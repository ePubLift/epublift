//! Report a problem: what the app noticed during this run (the errors it
//! showed, the mode they came from), a crash from the last run, and the
//! report built from them. Nothing here is sent anywhere: the person reads
//! the whole report, then opens it on GitHub or copies it.

use std::collections::VecDeque;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// How many of the run's errors a report keeps (the newest).
const KEEP: usize = 10;
/// A crash file larger than this is cut (a backtrace can be long).
const CRASH_MAX: usize = 12_000;
/// GitHub refuses a new-issue address much longer than this.
const URL_MAX: usize = 7_500;
pub const ISSUES: &str = "https://github.com/ePubLift/epublift/issues/new";

#[derive(Clone, Debug, PartialEq)]
pub struct Noted {
    /// Seconds into the run.
    pub at: u64,
    pub mode: &'static str,
    /// The message's id (`save-failed`, …), so the report reads the same in
    /// every language.
    pub key: String,
    pub reason: String,
}

struct Log {
    start: Option<std::time::Instant>,
    mode: &'static str,
    errors: VecDeque<Noted>,
}

static LOG: Mutex<Log> = Mutex::new(Log {
    start: None,
    mode: "Library",
    errors: VecDeque::new(),
});

fn log() -> std::sync::MutexGuard<'static, Log> {
    LOG.lock().unwrap_or_else(|e| e.into_inner())
}

/// The mode the person works in (not Settings, where the report is made).
pub fn set_mode(mode: &'static str) {
    let mut l = log();
    l.start.get_or_insert_with(std::time::Instant::now);
    l.mode = mode;
}

pub fn mode() -> &'static str {
    log().mode
}

/// An error the app showed. Messages are drawn every frame, so one already
/// kept is not kept again.
pub fn error(key: &str, reason: &str) {
    let mut l = log();
    if l.errors.iter().any(|e| e.key == key && e.reason == reason) {
        return;
    }
    let at = l.start.map_or(0, |s| s.elapsed().as_secs());
    let mode = l.mode;
    l.errors.push_back(Noted {
        at,
        mode,
        key: key.to_string(),
        reason: reason.to_string(),
    });
    while l.errors.len() > KEEP {
        l.errors.pop_front();
    }
}

pub fn errors() -> Vec<Noted> {
    log().errors.iter().cloned().collect()
}

/// Where a crash is written: beside settings.toml.
pub fn crash_path() -> Option<PathBuf> {
    crate::prefs::path().and_then(|p| p.parent().map(|d| d.join("crash.txt")))
}

/// On a panic, keep its message, place and backtrace in memory (for a report
/// made in this run) and in the crash file (for the next run, when the app
/// did not survive it). The default hook still runs.
pub fn install_crash_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".to_string());
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        error("panic", &format!("{what} at {place} (thread {thread})"));
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let mut text = format!(
            "ePubLift {} panicked in thread {thread}: {what}\nat {place}\nmode: {}\n\n{bt}",
            env!("CARGO_PKG_VERSION"),
            mode()
        );
        if text.len() > CRASH_MAX {
            let mut cut = CRASH_MAX;
            while !text.is_char_boundary(cut) {
                cut -= 1;
            }
            text.truncate(cut);
            text.push_str("\n…");
        }
        if let Some(p) = crash_path() {
            let _ = std::fs::write(p, text);
        }
        prev(info);
    }));
}

/// The last run's crash, if it left one; the file is removed once read, so
/// it is offered once.
pub fn take_crash() -> Option<String> {
    let p = crash_path()?;
    let text = std::fs::read_to_string(&p).ok()?;
    let _ = std::fs::remove_file(&p);
    (!text.trim().is_empty()).then_some(text)
}

/// The app closed normally: a panic it survived is no crash.
pub fn clean_exit() {
    if let Some(p) = crash_path() {
        let _ = std::fs::remove_file(p);
    }
}

/// The operating system and its version, as far as it says.
pub fn system() -> String {
    let arch = std::env::consts::ARCH;
    let version = if cfg!(target_os = "macos") {
        std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .ok()
            .map(|o| format!("macOS {}", String::from_utf8_lossy(&o.stdout).trim()))
    } else if cfg!(windows) {
        crate::temp::no_window(&mut std::process::Command::new("cmd"))
            .args(["/C", "ver"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    } else {
        std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find_map(|l| l.strip_prefix("PRETTY_NAME="))
                    .map(|v| v.trim_matches('"').to_string())
            })
    };
    let version = version
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| std::env::consts::OS.to_string());
    format!("{version} ({arch})")
}

