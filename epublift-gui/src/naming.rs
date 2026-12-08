//! The names new books get: the book's own file name, or its title and author
//! from the metadata (Settings › Output). A copy gets its step's ending (`_v3.3`); a
//! book written over is renamed without one. An archive keeps the book's name.

use std::path::{Path, PathBuf};

/// The longest name made of metadata, without the step's ending (`_v3.3`):
/// in characters (Windows counts the folder too) and in bytes (most other
/// systems hold 255 a name; a CJK character takes three).
const MAX_CHARS: usize = 120;
const MAX_BYTES: usize = 180;
const MAX_AUTHOR: usize = 50;

/// What a new book is called, as Settings says.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Naming {
    /// 0 the file's name, 1 title - author, 2 author - title.
    pub by: usize,
    /// The ISBN at the end (title and author names only).
    pub isbn: bool,
    /// ASCII letters only (Işık → Isik), for readers that need it.
    pub ascii: bool,
}

impl Naming {
    /// The name (no ending, no extension) for a copy of `input`, whose
    /// metadata is read from `book` (`input`, or what a step made of it).
    pub fn stem(self, input: &Path, book: &Path) -> String {
        if self.by == 0 {
            return epublift::output_stem(input, self.ascii);
        }
        match crate::engine::read_form(book) {
            Ok(m) => self.stem_of(input, &m.title, &m.author, &m.isbn),
            Err(_) => epublift::output_stem(input, self.ascii),
        }
    }

    /// The same from known fields; `author` as the form holds it ("A; B": the
    /// first one is used). A book without a title keeps its file's name.
    pub fn stem_of(self, input: &Path, title: &str, author: &str, isbn: &str) -> String {
        let own = || epublift::output_stem(input, self.ascii);
        let part = |s: &str| {
            let s = clean(s);
            if self.ascii && !s.is_empty() {
                // Nothing of it has a Latin form: "output" is not a name.
                match epublift::output_stem(Path::new(&format!("{s}.epub")), true) {
                    o if o == "output" && !s.eq_ignore_ascii_case("output") => String::new(),
                    o => o,
                }
            } else {
                s
            }
        };
        let title = part(title);
        if self.by == 0 || title.is_empty() {
            return own();
        }
        let author = part(author.split(';').next().unwrap_or_default());
        let author = match author.to_lowercase().as_str() {
            "unknown" => String::new(), // calibre's word for no author
            _ => cut(&author, MAX_AUTHOR, MAX_BYTES / 2),
        };
        let isbn = if self.isbn {
            epublift::unique_id::isbn13(isbn).unwrap_or_default()
        } else {
            String::new()
        };
        let sep = if self.ascii { "_-_" } else { " - " };
        // The title gives way; author and ISBN stay whole.
        let rest: Vec<&str> = [author.as_str(), isbn.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        let taken = |len: fn(&str) -> usize| rest.iter().map(|s| len(s) + 3).sum::<usize>();
        let title = cut(
            &title,
            MAX_CHARS - taken(|s| s.chars().count()),
            MAX_BYTES - taken(str::len),
        );
        let parts = if self.by == 1 {
            [&title, &author, &isbn]
        } else {
            [&author, &title, &isbn]
        };
        parts
            .into_iter()
            .filter(|s| !s.is_empty())
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(sep)
    }
}

impl Naming {
    /// What the book at `book`, just written over, is to be called: its own
    /// path when names follow the file, else the new name in the same folder.
    pub fn over(self, book: &Path) -> PathBuf {
        if self == Naming::default() {
            return book.to_path_buf();
        }
        match crate::engine::read_form(book) {
            Ok(m) => self.over_of(book, &m.title, &m.author, &m.isbn),
            Err(_) => self.over_of(book, "", "", ""),
        }
    }

