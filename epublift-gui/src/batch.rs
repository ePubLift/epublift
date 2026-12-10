//! The Library's work on many books at once: Repair all (the fixes that need
//! no decision, written over each book once its original is kept) and
//! Organize by author (each book moved into a folder named after its first
//! author). Both can be undone. Everything here runs on worker threads and
//! hands back plain data.
//!
//! The originals a batch repair replaces go to `.epublift-backup/<time>/`
//! inside the library folder, under their own path there: a rename on the
//! same volume, never a copy, and a folder that works on a memory card,
//! where Windows has no Recycle Bin. The folder is hidden, so the Library's
//! scan and an e-reader's both pass it by.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::engine;

/// The folder in the library that keeps the originals of a batch repair.
pub const BACKUP_DIR: &str = ".epublift-backup";

/// epubsana passes per book, as in the CLI: a fix can let the validator
/// reach what was behind it.
const MAX_PASSES: usize = 3;

// ---------------------------------------------------------------------------
// Repair all

/// What a batch repair did to one book.
#[derive(Debug, Clone, PartialEq)]
pub enum Repaired {
    /// Written over; the original is at `backup`. `valid`: no error is left.
    Done { backup: PathBuf, valid: bool },
    /// No fix that needs no decision applied: the book is as it was (open it
    /// in Repair to decide the rest).
    Untouched,
    /// The fixes left more errors than before: nothing was written.
    Worse,
    /// The book could not be read or written; it is as it was.
    Failed(String),
}

/// Where this run keeps its originals: `.epublift-backup/<UTC time>` in the
/// library, a new folder each run.
pub fn backup_root(library: &Path) -> PathBuf {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (y, m, d) = crate::dates::civil(secs.div_euclid(86_400));
    let t = secs.rem_euclid(86_400);
    let base = library.join(BACKUP_DIR).join(format!(
        "{y:04}-{m:02}-{d:02}_{:02}-{:02}-{:02}",
        t / 3600,
        t / 60 % 60,
        t % 60
    ));
    (1..)
        .map(|n| {
            if n == 1 {
                base.clone()
            } else {
                PathBuf::from(format!("{}-{n}", base.display()))
            }
        })
        .find(|p| !p.exists())
        .expect("a free name")
}

/// Repair `book` with every fix that needs no decision (all of them with
/// `decide`) and write the result
/// over it; the original moves to `backup_root`, under its path in `library`.
/// The book is replaced whole or not at all.
/// `decide`: the fixes that need a decision are approved too (epubsana's
/// own choice, as `epublift repair -y` does).
pub fn repair_in_place(book: &Path, library: &Path, backup_root: &Path, decide: bool) -> Repaired {
    struct Decline(bool);
    impl epubsana::Confirmer for Decline {
        fn decide(&mut self, _: &epubsana::ProposedFix) -> epubsana::Decision {
            if self.0 {
                epubsana::Decision::Approve
            } else {
                epubsana::Decision::Reject
            }
        }
    }
    let bytes = match std::fs::read(book) {
        Ok(b) => b,
        Err(e) => return Repaired::Failed(e.to_string()),
    };
    let mut ws = match epubsana::Workspace::load(&bytes) {
        Ok(w) => w,
        Err(e) => return Repaired::Failed(e.to_string()),
    };
    let (mut before, mut after, mut changed) = (None, 0, false);
    for _ in 0..MAX_PASSES {
        let pass = match epubsana::repair(
            &mut ws,
            epubsana::Goal::Valid,
            epubsana::Policy::AutoSafeThenAsk,
            &mut Decline(decide),
        ) {
            Ok(p) => p,
            Err(e) => return Repaired::Failed(e.to_string()),
        };
        before.get_or_insert(pass.fatals_before + pass.errors_before);
        after = pass.fatals_after + pass.errors_after;
        if !pass.changed() {
            break;
        }
        changed = true;
    }
    if !changed {
        return Repaired::Untouched;
    }
    if after > before.unwrap_or(0) {
        return Repaired::Worse;
    }
    let out = match ws.serialize() {
        Ok(b) => b,
        Err(e) => return Repaired::Failed(e.to_string()),
    };
    // Beside the book, so the last step is a rename on its own volume.
    let temp = hidden_beside(book);
    if let Err(e) = std::fs::write(&temp, out) {
        let _ = std::fs::remove_file(&temp);
        return Repaired::Failed(e.to_string());
    }
    let backup = match swap_in(book, &temp, library, backup_root) {
        Ok(b) => b,
        Err(e) => return Repaired::Failed(e),
    };
    Repaired::Done {
        backup,
        valid: after == 0,
    }
}

