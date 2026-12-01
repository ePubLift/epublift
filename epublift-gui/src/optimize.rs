//! Optimize, the desktop's way: the library's `convert` (what `epublift -i`
//! and the web page run), behind two guards (Baris, 2026-10-03):
//!
//! - **Only a valid book goes in.** A book with a fatal error or an error is
//!   not upgraded: converting it can make it worse. The screen sends it to
//!   Metadata (when core metadata is missing) or Repair first.
//! - **Only a valid book comes out.** The result is written beside its
//!   destination, validated, and put in place only when it has no fatal error
//!   and no error; otherwise it is deleted and nothing is written.
//!
//! Runs on a worker thread and hands back plain data.

use crate::temp::TempBook;
use std::path::{Path, PathBuf};

/// What the user chose (Settings › Optimize, or on the screen).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    /// EPUB 3.4 (experimental) instead of 3.3.
    pub v34: bool,
    /// 0 keep the images, 1 WebP, 2 JPEG XL (3.4 only; WebP under 3.3).
    pub images: usize,
    /// Image quality, 1–100, when images are converted.
    pub quality: u8,
}

impl Choice {
    pub fn options(&self) -> epublift::Options {
        let target_version = if self.v34 {
            epublift::EpubVersion::V3_4
        } else {
            epublift::EpubVersion::V3_3
        };
        let keep = self.images == 0;
        // An explicit format, as the web page sends it: WebP stays WebP under
        // 3.4 (not its content-adaptive default); JPEG XL only under 3.4.
        let image_policy = match self.images {
            1 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP)),
            2 if self.v34 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Jxl)),
            2 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP)),
            _ => None,
        };
        epublift::Options {
            quality: self.quality.clamp(1, 100),
            target_version,
            image_strategy: if keep {
                epublift::ImageStrategy::KeepOriginal
            } else {
                epublift::ImageStrategy::WebP
            },
            image_policy,
            ..Default::default()
        }
    }
}

/// Where the optimized book goes.
#[derive(Debug, Clone)]
pub enum Out {
    /// `<name>_v3.3.epub` beside the book (or in this folder); `-2`, `-3` …
    /// when the name is taken.
    Copy(Option<PathBuf>),
    /// Over the book itself.
    Replace,
}

/// An optimized book waiting for the user: what it would be, before anything
/// is written where the user keeps books.
#[derive(Debug, Clone)]
pub struct Preview {
    pub before: u64,
    pub after: u64,
    /// Images re-encoded, and images seen in all.
    pub converted: usize,
    pub images: usize,
    pub warnings_after: usize,
    /// Where the size change came from, largest first.
    pub why: Vec<(Why, i64)>,
}

/// One part of the size change, by what happened to the files in the book.
#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// The images: re-encoded, kept, or written again.
    Images,
    /// Files EPUB 3 needs that the book did not have (the navigation
    /// document `nav.xhtml`), by name.
    Added(Vec<String>),
    /// Files the upgrade dropped, by name.
    Removed(Vec<String>),
    /// Text, style and package files the upgrade changed.
    Changed,
    /// Files that did not change, compressed again.
    Packaging,
}

fn is_image(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    [
        ".jpg", ".jpeg", ".png", ".gif", ".webp", ".svg", ".jxl", ".avif",
    ]
    .iter()
    .any(|e| n.ends_with(e))
}

