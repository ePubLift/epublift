//! The GUI's engine side, free of any UI type: scan, validate on a worker
//! pool, metadata + cover, the reference palette and the bead-blasted grain.

use crate::naming::{self, Naming};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

// ---------------------------------------------------------------------------
// Validate

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Status {
    Valid,
    Warnings,
    Errors,
    Unreadable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Severity {
    Fatal,
    Error,
    Warning,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Finding {
    pub severity: Severity,
    pub id: String,
    /// epubveri's semantic sub-code, when the check has one: tells apart
    /// unrelated problems that share an epubcheck id.
    pub rule: Option<String>,
    pub location: String,
    pub text: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BookResult {
    pub index: usize,
    /// Where the book was found (the library record's key).
    #[serde(default)]
    pub path: PathBuf,
    /// Modification time when validated (ns since the epoch) and SHA-256 of
    /// the bytes: what tells a rescan the result still holds.
    #[serde(default)]
    pub mtime: i128,
    #[serde(default)]
    pub hash: String,
    pub title: String,
    /// The book's creators, `; `-joined (searchable, shown in the detail).
    pub authors: String,
    /// Core metadata the book lacks, as the form's label ids (`f-title`, …):
    /// title, author, language, identifier, ISBN. Metadata comes before
    /// Repair for a book with errors and gaps.
    pub missing: Vec<String>,
    /// The book's first language tag, as written (`None`: a record from
    /// before languages were kept; such a library is checked again).
    #[serde(default)]
    pub language: Option<String>,
    /// What the app has done to this book, oldest first: `repaired`,
    /// `optimized`, `metadata` (the Library's Done column). Kept
    /// across validations of the same book.
    #[serde(default)]
    pub done: Vec<String>,
    pub epub_version: String,
    pub size: u64,
    pub errors: usize,
    pub warnings: usize,
    pub status: Status,
    /// The findings kept: all of them, or the first [`KEEP_PER_KIND`] of each
    /// kind once stored (see [`cap_findings`]).
    pub findings: Vec<Finding>,
    /// Each kind's (id, rule) true count, when `findings` was capped.
    #[serde(default)]
    pub kinds: Vec<(String, Option<String>, usize)>,
    pub millis: f64,
    /// What Repair could do for a book with findings: the epubsana version
    /// asked and how many fixes it has (`None`: not asked yet). The Library
    /// asks in the background once its books are checked.
    #[serde(default)]
    pub fixes: Option<(String, usize)>,
}

impl BookResult {
    /// The fixes Repair has, when this epubsana was asked.
    pub fn fixes_known(&self) -> Option<usize> {
        self.fixes
            .as_ref()
            .filter(|(v, _)| v == epubsana::VERSION)
            .map(|(_, n)| *n)
    }

    /// A Kobo book, by its file name: Kobo knows them by `.kepub.epub` too.
    pub fn is_kepub(&self) -> bool {
        self.path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().to_lowercase().ends_with(".kepub.epub"))
    }

    /// The Library's Format column: `EPUB 3.0`, `KEPUB 3.0`.
    pub fn format(&self) -> String {
        let kind = if self.is_kepub() { "KEPUB" } else { "EPUB" };
        format!("{kind} {}", self.epub_version)
            .trim_end()
            .to_string()
    }

    /// It has problems and Repair has no fix for any: only a person can
    /// mend it.
    pub fn by_hand(&self) -> bool {
        self.errors + self.warnings > 0 && self.fixes_known() == Some(0)
    }
}

/// Every `.epub` under `dir`, recursively, sorted by path.
pub fn scan(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                // Hidden folders are not the library's: the originals a
                // batch repair kept (`.epublift-backup`), a volume's
                // `.Trashes`, a reader's own `.kobo`.
                if !e.file_name().to_string_lossy().starts_with('.') {
                    stack.push(p);
                }
            } else if p
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("epub"))
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// All cores but two, at least one (family rule R1).
pub fn default_workers() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(2).max(1))
        .unwrap_or(1)
}

/// EPUB extension profiles epubveri checks against (`None`: base EPUB only),
/// in Settings order; the values are the CLI's `--profile` names.
pub const PROFILES: [Option<&str>; 5] = [
    None,
    Some("dict"),
    Some("edupub"),
    Some("idx"),
    Some("preview"),
];

