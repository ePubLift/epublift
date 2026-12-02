//! Archive, the desktop's way: a book into a compact `.eparc` and back.
//!
//! This is the only place the desktop app touches the archive format (today
//! `epublift::eparc`). The format is to become a veripublica project of its
//! own (Baris, 2026-12-02); when it does, only this file changes.
//!
//! Both directions write into a temporary file first (Save or Cancel, as in
//! Repair and Optimize). An archive is offered only after it has been
//! restored again here and every file inside the book came back byte for
//! byte: restore gives the book's content back exactly, while the `.epub`
//! container itself is written anew, so the file as a whole may differ.

use crate::temp::TempBook;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Which way a file goes, by its extension.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dir {
    Archive,
    Restore,
}

pub fn direction(path: &Path) -> Option<Dir> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    match ext.as_str() {
        "epub" => Some(Dir::Archive),
        "eparc" => Some(Dir::Restore),
        _ => None,
    }
}

/// What came out, for the screen.
#[derive(Debug, Clone)]
pub struct Done {
    pub before: u64,
    pub after: u64,
    /// Files inside the book.
    pub files: usize,
    /// Restore: the restored book's errors (it is given back as it was
    /// archived; this only says what it is).
    pub errors: usize,
}

/// The files of an EPUB in order, by name, with their bytes.
fn entries(path: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        let name = e.name().map_err(|e| e.to_string())?.to_string();
        let mut b = Vec::new();
        e.read_to_end(&mut b).map_err(|e| e.to_string())?;
        out.push((name, b));
    }
    Ok(out)
}

/// Archive the book at `input` into a temporary `.eparc`, then restore that
/// into another temporary file and compare every file with the book's. Only
/// a verified archive is handed back.
pub fn archive(input: &Path) -> Result<(Done, TempBook), String> {
    let t = TempBook::new();
    let stats = epublift::eparc::archive_epub(input, t.path()).map_err(|e| format!("{e:#}"))?;
    let back = TempBook::new();
    epublift::eparc::restore_eparc(t.path(), back.path()).map_err(|e| format!("{e:#}"))?;
    let (a, b) = (entries(input)?, entries(back.path())?);
    if a != b {
        return Err("the archive did not give the book back exactly; nothing was written".into());
    }
    Ok((
        Done {
            before: stats.original_size,
            after: stats.archive_size,
            files: a.len(),
            errors: 0,
        },
        t,
    ))
}

/// Restore the archive at `input` into a temporary `.epub` (every file is
/// checked against the archive's checksums as it comes out), then validate
/// it to say what the book is.
pub fn restore(input: &Path) -> Result<(Done, TempBook), String> {
    let t = TempBook::new();
    let stats = epublift::eparc::restore_eparc(input, t.path()).map_err(|e| format!("{e:#}"))?;
    let errors = epubveri::validate_path(t.path()).map_or(0, |r| r.errors() + r.fatals());
    let before = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    Ok((
        Done {
            before,
            after: stats.output_size,
            files: stats.entries,
            errors,
        },
        t,
    ))
}

/// Where Save puts the result: beside the input (or in `dir`), named as the
/// command line names it (`book.eparc`, `book.epub`), `-2`, `-3` … when
/// taken. Never the input itself.
pub fn destination(input: &Path, dir: Option<&Path>, d: Dir) -> PathBuf {
    let dir = dir
        .map(Path::to_path_buf)
        .unwrap_or_else(|| input.parent().map(Path::to_path_buf).unwrap_or_default());
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "book".into());
    let ext = match d {
        Dir::Archive => "eparc",
        Dir::Restore => "epub",
    };
    (1..)
        .map(|n| {
            dir.join(if n == 1 {
                format!("{stem}.{ext}")
            } else {
                format!("{stem}-{n}.{ext}")
            })
        })
        .find(|p| !p.exists() && p != input)
        .expect("a free name")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("epublift-gui-arc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn book(dir: &Path) -> PathBuf {
        let path = dir.join("book.epub");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let mut add = |name: &str, body: &str| {
            z.start_file(name, stored).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        };
        add("mimetype", "application/epub+zip");
        add(
            "META-INF/container.xml",
            r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        );
        add(
            "OEBPS/content.opf",
            r#"<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:12345678-1234-1234-1234-123456789abc</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language><meta property="dcterms:modified">2026-01-01T00:00:00Z</meta></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
        );
        add(
            "OEBPS/nav.xhtml",
            r#"<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>N</title></head><body><nav epub:type="toc"><ol><li><a href="c1.xhtml">C</a></li></ol></nav></body></html>"#,
        );
        let text = "<p>Words, words, words.</p>".repeat(400);
        add(
            "OEBPS/c1.xhtml",
            &format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>C</title></head><body>{text}</body></html>"#
            ),
        );
        z.finish().unwrap();
        path
    }

    #[test]
    fn archive_then_restore_gives_the_book_back() {
        let d = tmp("round");
        let b = book(&d);
        assert_eq!(direction(&b), Some(Dir::Archive));
        let (done, t) = archive(&b).unwrap();
        assert!(done.after < done.before, "{done:?}");
        // Nothing is written beside the book until Save.
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        let arc = destination(&b, None, Dir::Archive);
        assert_eq!(arc, d.join("book.eparc"));
        t.save(&arc).unwrap();
        assert_eq!(direction(&arc), Some(Dir::Restore));
        let (back, t) = restore(&arc).unwrap();
        assert_eq!(back.files, done.files);
        assert_eq!(back.errors, 0, "{back:?}");
        // The book is still there: the restored one is numbered.
        let out = destination(&arc, None, Dir::Restore);
        assert_eq!(out, d.join("book-2.epub"));
        t.save(&out).unwrap();
        assert_eq!(entries(&b).unwrap(), entries(&out).unwrap());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_damaged_archive_is_refused() {
        let d = tmp("bad");
        let b = book(&d);
        let (_, t) = archive(&b).unwrap();
        let arc = d.join("book.eparc");
        t.save(&arc).unwrap();
        // Flip bytes in the middle of the compressed stream.
        let mut bytes = std::fs::read(&arc).unwrap();
        let mid = bytes.len() / 2;
        for x in &mut bytes[mid..mid + 16] {
            *x ^= 0xff;
        }
        std::fs::write(&arc, bytes).unwrap();
        assert!(restore(&arc).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
