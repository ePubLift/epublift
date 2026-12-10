//! Many books at once, from the Library: Rename files (each book named from
//! its metadata, in its own folder) and Edit metadata of N books (a few
//! fields set alike, written over each book once its original is kept in
//! `.epublift-backup/`). Both are planned first, shown, then made, and can
//! be undone. Plain data in and out; the threads are the caller's.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::batch::{self, Move};
use crate::engine::{self, MetaForm};
use crate::naming::Naming;

// ---------------------------------------------------------------------------
// Rename files

/// What a book's name is made of.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Names {
    pub title: String,
    /// As the form holds it ("A; B": the first is used).
    pub author: String,
    pub isbn: String,
}

impl Names {
    pub fn of(form: &MetaForm) -> Self {
        Names {
            title: form.title.clone(),
            author: form.author.clone(),
            isbn: form.isbn.clone(),
        }
    }
}

/// The renames for some books, and what was left as it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenamePlan {
    pub moves: Vec<Move>,
    /// Already named this way.
    pub same: usize,
    /// No title: the name is kept.
    pub no_title: usize,
    /// Could not be read: the name is kept.
    pub unreadable: usize,
}

/// The naming a rename uses: Settings' choices, and title - author where
/// Settings keeps the file's own name (renaming by it would change nothing).
pub fn rename_naming(n: Naming) -> Naming {
    Naming {
        by: if n.by == 0 { 1 } else { n.by },
        ..n
    }
}

/// Plan the renames of `books` (in order; the first to want a name gets
/// it). A book stays in its folder and keeps its extension (`.kepub.epub`
/// whole); a name taken by another file or by an earlier book of the plan
/// gets "-2", "-3" …, as Organize does; a KOReader `.sdr` folder follows its
/// book. Nothing is renamed.
pub fn rename_plan(books: &[(PathBuf, Option<Names>)], naming: Naming) -> RenamePlan {
    let naming = rename_naming(naming);
    let lc = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    let mut plan = RenamePlan::default();
    // Names this plan gives (lower case: most cards and Macs do not tell
    // case apart).
    let mut taken: HashSet<PathBuf> = HashSet::new();
    for (from, names) in books {
        let Some(n) = names else {
            plan.unreadable += 1;
            continue;
        };
        if n.title.trim().is_empty() {
            plan.no_title += 1;
            continue;
        }
        let name = from
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (_, ext) = batch::split_ext(&name);
        let plain = from.with_file_name(format!("{}.epub", batch::split_ext(&name).0));
        let stem = naming.stem_of(&plain, &n.title, &n.author, &n.isbn);
        let has_sidecar = batch::sidecar_of(from).is_dir();
        // The book's own name, in any case, is free for it.
        let own = |p: &Path| lc(p) == lc(from);
        let to = (1..)
            .map(|k| {
                from.with_file_name(if k == 1 {
                    format!("{stem}{ext}")
                } else {
                    format!("{stem}-{k}{ext}")
                })
            })
            .find(|p| {
                !taken.contains(&lc(p))
                    && (own(p) || (!p.exists() && (!has_sidecar || !batch::sidecar_of(p).exists())))
            })
            .expect("a free name");
        taken.insert(lc(&to));
        if to == *from {
            plan.same += 1;
            continue;
        }
        let sidecar = has_sidecar.then(|| (batch::sidecar_of(from), batch::sidecar_of(&to)));
        plan.moves.push(Move {
            from: from.clone(),
            to,
            sidecar,
        });
    }
    plan
}

// ---------------------------------------------------------------------------
// Edit metadata of N books

/// What a field becomes.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Set {
    #[default]
    Keep,
    To(String),
    Clear,
}

/// What the subjects become ("; "-separated, like the form).
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Subjects {
    #[default]
    Keep,
    Add(String),
    Remove(String),
    Replace(String),
}

/// The number in the series.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Number {
    #[default]
    Keep,
    /// 1, 2, 3 … in the books' order, from this one.
    From(u32),
    Clear,
}

/// The fields set alike on every book. Title, subtitle, ISBN, identifier,
/// date, description and cover are each book's own and are not here.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Changes {
    pub author: Set,
    pub sort_as: Set,
    pub series: Set,
    pub number: Number,
    pub publisher: Set,
    pub language: Set,
    pub subjects: Subjects,
    pub translators: Set,
    pub editors: Set,
    pub illustrators: Set,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        *self == Changes::default()
    }
}