/// Put `temp` (a new version of `book`, written beside it) in its place; the
/// original moves to `backup_root`, under its path in `library`, and that
/// path is returned. On failure the book is as it was and `temp` is gone.
pub fn swap_in(
    book: &Path,
    temp: &Path,
    library: &Path,
    backup_root: &Path,
) -> Result<PathBuf, String> {
    let rel = book
        .strip_prefix(library)
        .map(Path::to_path_buf)
        .unwrap_or_else(|_| book.file_name().map(PathBuf::from).unwrap_or_default());
    let backup = backup_root.join(rel);
    let kept = backup
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::rename(book, &backup));
    if let Err(e) = kept {
        let _ = std::fs::remove_file(temp);
        return Err(e.to_string());
    }
    if let Err(e) = std::fs::rename(temp, book) {
        let _ = std::fs::rename(&backup, book);
        let _ = std::fs::remove_file(temp);
        return Err(e.to_string());
    }
    Ok(backup)
}

/// Undo a batch repair of `book`: its original comes back from `backup` in
/// place of the repaired one. Folders the run made and left empty go.
pub fn put_back(book: &Path, backup: &Path, backup_root: &Path) -> Result<(), String> {
    std::fs::rename(backup, book).map_err(|e| e.to_string())?;
    remove_empty_up(backup.parent(), backup_root.parent());
    Ok(())
}

/// A free hidden name beside `book`.
pub fn hidden_beside(book: &Path) -> PathBuf {
    let dir = book.parent().map(Path::to_path_buf).unwrap_or_default();
    let name = book
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    (1..)
        .map(|n| dir.join(format!(".{name}.epublift-{n}.tmp.epub")))
        .find(|p| !p.exists())
        .expect("a free name")
}