    /// The same from known fields.
    pub fn over_of(self, book: &Path, title: &str, author: &str, isbn: &str) -> PathBuf {
        if self.by == 0 && !self.ascii {
            return book.to_path_buf();
        }
        let name = book
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        // Kobo knows its books by the whole `.kepub.epub`.
        let ext_at = if name.to_ascii_lowercase().ends_with(".kepub.epub") {
            name.len() - ".kepub.epub".len()
        } else {
            name.rfind('.').filter(|i| *i > 0).unwrap_or(name.len())
        };
        let (base, ext) = name.split_at(ext_at);
        let plain = book.with_file_name(format!("{base}.epub"));
        let stem = self.stem_of(&plain, title, author, isbn);
        // The book's own file does not stand in its way, also where the system
        // sees two spellings as one name (`budala`, `Budala`).
        let own = |p: &Path| {
            p == book || matches!((p.canonicalize(), book.canonicalize()), (Ok(a), Ok(b)) if a == b)
        };
        (1..)
            .map(|n| {
                book.with_file_name(if n == 1 {
                    format!("{stem}{ext}")
                } else {
                    format!("{stem}-{n}{ext}")
                })
            })
            .find(|p| own(p) || !p.exists())
            .expect("a free name")
    }
}

/// A free path for a new book in `dir` (or beside `input`): `<base><ext>`,
/// then `<base>-2<ext>`, … Never the input, never an existing file.
pub fn free(input: &Path, dir: Option<&Path>, base: &str, ext: &str) -> PathBuf {
    let dir = dir
        .map(Path::to_path_buf)
        .unwrap_or_else(|| input.parent().map(Path::to_path_buf).unwrap_or_default());
    (1..)
        .map(|n| {
            dir.join(if n == 1 {
                format!("{base}{ext}")
            } else {
                format!("{base}-{n}{ext}")
            })
        })
        .find(|p| !p.exists() && p != input)
        .expect("a free name")
}

/// Text as part of a file name on every system: none of `/ \ : * ? " < > |`,
/// no control or invisible direction characters, single spaces, no dot
/// (hidden on Unix, dropped on Windows) or dash (an option to a command) at
/// either end.
pub fn clean(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            // "Title: Subtitle", "Title / Title"
            ':' | '/' | '\\' | '|' => out.push_str(" - "),
            '"' | '<' | '>' | '*' | '?' => {}
            '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' => {}
            '\u{2060}'..='\u{2069}' | '\u{feff}' => {}
            c if c.is_control() || c.is_whitespace() => out.push(' '),
            c => out.push(c),
        }
    }
    let words: Vec<&str> = out.split_whitespace().collect();
    // "a - - b" of "a: / b", and a dash left at an end.
    let mut kept: Vec<&str> = vec![];
    for w in words {
        if w != "-" || kept.last().is_some_and(|l| *l != "-") {
            kept.push(w);
        }
    }
    if kept.last() == Some(&"-") {
        kept.pop();
    }
    kept.join(" ").trim_matches(['.', ' ', '-']).to_string()
}