fn items(s: &str) -> Vec<String> {
    s.split(';')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

fn joined(v: &[String]) -> String {
    v.join("; ")
}

fn set(field: &mut String, s: &Set) {
    match s {
        Set::Keep => {}
        Set::To(v) => *field = v.trim().to_string(),
        Set::Clear => field.clear(),
    }
}

/// The form of the book at place `k` (0 first) once `ch` is applied.
pub fn apply(form: &MetaForm, ch: &Changes, k: usize) -> MetaForm {
    let mut f = form.clone();
    set(&mut f.author, &ch.author);
    set(&mut f.sort_as, &ch.sort_as);
    // A new author brings their sort name, unless one is given.
    if ch.sort_as == Set::Keep && items(&f.author) != items(&form.author) {
        f.sort_as = items(&f.author)
            .first()
            .map(|a| engine::sort_name_for(a))
            .unwrap_or_default();
    }
    set(&mut f.series, &ch.series);
    match ch.number {
        Number::Keep => {}
        Number::From(start) => f.series_pos = (start as usize + k).to_string(),
        Number::Clear => f.series_pos.clear(),
    }
    // No series, no number.
    if f.series.trim().is_empty() {
        f.series_pos.clear();
    }
    set(&mut f.publisher, &ch.publisher);
    if let Set::To(_) = ch.language {
        set(&mut f.language, &ch.language);
    }
    match &ch.subjects {
        Subjects::Keep => {}
        Subjects::Add(s) => {
            let mut v = items(&f.subjects);
            for x in items(s) {
                if !v.iter().any(|y| y.to_lowercase() == x.to_lowercase()) {
                    v.push(x);
                }
            }
            f.subjects = joined(&v);
        }
        Subjects::Remove(s) => {
            let gone: Vec<String> = items(s).iter().map(|x| x.to_lowercase()).collect();
            let v: Vec<String> = items(&f.subjects)
                .into_iter()
                .filter(|x| !gone.contains(&x.to_lowercase()))
                .collect();
            f.subjects = joined(&v);
        }
        Subjects::Replace(s) => f.subjects = joined(&items(s)),
    }
    set(&mut f.translators, &ch.translators);
    set(&mut f.editors, &ch.editors);
    set(&mut f.illustrators, &ch.illustrators);
    f
}

/// The fields that differ between `a` and `b`: (label key, before, after).
pub fn diff(a: &MetaForm, b: &MetaForm) -> Vec<(&'static str, String, String)> {
    let one = |s: &str| s.trim().to_string();
    let list = |s: &str| joined(&items(s));
    [
        ("f-author", list(&a.author), list(&b.author)),
        ("f-sort-as", one(&a.sort_as), one(&b.sort_as)),
        ("f-series", one(&a.series), one(&b.series)),
        ("f-series-number", one(&a.series_pos), one(&b.series_pos)),
        ("f-publisher", one(&a.publisher), one(&b.publisher)),
        ("f-language", one(&a.language), one(&b.language)),
        ("f-subjects", list(&a.subjects), list(&b.subjects)),
        ("f-translator", list(&a.translators), list(&b.translators)),
        ("f-editor", list(&a.editors), list(&b.editors)),
        (
            "f-illustrator",
            list(&a.illustrators),
            list(&b.illustrators),
        ),
    ]
    .into_iter()
    .filter(|(_, x, y)| x != y)
    .collect()
}

/// One book of the plan: its form as read and as it would be written.
#[derive(Debug, Clone)]
pub struct Planned {
    pub book: PathBuf,
    pub orig: MetaForm,
    pub now: MetaForm,
}

/// What saving one book did.
#[derive(Debug, Clone, PartialEq)]
pub enum Saved {
    /// Written over; the original is at `backup`. `sig`: the new file's
    /// size and time, so Undo can tell whether it was changed since.
    Done {
        backup: PathBuf,
        sig: Option<(u64, i128)>,
    },
    /// Nothing differs: not written.
    Same,
    /// The result had more errors than the book: not written.
    Worse,
    /// Refused before writing (the reason's key, as Metadata says it).
    Refused(&'static str),
    /// The book could not be read or written; it is as it was.
    Failed(String),
}

/// The key of a reason Save refuses for.
pub fn refusal_key(e: &engine::SaveError) -> &'static str {
    match e {
        engine::SaveError::Required(_) => "bulk-refused-required",
        engine::SaveError::BadSeries => "bulk-refused-series",
        _ => "bulk-refused",
    }
}

/// Write `p.now` over `p.book`; its original moves to `backup_root`, under
/// its path in `library`. The book is replaced whole or not at all.
pub fn save_in_place(p: &Planned, library: &Path, backup_root: &Path) -> Saved {
    let update = match engine::update_from(&p.orig, &p.now) {
        Ok(u) => u,
        Err(e) => return Saved::Refused(refusal_key(&e)),
    };
    if update.is_empty() {
        return Saved::Same;
    }
    let temp = engine::temp_for(&p.book);
    match engine::write_checked(&p.book, &update, None, &temp) {
        Ok(_) => {}
        Err(engine::SaveError::Worse { .. }) => return Saved::Worse,
        Err(engine::SaveError::Failed(e)) => return Saved::Failed(e),
        Err(e) => return Saved::Refused(refusal_key(&e)),
    }
    match batch::swap_in(&p.book, &temp, library, backup_root) {
        Ok(backup) => Saved::Done {
            backup,
            sig: crate::library::signature(&p.book),
        },
        Err(e) => Saved::Failed(e),
    }
}

/// Undo one saved book: its original comes back, unless the book was
/// changed since (`Err` with the reason; the book stays as it is).
pub fn put_back(book: &Path, saved: &Saved, backup_root: &Path) -> Result<bool, String> {
    let Saved::Done { backup, sig } = saved else {
        return Ok(false);
    };
    if crate::library::signature(book) != *sig {
        return Err(format!("{} changed since", book.display()));
    }
    // The saved version steps aside, the original takes its place, then
    // the saved one goes.
    let gone = batch::hidden_beside(book);
    std::fs::rename(book, &gone).map_err(|e| e.to_string())?;
    if let Err(e) = batch::put_back(book, backup, backup_root) {
        let _ = std::fs::rename(&gone, book);
        return Err(e);
    }
    let _ = std::fs::remove_file(&gone);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "epublift-bulk-{name}-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn names(title: &str, author: &str) -> Option<Names> {
        Some(Names {
            title: title.into(),
            author: author.into(),
            isbn: String::new(),
        })
    }

    fn by_title() -> Naming {
        Naming {
            by: 1,
            isbn: false,
            ascii: false,
        }
    }

    #[test]
    fn books_are_named_from_their_metadata_in_their_own_folder() {
        let d = tmp("names");
        std::fs::create_dir_all(d.join("sub")).unwrap();
        let a = d.join("sub/x1.epub");
        let b = d.join("y.kepub.epub");
        let c = d.join("Emma - Jane Austen.epub");
        let e = d.join("z.epub");
        for p in [&a, &b, &c, &e] {
            std::fs::write(p, b"x").unwrap();
        }
        std::fs::create_dir(d.join("sub/x1.sdr")).unwrap();
        let plan = rename_plan(
            &[
                (a.clone(), names("Dune", "Frank Herbert; Someone")),
                (b.clone(), names("Kobo Book", "")),
                (c.clone(), names("Emma", "Jane Austen")),
                (e.clone(), names(" ", "Nobody")),
                (d.join("w.epub"), None),
            ],
            Naming::default(), // file names in Settings: title - author here
        );
        assert_eq!(plan.same, 1);
        assert_eq!(plan.no_title, 1);
        assert_eq!(plan.unreadable, 1);
        let to: Vec<_> = plan.moves.iter().map(|m| m.to.clone()).collect();
        assert_eq!(
            to,
            [
                d.join("sub/Dune - Frank Herbert.epub"),
                d.join("Kobo Book.kepub.epub")
            ]
        );
        assert_eq!(
            plan.moves[0].sidecar,
            Some((d.join("sub/x1.sdr"), d.join("sub/Dune - Frank Herbert.sdr")))
        );
        let (done, failed) = batch::apply(&d, &plan.moves);
        assert_eq!((done.len(), failed.len()), (2, 0));
        assert!(d.join("sub/Dune - Frank Herbert.sdr").is_dir());
        let (back, errors) = batch::undo(&d, &done);
        assert_eq!((back, errors.len()), (2, 0));
        assert!(a.exists() && b.exists() && d.join("sub/x1.sdr").is_dir());
    }

    #[test]
    fn a_name_taken_gets_a_number() {
        let d = tmp("taken");
        let a = d.join("a.epub");
        let b = d.join("b.epub");
        let other = d.join("Dune.epub");
        for p in [&a, &b, &other] {
            std::fs::write(p, b"x").unwrap();
        }
        let plan = rename_plan(
            &[(a, names("Dune", "")), (b, names("Dune", ""))],
            by_title(),
        );
        let to: Vec<_> = plan.moves.iter().map(|m| m.to.clone()).collect();
        assert_eq!(to, [d.join("Dune-2.epub"), d.join("Dune-3.epub")]);
    }

    #[test]
    fn a_change_of_case_only_is_made() {
        let d = tmp("case");
        let a = d.join("the hobbit.epub");
        std::fs::write(&a, b"x").unwrap();
        let plan = rename_plan(&[(a.clone(), names("The Hobbit", ""))], by_title());
        assert_eq!(plan.moves.len(), 1);
        assert_eq!(plan.moves[0].to, d.join("The Hobbit.epub"));
        let (done, failed) = batch::apply(&d, &plan.moves);
        assert_eq!((done.len(), failed.len()), (1, 0));
        let listed: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(listed, ["The Hobbit.epub"]);
        assert_eq!(batch::undo(&d, &done).0, 1);
        assert!(a.exists());
    }

    fn form() -> MetaForm {
        MetaForm {
            title: "T".into(),
            author: "Ann Lee".into(),
            sort_as: "Lee, Ann".into(),
            language: "en".into(),
            series: "Old".into(),
            series_pos: "7".into(),
            subjects: "Fiction; Sea".into(),
            publisher: "P".into(),
            ..Default::default()
        }
    }

    #[test]
    fn fields_are_set_kept_and_cleared() {
        let ch = Changes {
            author: Set::To("Mary Ann Shelley".into()),
            series: Set::To("Saga".into()),
            number: Number::From(1),
            publisher: Set::Clear,
            subjects: Subjects::Add("sea; Horror".into()),
            ..Default::default()
        };
        let f = apply(&form(), &ch, 2);
        assert_eq!(f.author, "Mary Ann Shelley");
        assert_eq!(f.sort_as, "Shelley, Mary Ann");
        assert_eq!((f.series.as_str(), f.series_pos.as_str()), ("Saga", "3"));
        assert_eq!(f.publisher, "");
        assert_eq!(f.subjects, "Fiction; Sea; Horror");
        assert_eq!(f.language, "en");
        let keys: Vec<_> = diff(&form(), &f).into_iter().map(|d| d.0).collect();
        assert_eq!(
            keys,
            [
                "f-author",
                "f-sort-as",
                "f-series",
                "f-series-number",
                "f-publisher",
                "f-subjects"
            ]
        );
    }

    #[test]
    fn subjects_are_removed_and_a_series_cleared_takes_its_number() {
        let ch = Changes {
            series: Set::Clear,
            subjects: Subjects::Remove("SEA".into()),
            sort_as: Set::To("Lee, A.".into()),
            author: Set::To("Ann Lee".into()),
            language: Set::Clear, // not offered: the language stays
            ..Default::default()
        };
        let f = apply(&form(), &ch, 0);
        assert_eq!((f.series.as_str(), f.series_pos.as_str()), ("", ""));
        assert_eq!(f.subjects, "Fiction");
        assert_eq!(f.sort_as, "Lee, A.");
        assert_eq!(f.language, "en");
        assert!(diff(&form(), &apply(&form(), &Changes::default(), 0)).is_empty());
    }

    fn tiny_epub(path: &Path) {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let stored =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("mimetype", stored).unwrap();
        zip.write_all(b"application/epub+zip").unwrap();
        zip.start_file("META-INF/container.xml", stored).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        zip.start_file("content.opf", stored).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:1</dc:identifier><dc:title>Tiny Book</dc:title><dc:creator>Ada Lovelace</dc:creator><dc:language>en</dc:language></metadata><manifest/><spine/></package>"#).unwrap();
        zip.finish().unwrap();
    }

    #[test]
    fn a_book_is_written_over_and_put_back_unless_changed_since() {
        let d = tmp("save");
        std::fs::create_dir_all(d.join("sub")).unwrap();
        let book = d.join("sub/tiny.epub");
        tiny_epub(&book);
        let before = std::fs::read(&book).unwrap();
        let orig = engine::read_form(&book).unwrap();
        let ch = Changes {
            series: Set::To("Saga".into()),
            number: Number::From(4),
            ..Default::default()
        };
        let p = Planned {
            book: book.clone(),
            now: apply(&orig, &ch, 0),
            orig: orig.clone(),
        };
        let root = batch::backup_root(&d);
        let saved = save_in_place(&p, &d, &root);
        let Saved::Done { backup, .. } = &saved else {
            panic!("{saved:?}");
        };
        assert_eq!(std::fs::read(backup).unwrap(), before);
        let now = engine::read_form(&book).unwrap();
        assert_eq!(
            (now.series.as_str(), now.series_pos.as_str()),
            ("Saga", "4")
        );
        // Nothing left to change: not written again.
        let again = Planned {
            book: book.clone(),
            orig: now.clone(),
            now: apply(&now, &ch, 0),
        };
        assert_eq!(save_in_place(&again, &d, &root), Saved::Same);
        assert_eq!(put_back(&book, &saved, &root), Ok(true));
        assert_eq!(std::fs::read(&book).unwrap(), before);
        // A second run, then the book changes: Undo leaves it alone.
        let root2 = batch::backup_root(&d);
        let saved = save_in_place(&p, &d, &root2);
        assert!(matches!(saved, Saved::Done { .. }));
        std::fs::write(&book, b"edited elsewhere, a different size").unwrap();
        assert!(put_back(&book, &saved, &root2).is_err());
        assert_eq!(
            std::fs::read(&book).unwrap(),
            b"edited elsewhere, a different size"
        );
    }
}