pub fn validate_one(index: usize, path: &Path, profile: Option<&str>) -> BookResult {
    let t0 = Instant::now();
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let md = epublift::read_metadata(path).ok();
    let title = md
        .as_ref()
        .and_then(|m| m.titles.first().map(|t| t.value.clone()))
        .unwrap_or_else(|| file_name.trim_end_matches(".epub").to_string());
    let missing: Vec<&'static str> = match &md {
        None => vec![
            "f-title",
            "f-author",
            "f-language",
            "f-identifier",
            "f-isbn",
        ],
        Some(m) => {
            let blank = |v: Option<&String>| v.is_none_or(|s| s.trim().is_empty());
            let mut out = vec![];
            if blank(m.titles.first().map(|t| &t.value)) {
                out.push("f-title");
            }
            if m.creators.iter().all(|c| c.name.trim().is_empty()) {
                out.push("f-author");
            }
            if blank(m.languages.first()) {
                out.push("f-language");
            }
            if !m
                .identifiers
                .iter()
                .any(|i| i.unique && !i.value.trim().is_empty())
            {
                out.push("f-identifier");
            }
            let isbn = m.identifiers.iter().any(|i| {
                i.scheme
                    .as_deref()
                    .is_some_and(|s| s.eq_ignore_ascii_case("isbn"))
                    || i.value.to_ascii_lowercase().starts_with("urn:isbn:")
                    || epublift::unique_id::isbn13(&i.value).is_some()
            });
            if !isbn {
                out.push("f-isbn");
            }
            out
        }
    };
    let language = md
        .as_ref()
        .and_then(|m| m.languages.first())
        .map(|l| l.trim().to_string())
        .unwrap_or_default();
    let authors = md
        .as_ref()
        .map(|m| {
            m.creators
                .iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default();
    let (status, errors, warnings, findings, epub_version) =
        match epubveri::validate_path_with_profile(path, profile) {
            Ok(r) => {
                let errors = r.errors() + r.fatals();
                let warnings = r.warnings();
                let status = if errors > 0 {
                    Status::Errors
                } else if warnings > 0 {
                    Status::Warnings
                } else {
                    Status::Valid
                };
                let findings = r
                    .messages
                    .iter()
                    .filter_map(|m| {
                        let severity = match m.severity {
                            epubveri::report::Severity::Fatal => Severity::Fatal,
                            epubveri::report::Severity::Error => Severity::Error,
                            epubveri::report::Severity::Warning => Severity::Warning,
                            _ => return None,
                        };
                        let mut location = m.location.clone().unwrap_or_default();
                        if let Some(p) = &m.position {
                            location = format!("{location}:{}", p.line);
                        }
                        Some(Finding {
                            severity,
                            id: m.id.to_string(),
                            rule: m.rule.map(str::to_string),
                            location,
                            text: m.text.clone(),
                        })
                    })
                    .collect::<Vec<Finding>>();
                let mut findings = findings;
                findings.sort_by_key(|f| match f.severity {
                    Severity::Fatal => 0,
                    Severity::Error => 1,
                    Severity::Warning => 2,
                });
                (
                    status,
                    errors,
                    warnings,
                    findings,
                    r.epub_version.unwrap_or_default(),
                )
            }
            Err(e) => (
                Status::Unreadable,
                1,
                0,
                vec![Finding {
                    severity: Severity::Fatal,
                    id: "IO".into(),
                    rule: None,
                    location: String::new(),
                    text: e.to_string(),
                }],
                String::new(),
            ),
        };
    BookResult {
        index,
        path: path.to_path_buf(),
        mtime: crate::library::signature(path).map(|s| s.1).unwrap_or(0),
        // Read again right after validating: the bytes are in the page cache.
        hash: crate::library::sha256_file(path).unwrap_or_default(),
        kinds: vec![],
        title,
        authors,
        missing: missing.into_iter().map(String::from).collect(),
        language: Some(language),
        done: vec![],
        epub_version,
        size,
        errors,
        warnings,
        status,
        findings,
        millis: t0.elapsed().as_secs_f64() * 1000.0,
        fixes: None,
    }
}

/// A running validation job. Drop or [`Job::cancel`] stops it after the books
/// in flight.
pub struct Job {
    cancel: Arc<AtomicBool>,
    pub started: Instant,
}

impl Job {
    pub fn new(cancel: Arc<AtomicBool>) -> Self {
        Job {
            cancel,
            started: Instant::now(),
        }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// One kind of problem in a book: the findings that share an id and rule.
/// Books repeat the same problem many times (measured over 562 books: a
/// median of 8 findings but 1 kind; at most 7 kinds), so the UI shows kinds.
#[derive(Debug, Clone)]
pub struct Group {
    /// The worst severity among its findings.
    pub severity: Severity,
    pub id: String,
    pub rule: Option<String>,
    /// Indices into the book's kept findings, in document order.
    pub items: Vec<usize>,
    /// How many there are in the book (more than `items` when capped).
    pub total: usize,
}

fn rank(s: Severity) -> u8 {
    match s {
        Severity::Fatal => 0,
        Severity::Error => 1,
        Severity::Warning => 2,
    }
}

/// Group `findings` by (id, rule); worst severity first, then the most
/// frequent.
pub fn group(findings: &[Finding]) -> Vec<Group> {
    let mut groups: Vec<(Option<String>, Group)> = Vec::new();
    for (i, f) in findings.iter().enumerate() {
        match groups
            .iter_mut()
            .find(|(r, g)| g.id == f.id && *r == f.rule)
        {
            Some((_, g)) => {
                g.items.push(i);
                if rank(f.severity) < rank(g.severity) {
                    g.severity = f.severity;
                }
            }
            None => groups.push((
                f.rule.clone(),
                Group {
                    severity: f.severity,
                    id: f.id.clone(),
                    rule: f.rule.clone(),
                    items: vec![i],
                    total: 0,
                },
            )),
        }
    }
    let mut out: Vec<Group> = groups
        .into_iter()
        .map(|(_, mut g)| {
            g.total = g.items.len();
            g
        })
        .collect();
    out.sort_by(|a, b| {
        rank(a.severity)
            .cmp(&rank(b.severity))
            .then(b.items.len().cmp(&a.items.len()))
    });
    out
}

/// [`group`] for a stored book: kinds keep their true count when the
/// findings were capped.
pub fn group_book(b: &BookResult) -> Vec<Group> {
    let mut gs = group(&b.findings);
    for g in &mut gs {
        if let Some((_, _, n)) = b
            .kinds
            .iter()
            .find(|(id, rule, _)| *id == g.id && *rule == g.rule)
        {
            g.total = *n;
        }
    }
    gs.sort_by(|a, b| {
        rank(a.severity)
            .cmp(&rank(b.severity))
            .then(b.total.cmp(&a.total))
    });
    gs
}

/// Places kept per kind of problem in a stored result. A book repeats one
/// problem many times (one shelf book: 6 852 findings, 7 kinds); keeping
/// every place for 17 000 books would take hundreds of MB. A capped book's
/// report reads it again in full.
pub const KEEP_PER_KIND: usize = 20;

/// Keep the first [`KEEP_PER_KIND`] findings of each kind, noting the counts.
pub fn cap_findings(b: &mut BookResult) {
    let mut counts: Vec<(String, Option<String>, usize)> = vec![];
    let mut kept = Vec::with_capacity(b.findings.len().min(200));
    for f in b.findings.drain(..) {
        match counts
            .iter_mut()
            .find(|(id, rule, _)| *id == f.id && *rule == f.rule)
        {
            Some(c) => {
                c.2 += 1;
                if c.2 <= KEEP_PER_KIND {
                    kept.push(f);
                }
            }
            None => {
                counts.push((f.id.clone(), f.rule.clone(), 1));
                kept.push(f);
            }
        }
    }
    b.findings = kept;
    b.kinds = counts;
}

/// All of a book's findings, capped or not.
pub fn total_findings(b: &BookResult) -> usize {
    if b.kinds.is_empty() {
        b.findings.len()
    } else {
        b.kinds.iter().map(|k| k.2).sum()
    }
}

/// Whether some findings were left out when the result was stored.
#[cfg(test)]
pub fn is_capped(b: &BookResult) -> bool {
    total_findings(b) > b.findings.len()
}

/// Validate `book` again and write its full report to `out`: the family's JSON
/// envelope (as `epublift check --format json`) for `.json`, else text.
pub fn write_report(book: &Path, out: &Path, profile: Option<&str>) -> Result<(), String> {
    use epubveri::envelope::{Envelope, Input};
    let name = book.display().to_string();
    let json = out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"));
    let input = match epubveri::validate_path_with_profile(book, profile) {
        Ok(r) if !json => {
            let text = format!("{name}\n\n{}", r.render_human());
            return std::fs::write(out, text).map_err(|e| e.to_string());
        }
        Err(e) if !json => {
            let text = format!("{name}\n\ncould not read: {e}\n");
            return std::fs::write(out, text).map_err(|e| e.to_string());
        }
        Ok(r) => Input::from_report(name, &r, &[]),
        Err(e) => Input::from_error(name, e.to_string()),
    };
    let env = Envelope::for_tool(
        "epublift-gui",
        env!("CARGO_PKG_VERSION"),
        "0.7",
        None,
        vec![input],
    );
    let text = serde_json::to_string_pretty(&env).map_err(|e| e.to_string())?;
    std::fs::write(out, text).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Metadata

/// The form's fields, as strings.
#[derive(Debug, Clone, Default)]
pub struct MetaForm {
    pub file_name: String,
    pub epub_version: String,
    pub size: u64,
    pub title: String,
    /// EPUB 3 only: EPUB 2 has no subtitle field.
    pub subtitle: String,
    pub author: String,
    /// The first author's sort name (`file-as`): "Surname, Name".
    pub sort_as: String,
    /// The translators, "; "-separated like the authors.
    pub translators: String,
    pub editors: String,
    pub illustrators: String,
    pub language: String,
    pub date: String,
    pub publisher: String,
    /// The series' name and the book's place in it ("4", "2.5", "1-6").
    pub series: String,
    pub series_pos: String,
    pub isbn: String,
    /// The ISBN shown is also the package's unique identifier, or the only
    /// identifier it has: it can be replaced but not emptied.
    pub isbn_required: bool,
    /// The package's unique identifier; empty when the book names none.
    pub identifier: String,
    /// Every non-empty `dc:identifier` (value, scheme): the unique one's
    /// candidates.
    pub identifiers: Vec<(String, Option<String>)>,
    /// What Save does with the unique identifier.
    pub uid: UidChoice,
    pub subjects: String,
    /// The description as plain text (see `epublift::description`).
    pub description: String,
    /// The book's own description, as stored: what an edit is written like.
    pub description_raw: String,
    /// The stored description has italic, bold, links …: lost if edited.
    pub description_rich: bool,
    /// Encoded cover (JPEG/PNG) for display, and its label.
    pub cover: Option<Vec<u8>>,
    pub cover_label: String,
}

impl MetaForm {
    /// Whether the book can hold a subtitle (EPUB 3).
    pub fn has_subtitle_field(&self) -> bool {
        self.epub_version.trim_start().starts_with('3')
    }

    pub fn missing(&self) -> usize {
        [
            &self.title,
            &self.author,
            &self.language,
            &self.isbn,
            &self.publisher,
        ]
        .iter()
        .filter(|s| s.trim().is_empty())
        .count()
    }
}

pub fn read_form(path: &Path) -> Result<MetaForm, String> {
    let m = epublift::read_metadata(path).map_err(|e| e.to_string())?;
    // Translators have their own field; the author field holds the others.
    let is_trl = |c: &&epublift::meta::Contributor| {
        c.role
            .as_deref()
            .is_some_and(epublift::meta::is_translator_role)
    };
    let author = m.creators.iter().find(|c| !is_trl(c));
    // The ISBN shown: one that is not the unique identifier if there is one,
    // as that is the one Save can replace or remove.
    let isbns = || {
        m.identifiers.iter().filter(|i| {
            i.scheme
                .as_deref()
                .is_some_and(|s| s.eq_ignore_ascii_case("isbn"))
                || i.value.to_ascii_lowercase().starts_with("urn:isbn:")
        })
    };
    let isbn_id = isbns().find(|i| !i.unique).or_else(|| isbns().next());
    let isbn = isbn_id
        .map(|i| i.value.trim_start_matches("urn:isbn:").to_string())
        .unwrap_or_default();
    let identifier = m
        .identifiers
        .iter()
        .find(|i| i.unique && !i.value.trim().is_empty())
        .map(|i| i.value.clone())
        .unwrap_or_default();
    let identifiers = m
        .identifiers
        .iter()
        .filter(|i| !i.value.trim().is_empty())
        .map(|i| (i.value.trim().to_string(), i.scheme.clone()))
        .collect();
    let (cover, cover_label) = match epublift::read_cover(path) {
        Ok(Some(c)) => {
            let label = format!(
                "{} · {} · {} KB",
                short_name(c.path.rsplit('/').next().unwrap_or(&c.path), 18),
                match (c.width, c.height) {
                    (Some(w), Some(h)) => format!("{w} × {h}"),
                    _ => "?".into(),
                },
                c.bytes.len() / 1024
            );
            (epublift::cover::preview(&c).map(|(_, b)| b), label)
        }
        _ => (None, "No cover".into()),
    };
    Ok(MetaForm {
        file_name: path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        epub_version: m.epub_version.clone().unwrap_or_default(),
        size: std::fs::metadata(path).map(|x| x.len()).unwrap_or(0),
        title: m.main_title().unwrap_or_default().to_string(),
        subtitle: m.subtitle().unwrap_or_default().to_string(),
        // Every creator, so saving the field never drops a co-author.
        author: m
            .creators
            .iter()
            .filter(|c| !is_trl(c))
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>()
            .join("; "),
        sort_as: author.and_then(|a| a.file_as.clone()).unwrap_or_default(),
        translators: m.translators().join("; "),
        editors: m.editors().join("; "),
        illustrators: m.illustrators().join("; "),
        language: m.languages.first().cloned().unwrap_or_default(),
        date: m.date.clone().unwrap_or_default(),
        publisher: m.publisher.clone().unwrap_or_default(),
        series: m
            .series
            .as_ref()
            .map(|s| s.name.clone())
            .unwrap_or_default(),
        // Calibre writes whole numbers as "4.0": shown "4" (unchanged, not written).
        series_pos: m
            .series
            .as_ref()
            .and_then(|s| s.position.as_deref())
            .map(|p| p.trim().strip_suffix(".0").unwrap_or(p.trim()).to_string())
            .unwrap_or_default(),
        isbn,
        isbn_required: isbn_id.is_some_and(|s| {
            let digits = |v: &str| v.trim_start_matches("urn:isbn:").replace(['-', ' '], "");
            m.identifiers.len() == 1
                || isbns().any(|i| i.unique && digits(&i.value) == digits(&s.value))
        }),
        identifier,
        identifiers,
        uid: UidChoice::Keep,
        subjects: m.subjects.join("; "),
        description: epublift::description::to_plain(m.description.as_deref().unwrap_or("")),
        description_raw: m.description.clone().unwrap_or_default(),
        description_rich: epublift::description::has_formatting(
            m.description.as_deref().unwrap_or(""),
        ),
        cover,
        cover_label,
    })
}

// ---------------------------------------------------------------------------
// Save

/// The unique identifier a save writes (decided 2026-10-26: the user picks
/// one of the book's identifiers or a new one; epublift never guesses).
#[derive(Debug, Clone, Default, PartialEq)]
pub enum UidChoice {
    #[default]
    Keep,
    Existing(String),
    New,
}

/// Why a save wrote nothing.
#[derive(Debug, PartialEq)]
pub enum SaveError {
    /// No field differs from the book and no new cover.
    Nothing,
    /// An emptied field EPUB requires (its label key): title or language.
    Required(&'static str),
    /// The emptied ISBN is also the unique identifier.
    IsbnIsIdentifier,
    /// The ISBN field holds something that is not an ISBN-10 or ISBN-13; the
    /// check character it should end in when only that one is off.
    BadIsbn(Option<char>),
    /// A series number that is not a number (`4`, `2.5`, `1-6`), or a number
    /// with no series name.
    BadSeries,
    /// The new cover was refused (format, size or decode limits).
    BadCover(String),
    /// The written book had more errors than the original: it was removed.
    Worse {
        before: usize,
        after: usize,
    },
    Failed(String),
}

#[derive(Debug)]
pub struct Saved {
    pub path: PathBuf,
    /// Errors (and fatals) the new book still has: the save does not repair.
    pub errors_after: usize,
}

/// `a; b ; ;c` → `[a, b, c]`.
fn list(s: &str) -> Vec<String> {
    s.split(';')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// The fields `now` empties (their label keys): Save takes them out of the
/// book, and the form says so before.
pub fn emptied(orig: &MetaForm, now: &MetaForm) -> Vec<&'static str> {
    let gone = |a: &str, b: &str| !a.trim().is_empty() && b.trim().is_empty();
    [
        ("f-title", &orig.title, &now.title),
        ("f-subtitle", &orig.subtitle, &now.subtitle),
        ("f-series", &orig.series, &now.series),
        ("f-author", &orig.author, &now.author),
        ("f-sort-as", &orig.sort_as, &now.sort_as),
        ("f-translator", &orig.translators, &now.translators),
        ("f-editor", &orig.editors, &now.editors),
        ("f-illustrator", &orig.illustrators, &now.illustrators),
        ("f-publisher", &orig.publisher, &now.publisher),
        ("f-language", &orig.language, &now.language),
        ("f-published", &orig.date, &now.date),
        ("f-isbn", &orig.isbn, &now.isbn),
        ("f-subjects", &orig.subjects, &now.subjects),
        ("f-description", &orig.description, &now.description),
    ]
    .into_iter()
    // The sort name goes with its author.
    .filter(|(k, _, _)| *k != "f-sort-as" || !now.author.trim().is_empty())
    .filter(|(_, a, b)| gone(a, b))
    .map(|(k, _, _)| k)
    .collect()
}

/// The fields of `now` that differ from `orig`, as a library update. An emptied
/// field is taken out of the book, except the title and the language, which
/// EPUB requires.
pub fn update_from(
    orig: &MetaForm,
    now: &MetaForm,
) -> Result<epublift::meta::MetadataUpdate, SaveError> {
    let changed = |a: &str, b: &str| {
        let b = b.trim();
        (a.trim() != b && !b.is_empty()).then(|| b.to_string())
    };
    // An empty list takes the field out.
    let changed_list = |a: &str, b: &str| {
        let (a, b) = (list(a), list(b));
        (a != b).then_some(b)
    };
    let mut remove = vec![];
    for key in emptied(orig, now) {
        use epublift::meta::Field;
        remove.push(match key {
            "f-title" | "f-language" => return Err(SaveError::Required(key)),
            "f-isbn" if orig.isbn_required => return Err(SaveError::IsbnIsIdentifier),
            "f-subtitle" => Field::Subtitle,
            "f-sort-as" => Field::AuthorSort,
            "f-publisher" => Field::Publisher,
            "f-published" => Field::Date,
            "f-description" => Field::Description,
            "f-series" => Field::Series,
            "f-isbn" => Field::Isbn(orig.isbn.clone()),
            _ => continue, // the lists: written empty
        });
    }
    let isbn = match changed(&orig.isbn, &now.isbn) {
        Some(v) if epublift::unique_id::isbn13(&v).is_none() => {
            return Err(SaveError::BadIsbn(epublift::unique_id::isbn_check_digit(
                &v,
            )));
        }
        other => other,
    };
    // A new ISBN takes the old one's place (the library leaves the unique
    // identifier as it is).
    if isbn.is_some() && !orig.isbn.trim().is_empty() {
        remove.push(epublift::meta::Field::Isbn(orig.isbn.clone()));
    }
    // The series is written whole: its name, and the number when given.
    let (name, pos) = (now.series.trim(), now.series_pos.trim());
    let series_changed = name != orig.series.trim() || pos != orig.series_pos.trim();
    let number_ok = |p: &str| {
        p.starts_with(|c: char| c.is_ascii_digit())
            && p.chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
    };
    let series = if !series_changed {
        None
    } else if !pos.is_empty() && (name.is_empty() || !number_ok(pos)) {
        return Err(SaveError::BadSeries);
    } else if name.is_empty() {
        None // emptied: in `remove`
    } else {
        Some(epublift::meta::Series {
            name: name.to_string(),
            position: (!pos.is_empty()).then(|| pos.to_string()),
        })
    };
    Ok(epublift::meta::MetadataUpdate {
        title: changed(&orig.title, &now.title),
        subtitle: changed(&orig.subtitle, &now.subtitle),
        authors: changed_list(&orig.author, &now.author),
        translators: changed_list(&orig.translators, &now.translators),
        editors: changed_list(&orig.editors, &now.editors),
        illustrators: changed_list(&orig.illustrators, &now.illustrators),
        author_sort: changed(&orig.sort_as, &now.sort_as),
        language: changed(&orig.language, &now.language),
        publisher: changed(&orig.publisher, &now.publisher),
        date: changed(&orig.date, &now.date),
        // Written the way the book had it: HTML paragraphs or plain text.
        description: changed(&orig.description, &now.description)
            .map(|v| epublift::description::for_book(&orig.description_raw, &v)),
        subjects: changed_list(&orig.subjects, &now.subjects),
        unique_identifier: match &now.uid {
            UidChoice::Keep => None,
            UidChoice::Existing(v) if v.trim() == orig.identifier.trim() => None,
            UidChoice::Existing(v) => {
                Some(epublift::unique_id::UniqueIdentifier::Existing(v.clone()))
            }
            UidChoice::New => Some(epublift::unique_id::UniqueIdentifier::New),
        },
        isbn,
        series,
        remove,
    })
}

/// The value "make a new one" gives: a UUID v5 from the form's ISBN (the same
/// ISBN always gives the same one), `None` when there is no valid ISBN and
/// a random v4 will be made at save.
pub fn new_uid_preview(form: &MetaForm) -> Option<String> {
    epublift::unique_id::isbn13(&form.isbn).map(|d| epublift::unique_id::new_value(Some(&d)))
}

fn error_count(p: &Path) -> usize {
    epubveri::validate_path(p)
        .map(|r| r.errors() + r.fatals())
        .unwrap_or(usize::MAX)
}

/// Where Save writes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SaveTo<'a> {
    /// A new book beside the input (or in the folder): `<stem>_meta.epub`.
    Copy(Naming, Option<&'a Path>),
    /// Over the input itself: the original, or the copy this session made.
    Replace,
}

/// Write the edited metadata (and an optional new cover). The result is
/// validated: if it has more errors than the input it is deleted and
/// `Worse` returned. `Replace` writes a temporary file beside the input and
/// renames it over the input only once it passed, so the input is changed
/// whole or not at all.
pub fn save_form(
    input: &Path,
    orig: &MetaForm,
    now: &MetaForm,
    new_cover: Option<&[u8]>,
    to: SaveTo,
) -> Result<Saved, SaveError> {
    let update = update_from(orig, now)?;
    let cover = new_cover
        .map(|b| epublift::cover::CoverImage::from_bytes(b.to_vec()))
        .transpose()
        .map_err(|e| SaveError::BadCover(e.to_string()))?;
    if update.is_empty() && cover.is_none() {
        return Err(SaveError::Nothing);
    }
    let out = match to {
        SaveTo::Copy(naming, dir) => {
            let stem = naming.stem_of(input, &now.title, &now.author, &now.isbn);
            naming::free(input, dir, &format!("{stem}_meta"), ".epub")
        }
        SaveTo::Replace => temp_for(input),
    };
    let after = write_checked(input, &update, cover.as_ref(), &out)?;
    let path = match to {
        SaveTo::Copy(..) => out,
        SaveTo::Replace => {
            if let Err(e) = std::fs::rename(&out, input) {
                let _ = std::fs::remove_file(&out);
                return Err(SaveError::Failed(e.to_string()));
            }
            input.to_path_buf()
        }
    };
    Ok(Saved {
        path,
        errors_after: after,
    })
}

/// A free hidden name beside `input` for a write that replaces it (same
/// folder, so the rename cannot cross file systems).
/// Write `input` with `update` (and a cover) to `out`, and check the result:
/// one with more errors than the input is deleted (`Worse`). Returns the
/// errors left.
pub fn write_checked(
    input: &Path,
    update: &epublift::meta::MetadataUpdate,
    cover: Option<&epublift::cover::CoverImage>,
    out: &Path,
) -> Result<usize, SaveError> {
    let before = error_count(input);
    let written = epublift::write_metadata_and_cover(input, update, cover, out)
        .map_err(|e| SaveError::Failed(e.to_string()));
    if let Err(e) = written {
        let _ = std::fs::remove_file(out);
        return Err(e);
    }
    let after = error_count(out);
    if after > before {
        let _ = std::fs::remove_file(out);
        return Err(SaveError::Worse { before, after });
    }
    Ok(after)
}

pub fn temp_for(input: &Path) -> PathBuf {
    let dir = input.parent().map(Path::to_path_buf).unwrap_or_default();
    let name = input
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    (1..)
        .map(|n| dir.join(format!(".{name}.epublift-{n}.tmp.epub")))
        .find(|p| !p.exists())
        .expect("a free name")
}

/// A file name of at most `max` characters for a label: a longer one keeps
/// its start and its extension around an ellipsis (`a-very-lo…cover.jpg`).
pub fn short_name(name: &str, max: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max || max < 8 {
        return name.to_string();
    }
    let ext = name
        .rfind('.')
        .map(|i| name[i..].chars().count())
        .filter(|&n| n <= 5)
        .unwrap_or(0);
    // The tail: the extension and a few characters before it.
    let tail = (ext + 5).min(max / 2);
    let head = max - 1 - tail;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

/// What "Fill gaps" found: each empty form field it filled (by its label
/// key, `f-title` …) with the value, the catalogues asked, whether a field was
/// left out because the catalogue's edition is in another language, and the
/// last lookup error (when nothing was found).
#[derive(Debug, Default, Clone)]
pub struct Filled {
    pub fields: Vec<(&'static str, String)>,
    pub providers: Vec<&'static str>,
    pub other_language: bool,
    pub error: Option<String>,
}

/// The catalogues' display names.
pub fn provider_name(p: &str) -> &'static str {
    if p == "google" {
        "Google Books"
    } else {
        "Open Library"
    }
}

/// The form as the library's metadata, for the gap check: an empty field is
/// a gap.
fn form_as_metadata(f: &MetaForm) -> epublift::meta::Metadata {
    use epublift::meta::{Contributor, Metadata, Title};
    let some = |s: &str| (!s.trim().is_empty()).then(|| s.trim().to_string());
    Metadata {
        epub_version: some(&f.epub_version),
        titles: some(&f.title)
            .map(|value| Title {
                value,
                title_type: None,
            })
            .into_iter()
            .collect(),
        creators: some(&f.author)
            .map(|name| Contributor {
                name,
                ..Default::default()
            })
            .into_iter()
            .collect(),
        languages: some(&f.language).into_iter().collect(),
        publisher: some(&f.publisher),
        date: some(&f.date),
        description: some(&f.description),
        ..Default::default()
    }
}

/// The empty fields of `form` that `fetched` fills, under the library's
/// language policy (`enrich::plan_enrich`: gaps only; an edition in another
/// language fills no title, author or publisher; a description only for an
/// English book). The book's language, when the form has none, comes from
/// the edition.
pub fn fill_from(form: &MetaForm, fetched: &epublift::enrich::Fetched) -> Filled {
    use epublift::enrich::{EnrichOptions, SkipReason, plan_enrich};
    let mut out = Filled::default();
    let lang_gap = form.language.trim().is_empty();
    let lang_override = if lang_gap {
        fetched.edition_language.clone()
    } else {
        None
    };
    let opts = EnrichOptions {
        lang_override: lang_override.clone(),
        include_description: true,
        ..Default::default()
    };
    let Ok(plan) = plan_enrich(&form_as_metadata(form), fetched, &opts) else {
        return out; // no language at all: the policy cannot be applied
    };
    if let Some(l) = lang_override {
        out.fields.push(("f-language", l));
    }
    let u = plan.update;
    let mut put = |key: &'static str, v: Option<String>| {
        if let Some(v) = v.filter(|v| !v.trim().is_empty()) {
            out.fields.push((key, v));
        }
    };
    put("f-title", u.title);
    put("f-author", u.authors.map(|a| a.join("; ")));
    put("f-publisher", u.publisher);
    put("f-published", u.date);
    put(
        "f-description",
        u.description.map(|d| epublift::description::to_plain(&d)),
    );
    out.other_language = plan
        .skipped
        .iter()
        .any(|s| s.reason == SkipReason::LanguageMismatch);
    out
}

/// Put what was found into the form, each field only if it is still empty
/// (the user may have typed while the lookup ran). Returns how many changed.
pub fn apply_filled(form: &mut MetaForm, filled: &Filled) -> usize {
    let mut n = 0;
    for (key, v) in &filled.fields {
        let slot = match *key {
            "f-title" => &mut form.title,
            "f-author" => &mut form.author,
            "f-language" => &mut form.language,
            "f-publisher" => &mut form.publisher,
            "f-published" => &mut form.date,
            "f-description" => &mut form.description,
            _ => continue,
        };
        if slot.trim().is_empty() {
            *slot = v.clone();
            n += 1;
        }
    }
    n
}

/// Look the form's ISBN up in each catalogue in turn (`openlibrary`,
/// `google`), the next one only for what is still empty. Runs on a worker
/// thread: it waits on the network.
pub fn fill_gaps(form: &MetaForm, providers: &[&'static str], google_key: Option<&str>) -> Filled {
    let mut out = Filled::default();
    let Some(isbn) = epublift::unique_id::isbn13(&form.isbn) else {
        return out;
    };
    let http = match epublift::http::RustlsHttp::new() {
        Ok(h) => h,
        Err(e) => {
            out.error = Some(e.to_string());
            return out;
        }
    };
    let mut form = form.clone();
    for &p in providers {
        out.providers.push(p);
        match epublift::enrich::fetch_isbn_keyed(p, &isbn, &http, true, google_key) {
            Ok(fetched) => {
                let f = fill_from(&form, &fetched);
                out.other_language |= f.other_language;
                apply_filled(&mut form, &f);
                out.fields.extend(f.fields);
            }
            Err(e) => out.error = Some(format!("{}: {e:#}", provider_name(p))),
        }
        if form.missing() == 0 && !form.description.trim().is_empty() {
            break;
        }
    }
    if !out.fields.is_empty() {
        out.error = None;
    }
    out
}

/// The sort name a new author gets until it is edited: "Surname, Given
/// names" (the last word first); a one-word name stays as it is.
pub fn sort_name_for(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{last}, {}", rest.join(" ")),
        _ => name.trim().to_string(),
    }
}

/// Decode an encoded image to straight RGBA8 (for frameworks that want pixels).
pub fn decode_rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory(bytes)
        .ok()
        .or_else(|| {
            // `image` is built for JPEG and PNG: WebP and JPEG XL covers (as
            // Optimize writes them) come through imagoverto.
            let png = imagoverto::Options::new(imagoverto::Format::Png);
            let png = imagoverto::convert(bytes, &png).ok()?.bytes;
            image::load_from_memory(&png).ok()
        })?
        .to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

// ---------------------------------------------------------------------------
// Palette (the reference canvas' tokens)

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

const fn hex(v: u32) -> Rgba {
    Rgba((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub body_top: Rgba,
    pub body_bottom: Rgba,
    pub panel: Rgba,
    pub panel_edge_light: Rgba,
    pub well: Rgba,
    pub field: Rgba,
    pub ink: Rgba,
    pub muted: Rgba,
    pub line: Rgba,
    pub key_top: Rgba,
    pub key_bottom: Rgba,
    pub keydown_top: Rgba,
    pub keydown_bottom: Rgba,
    pub key_edge: Rgba,
    pub skirt1: Rgba,
    pub skirt2: Rgba,
    pub key_highlight: Rgba,
    pub accent: Rgba,
    pub accent_top: Rgba,
    pub accent_bottom: Rgba,
    pub accent_edge: Rgba,
    pub accent_skirt1: Rgba,
    pub accent_skirt2: Rgba,
    pub on_accent: Rgba,
    pub ok: Rgba,
    pub warn: Rgba,
    pub warn_text: Rgba,
    pub err: Rgba,
    pub lcd: Rgba,
    pub lcd_ink: Rgba,
    pub dot: Rgba,
    /// An unlit lamp on a key: keeps a row of keys symmetric.
    pub lamp_off: Rgba,
    pub sel: Rgba,
    pub shadow_alpha: u8,
}

impl Palette {
    pub fn light() -> Self {
        Palette {
            dark: false,
            body_top: hex(0xE9EAEC),
            body_bottom: hex(0xD4D6D9),
            panel: Rgba(255, 255, 255, 102),
            panel_edge_light: Rgba(255, 255, 255, 217),
            well: hex(0xD2D4D7),
            field: hex(0xF8F8F9),
            ink: hex(0x1F2022),
            muted: hex(0x55575B),
            line: hex(0xC5C7CA),
            key_top: hex(0xF5F6F7),
            key_bottom: hex(0xDCDEE0),
            keydown_top: hex(0xCDCFD2),
            keydown_bottom: hex(0xD8DADC),
            key_edge: hex(0xA7AAAE),
            skirt1: hex(0x9A9DA2),
            skirt2: hex(0xB8BBBF),
            key_highlight: Rgba(255, 255, 255, 242),
            accent: hex(0xE85E22),
            accent_top: hex(0xF78047),
            accent_bottom: hex(0xE85E22),
            accent_edge: hex(0xBF4D19),
            accent_skirt1: hex(0x9A3D12),
            accent_skirt2: hex(0xB44A18),
            on_accent: hex(0x1F2022),
            ok: hex(0x3F7D32),
            warn: hex(0xD69A1E),
            warn_text: hex(0x8A5A0E),
            err: hex(0xB5341F),
            lcd: hex(0xCBD0C7),
            lcd_ink: hex(0x22261E),
            dot: hex(0xC1C3C6),
            lamp_off: hex(0xB4B7BB),
            sel: hex(0xF4E0D4),
            shadow_alpha: 31,
        }
    }

    pub fn dark() -> Self {
        Palette {
            dark: true,
            body_top: hex(0x404145),
            body_bottom: hex(0x2C2D30),
            panel: Rgba(255, 255, 255, 9),
            panel_edge_light: Rgba(255, 255, 255, 15),
            well: hex(0x232427),
            field: hex(0x2A2B2E),
            ink: hex(0xECEDEE),
            muted: hex(0xB2B4B8),
            line: hex(0x47494D),
            key_top: hex(0x4B4C50),
            key_bottom: hex(0x3D3E42),
            keydown_top: hex(0x2D2E31),
            keydown_bottom: hex(0x35363A),
            key_edge: hex(0x1A1B1D),
            skirt1: hex(0x17181A),
            skirt2: hex(0x202124),
            key_highlight: Rgba(255, 255, 255, 26),
            accent: hex(0xEE6A2E),
            accent_top: hex(0xF57D43),
            accent_bottom: hex(0xE65F24),
            accent_edge: hex(0xB9501F),
            accent_skirt1: hex(0x7E3311),
            accent_skirt2: hex(0x95401A),
            on_accent: hex(0x1F2022),
            ok: hex(0x6FB35A),
            warn: hex(0xE0A93B),
            warn_text: hex(0xE0A93B),
            err: hex(0xE2614A),
            lcd: hex(0x1D211C),
            lcd_ink: hex(0xBFD8A8),
            dot: hex(0x4A4C50),
            lamp_off: hex(0x6E7075),
            sel: hex(0x4A3B33),
            shadow_alpha: 115,
        }
    }

    /// Light aluminium anodised rose gold: warm pink neutrals, same keys and lamps.
    pub fn rose_gold() -> Self {
        Palette {
            body_top: hex(0xF0DFD8),
            body_bottom: hex(0xDDC2B8),
            well: hex(0xDAC3BA),
            field: hex(0xFBF6F4),
            ink: hex(0x261D1C),
            muted: hex(0x58443F),
            line: hex(0xD0B5AB),
            key_top: hex(0xF8EEEA),
            key_bottom: hex(0xE4CFC7),
            keydown_top: hex(0xD6BDB3),
            keydown_bottom: hex(0xDFC8BF),
            key_edge: hex(0xB39388),
            skirt1: hex(0xA5857A),
            skirt2: hex(0xC2A398),
            dot: hex(0xCDB2A8),
            lamp_off: hex(0xBFA196),
            sel: hex(0xF5DCD2),
            ..Self::light()
        }
    }

    /// Light aluminium anodised champagne gold.
    pub fn gold() -> Self {
        Palette {
            body_top: hex(0xEDE3CC),
            body_bottom: hex(0xD9C9A3),
            well: hex(0xD6C7A4),
            field: hex(0xFAF6EC),
            ink: hex(0x221E16),
            muted: hex(0x524834),
            line: hex(0xCBBB95),
            key_top: hex(0xF6EFDD),
            key_bottom: hex(0xE0D2AF),
            keydown_top: hex(0xD2C29C),
            keydown_bottom: hex(0xDCCDA9),
            key_edge: hex(0xAE9C72),
            skirt1: hex(0xA08E64),
            skirt2: hex(0xBFAE85),
            dot: hex(0xC9BA94),
            lamp_off: hex(0xBBAA82),
            sel: hex(0xF2DFC4),
            ..Self::light()
        }
    }

    /// The Settings theme: 0 system, 1 light, 2 dark, 3 rose gold, 4 gold.
    /// `system_dark` is what the system asks for (used by 0 only).
    pub fn for_theme(theme: usize, system_dark: bool) -> Self {
        match theme {
            1 => Self::light(),
            2 => Self::dark(),
            3 => Self::rose_gold(),
            4 => Self::gold(),
            _ if system_dark => Self::dark(),
            _ => Self::light(),
        }
    }
}

// ---------------------------------------------------------------------------
// Bead-blasted grain

/// A tileable RGBA texture to lay over the body: fine non-directional grain
/// (light and dark specks at low alpha) plus sparse bright glints. `grain` and
/// `sparkle` are 0..1, as on the reference canvas.
pub fn grain_rgba(size: u32, grain: f32, sparkle: f32, dark: bool) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f32 / (1u64 << 53) as f32
    };
    let grain_a = if dark { 46.0 } else { 34.0 } * grain;
    for px in out.as_chunks_mut::<4>().0 {
        let v = rnd();
        // Two-sided grain: darker or lighter than the surface.
        let (c, a) = if v < 0.5 {
            (0u8, (0.5 - v) * 2.0 * grain_a)
        } else {
            (255u8, (v - 0.5) * 2.0 * grain_a)
        };
        let mut rgba = [c, c, c, a as u8];
        // Glints: rare, bright, the "sparkle after blasting".
        if rnd() < 0.006 * sparkle.max(0.0) {
            let g = 150.0 + 105.0 * rnd();
            rgba = [255, 255, 255, (g * sparkle.min(1.0)) as u8];
        }
        px.copy_from_slice(&rgba);
    }
    out
}

/// Save straight RGBA8 pixels as PNG (screenshots for the comparison).
pub fn save_png(path: &Path, w: u32, h: u32, rgba: Vec<u8>) -> Result<(), String> {
    image::RgbaImage::from_raw(w, h, rgba)
        .ok_or("bad size")?
        .save(path)
        .map_err(|e| e.to_string())
}

pub const EPUBVERI_VERSION: &str = epubveri::VERSION;

pub const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
pub const FONT_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
pub const FONT_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_epub(dir: &Path) -> PathBuf {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        let path = dir.join("tiny.epub");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("mimetype", stored).unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file("META-INF/container.xml", stored).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("content.opf", stored).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:1</dc:identifier><dc:title>Tiny Book</dc:title><dc:creator>Ada Lovelace</dc:creator><dc:creator>Charles Babbage</dc:creator><dc:language>en</dc:language></metadata><manifest/><spine/></package>"#).unwrap();
        zip.finish().unwrap();
        path
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("epublift-gui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn f(sev: Severity, id: &str, rule: Option<&str>) -> Finding {
        Finding {
            severity: sev,
            id: id.into(),
            rule: rule.map(str::to_string),
            location: String::new(),
            text: String::new(),
        }
    }

    #[test]
    fn capped_findings_keep_true_counts() {
        let mut b = validate_one(0, Path::new("/nonexistent/x.epub"), None);
        b.findings = (0..30)
            .map(|_| f(Severity::Error, "RSC-005", None))
            .chain((0..3).map(|_| f(Severity::Warning, "OPF-085", None)))
            .collect();
        cap_findings(&mut b);
        assert_eq!(b.findings.len(), KEEP_PER_KIND + 3);
        assert_eq!(total_findings(&b), 33);
        assert!(is_capped(&b));
        let g = group_book(&b);
        assert_eq!(
            (g[0].id.as_str(), g[0].total, g[0].items.len()),
            ("RSC-005", 30, KEEP_PER_KIND)
        );
        assert_eq!(g[1].total, 3);
    }

    #[test]
    fn findings_group_by_id_and_rule_worst_first() {
        let fs = [
            f(Severity::Warning, "OPF-085", None),
            f(Severity::Error, "RSC-020", None),
            f(Severity::Error, "RSC-020", None),
            f(Severity::Error, "RSC-005", Some("a")),
            f(Severity::Error, "RSC-005", Some("b")),
            f(Severity::Error, "RSC-020", None),
        ];
        let g = group(&fs);
        let shape: Vec<_> = g.iter().map(|g| (g.id.as_str(), g.items.len())).collect();
        assert_eq!(
            shape,
            [
                ("RSC-020", 3),
                ("RSC-005", 1),
                ("RSC-005", 1),
                ("OPF-085", 1)
            ]
        );
        assert_eq!(g[0].items, [1, 2, 5]);
        assert_eq!(g[3].severity, Severity::Warning);
    }

    #[test]
    fn report_is_written_as_json_or_text() {
        let d = tmp("report");
        let book = tiny_epub(&d);
        write_report(&book, &d.join("r.json"), None).unwrap();
        let j: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(d.join("r.json")).unwrap()).unwrap();
        assert_eq!(j["inputs"].as_array().unwrap().len(), 1);
        assert!(j.to_string().contains("epublift-gui"));
        write_report(&book, &d.join("r.txt"), Some("preview")).unwrap();
        assert!(
            std::fs::read_to_string(d.join("r.txt"))
                .unwrap()
                .contains("tiny.epub")
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn save_writes_a_new_book_and_keeps_the_original() {
        let d = tmp("save");
        let book = tiny_epub(&d);
        let orig_bytes = std::fs::read(&book).unwrap();
        let orig = read_form(&book).unwrap();
        assert_eq!(orig.author, "Ada Lovelace; Charles Babbage");
        let mut now = orig.clone();
        now.title = "Tiny Book, Revised".into();
        now.isbn = "978-0-306-40615-7".into();
        let saved = save_form(
            &book,
            &orig,
            &now,
            None,
            SaveTo::Copy(Naming::default(), None),
        )
        .unwrap();
        assert_eq!(saved.path, d.join("tiny_meta.epub"));
        assert_eq!(std::fs::read(&book).unwrap(), orig_bytes, "input untouched");
        let back = read_form(&saved.path).unwrap();
        assert_eq!(back.title, "Tiny Book, Revised");
        assert_eq!(
            back.author, "Ada Lovelace; Charles Babbage",
            "co-author kept"
        );
        // Stored as ISBN-13 digits, whatever was typed.
        assert_eq!(back.isbn, "9780306406157");
        // The tiny book lacked only an ISBN; the saved one lacks nothing.
        assert_eq!(validate_one(0, &book, None).missing, ["f-isbn"]);
        assert!(validate_one(0, &saved.path, None).missing.is_empty());
        // A second save does not overwrite the first.
        let again = save_form(
            &book,
            &orig,
            &now,
            None,
            SaveTo::Copy(Naming::default(), None),
        )
        .unwrap();
        assert_eq!(again.path, d.join("tiny_meta-2.epub"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn unique_identifier_existing_or_new_from_isbn() {
        let d = tmp("uid");
        let book = tiny_epub(&d);
        let orig = read_form(&book).unwrap();
        assert_eq!(orig.identifier, "urn:uuid:1");
        // New, with an ISBN given in the same edit: v5 from it, stable.
        let mut now = orig.clone();
        now.isbn = "978-0-306-40615-7".into();
        now.uid = UidChoice::New;
        let want = new_uid_preview(&now).unwrap();
        let saved = save_form(
            &book,
            &orig,
            &now,
            None,
            SaveTo::Copy(Naming::default(), None),
        )
        .unwrap();
        let back = read_form(&saved.path).unwrap();
        assert_eq!(back.identifier, want);
        assert!(
            back.identifiers.iter().any(|(v, _)| v == "urn:uuid:1"),
            "old id kept"
        );
        // Back to the old one: an existing identifier.
        let mut again = back.clone();
        again.uid = UidChoice::Existing("urn:uuid:1".into());
        let s2 = save_form(
            &saved.path,
            &back,
            &again,
            None,
            SaveTo::Copy(Naming::default(), None),
        )
        .unwrap();
        assert_eq!(read_form(&s2.path).unwrap().identifier, "urn:uuid:1");
        // Choosing the current one is no change.
        let mut same = orig.clone();
        same.uid = UidChoice::Existing("urn:uuid:1".into());
        assert_eq!(
            save_form(
                &book,
                &orig,
                &same,
                None,
                SaveTo::Copy(Naming::default(), None)
            )
            .unwrap_err(),
            SaveError::Nothing
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn nothing_changed_and_bad_isbn_write_nothing() {
        let d = tmp("nothing");
        let book = tiny_epub(&d);
        let orig = read_form(&book).unwrap();
        assert_eq!(
            save_form(
                &book,
                &orig,
                &orig,
                None,
                SaveTo::Copy(Naming::default(), None)
            )
            .unwrap_err(),
            SaveError::Nothing
        );
        let mut now = orig.clone();
        now.title = String::new(); // EPUB requires a title
        assert_eq!(
            save_form(
                &book,
                &orig,
                &now,
                None,
                SaveTo::Copy(Naming::default(), None)
            )
            .unwrap_err(),
            SaveError::Required("f-title")
        );
        now.title = orig.title.clone();
        now.isbn = "12345".into();
        assert_eq!(
            save_form(
                &book,
                &orig,
                &now,
                None,
                SaveTo::Copy(Naming::default(), None)
            )
            .unwrap_err(),
            SaveError::BadIsbn(None)
        );
        // Only the check digit off: the error names the right one.
        now.isbn = "978-0-14-032872-2".into();
        assert_eq!(
            save_form(
                &book,
                &orig,
                &now,
                None,
                SaveTo::Copy(Naming::default(), None)
            )
            .unwrap_err(),
            SaveError::BadIsbn(Some('1'))
        );
        assert!(!d.join("tiny_meta.epub").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn replace_writes_over_the_input_and_leaves_no_temp() {
        let d = tmp("replace");
        let book = tiny_epub(&d);
        let orig = read_form(&book).unwrap();
        let mut now = orig.clone();
        now.language = "en-GB".into();
        let saved = save_form(&book, &orig, &now, None, SaveTo::Replace).unwrap();
        assert_eq!(saved.path, book);
        assert_eq!(read_form(&book).unwrap().language, "en-GB");
        // Only the book itself: no copy, no temporary file.
        let names: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, [book.file_name().unwrap()]);
        // A refused save leaves the input as it was.
        let again = read_form(&book).unwrap();
        let mut bad = again.clone();
        bad.isbn = "12345".into();
        assert_eq!(
            save_form(&book, &again, &bad, None, SaveTo::Replace).unwrap_err(),
            SaveError::BadIsbn(None)
        );
        assert_eq!(read_form(&book).unwrap().language, "en-GB");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_bad_cover_is_refused() {
        let d = tmp("cover");
        let book = tiny_epub(&d);
        let orig = read_form(&book).unwrap();
        let r = save_form(
            &book,
            &orig,
            &orig,
            Some(b"not an image"),
            SaveTo::Copy(Naming::default(), None),
        );
        assert!(matches!(r, Err(SaveError::BadCover(_))));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn long_file_names_keep_start_and_extension() {
        assert_eq!(short_name("cover.jpg", 28), "cover.jpg");
        let s = short_name(
            "Ahmet Hamdi Tanpınar - Saatleri Ayarlama Enstitüsü (kapak).jpg",
            28,
        );
        assert_eq!(s.chars().count(), 28);
        assert!(s.starts_with("Ahmet Hamdi") && s.ends_with(".jpg"), "{s}");
        assert!(s.contains('…'));
    }

    #[test]
    fn an_edited_description_is_written_the_way_the_book_had_it() {
        let html = MetaForm {
            description: "Old.".into(),
            description_raw: "<div><p>Old.</p></div>".into(),
            ..Default::default()
        };
        // Unchanged: nothing written, the book's HTML stays.
        assert_eq!(update_from(&html, &html).unwrap().description, None);
        let mut now = html.clone();
        now.description = "New & better.\n\nSecond.".into();
        assert_eq!(
            update_from(&html, &now).unwrap().description.as_deref(),
            Some("<p>New &amp; better.</p><p>Second.</p>")
        );
        let plain = MetaForm {
            description: "Old.".into(),
            description_raw: "Old.".into(),
            ..Default::default()
        };
        let mut now = plain.clone();
        now.description = "New & better.".into();
        assert_eq!(
            update_from(&plain, &now).unwrap().description.as_deref(),
            Some("New & better.")
        );
    }

    #[test]
    fn fill_gaps_fills_only_empty_fields_in_the_books_language() {
        use epublift::enrich::Fetched;
        let form = MetaForm {
            title: "Kendi başlığım".into(),
            language: "tr".into(),
            ..Default::default()
        };
        let turkish = Fetched {
            title: Some("Katalog başlığı".into()),
            authors: vec!["Ahmet Hamdi Tanpınar".into()],
            publisher: Some("Dergâh".into()),
            date: Some("2019".into()),
            description: Some("<p>English blurb.</p>".into()),
            edition_language: Some("tr".into()),
            ..Default::default()
        };
        let f = fill_from(&form, &turkish);
        let keys: Vec<_> = f.fields.iter().map(|(k, _)| *k).collect();
        // The title was there; a description is filled for English books only.
        assert_eq!(keys, ["f-author", "f-publisher", "f-published"]);
        let mut now = form.clone();
        now.publisher = "Typed meanwhile".into();
        assert_eq!(apply_filled(&mut now, &f), 2);
        assert_eq!(now.title, "Kendi başlığım");
        assert_eq!(now.publisher, "Typed meanwhile");
        assert_eq!(now.author, "Ahmet Hamdi Tanpınar");

        // An English edition for a Turkish book: no title, author or publisher.
        let english = Fetched {
            edition_language: Some("en".into()),
            ..turkish.clone()
        };
        let f = fill_from(&form, &english);
        assert!(f.other_language);
        assert_eq!(
            f.fields.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
            ["f-published"]
        );

        // No language in the form: the edition's fills it and decides.
        let bare = MetaForm::default();
        let f = fill_from(&bare, &english);
        let keys: Vec<_> = f.fields.iter().map(|(k, _)| *k).collect();
        assert_eq!(
            keys,
            [
                "f-language",
                "f-title",
                "f-author",
                "f-publisher",
                "f-published",
                "f-description"
            ]
        );
        assert!(
            f.fields
                .iter()
                .any(|(k, v)| *k == "f-description" && v == "English blurb.")
        );
    }

    #[test]
    fn series_is_written_whole_and_its_number_checked() {
        let orig = MetaForm {
            series: "Klasikler".into(),
            series_pos: "4".into(),
            ..Default::default()
        };
        assert!(update_from(&orig, &orig).unwrap().series.is_none());
        let mut now = orig.clone();
        now.series_pos = "5".into();
        let s = update_from(&orig, &now).unwrap().series.unwrap();
        assert_eq!(
            (s.name.as_str(), s.position.as_deref()),
            ("Klasikler", Some("5"))
        );
        now.series_pos = "beş".into();
        assert_eq!(update_from(&orig, &now).unwrap_err(), SaveError::BadSeries);
        let none = MetaForm {
            series_pos: "2".into(),
            ..Default::default()
        };
        assert_eq!(
            update_from(&MetaForm::default(), &none).unwrap_err(),
            SaveError::BadSeries
        );
        // Emptied: taken out of the book.
        let mut gone = orig.clone();
        gone.series.clear();
        gone.series_pos.clear();
        let u = update_from(&orig, &gone).unwrap();
        assert!(u.series.is_none());
        assert_eq!(u.remove, [epublift::meta::Field::Series]);
        // A number without its series is still a mistake.
        gone.series_pos = "4".into();
        assert_eq!(update_from(&orig, &gone).unwrap_err(), SaveError::BadSeries);
    }

    #[test]
    fn emptied_fields_leave_the_book_and_the_rest_stays() {
        let d = tmp("emptied");
        let book = tiny_epub(&d);
        let orig = read_form(&book).unwrap();
        let mut full = orig.clone();
        full.subtitle = "A Subtitle".into();
        full.author = "Ada Author".into();
        full.sort_as = "Author, Ada".into();
        full.translators = "Tr One; Tr Two".into();
        full.editors = "Ed One".into();
        full.illustrators = "Il One".into();
        full.publisher = "House".into();
        full.date = "2020-01-02".into();
        full.series = "Set".into();
        full.series_pos = "2".into();
        full.isbn = "9789751026569".into();
        full.subjects = "a; b".into();
        full.description = "Text".into();
        let a = save_form(
            &book,
            &orig,
            &full,
            None,
            SaveTo::Copy(Naming::default(), None),
        )
        .unwrap();
        let read = read_form(&a.path).unwrap();
        assert!(emptied(&full, &read).is_empty());
        assert_eq!(read.subtitle, "A Subtitle");
        assert_eq!(
            (read.editors.as_str(), read.illustrators.as_str()),
            ("Ed One", "Il One")
        );
        // One ISBN replaces the other.
        let mut now = read.clone();
        now.isbn = "9780140328721".into();
        save_form(&a.path, &read, &now, None, SaveTo::Replace).unwrap();
        let read = read_form(&a.path).unwrap();
        assert_eq!(read.isbn, "9780140328721");
        assert!(
            !read
                .identifiers
                .iter()
                .any(|(v, _)| v.contains("9789751026569"))
        );
        // Everything that may go, goes; the required fields stay.
        let now = MetaForm {
            title: read.title.clone(),
            language: read.language.clone(),
            ..Default::default()
        };
        assert_eq!(emptied(&read, &now).len(), 11);
        save_form(&a.path, &read, &now, None, SaveTo::Replace).unwrap();
        let end = read_form(&a.path).unwrap();
        assert_eq!((&end.title, &end.language), (&orig.title, &orig.language));
        assert_eq!(end.identifier, orig.identifier);
        for (k, v) in [
            ("subtitle", &end.subtitle),
            ("author", &end.author),
            ("sort_as", &end.sort_as),
            ("translators", &end.translators),
            ("editors", &end.editors),
            ("illustrators", &end.illustrators),
            ("publisher", &end.publisher),
            ("date", &end.date),
            ("series", &end.series),
            ("isbn", &end.isbn),
            ("subjects", &end.subjects),
            ("description", &end.description),
        ] {
            assert_eq!(v, "", "{k}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_webp_cover_is_shown() {
        let img =
            image::RgbImage::from_fn(40, 60, |x, y| image::Rgb([x as u8 * 6, y as u8 * 4, 90]));
        let mut png = std::io::Cursor::new(vec![]);
        img.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let webp = imagoverto::convert(
            png.get_ref(),
            &imagoverto::Options::new(imagoverto::Format::WebP),
        )
        .unwrap();
        let (w, h, px) = decode_rgba(&webp.bytes).unwrap();
        assert_eq!((w, h, px.len()), (40, 60, 40 * 60 * 4));
    }

    /// Fill every field, then empty every field, on real books: each save must
    /// hold and add no error. `EPUBLIFT_SHELF=<dir> cargo test --release -p
    /// epublift-gui shelf_fill -- --ignored --nocapture` (reads the shelf,
    /// writes to the temp folder).
    #[test]
    #[ignore]
    fn shelf_fill_and_empty() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let shelf = PathBuf::from(std::env::var_os("EPUBLIFT_SHELF").expect("EPUBLIFT_SHELF"));
        let books = scan(&shelf);
        let d = tmp("shelf-fill");
        let (next, ok, unread) = (
            AtomicUsize::new(0),
            AtomicUsize::new(0),
            AtomicUsize::new(0),
        );
        let bad = std::sync::Mutex::new(vec![]);
        let one = |n: usize, book: &Path| -> Result<bool, String> {
            let Ok(orig) = read_form(book) else {
                return Ok(false);
            };
            let mut full = orig.clone();
            if full.has_subtitle_field() {
                full.subtitle = "Sub".into();
            }
            full.title = format!("{} x", orig.title);
            full.language = "en".into();
            full.author = "Ada Author; Bo Writer".into();
            full.sort_as = "Author, Ada".into();
            full.translators = "Tr One; Tr Two".into();
            full.editors = "Ed One".into();
            full.illustrators = "Il One".into();
            full.publisher = "House".into();
            full.date = "2020-01-02".into();
            (full.series, full.series_pos) = ("Set".into(), "2".into());
            full.isbn = "9789751026569".into();
            full.subjects = "a; b".into();
            full.description = "Text".into();
            let copy = d.join(format!("{n}.epub"));
            std::fs::copy(book, &copy).map_err(|e| e.to_string())?;
            let run = || {
                save_form(&copy, &orig, &full, None, SaveTo::Replace)
                    .map_err(|e| format!("fill: {e:?}"))?;
                let read = read_form(&copy).map_err(|e| format!("read: {e}"))?;
                for (k, a, b) in [
                    ("subtitle", &read.subtitle, &full.subtitle),
                    ("author", &read.author, &full.author),
                    ("sort", &read.sort_as, &full.sort_as),
                    ("translators", &read.translators, &full.translators),
                    ("editors", &read.editors, &full.editors),
                    ("illustrators", &read.illustrators, &full.illustrators),
                    ("series", &read.series, &full.series),
                    ("isbn", &read.isbn.replace('-', ""), &full.isbn),
                ] {
                    if a != b {
                        return Err(format!("fill {k}: {a:?}"));
                    }
                }
                let now = MetaForm {
                    title: read.title.clone(),
                    language: read.language.clone(),
                    isbn: if read.isbn_required {
                        read.isbn.clone()
                    } else {
                        String::new()
                    },
                    ..Default::default()
                };
                save_form(&copy, &read, &now, None, SaveTo::Replace)
                    .map_err(|e| format!("empty: {e:?}"))?;
                let end = read_form(&copy).map_err(|e| format!("read: {e}"))?;
                // A second ISBN of the book may show once the first is gone.
                let left: Vec<_> = emptied(&end, &now)
                    .into_iter()
                    .filter(|k| *k != "f-isbn" || end.isbn == read.isbn)
                    .collect();
                if !left.is_empty() {
                    return Err(format!("left: {left:?}"));
                }
                Ok(true)
            };
            let r = run();
            let _ = std::fs::remove_file(&copy);
            r
        };
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        std::thread::scope(|s| {
            for _ in 0..cores.saturating_sub(2).max(1) {
                s.spawn(|| {
                    while let Some((n, b)) = {
                        let n = next.fetch_add(1, Ordering::Relaxed);
                        books.get(n).map(|b| (n, b))
                    } {
                        match one(n, b) {
                            Ok(true) => ok.fetch_add(1, Ordering::Relaxed),
                            Ok(false) => unread.fetch_add(1, Ordering::Relaxed),
                            Err(e) => {
                                bad.lock().unwrap().push(format!("{}: {e}", b.display()));
                                0
                            }
                        };
                    }
                });
            }
        });
        std::fs::remove_dir_all(&d).unwrap();
        let bad = bad.into_inner().unwrap();
        println!(
            "books {} ok {ok:?} unreadable {unread:?} bad {}",
            books.len(),
            bad.len()
        );
        for b in &bad {
            println!("  {b}");
        }
        assert!(bad.is_empty());
    }

    #[test]
    fn a_copy_is_named_by_what_was_saved() {
        let d = tmp("named");
        let book = tiny_epub(&d);
        let orig = read_form(&book).unwrap();
        let mut now = orig.clone();
        now.title = "Işık: Doğudan".into();
        let by = Naming {
            by: 1,
            isbn: false,
            ascii: true,
        };
        let s = save_form(&book, &orig, &now, None, SaveTo::Copy(by, None)).unwrap();
        assert_eq!(s.path, d.join("Isik_-_Dogudan_-_Ada_Lovelace_meta.epub"));
        assert!(book.exists());
        // The next step names it anew: endings do not pile up.
        assert_eq!(by.stem(&s.path, &s.path), "Isik_-_Dogudan_-_Ada_Lovelace");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn an_isbn_that_is_the_identifier_cannot_be_emptied() {
        let orig = MetaForm {
            isbn: "9789751026569".into(),
            isbn_required: true,
            ..Default::default()
        };
        assert_eq!(
            update_from(&orig, &MetaForm::default()).unwrap_err(),
            SaveError::IsbnIsIdentifier
        );
    }

    #[test]
    fn translators_and_sort_name_reach_the_update() {
        assert_eq!(sort_name_for("Reşat Nuri Güntekin"), "Güntekin, Reşat Nuri");
        assert_eq!(sort_name_for(" Dante "), "Dante");
        let orig = MetaForm {
            author: "Dante".into(),
            sort_as: "Dante".into(),
            translators: String::new(),
            ..Default::default()
        };
        let mut now = orig.clone();
        now.translators = "Rekin Teksoy".into();
        now.sort_as = "Alighieri, Dante".into();
        let u = update_from(&orig, &now).unwrap();
        assert_eq!(u.translators, Some(vec!["Rekin Teksoy".to_string()]));
        assert_eq!(u.author_sort.as_deref(), Some("Alighieri, Dante"));
        assert!(u.authors.is_none());
    }

    #[test]
    fn workers_leave_two_cores() {
        let n = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        assert_eq!(default_workers(), n.saturating_sub(2).max(1));
    }

    #[test]
    fn grain_is_a_full_rgba_tile() {
        let t = grain_rgba(64, 0.85, 0.5, true);
        assert_eq!(t.len(), 64 * 64 * 4);
        // Faint: no grain speck is opaque; only glints may be bright.
        assert!(t.as_chunks::<4>().0.iter().all(|p| p[3] < 255));
    }

    #[test]
    fn scan_finds_epubs_recursively_and_sorted() {
        let dir = std::env::temp_dir().join(format!("epublift-gui-scan-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::create_dir_all(dir.join(".epublift-backup")).unwrap();
        for f in ["b.epub", "sub/a.EPUB", "c.txt", ".epublift-backup/b.epub"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let found = scan(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let names: Vec<_> = found
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["b.epub", "a.EPUB"]);
    }

    #[test]
    fn unreadable_book_is_reported_not_panicked() {
        let r = validate_one(0, Path::new("/nonexistent/none.epub"), None);
        assert_eq!(r.status, Status::Unreadable);
        assert_eq!(r.errors, 1);
    }

    #[test]
    fn palettes_keep_text_readable() {
        // WCAG contrast of ink and muted text on the body, every theme.
        fn lum(c: Rgba) -> f64 {
            let f = |v: u8| {
                let v = v as f64 / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
        }
        fn ratio(a: Rgba, b: Rgba) -> f64 {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        }
        for p in [
            Palette::light(),
            Palette::dark(),
            Palette::rose_gold(),
            Palette::gold(),
        ] {
            for bg in [p.body_top, p.body_bottom] {
                assert!(ratio(p.ink, bg) >= 7.0, "ink");
                assert!(ratio(p.muted, bg) >= 4.5, "muted");
            }
            assert!(ratio(p.on_accent, p.accent_bottom) >= 4.5, "key label");
            assert!(ratio(p.lcd_ink, p.lcd) >= 4.5, "lcd");
        }
    }
}
