//! The remembered library: a folder's books with their last results, so the
//! app opens where it left off and checks only what changed.
//!
//! A rescan reads only each file's size and modification time (17 000 books:
//! about 65 ms; hashing them all would read 26 GB). A book whose size and time
//! match its record keeps its result. A content hash is taken when a book is
//! validated (the file is then in the page cache) and is used only for the
//! few doubtful cases: a time that changed on unchanged content (a sync tool
//! touched it), and a book that moved or was renamed. Results are kept with
//! the epubveri version and profile that made them; when either differs,
//! nothing is reused.

use crate::engine::{self, BookResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

#[derive(Serialize, Deserialize)]
pub struct Cache {
    pub folder: PathBuf,
    pub epubveri: String,
    pub profile: Option<String>,
    pub books: Vec<BookResult>,
}

/// Size and modification time (nanoseconds since the epoch).
pub fn signature(path: &Path) -> Option<(u64, i128)> {
    let m = std::fs::metadata(path).ok()?;
    let t = m.modified().ok()?;
    let ns = t
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as i128)
        .unwrap_or(0);
    Some((m.len(), ns))
}

/// SHA-256 of a file's bytes, as hex.
pub fn sha256_file(path: &Path) -> Option<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Where a folder's results are kept: beside settings.toml, one file per folder.
pub fn cache_file(folder: &Path) -> Option<PathBuf> {
    use sha2::{Digest, Sha256};
    let dir = crate::prefs::path()?.parent()?.join("library");
    let key: String = Sha256::digest(folder.display().to_string().as_bytes())[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Some(dir.join(format!("{key}.json.gz")))
}

pub fn load(folder: &Path) -> Option<Cache> {
    let file = std::fs::File::open(cache_file(folder)?).ok()?;
    let gz = flate2::read::GzDecoder::new(std::io::BufReader::new(file));
    let mut c: Cache = serde_json::from_reader(gz).ok()?;
    // Up to gui-v0.9.1 a book a Kobo copy was made from was marked `kobo`.
    for r in &mut c.books {
        r.done.retain(|k| k != "kobo");
    }
    (c.folder == folder).then_some(c)
}

/// Write atomically (temp file, then rename).
pub fn save(cache: &Cache) -> Result<(), String> {
    let p = cache_file(&cache.folder).ok_or("no config folder")?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("gz.tmp");
    let file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut gz =
        flate2::write::GzEncoder::new(std::io::BufWriter::new(file), flate2::Compression::fast());
    serde_json::to_writer(&mut gz, cache).map_err(|e| e.to_string())?;
    gz.finish()
        .and_then(|mut w| std::io::Write::flush(&mut w))
        .map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

/// What became of a book that needed a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Its time changed but its content did not: the old result stands.
    Same,
    /// Renamed or moved: same content under a new path, old result kept.
    Moved,
    /// Not seen before: validated.
    New,
    /// Its content changed: validated again.
    Changed,
}

pub struct Task {
    pub index: usize,
    pub path: PathBuf,
    /// A result that may still hold, if the content's hash matches.
    pub prior: Option<BookResult>,
    /// The path was in the record (else the book is new or moved).
    pub known: bool,
}

pub struct Plan {
    pub paths: Vec<PathBuf>,
    pub results: Vec<Option<BookResult>>,
    pub tasks: Vec<Task>,
    /// Recorded books no longer in the folder.
    pub removed: usize,
}

/// Compare a fresh scan with the recorded results. `reuse` is false when the
/// rules changed (another epubveri or profile): then every book is a task.
pub fn plan(scanned: Vec<PathBuf>, recorded: &[BookResult], reuse: bool) -> Plan {
    let by_path: HashMap<&Path, &BookResult> =
        recorded.iter().map(|b| (b.path.as_path(), b)).collect();
    let mut results = vec![None; scanned.len()];
    let mut tasks = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut fresh = Vec::new();
    for (i, p) in scanned.iter().enumerate() {
        match by_path.get(p.as_path()) {
            Some(b) => {
                seen.insert(p.clone());
                if reuse && signature(p) == Some((b.size, b.mtime)) {
                    let mut r = (*b).clone();
                    r.index = i;
                    results[i] = Some(r);
                } else {
                    tasks.push(Task {
                        index: i,
                        path: p.clone(),
                        prior: reuse.then(|| (*b).clone()),
                        known: true,
                    });
                }
            }
            None => fresh.push(i),
        }
    }
    // Records whose path is gone, by size: a new path of the same size may be
    // the same book moved (its hash decides).
    let mut orphans: HashMap<u64, Vec<&BookResult>> = HashMap::new();
    for b in recorded.iter().filter(|b| !seen.contains(&b.path)) {
        orphans.entry(b.size).or_default().push(b);
    }
    for i in fresh {
        let p = &scanned[i];
        let prior = if reuse {
            signature(p)
                .and_then(|(size, _)| orphans.get_mut(&size))
                .and_then(|v| v.pop())
                .cloned()
        } else {
            None
        };
        tasks.push(Task {
            index: i,
            path: p.clone(),
            prior,
            known: false,
        });
    }
    let removed = orphans.values().map(Vec::len).sum();
    Plan {
        paths: scanned,
        results,
        tasks,
        removed,
    }
}

/// One task: keep the prior result when the content's hash matches it, else
/// validate.
pub fn run_one(t: &Task, profile: Option<&str>) -> (BookResult, Origin) {
    if let Some(prior) = &t.prior
        && !prior.hash.is_empty()
        && sha256_file(&t.path).as_deref() == Some(prior.hash.as_str())
    {
        let mut r = prior.clone();
        r.index = t.index;
        r.path = t.path.clone();
        if let Some((size, mtime)) = signature(&t.path) {
            r.size = size;
            r.mtime = mtime;
        }
        return (r, if t.known { Origin::Same } else { Origin::Moved });
    }
    let mut r = engine::validate_one(t.index, &t.path, profile);
    engine::cap_findings(&mut r);
    // The same book, changed: what was done to it still holds.
    if let Some(prior) = &t.prior {
        r.done.clone_from(&prior.done);
    }
    (
        r,
        if t.known {
            Origin::Changed
        } else {
            Origin::New
        },
    )
}

/// Run `tasks` on `workers` threads; `on_result` runs on a worker thread.
pub fn run(
    tasks: Vec<Task>,
    workers: usize,
    profile: Option<&'static str>,
    on_result: impl Fn(BookResult, Origin) + Send + Sync + 'static,
) -> engine::Job {
    let cancel = Arc::new(AtomicBool::new(false));
    let next = Arc::new(AtomicUsize::new(0));
    let tasks = Arc::new(tasks);
    let on_result = Arc::new(on_result);
    for _ in 0..workers.max(1) {
        let (cancel, next, tasks, on_result) = (
            cancel.clone(),
            next.clone(),
            tasks.clone(),
            on_result.clone(),
        );
        std::thread::spawn(move || {
            loop {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(t) = tasks.get(i) else { break };
                let (r, o) = run_one(t, profile);
                on_result(r, o);
            }
        });
    }
    engine::Job::new(cancel)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(dir: &Path, name: &str, body: &[u8]) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        p
    }

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("epublift-gui-lib-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// What a validation recorded, without validating (the plan never reads
    /// results, only path, size, time and hash).
    fn recorded(i: usize, p: &Path) -> BookResult {
        let mut r = engine::validate_one(i, p, None);
        r.hash = sha256_file(p).unwrap();
        r
    }

    #[test]
    fn unchanged_new_moved_removed_and_touched() {
        let d = tmp("plan");
        let a = book(&d, "a.epub", b"aaaa");
        let b = book(&d, "b.epub", b"bbbbbb");
        let c = book(&d, "c.epub", b"cc");
        let rec = vec![recorded(0, &a), recorded(1, &b), recorded(2, &c)];
        // b moves to b2; c goes; n arrives; a is touched but not changed.
        std::fs::rename(&b, d.join("b2.epub")).unwrap();
        std::fs::remove_file(&c).unwrap();
        book(&d, "n.epub", b"new book");
        let a_bytes = std::fs::read(&a).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&a, &a_bytes).unwrap();

        let plan = plan(engine::scan(&d), &rec, true);
        assert_eq!(plan.removed, 1, "c is gone");
        let mut got: Vec<(String, Origin)> = plan
            .tasks
            .iter()
            .map(|t| {
                let (_, o) = run_one(t, None);
                (
                    t.path.file_name().unwrap().to_string_lossy().into_owned(),
                    o,
                )
            })
            .collect();
        got.sort_by(|x, y| x.0.cmp(&y.0));
        assert_eq!(
            got,
            [
                ("a.epub".into(), Origin::Same),
                ("b2.epub".into(), Origin::Moved),
                ("n.epub".into(), Origin::New),
            ]
        );
        // Rules changed: nothing is reused.
        let again = super::plan(engine::scan(&d), &rec, false);
        assert_eq!(again.tasks.len(), 3);
        assert!(again.tasks.iter().all(|t| t.prior.is_none()));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn an_untouched_book_is_not_a_task() {
        let d = tmp("same");
        let a = book(&d, "a.epub", b"aaaa");
        let rec = vec![recorded(0, &a)];
        let plan = plan(engine::scan(&d), &rec, true);
        assert!(plan.tasks.is_empty());
        assert!(plan.results[0].is_some());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