/// What a report says about a book: its shape, never its words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub file_name: String,
    pub size: u64,
    pub epub_version: String,
    /// File extensions inside the book and how many of each.
    pub files: Vec<(String, usize)>,
    /// Validation findings by id, when the book was checked.
    pub findings: Vec<(String, usize)>,
}

/// Read `path`'s shape: size, the package's version, the files inside by
/// extension. `checked` adds what validation found.
pub fn book(path: &Path, checked: Option<&crate::engine::BookResult>) -> Option<Book> {
    let meta = std::fs::metadata(path).ok()?;
    let mut b = Book {
        file_name: path.file_name()?.to_string_lossy().into_owned(),
        size: meta.len(),
        ..Book::default()
    };
    if let Ok(f) = std::fs::File::open(path)
        && let Ok(mut z) = zip::ZipArchive::new(f)
    {
        let mut by: std::collections::BTreeMap<String, usize> = Default::default();
        let mut opf = None;
        for i in 0..z.len() {
            let Ok(e) = z.by_index(i) else { continue };
            let Ok(name) = e.name().map(|n| n.to_string()) else {
                continue;
            };
            if e.is_dir() {
                continue;
            }
            let ext = Path::new(&name)
                .extension()
                .map(|x| x.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_else(|| "(none)".into());
            if ext == "opf" && opf.is_none() {
                opf = Some(name);
            }
            *by.entry(ext).or_default() += 1;
        }
        b.files = by.into_iter().collect();
        b.files.sort_by(|a, c| c.1.cmp(&a.1).then(a.0.cmp(&c.0)));
        if let Some(name) = opf
            && let Ok(mut e) = z.by_name(&name)
        {
            let mut head = vec![0u8; 4096];
            let n = e.read(&mut head).unwrap_or(0);
            let head = String::from_utf8_lossy(&head[..n]);
            b.epub_version = package_version(&head).unwrap_or_default();
        }
    }
    if let Some(r) = checked {
        if b.epub_version.is_empty() {
            b.epub_version = r.epub_version.clone();
        }
        let mut by: std::collections::BTreeMap<String, usize> = Default::default();
        if r.kinds.is_empty() {
            for f in &r.findings {
                *by.entry(f.id.clone()).or_default() += 1;
            }
        } else {
            for (id, _, n) in &r.kinds {
                *by.entry(id.clone()).or_default() += n;
            }
        }
        b.findings = by.into_iter().collect();
        b.findings.sort_by(|a, c| c.1.cmp(&a.1).then(a.0.cmp(&c.0)));
    }
    Some(b)
}

/// The `version` attribute of the `<package>` element in the head of an OPF.
fn package_version(opf: &str) -> Option<String> {
    let at = opf.find("<package")?;
    let tag = &opf[at..at + opf[at..].find('>')?];
    let v = tag.find("version")?;
    let rest = tag[v + 7..].trim_start().strip_prefix('=')?.trim_start();
    let q = rest.chars().next()?;
    let rest = &rest[1..];
    Some(rest[..rest.find(q)?].to_string())
}

/// `text` with the person's folders taken out: the book's path becomes its
/// file name (or `[book]`), the library folder `[library]`, the home folder
/// `~`, and any other absolute path keeps only its last part.
pub fn redact(text: &str, book: Option<&Path>, library: Option<&Path>, with_name: bool) -> String {
    let mut s = text.to_string();
    if let Some(b) = book {
        let full = b.display().to_string();
        let name = b
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let shown = if with_name {
            name.clone()
        } else {
            "[book]".into()
        };
        if !full.is_empty() {
            s = s.replace(&full, &shown);
        }
        if !with_name && !name.is_empty() {
            s = s.replace(&name, "[book]");
        }
    }
    if let Some(l) = library {
        let full = l.display().to_string();
        if full.len() > 1 {
            s = s.replace(&full, "[library]");
        }
    }
    for var in ["HOME", "USERPROFILE"] {
        if let Ok(h) = std::env::var(var)
            && h.len() > 1
        {
            s = s.replace(&h, "~");
        }
    }
    // Any other absolute path: keep its last part.
    s.split_inclusive(char::is_whitespace)
        .map(|w| {
            let t = w.trim_end();
            let abs = t.starts_with("~/")
                || t.starts_with('/')
                || (t.len() > 3 && t.as_bytes()[1] == b':' && t.as_bytes()[2] == b'\\');
            let sep = t.rfind(['/', '\\']);
            match sep {
                Some(i) if abs && t[..i].len() > 1 => {
                    format!("…/{}{}", &t[i + 1..], &w[t.len()..])
                }
                _ => w.to_string(),
            }
        })
        .collect()
}

/// Everything a report holds besides the person's note.
pub struct Facts {
    pub app: String,
    pub system: String,
    pub language: String,
    pub mode: &'static str,
    pub settings: String,
    pub book: Option<Book>,
    pub errors: Vec<Noted>,
    pub crash: Option<String>,
}

fn kb(n: u64) -> String {
    if n >= 1 << 20 {
        format!("{:.1} MB", n as f64 / (1u64 << 20) as f64)
    } else {
        format!("{} KB", n.div_ceil(1024))
    }
}

/// The report as GitHub shows it (Markdown). `with_name` puts the book's
/// file name in; the text is redacted by the caller.
pub fn report(note: &str, f: &Facts, with_name: bool) -> String {
    let mut r = String::new();
    r.push_str("### What happened\n\n");
    let note = note.trim();
    r.push_str(if note.is_empty() { "(no note)" } else { note });
    r.push_str("\n\n### Details (added by ePubLift)\n\n");
    r.push_str(&format!("- App: {}\n", f.app));
    r.push_str(&format!("- System: {}\n", f.system));
    r.push_str(&format!("- Language: {}\n", f.language));
    r.push_str(&format!("- Mode: {}\n", f.mode));
    r.push_str(&format!("- Settings: {}\n", f.settings));
    match &f.book {
        Some(b) => {
            let name = if with_name {
                format!("{}, ", b.file_name)
            } else {
                String::new()
            };
            let files: Vec<String> = b.files.iter().map(|(e, n)| format!("{n} {e}")).collect();
            r.push_str(&format!(
                "- Book: {name}EPUB {}, {}, files: {}\n",
                if b.epub_version.is_empty() {
                    "?"
                } else {
                    &b.epub_version
                },
                kb(b.size),
                files.join(", ")
            ));
            if !b.findings.is_empty() {
                let fs: Vec<String> = b
                    .findings
                    .iter()
                    .map(|(id, n)| {
                        if *n > 1 {
                            format!("{id} ×{n}")
                        } else {
                            id.clone()
                        }
                    })
                    .collect();
                r.push_str(&format!("- Findings: {}\n", fs.join(", ")));
            }
        }
        None => r.push_str("- Book: none open\n"),
    }
    if f.errors.is_empty() {
        r.push_str("- Errors this run: none\n");
    } else {
        r.push_str("- Errors this run:\n");
        for e in &f.errors {
            r.push_str(&format!(
                "  - {}:{:02} {} {}: {}\n",
                e.at / 60,
                e.at % 60,
                e.mode,
                e.key,
                e.reason
            ));
        }
    }
    if let Some(c) = &f.crash {
        r.push_str("\n### The last run ended in a crash\n\n```\n");
        r.push_str(c.trim_end());
        r.push_str("\n```\n");
    }
    r
}

fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A new-issue address on GitHub with the report filled in. A report too
/// long for an address is cut, and says so (Copy has all of it).
pub fn issue_url(title: &str, body: &str, cut_note: &str) -> String {
    let head = format!(
        "{ISSUES}?template=problem_report.md&title={}&body=",
        encode(title)
    );
    let full = encode(body);
    if head.len() + full.len() <= URL_MAX {
        return head + &full;
    }
    let tail = format!("\n\n_{cut_note}_\n");
    let room = URL_MAX - head.len() - encode(&tail).len();
    let mut end = body.len();
    while encode(&body[..end]).len() > room {
        end = body[..end]
            .char_indices()
            .rev()
            .nth(200)
            .map_or(0, |(i, _)| i);
    }
    head + &encode(&body[..end]) + &encode(&tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_kept_once_and_the_newest_ten() {
        set_mode("Optimize");
        for i in 0..14 {
            error("save-failed", &format!("reason {i}"));
            error("save-failed", &format!("reason {i}"));
        }
        let e: Vec<Noted> = errors()
            .into_iter()
            .filter(|e| e.reason.starts_with("reason "))
            .collect();
        assert!(e.len() <= KEEP);
        assert_eq!(e.last().unwrap().reason, "reason 13");
        assert_eq!(e.last().unwrap().mode, "Optimize");
    }

    #[test]
    fn folders_are_taken_out_of_a_report() {
        let book = Path::new("/Users/x/Books/Jane Doe/A Title.epub");
        let lib = Path::new("/Users/x/Books");
        let msg = "Permission denied: /Users/x/Books/Jane Doe/A Title.epub, \
                   tried /Volumes/KOBOeReader/.kobo/x.sqlite";
        let out = redact(msg, Some(book), Some(lib), false);
        assert_eq!(out, "Permission denied: [book], tried …/x.sqlite");
        let out = redact(msg, Some(book), Some(lib), true);
        assert!(out.starts_with("Permission denied: A Title.epub,"));
        // A path inside the book stays: it says where the fault is.
        assert_eq!(
            redact("bad OEBPS/text/ch1.xhtml", None, None, false),
            "bad OEBPS/text/ch1.xhtml"
        );
    }

    #[test]
    fn a_book_is_read_for_its_shape_only() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("epublift-diag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("My Book.epub");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        for (name, body) in [
            ("mimetype", "application/epub+zip"),
            (
                "OEBPS/content.opf",
                "<package version=\"2.0\" unique-identifier=\"id\">",
            ),
            ("OEBPS/a.xhtml", "secret words"),
            ("OEBPS/b.xhtml", "more"),
            ("OEBPS/c.jpg", "x"),
        ] {
            z.start_file(name, o).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let b = book(&path, None).unwrap();
        assert_eq!(b.file_name, "My Book.epub");
        assert_eq!(b.epub_version, "2.0");
        assert_eq!(b.files[0], ("xhtml".to_string(), 2));
        let f = Facts {
            app: String::new(),
            system: String::new(),
            language: String::new(),
            mode: "Validate",
            settings: String::new(),
            book: Some(b),
            errors: vec![],
            crash: None,
        };
        assert!(!report("", &f, false).contains("secret"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_package_version_is_read() {
        assert_eq!(
            package_version("<?xml?><package xmlns=\"x\" version=\"3.0\" unique-identifier='id'>"),
            Some("3.0".into())
        );
        assert_eq!(
            package_version("<package version = '2.0'>"),
            Some("2.0".into())
        );
        assert_eq!(package_version("<package>"), None);
    }

    #[test]
    fn a_long_report_is_cut_to_fit_an_address() {
        let body = "é".repeat(20_000);
        let url = issue_url("t", &body, "cut");
        assert!(url.len() <= URL_MAX, "{}", url.len());
        assert!(url.ends_with(&encode("\n\n_cut_\n")));
        let short = issue_url("Problem: Optimize", "hello world", "cut");
        assert!(short.ends_with("&body=hello%20world"));
        assert!(short.contains("title=Problem%3A%20Optimize"));
    }

    #[test]
    fn a_report_names_the_book_only_when_asked() {
        let f = Facts {
            app: "ePubLift 0.8.0".into(),
            system: "macOS 15.2 (aarch64)".into(),
            language: "tr".into(),
            mode: "Optimize",
            settings: "target 3.3".into(),
            book: Some(Book {
                file_name: "A Title.epub".into(),
                size: 3 << 20,
                epub_version: "2.0".into(),
                files: vec![("xhtml".into(), 12), ("jpg".into(), 3)],
                findings: vec![("CSS-008".into(), 3), ("RSC-005".into(), 1)],
            }),
            errors: vec![],
            crash: None,
        };
        let r = report("It stopped.", &f, false);
        assert!(!r.contains("A Title"));
        assert!(r.contains("EPUB 2.0, 3.0 MB, files: 12 xhtml, 3 jpg"));
        assert!(r.contains("Findings: CSS-008 ×3, RSC-005"));
        assert!(report("", &f, true).contains("A Title.epub, EPUB 2.0"));
    }
}