/// Remove `dir` and the folders above it while they are empty, up to and
/// not including `stop` (an absent `stop`: only `dir`).
fn remove_empty_up(dir: Option<&Path>, stop: Option<&Path>) {
    let mut d = dir.map(Path::to_path_buf);
    while let Some(cur) = d {
        if Some(cur.as_path()) == stop || std::fs::remove_dir(&cur).is_err() {
            break;
        }
        d = cur.parent().map(Path::to_path_buf);
        if stop.is_none() {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// Organize by author

/// A book's first author (a creator with no role, or `aut`) and its sort
/// name when the book gives one. `None`: no author, or unreadable.
pub fn first_author(book: &Path) -> Author {
    let m = epublift::read_metadata(book).ok()?;
    let c = m.creators.iter().find(|c| {
        !c.name.trim().is_empty()
            && c.role
                .as_deref()
                .is_none_or(|r| r.trim().is_empty() || r.eq_ignore_ascii_case("aut"))
    })?;
    // Some books put every author in one field: "Craig; Risi".
    let first = |s: &str| s.split(';').next().unwrap_or("").trim().to_string();
    let name = first(&c.name);
    if is_placeholder(&name) {
        return None;
    }
    let sort = c.file_as.as_deref().map(first).filter(|s| !s.is_empty());
    Some((name, sort))
}

/// A name that stands for no author ("Unknown", as some tools write it).
fn is_placeholder(name: &str) -> bool {
    matches!(
        author_key(name).as_str(),
        "" | "unknown" | "unknownauthor" | "authorunknown"
    )
}

/// A book's first author and sort name, as [`first_author`] reads it.
pub type Author = Option<(String, Option<String>)>;

/// What [`apply`] did: the moves made, and those refused with the reason.
pub type Applied = (Vec<Move>, Vec<(Move, String)>);

/// How an author's folder is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    /// "Jane Austen", as the book writes it.
    #[default]
    Name,
    /// "Austen, Jane": the book's sort name, else the last word first.
    Sort,
}

/// One book's move (and its KOReader `.sdr` folder's, when it has one).
#[derive(Debug, Clone, PartialEq)]
pub struct Move {
    pub from: PathBuf,
    pub to: PathBuf,
    pub sidecar: Option<(PathBuf, PathBuf)>,
}

#[derive(Debug, Clone, Default)]
pub struct OrgPlan {
    /// Sorted by author folder, then file name.
    pub moves: Vec<Move>,
    /// Books already in their author's folder.
    pub in_place: usize,
    /// Books without an author (or unreadable): they stay where they are.
    pub no_author: usize,
    /// Author folders the books go to (some may exist already).
    pub folders: usize,
}

/// The key that tells two spellings of one author apart from two authors:
/// "Surname, Given" turned round, accents, case, dots and spaces dropped
/// ("J.R.R. Tolkien", "J. R. R. Tolkien" and "Tolkien, J.R.R." are one).
pub fn author_key(name: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    use unicode_normalization::char::is_combining_mark;
    let name = name.trim();
    let turned = match name.split_once(',') {
        Some((last, first)) if !first.contains(',') && !first.trim().is_empty() => {
            format!("{} {}", first.trim(), last.trim())
        }
        _ => name.to_string(),
    };
    turned
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// "Surname, Given" written as "Given Surname" (the name in a book whose
/// only author field is its sort name).
fn display_form(name: &str) -> String {
    match name.split_once(',') {
        Some((last, first)) if !first.contains(',') && !first.trim().is_empty() => {
            format!("{} {}", first.trim(), last.trim())
        }
        _ => name.trim().to_string(),
    }
}

/// A folder name every system takes: no reserved character, no reserved
/// Windows name, no dot at either end, at most 80 characters.
fn folder_name(s: &str) -> Option<String> {
    use unicode_normalization::UnicodeNormalization;
    let s: String = crate::naming::clean(s).nfc().collect();
    let s = crate::naming::cut(&s, 80, 200);
    if s.is_empty() {
        return None;
    }
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit());
    Some(if reserved { format!("{s}_") } else { s })
}

/// The file name's base and extension, with `.kepub.epub` kept whole.
pub fn split_ext(name: &str) -> (&str, &str) {
    let lower = name.to_ascii_lowercase();
    let n = if lower.ends_with(".kepub.epub") {
        ".kepub.epub".len()
    } else {
        lower.rfind('.').map_or(0, |i| name.len() - i)
    };
    name.split_at(name.len() - n)
}

/// KOReader keeps a book's notes and progress in `<name without its last
/// extension>.sdr` beside it.
pub fn sidecar_of(book: &Path) -> PathBuf {
    book.with_extension("sdr")
}

/// Plan the moves of `books` (each with its first author, as
/// [`first_author`] reads it) into `<library>/<author>/`. Nothing is moved.
/// A taken name gets "-2", "-3" … (with its `.sdr` folder too); a book in
/// its author's folder stays.
pub fn plan(library: &Path, books: &[(PathBuf, Author)], style: Style) -> OrgPlan {
    // One group per author key; its folder is named after the spelling most
    // of its books use (ties: the first in order).
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    let mut no_author = 0;
    for (i, (_, a)) in books.iter().enumerate() {
        match a {
            Some((name, _)) if !author_key(name).is_empty() => {
                groups.entry(author_key(name)).or_default().push(i)
            }
            _ => no_author += 1,
        }
    }
    let most = |v: Vec<String>| -> Option<String> {
        let mut count: HashMap<&str, usize> = HashMap::new();
        for s in &v {
            *count.entry(s.as_str()).or_default() += 1;
        }
        let mut best: Vec<(&str, usize)> = count.into_iter().collect();
        best.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        best.first().map(|(s, _)| s.to_string())
    };
    let mut folder_of: HashMap<usize, String> = HashMap::new();
    let mut folders: HashSet<String> = HashSet::new();
    for idx in groups.values() {
        let names: Vec<String> = idx
            .iter()
            .filter_map(|&i| books[i].1.as_ref().map(|(n, _)| display_form(n)))
            .collect();
        let shown = most(names).unwrap_or_default();
        let label = match style {
            Style::Name => shown,
            Style::Sort => {
                let sorts: Vec<String> = idx
                    .iter()
                    .filter_map(|&i| books[i].1.as_ref().and_then(|(_, s)| s.clone()))
                    .collect();
                most(sorts).unwrap_or_else(|| engine::sort_name_for(&shown))
            }
        };
        let Some(f) = folder_name(&label) else {
            no_author += idx.len();
            continue;
        };
        folders.insert(f.to_lowercase());
        for &i in idx {
            folder_of.insert(i, f.clone());
        }
    }
    // Names taken by this plan (lower case: most cards and Macs do not tell
    // case apart).
    let mut taken: HashSet<PathBuf> = HashSet::new();
    let lc = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    let mut moves = Vec::new();
    let mut in_place = 0;
    let mut order: Vec<usize> = folder_of.keys().copied().collect();
    order.sort_by(|a, b| {
        folder_of[a]
            .to_lowercase()
            .cmp(&folder_of[b].to_lowercase())
            .then(books[*a].0.file_name().cmp(&books[*b].0.file_name()))
    });
    for i in order {
        let from = &books[i].0;
        let dir = library.join(&folder_of[&i]);
        if from.parent().map(lc) == Some(lc(&dir)) {
            in_place += 1;
            continue;
        }
        let name = from
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (base, ext) = split_ext(&name);
        let has_sidecar = sidecar_of(from).is_dir();
        let to = (1..)
            .map(|n| {
                dir.join(if n == 1 {
                    format!("{base}{ext}")
                } else {
                    format!("{base}-{n}{ext}")
                })
            })
            .find(|p| {
                !p.exists() && !taken.contains(&lc(p)) && (!has_sidecar || !sidecar_of(p).exists())
            })
            .expect("a free name");
        taken.insert(lc(&to));
        let sidecar = has_sidecar.then(|| (sidecar_of(from), sidecar_of(&to)));
        moves.push(Move {
            from: from.clone(),
            to,
            sidecar,
        });
    }
    OrgPlan {
        moves,
        in_place,
        no_author,
        folders: folders.len(),
    }
}

/// Make the moves, one by one; a book is never moved over a file. The
/// folders the books left are removed when that left them empty, up to the
/// library. Returns the moves made and those refused, with the reason.
pub fn apply(library: &Path, moves: &[Move]) -> Applied {
    let mut done = Vec::new();
    let mut failed = Vec::new();
    for m in moves {
        match move_one(&m.from, &m.to, m.sidecar.as_ref()) {
            Ok(()) => {
                remove_empty_up(m.from.parent(), Some(library));
                done.push(m.clone());
            }
            Err(e) => failed.push((m.clone(), e)),
        }
    }
    (done, failed)
}

/// Undo `moves` (the ones [`apply`] made): each book goes back where it
/// was; author folders left empty are removed.
pub fn undo(library: &Path, moves: &[Move]) -> (usize, Vec<String>) {
    let mut back = 0;
    let mut errors = Vec::new();
    for m in moves.iter().rev() {
        let side = m.sidecar.as_ref().map(|(a, b)| (b.clone(), a.clone()));
        match move_one(&m.to, &m.from, side.as_ref()) {
            Ok(()) => {
                remove_empty_up(m.to.parent(), Some(library));
                back += 1;
            }
            Err(e) => errors.push(e),
        }
    }
    (back, errors)
}

fn move_one(from: &Path, to: &Path, sidecar: Option<&(PathBuf, PathBuf)>) -> Result<(), String> {
    if to.exists() && !case_only(from, to) {
        return Err(format!("{} exists", to.display()));
    }
    if let Some((sf, st)) = sidecar
        && st.exists()
        && !case_only(sf, st)
    {
        return Err(format!("{} exists", st.display()));
    }
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    rename_one(from, to)?;
    if let Some((sf, st)) = sidecar
        && sf.exists()
        && let Err(e) = rename_one(sf, st)
    {
        // The book without its notes would lose them: it goes back.
        let _ = rename_one(to, from);
        return Err(e);
    }
    Ok(())
}

/// Two paths that differ only in letter case: on most Macs, Windows and
/// memory cards they name one file.
fn case_only(a: &Path, b: &Path) -> bool {
    a != b && a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Rename `from` to `to`, never over another file. A change of letter case
/// only goes through a hidden name: where the system tells case apart and
/// `to` is another file, the book goes back and the rename is refused.
fn rename_one(from: &Path, to: &Path) -> Result<(), String> {
    if !case_only(from, to) {
        return std::fs::rename(from, to).map_err(|e| e.to_string());
    }
    let temp = hidden_beside(from);
    std::fs::rename(from, &temp).map_err(|e| e.to_string())?;
    if to.exists() {
        let _ = std::fs::rename(&temp, from);
        return Err(format!("{} exists", to.display()));
    }
    std::fs::rename(&temp, to).map_err(|e| {
        let _ = std::fs::rename(&temp, from);
        e.to_string()
    })
}

// ---------------------------------------------------------------------------
// Workers

/// A run on worker threads: cancel it, and see when every thread is done.
pub struct Run {
    pub job: engine::Job,
    workers: usize,
    ended: Arc<AtomicUsize>,
}

impl Run {
    /// Every worker has stopped (all done, or cancelled and the books in
    /// flight finished).
    pub fn ended(&self) -> bool {
        self.ended.load(Ordering::Acquire) >= self.workers
    }
}

/// Run `work` over `items` on `workers` threads; `on_result` (item index,
/// result) runs on a worker thread. Cancel stops after the books in flight.
pub fn run<T, R>(
    items: Vec<T>,
    workers: usize,
    work: impl Fn(&T) -> R + Send + Sync + 'static,
    on_result: impl Fn(usize, R) + Send + Sync + 'static,
) -> Run
where
    T: Send + Sync + 'static,
    R: Send + 'static,
{
    let cancel = Arc::new(AtomicBool::new(false));
    let next = Arc::new(AtomicUsize::new(0));
    let items = Arc::new(items);
    let work = Arc::new(work);
    let on_result = Arc::new(on_result);
    let workers = workers.max(1);
    let ended = Arc::new(AtomicUsize::new(0));
    for _ in 0..workers {
        let (cancel, next, items, work, on_result, ended) = (
            cancel.clone(),
            next.clone(),
            items.clone(),
            work.clone(),
            on_result.clone(),
            ended.clone(),
        );
        std::thread::spawn(move || {
            loop {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(t) = items.get(i) else { break };
                on_result(i, work(t));
            }
            ended.fetch_add(1, Ordering::Release);
        });
    }
    Run {
        job: engine::Job::new(cancel),
        workers,
        ended,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("epublift-gui-batch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn author(n: &str) -> Author {
        Some((n.to_string(), None))
    }

    #[test]
    fn spellings_of_one_author_share_a_key() {
        let k = author_key("J. R. R. Tolkien");
        assert_eq!(author_key("J.R.R. Tolkien"), k);
        assert_eq!(author_key("Tolkien, J.R.R."), k);
        assert_eq!(
            author_key("Gabriel García Márquez"),
            author_key("Gabriel Garcia Marquez")
        );
        assert_ne!(author_key("Jane Austen"), author_key("Austen Jane Smith"));
        assert_eq!(author_key("村上 春樹"), author_key("村上春樹"));
    }

    #[test]
    fn placeholders_are_no_author() {
        assert!(is_placeholder("Unknown"));
        assert!(is_placeholder("Unknown Author"));
        assert!(!is_placeholder("Anonymous"));
    }

    #[test]
    fn folder_names_are_safe_everywhere() {
        assert_eq!(folder_name("AC/DC: Live").unwrap(), "AC - DC - Live");
        assert_eq!(folder_name("Con").unwrap(), "Con_");
        assert_eq!(folder_name("COM1").unwrap(), "COM1_");
        assert_eq!(folder_name("...").as_deref(), None);
        assert!(folder_name(&"a".repeat(300)).unwrap().chars().count() <= 80);
    }

    #[test]
    fn plan_groups_by_author_and_keeps_names_free() {
        let d = tmp("plan");
        let lib = d.join("lib");
        std::fs::create_dir_all(lib.join("Jane Austen")).unwrap();
        std::fs::create_dir_all(lib.join("misc")).unwrap();
        let p = |r: &str| lib.join(r);
        for f in [
            "Jane Austen/Emma.epub",
            "misc/Emma.epub",
            "pp.epub",
            "pp.sdr/x",
            "lotr.kepub.epub",
            "hobbit.epub",
            "anon.epub",
        ] {
            let path = p(f);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"x").unwrap();
        }
        let books = vec![
            (p("Jane Austen/Emma.epub"), author("Jane Austen")),
            (p("misc/Emma.epub"), author("Austen, Jane")),
            (p("pp.epub"), author("Jane Austen")),
            (p("lotr.kepub.epub"), author("J.R.R. Tolkien")),
            (p("hobbit.epub"), author("J. R. R. Tolkien")),
            (p("anon.epub"), None),
        ];
        let plan = plan(&lib, &books, Style::Name);
        assert_eq!(plan.in_place, 1);
        assert_eq!(plan.no_author, 1);
        assert_eq!(plan.folders, 2);
        let to: Vec<String> = plan
            .moves
            .iter()
            .map(|m| m.to.strip_prefix(&lib).unwrap().display().to_string())
            .collect();
        assert!(
            to.contains(&"Jane Austen/Emma-2.epub".to_string()),
            "{to:?}"
        );
        assert!(to.contains(&"Jane Austen/pp.epub".to_string()));
        assert!(to.iter().any(|t| t.ends_with("/lotr.kepub.epub")));
        let pp = plan.moves.iter().find(|m| m.from == p("pp.epub")).unwrap();
        assert_eq!(pp.sidecar, Some((p("pp.sdr"), p("Jane Austen/pp.sdr"))));
        // By sort name.
        let sorted = super::plan(&lib, &books, Style::Sort);
        assert!(
            sorted
                .moves
                .iter()
                .any(|m| m.to.starts_with(lib.join("Austen, Jane")))
        );

        // Apply, then undo: everything is back, the new folders are gone.
        let (done, failed) = apply(&lib, &plan.moves);
        assert!(failed.is_empty(), "{failed:?}");
        assert!(p("Jane Austen/pp.sdr/x").exists());
        assert!(!p("misc").exists(), "an emptied folder goes");
        let (back, errors) = undo(&lib, &done);
        assert_eq!((back, errors.len()), (done.len(), 0));
        assert!(p("pp.sdr/x").exists() && p("misc/Emma.epub").exists());
        assert!(p("Jane Austen/Emma.epub").exists());
        let tolkien = plan
            .moves
            .iter()
            .find(|m| m.from == p("hobbit.epub"))
            .unwrap();
        assert!(!tolkien.to.parent().unwrap().exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_move_never_writes_over_a_file() {
        let d = tmp("over");
        std::fs::write(d.join("a.epub"), b"a").unwrap();
        std::fs::create_dir_all(d.join("X")).unwrap();
        std::fs::write(d.join("X/a.epub"), b"other").unwrap();
        let m = Move {
            from: d.join("a.epub"),
            to: d.join("X/a.epub"),
            sidecar: None,
        };
        let (done, failed) = apply(&d, &[m]);
        assert!(done.is_empty() && failed.len() == 1);
        assert_eq!(std::fs::read(d.join("X/a.epub")).unwrap(), b"other");
        assert!(d.join("a.epub").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn repair_keeps_the_original_and_undo_brings_it_back() {
        let d = tmp("repair");
        let lib = d.join("lib");
        std::fs::create_dir_all(lib.join("sub")).unwrap();
        let book = lib.join("sub/broken.epub");
        std::fs::copy(crate::repair::tests::broken_book(&d), &book).unwrap();
        let original = std::fs::read(&book).unwrap();
        let root = backup_root(&lib);
        assert!(root.starts_with(lib.join(BACKUP_DIR)));
        let r = repair_in_place(&book, &lib, &root, false);
        let Repaired::Done { backup, valid } = r else {
            panic!("{r:?}")
        };
        // The repeated spine entry needs a decision: an error is left.
        assert!(!valid);
        assert_eq!(backup, root.join("sub/broken.epub"));
        assert_eq!(std::fs::read(&backup).unwrap(), original);
        assert_ne!(std::fs::read(&book).unwrap(), original);
        // Nothing but the book in its folder (no temporary file left).
        assert_eq!(std::fs::read_dir(lib.join("sub")).unwrap().count(), 1);
        // Hidden: the Library does not list the original.
        assert_eq!(engine::scan(&lib), std::slice::from_ref(&book));
        // Only the decision is left: a second run changes nothing.
        let root2 = backup_root(&lib);
        assert_eq!(
            repair_in_place(&book, &lib, &root2, false),
            Repaired::Untouched
        );
        // All fixes: the decision is taken too, and the book is valid.
        let root3 = backup_root(&lib);
        let all = repair_in_place(&book, &lib, &root3, true);
        assert!(matches!(all, Repaired::Done { valid: true, .. }), "{all:?}");
        let Repaired::Done { backup: b3, .. } = all else {
            unreachable!()
        };
        put_back(&book, &b3, &root3).unwrap();
        put_back(&book, &backup, &root).unwrap();
        assert_eq!(std::fs::read(&book).unwrap(), original);
        assert!(!root.exists(), "the run's emptied folder goes");
        std::fs::remove_dir_all(&d).unwrap();
    }
}

/// A measurement over a real folder, on a copy: `BATCH_SHELF=<dir>` (it is
/// changed: repaired, then put back; organized, then moved back).
#[cfg(test)]
mod shelf {
    use super::*;

    #[test]
    #[ignore]
    fn shelf_repair_and_organize() {
        let Some(lib) = std::env::var_os("BATCH_SHELF").map(PathBuf::from) else {
            return;
        };
        let books = engine::scan(&lib);
        let hashes: Vec<String> = books
            .iter()
            .map(|b| crate::library::sha256_file(b).unwrap())
            .collect();
        // Which books the Library sends to Repair (errors, no metadata gap).
        let t0 = std::time::Instant::now();
        let to_repair: Vec<PathBuf> = books
            .iter()
            .filter(|b| {
                let r = engine::validate_one(0, b, None);
                r.status == engine::Status::Errors || r.status == engine::Status::Unreadable
            })
            .cloned()
            .collect();
        eprintln!(
            "{} books, {} with errors ({:?})",
            books.len(),
            to_repair.len(),
            t0.elapsed()
        );
        let root = backup_root(&lib);
        let got = std::sync::Mutex::new(Vec::new());
        let t0 = std::time::Instant::now();
        let workers = engine::default_workers();
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(b) = to_repair.get(i) else { break };
                        let before = engine::validate_one(0, b, None).errors;
                        let all = std::env::var_os("BATCH_DECIDE").is_some();
                        let r = repair_in_place(b, &lib, &root, all);
                        let after = engine::validate_one(0, b, None).errors;
                        got.lock().unwrap().push((b.clone(), r, before, after));
                    }
                });
            }
        });
        let got = got.into_inner().unwrap();
        let count = |f: &dyn Fn(&Repaired) -> bool| got.iter().filter(|g| f(&g.1)).count();
        let done = count(&|r| matches!(r, Repaired::Done { .. }));
        let valid = count(&|r| matches!(r, Repaired::Done { valid: true, .. }));
        let worse_after = got
            .iter()
            .filter(|g| matches!(g.1, Repaired::Done { .. }) && g.3 > g.2)
            .count();
        let (eb, ea): (usize, usize) = got
            .iter()
            .filter(|g| matches!(g.1, Repaired::Done { .. }))
            .fold((0, 0), |(a, b), g| (a + g.2, b + g.3));
        eprintln!(
            "repair: {:?} on {workers} workers; done {done} (valid {valid}), untouched {}, worse {}, failed {}; errors in repaired books {eb} -> {ea}; more errors by epubveri after: {worse_after}",
            t0.elapsed(),
            count(&|r| matches!(r, Repaired::Untouched)),
            count(&|r| matches!(r, Repaired::Worse)),
            count(&|r| matches!(r, Repaired::Failed(_))),
        );
        for g in &got {
            if let Repaired::Failed(e) = &g.1 {
                eprintln!("  failed: {e}");
            }
        }
        assert_eq!(
            engine::scan(&lib).len(),
            books.len(),
            "backups are not listed"
        );
        for g in &got {
            if let Repaired::Done { backup, .. } = &g.1 {
                put_back(&g.0, backup, &root).unwrap();
            }
        }
        assert!(
            !lib.join(BACKUP_DIR)
                .join(root.file_name().unwrap())
                .exists()
        );

        // Organize.
        let t0 = std::time::Instant::now();
        let authors: Vec<(PathBuf, Author)> =
            books.iter().map(|b| (b.clone(), first_author(b))).collect();
        let read = t0.elapsed();
        for style in [Style::Name, Style::Sort] {
            let p = plan(&lib, &authors, style);
            eprintln!(
                "organize {style:?}: authors read in {read:?}; {} moves into {} folders, {} in place, {} without author, {} renamed for a taken name",
                p.moves.len(),
                p.folders,
                p.in_place,
                p.no_author,
                p.moves
                    .iter()
                    .filter(|m| m.to.file_name() != m.from.file_name())
                    .count()
            );
        }
        let p = plan(&lib, &authors, Style::Name);
        if std::env::var_os("BATCH_FOLDERS").is_some() {
            let mut f: Vec<String> = p
                .moves
                .iter()
                .map(|m| {
                    m.to.parent()
                        .unwrap()
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            f.sort();
            f.dedup();
            eprintln!("{}", f.join("\n"));
        }
        let t0 = std::time::Instant::now();
        let (done, failed) = apply(&lib, &p.moves);
        eprintln!(
            "moved {} ({} refused) in {:?}",
            done.len(),
            failed.len(),
            t0.elapsed()
        );
        let (back, errors) = undo(&lib, &done);
        eprintln!("moved back {back} ({} refused)", errors.len());
        let again = engine::scan(&lib);
        assert_eq!(again, books, "every book back in its place");
        for (b, h) in books.iter().zip(&hashes) {
            assert_eq!(
                &crate::library::sha256_file(b).unwrap(),
                h,
                "{}",
                b.display()
            );
        }
    }
}