/// The size change from `before` to `after`, file by file, grouped by
/// [`Why`]; what the per-file sizes do not cover (the ZIP's own headers) is
/// counted as packaging, so the parts add up to the whole change.
pub fn why(before: &Path, after: &Path) -> Vec<(Why, i64)> {
    use std::collections::HashMap;
    use std::io::Read;
    let read = |p: &Path| -> Option<HashMap<String, (u64, Vec<u8>)>> {
        let mut z = zip::ZipArchive::new(std::fs::File::open(p).ok()?).ok()?;
        let mut m = HashMap::new();
        for i in 0..z.len() {
            let mut f = z.by_index(i).ok()?;
            let name = f.name().ok()?.to_string();
            let size = f.compressed_size();
            let mut data = Vec::new();
            // Bounded: a book's own entries, already read once by the upgrade.
            f.by_ref().take(256 << 20).read_to_end(&mut data).ok()?;
            m.insert(name, (size, data));
        }
        Some(m)
    };
    let (Some(a), Some(b)) = (read(before), read(after)) else {
        return vec![];
    };
    let (mut images, mut changed, mut packaging) = (0i64, 0i64, 0i64);
    let (mut added, mut added_n, mut removed, mut removed_n) = (0i64, vec![], 0i64, vec![]);
    for (name, (bs, bd)) in &b {
        match a.get(name) {
            None if is_image(name) => images += *bs as i64,
            None => {
                added += *bs as i64;
                added_n.push(name.rsplit('/').next().unwrap_or(name).to_string());
            }
            Some((as_, ad)) => {
                let d = *bs as i64 - *as_ as i64;
                if is_image(name) {
                    images += d;
                } else if ad == bd {
                    packaging += d;
                } else {
                    changed += d;
                }
            }
        }
    }
    for (name, (as_, _)) in &a {
        if !b.contains_key(name) {
            if is_image(name) {
                images -= *as_ as i64;
            } else {
                removed -= *as_ as i64;
                removed_n.push(name.rsplit('/').next().unwrap_or(name).to_string());
            }
        }
    }
    let total = std::fs::metadata(after).map_or(0, |m| m.len() as i64)
        - std::fs::metadata(before).map_or(0, |m| m.len() as i64);
    packaging += total - (images + changed + packaging + added + removed);
    added_n.sort();
    removed_n.sort();
    let mut out = vec![
        (Why::Images, images),
        (Why::Added(added_n), added),
        (Why::Removed(removed_n), removed),
        (Why::Changed, changed),
        (Why::Packaging, packaging),
    ];
    out.retain(|(_, d)| *d != 0);
    out.sort_by_key(|(_, d)| -d.abs());
    out
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fail {
    /// The result had fatal errors or errors: deleted, nothing written.
    Worse(usize),
    Other(String),
}

/// The name an optimized copy of `input` gets, in `dir` or beside the book.
pub fn output_for(input: &Path, choice: &Choice, dir: Option<&Path>) -> PathBuf {
    let default = epublift::default_output_path(input, &choice.options());
    let dir = dir
        .map(Path::to_path_buf)
        .or_else(|| default.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    let stem = default
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    (1..)
        .map(|n| {
            dir.join(if n == 1 {
                format!("{stem}.epub")
            } else {
                format!("{stem}-{n}.epub")
            })
        })
        .find(|p| !p.exists() && p != input)
        .expect("a free name")
}

/// Where `out` puts the optimized copy of `input`.
pub fn destination(input: &Path, choice: &Choice, out: &Out) -> PathBuf {
    match out {
        Out::Copy(dir) => output_for(input, choice, dir.as_deref()),
        Out::Replace => input.to_path_buf(),
    }
}

/// Optimize the (valid) book at `input` as `choice` says into a temporary
/// file, and check the result: a valid one comes back with what changed, to
/// be saved or dropped by the user; an invalid one is deleted.
pub fn preview(input: &Path, choice: &Choice) -> Result<(Preview, TempBook), Fail> {
    let tmp = TempBook::new();
    let mut opts = choice.options();
    opts.output = Some(tmp.path().to_path_buf());
    let report =
        epublift::convert(input, &opts, |_| {}).map_err(|e| Fail::Other(format!("{e:#}")))?;
    let (errors, warnings) = match epubveri::validate_path(tmp.path()) {
        Ok(r) => (r.errors() + r.fatals(), r.warnings()),
        Err(_) => (usize::MAX, 0),
    };
    if errors > 0 {
        return Err(Fail::Worse(errors));
    }
    let why = why(input, tmp.path());
    Ok((
        Preview {
            before: report.original_size,
            after: report.final_size,
            converted: report
                .image_metrics
                .iter()
                .filter(|m| !m.kept && m.format.is_some())
                .count(),
            images: report.image_metrics.len(),
            warnings_after: warnings,
            why,
        },
        tmp,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("epublift-gui-opt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A small valid EPUB 2 book.
    fn epub2(dir: &Path) -> PathBuf {
        use std::io::Write;
        let path = dir.join("old.epub");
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
            r#"<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf"><dc:identifier id="id" opf:scheme="uuid">urn:uuid:12345678-1234-1234-1234-123456789abc</dc:identifier><dc:title>Old</dc:title><dc:creator opf:role="aut">A. Author</dc:creator><dc:language>en</dc:language></metadata><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine toc="ncx"><itemref idref="c1"/></spine></package>"#,
        );
        add(
            "OEBPS/toc.ncx",
            r#"<?xml version="1.0" encoding="UTF-8"?><ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head><meta name="dtb:uid" content="urn:uuid:12345678-1234-1234-1234-123456789abc"/></head><docTitle><text>Old</text></docTitle><navMap><navPoint id="n1" playOrder="1"><navLabel><text>One</text></navLabel><content src="c1.xhtml"/></navPoint></navMap></ncx>"#,
        );
        add(
            "OEBPS/c1.xhtml",
            r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd"><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p>Text.</p></body></html>"#,
        );
        z.finish().unwrap();
        path
    }

    #[test]
    fn a_valid_book_is_previewed_then_saved_where_the_user_says() {
        let d = tmp("ok");
        let book = epub2(&d);
        assert_eq!(epubveri::validate_path(&book).unwrap().errors(), 0);
        let c = Choice {
            v34: false,
            images: 0,
            quality: 80,
        };
        let (pv, tmp) = preview(&book, &c).unwrap();
        // Nothing is written beside the book until saved.
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        // EPUB 3's navigation document is added, and the parts add up.
        assert!(
            pv.why
                .iter()
                .any(|(w, _)| matches!(w, Why::Added(n) if n == &["nav.xhtml".to_string()])),
            "{:?}",
            pv.why
        );
        let sum: i64 = pv.why.iter().map(|(_, d)| d).sum();
        assert_eq!(sum, pv.after as i64 - pv.before as i64);
        let dest = destination(&book, &c, &Out::Copy(None));
        assert_eq!(dest, d.join("old_v3.3.epub"));
        tmp.save(&dest).unwrap();
        let md = epublift::read_metadata(&dest).unwrap();
        assert!(md.epub_version.unwrap().starts_with('3'));
        // Again: a free name, the first copy untouched.
        let (_, tmp) = preview(&book, &c).unwrap();
        let dest2 = destination(&book, &c, &Out::Copy(None));
        assert_eq!(dest2, d.join("old_v3.3-2.epub"));
        tmp.save(&dest2).unwrap();
        // Cancelled: nothing anywhere.
        let (_, tmp) = preview(&book, &c).unwrap();
        let gone = tmp.path().to_path_buf();
        drop(tmp);
        assert!(!gone.exists());
        // Over the book.
        let (_, tmp) = preview(&book, &c).unwrap();
        tmp.save(&destination(&book, &c, &Out::Replace)).unwrap();
        assert!(
            epublift::read_metadata(&book)
                .unwrap()
                .epub_version
                .unwrap()
                .starts_with('3')
        );
        let mut names: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["old.epub", "old_v3.3-2.epub", "old_v3.3.epub"]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn options_follow_the_choice() {
        let o = Choice {
            v34: false,
            images: 2,
            quality: 0,
        }
        .options();
        assert_eq!(o.quality, 1);
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP))
        ));
        let o = Choice {
            v34: true,
            images: 2,
            quality: 80,
        }
        .options();
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Jxl))
        ));
        let o = Choice {
            v34: true,
            images: 0,
            quality: 80,
        }
        .options();
        assert!(o.image_policy.is_none());
        assert!(matches!(
            o.image_strategy,
            epublift::ImageStrategy::KeepOriginal
        ));
    }
}