/// At most `chars` characters and `bytes` bytes, at the end of a word when
/// that keeps more than half.
pub fn cut(s: &str, chars: usize, bytes: usize) -> String {
    let end = s
        .char_indices()
        .enumerate()
        .find(|(n, (i, c))| *n >= chars || i + c.len_utf8() > bytes)
        .map(|(_, (i, _))| i);
    let Some(end) = end else {
        return s.to_string();
    };
    let head = &s[..end];
    let at_word = s[end..].starts_with([' ', '_']);
    let head = match head.rfind([' ', '_']) {
        Some(i) if !at_word && i > end / 2 => &head[..i],
        _ => head,
    };
    head.trim_end_matches([' ', '_', '-', '.', ',']).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const F: &str = "/b/Işık.Doğudan v2.epub";

    fn name(by: usize, isbn: bool, ascii: bool, t: &str, a: &str, i: &str) -> String {
        Naming { by, isbn, ascii }.stem_of(Path::new(F), t, a, i)
    }

    #[test]
    fn names_by_file_title_and_author() {
        let (t, a, i) = (
            "Işık Doğudan Yükselir",
            "Ece Şen; Can Ak",
            "978-975-10-2656-9",
        );
        assert_eq!(name(0, true, false, t, a, i), "Işık.Doğudan v2");
        assert_eq!(name(0, true, true, t, a, i), "Isik.Dogudan_v2");
        assert_eq!(
            name(1, false, false, t, a, i),
            "Işık Doğudan Yükselir - Ece Şen"
        );
        assert_eq!(
            name(2, false, false, t, a, i),
            "Ece Şen - Işık Doğudan Yükselir"
        );
        assert_eq!(
            name(1, true, true, t, a, i),
            "Isik_Dogudan_Yukselir_-_Ece_Sen_-_9789751026569"
        );
        // What is missing leaves no gap; no title, the file's name.
        assert_eq!(name(1, true, false, t, "", "none"), t);
        assert_eq!(
            name(2, true, false, t, "Unknown", i),
            format!("{t} - 9789751026569")
        );
        assert_eq!(name(1, true, false, "  ", a, i), "Işık.Doğudan v2");
        assert_eq!(name(1, false, true, "！？", a, i), "Isik.Dogudan_v2");
    }

    #[test]
    fn a_book_written_over_is_renamed_in_place() {
        let d = std::env::temp_dir().join(format!("epublift-over-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let by = Naming {
            by: 1,
            ..Default::default()
        };
        let put = |n: &str| {
            std::fs::write(d.join(n), b"").unwrap();
            d.join(n)
        };
        let over = |n: Naming, b: &Path| {
            let p = n.over_of(b, "Işık", "Ece", "");
            p.file_name().unwrap().to_string_lossy().into_owned()
        };
        let a = put("x_meta.epub");
        assert_eq!(over(Naming::default(), &a), "x_meta.epub");
        assert_eq!(over(by, &a), "Işık - Ece.epub");
        assert_eq!(over(by, &put("x.kepub.epub")), "Işık - Ece.kepub.epub");
        // Another book has the name: the next number, which then stays.
        let first = put("Işık - Ece.epub");
        assert_eq!(over(by, &a), "Işık - Ece-2.epub");
        assert_eq!(over(by, &put("Işık - Ece-2.epub")), "Işık - Ece-2.epub");
        assert_eq!(over(by, &first), "Işık - Ece.epub");
        let ascii = Naming {
            ascii: true,
            ..Default::default()
        };
        assert_eq!(over(ascii, &put("Çöl gülü.epub")), "Col_gulu.epub");
        assert_eq!(over(ascii, &put("Çöl.kepub.epub")), "Col.kepub.epub");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn names_hold_on_every_system() {
        let n = |t: &str| name(1, false, false, t, "", "");
        assert_eq!(n("Dune: Part / Two?"), "Dune - Part - Two");
        assert_eq!(n("../../etc/passwd"), "etc - passwd");
        assert_eq!(n("a\n\tb \u{202e}c\u{200b}"), "a b c");
        assert_eq!(n("...And Then?.."), "And Then");
        assert_eq!(n("<\"*\">"), "Işık.Doğudan v2");
        for (t, a) in [
            ("Kelime ".repeat(60), "Ad Soyad ".repeat(20)),
            ("本".repeat(300), "著".repeat(90)),
            ("x".repeat(400), "y".repeat(400)),
        ] {
            for ascii in [false, true] {
                let s = name(1, true, ascii, &t, &a, "9789751026569");
                assert!(
                    s.chars().count() <= MAX_CHARS && s.len() <= MAX_BYTES,
                    "{s}"
                );
                assert!(s.ends_with("- 9789751026569") || s.ends_with("-_9789751026569"));
            }
        }
        assert_eq!(cut("one two three", 9, 99), "one two");
        assert_eq!(cut("one two three", 7, 99), "one two");
        assert_eq!(cut("one", 3, 3), "one");
    }

    /// Names for real books: `EPUBLIFT_SHELF=<dir> cargo test --release -p
    /// epublift-gui shelf_names -- --ignored --nocapture` (reads only).
    #[test]
    #[ignore]
    fn shelf_names() {
        let shelf = PathBuf::from(std::env::var_os("EPUBLIFT_SHELF").expect("EPUBLIFT_SHELF"));
        let d = std::env::temp_dir().join(format!("epublift-names-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (mut n, mut own, mut isbn) = (0, 0, 0);
        for b in crate::engine::scan(&shelf) {
            for ascii in [false, true] {
                let by = Naming {
                    by: 1,
                    isbn: true,
                    ascii,
                };
                let s = by.stem(&b, &b);
                assert!(!s.is_empty() && !s.contains(['/', ':']), "{s}");
                assert!(!ascii || s.is_ascii(), "{s}");
                // The system takes the name.
                let f = free(&b, Some(&d), &format!("{s}_v3.3"), ".kepub.epub");
                std::fs::write(&f, b"").unwrap_or_else(|e| panic!("{}: {e}", f.display()));
                std::fs::remove_file(&f).unwrap();
                if !ascii {
                    n += 1;
                    own += usize::from(s == epublift::output_stem(&b, false));
                    isbn += usize::from(s.contains(" - 978"));
                    println!("{s}");
                }
            }
        }
        std::fs::remove_dir(&d).unwrap();
        println!("books {n}, kept the file's name {own}, with ISBN {isbn}");
    }
}
