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

use crate::naming::{self, Naming};
use crate::temp::TempBook;
use std::path::{Path, PathBuf};

/// What the user chose (Settings › Optimize, or on the screen).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    /// EPUB 3.4 (experimental) instead of 3.3.
    pub v34: bool,
    /// 0 keep the images, 1 WebP, 2 JPEG XL, 3 AVIF (JPEG XL and AVIF 3.4
    /// only; WebP under 3.3), 4 back to JPEG: WebP, AVIF and JPEG XL images
    /// become JPEG, or PNG when lossless or transparent (offered under 3.3).
    pub images: usize,
    /// Image quality, 1–100, when images are converted.
    pub quality: u8,
    /// The smallest files (imagoverto's `smaller`), at a longer encode.
    pub smallest: bool,
    /// Cut each embedded font to the characters the book uses.
    pub subset_fonts: bool,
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
        // 3.4 (not its content-adaptive default); JPEG XL and AVIF only under
        // 3.4.
        let image_policy = match self.images {
            1 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP)),
            2 if self.v34 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Jxl)),
            3 if self.v34 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Avif)),
            2 | 3 => Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP)),
            4 => Some(epublift::FormatPolicy::Classic(epublift::ImageFormat::Jpeg)),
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
            image_compression: if self.smallest {
                epublift::ImageCompression::Smaller
            } else {
                epublift::ImageCompression::Balanced
            },
            subset_fonts: self.subset_fonts,
            ..Default::default()
        }
    }
}

/// Where the optimized book goes.
#[derive(Debug, Clone)]
pub enum Out {
    /// `<name>_v3.3.epub` beside the book (or in this folder); `-2`, `-3` …
    /// when the name is taken.
    Copy(Naming, Option<PathBuf>),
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
    /// Errors (fatal ones too) the result still has: none for a valid book;
    /// the book's own, never more of any kind, for one Repair cannot fix.
    pub errors_after: usize,
    /// Images EPUB 3 asks an `alt` text for that EPUB 2 did not check: the
    /// one kind allowed to grow (see [`Gate::NotWorse`]).
    pub alt_revealed: usize,
    /// Where the size change came from, largest first.
    pub why: Vec<(Why, i64)>,
    /// Nothing to gain: see [`nothing_changed`].
    pub unchanged: bool,
}

/// What a result must be to be offered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gate {
    /// No fatal error, no error: for a valid book.
    Valid,
    /// For a book whose errors Repair cannot fix (Baris, 2026-12-02): no new
    /// fatal error and no kind of error more often than before, by (id,
    /// rule). The one exception is an `img` without `alt`, which EPUB 3
    /// requires and EPUB 2 never checked: it was always in the book. On the
    /// shelf this offers 158 of the 189 books Repair leaves with errors; the
    /// 31 refused are the upgrade's own faults (broken links, identifier).
    NotWorse,
}

/// The `img`-without-`alt` finding EPUB 3 adds to an upgraded EPUB 2 book.
const ALT: (&str, Option<&str>) = ("RSC-005", Some("opf.content_document.img_missing_alt"));

/// Fatal errors and errors by (id, rule), and how many fatal ones.
fn tally(
    r: &epubveri::report::Report,
) -> (
    std::collections::HashMap<(&'static str, Option<&'static str>), usize>,
    usize,
) {
    use epubveri::report::Severity;
    let mut m = std::collections::HashMap::new();
    let mut fatal = 0;
    for msg in &r.messages {
        match msg.severity {
            Severity::Fatal => {
                fatal += 1;
                *m.entry((msg.id, msg.rule)).or_insert(0) += 1;
            }
            Severity::Error => *m.entry((msg.id, msg.rule)).or_insert(0) += 1,
            _ => {}
        }
    }
    (m, fatal)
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

/// A book's files by name: compressed size and content.
fn read_book(p: &Path) -> Option<std::collections::HashMap<String, (u64, Vec<u8>)>> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::fs::File::open(p).ok()?).ok()?;
    let mut m = std::collections::HashMap::new();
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
}

/// A package document without its `dcterms:modified` element, which every
/// upgrade renews, and with each run of white space as one space.
fn opf_core(data: &[u8]) -> String {
    let mut s = String::from_utf8_lossy(data).into_owned();
    if let Some(at) = s.find("\"dcterms:modified\"")
        && let Some(from) = s[..at].rfind('<')
        && let Some(close) = s[at..].find("</").map(|i| at + i)
        && let Some(to) = s[close..].find('>').map(|i| close + i + 1)
    {
        s.replace_range(from..to, " ");
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether optimizing `before` into `after` changed nothing worth saving: the
/// same files with the same content, but for the package document's
/// modification date, and not 1% smaller by compression alone.
pub fn nothing_changed(before: &Path, after: &Path) -> bool {
    let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    if size(after) * 100 <= size(before) * 99 {
        return false;
    }
    let (Some(a), Some(b)) = (read_book(before), read_book(after)) else {
        return false;
    };
    a.len() == b.len()
        && a.iter().all(|(name, (_, x))| {
            b.get(name).is_some_and(|(_, y)| {
                x == y
                    || (name.to_ascii_lowercase().ends_with(".opf") && opf_core(x) == opf_core(y))
            })
        })
}

/// The size change from `before` to `after`, file by file, grouped by
/// [`Why`]; what the per-file sizes do not cover (the ZIP's own headers) is
/// counted as packaging, so the parts add up to the whole change.
pub fn why(before: &Path, after: &Path) -> Vec<(Why, i64)> {
    let (Some(a), Some(b)) = (read_book(before), read_book(after)) else {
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
    /// [`Gate::NotWorse`]: these kinds of error (id) would have grown.
    Rose(Vec<String>),
    /// The user pressed Stop: nothing written.
    Stopped,
    Other(String),
}

/// Where `out` puts the optimized copy of `input` (a Kobo `.kepub.epub` too):
/// `-2`, `-3` … when the name is taken, before `.kepub.epub` for a Kobo copy
/// (Kobo knows a kepub by that ending). `made` is the optimized book, whose
/// metadata may name it.
pub fn destination_with(input: &Path, made: &Path, opts: &epublift::Options, out: &Out) -> PathBuf {
    let Out::Copy(naming, dir) = out else {
        return input.to_path_buf();
    };
    // The library adds the version's ending to the name we chose.
    let named = input.with_file_name(format!("{}.epub", naming.stem(input, made)));
    let stem = epublift::default_output_path(&named, opts)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (base, ext) = match stem.strip_suffix(".kepub") {
        Some(b) => (b, ".kepub.epub"),
        None => (stem.as_str(), ".epub"),
    };
    naming::free(input, dir.as_deref(), base, ext)
}

/// The options for a Kobo `.kepub.epub` of `input` (eReader › Kobo): EPUB 3.3
/// with Kobo's markup. `images`: 0 kept as they are, 1 WebP (a Kobo with the
/// WebP plugin), 2 WebP, AVIF and JPEG XL back to JPEG (PNG when lossless or
/// transparent), which a stock Kobo shows. `styles`: 0 the book's CSS kept
/// working inside Kobo's wrapper, 1 left as kepubify leaves it.
pub fn kobo_options(images: usize, styles: usize) -> epublift::Options {
    epublift::Options {
        target_version: epublift::EpubVersion::V3_3,
        kepub: true,
        kepub_webp: images == 1,
        wrapper_style_fixes: styles == 0,
        image_strategy: if images == 0 {
            epublift::ImageStrategy::KeepOriginal
        } else {
            epublift::ImageStrategy::WebP
        },
        image_policy: (images == 2)
            .then_some(epublift::FormatPolicy::Classic(epublift::ImageFormat::Jpeg)),
        ..Default::default()
    }
}

/// Optimize the (valid) book at `input` as `opts` say into a temporary
/// file, and check the result: a valid one comes back with what changed, to
/// be saved or dropped by the user; an invalid one is deleted.
pub fn preview_with(
    input: &Path,
    opts: &epublift::Options,
    gate: Gate,
) -> Result<(Preview, TempBook), Fail> {
    let before = match gate {
        Gate::Valid => None,
        Gate::NotWorse => {
            Some(epubveri::validate_path(input).map_err(|e| Fail::Other(e.to_string()))?)
        }
    };
    let tmp = TempBook::new();
    let mut opts = opts.clone();
    opts.output = Some(tmp.path().to_path_buf());
    let report = epublift::convert(input, &opts, |_| {}).map_err(|e| {
        if e.downcast_ref::<epublift::Stopped>().is_some() {
            Fail::Stopped
        } else {
            Fail::Other(format!("{e:#}"))
        }
    })?;
    let after = epubveri::validate_path(tmp.path()).map_err(|e| Fail::Other(e.to_string()))?;
    let (errors, warnings) = (after.errors() + after.fatals(), after.warnings());
    let mut alt_revealed = 0;
    match &before {
        None if errors > 0 => return Err(Fail::Worse(errors)),
        None => {}
        Some(b) => {
            let ((tb, fb), (ta, fa)) = (tally(b), tally(&after));
            let mut rose: Vec<String> = ta
                .iter()
                .filter(|(k, n)| **n > tb.get(*k).copied().unwrap_or(0))
                .filter(|(k, n)| {
                    if **k == ALT {
                        alt_revealed = **n - tb.get(*k).copied().unwrap_or(0);
                        false
                    } else {
                        true
                    }
                })
                .map(|(k, _)| k.0.to_string())
                .collect();
            if fa > fb && !rose.iter().any(|r| r.starts_with("FATAL")) {
                rose.push(format!("FATAL ({fb} → {fa})"));
            }
            rose.sort();
            rose.dedup();
            if !rose.is_empty() {
                return Err(Fail::Rose(rose));
            }
        }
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
            errors_after: errors,
            alt_revealed,
            why,
            unchanged: nothing_changed(input, tmp.path()),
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
            smallest: false,
            subset_fonts: false,
        };
        let (pv, tmp) = preview_with(&book, &c.options(), Gate::Valid).unwrap();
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
        let dest = destination_with(
            &book,
            &book,
            &c.options(),
            &Out::Copy(Naming::default(), None),
        );
        assert_eq!(dest, d.join("old_v3.3.epub"));
        tmp.save(&dest).unwrap();
        let md = epublift::read_metadata(&dest).unwrap();
        assert!(md.epub_version.unwrap().starts_with('3'));
        // Again: a free name, the first copy untouched.
        let (_, tmp) = preview_with(&book, &c.options(), Gate::Valid).unwrap();
        let dest2 = destination_with(
            &book,
            &book,
            &c.options(),
            &Out::Copy(Naming::default(), None),
        );
        assert_eq!(dest2, d.join("old_v3.3-2.epub"));
        tmp.save(&dest2).unwrap();
        // Cancelled: nothing anywhere.
        let (_, tmp) = preview_with(&book, &c.options(), Gate::Valid).unwrap();
        let gone = tmp.path().to_path_buf();
        drop(tmp);
        assert!(!gone.exists());
        // Over the book.
        let (_, tmp) = preview_with(&book, &c.options(), Gate::Valid).unwrap();
        tmp.save(&destination_with(&book, &book, &c.options(), &Out::Replace))
            .unwrap();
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
        // Optimized once, the book has nothing left to gain; a changed text
        // or title is a change.
        assert!(!pv.unchanged);
        let (again, tmp) = preview_with(&book, &c.options(), Gate::Valid).unwrap();
        assert!(again.unchanged, "{:?}", again.why);
        drop(tmp);
        let titled = d.join("titled.epub");
        let up = epublift::meta::MetadataUpdate {
            title: Some("New".into()),
            ..Default::default()
        };
        epublift::write_metadata(&book, &up, &titled).unwrap();
        assert!(!nothing_changed(&book, &titled));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_kobo_copy_is_valid_and_named_kepub() {
        let d = tmp("kobo");
        let book = epub2(&d);
        let opts = kobo_options(0, 0);
        let (pv, tmp) = preview_with(&book, &opts, Gate::Valid).unwrap();
        assert!(pv.after > 0);
        let dest = destination_with(&book, &book, &opts, &Out::Copy(Naming::default(), None));
        assert_eq!(dest, d.join("old_v3.3.kepub.epub"));
        tmp.save(&dest).unwrap();
        // Taken: the number goes before `.kepub.epub`, which Kobo needs.
        assert_eq!(
            destination_with(&book, &book, &opts, &Out::Copy(Naming::default(), None)),
            d.join("old_v3.3-2.kepub.epub")
        );
        let opf = epublift::read_opf_text(&dest).unwrap();
        assert!(opf.contains("version=\"3.0\""), "{opf}");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// An EPUB 2 book with a link to a page it lacks (an error no fixer may
    /// guess at) and an image without `alt` (which EPUB 3 adds as an error).
    fn epub2_with_errors(dir: &Path) -> PathBuf {
        use std::io::Write;
        let path = dir.join("broken.epub");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let mut add = |name: &str, body: &[u8]| {
            z.start_file(name, stored).unwrap();
            z.write_all(body).unwrap();
        };
        add("mimetype", b"application/epub+zip");
        add("META-INF/container.xml", br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#);
        add("OEBPS/content.opf", br#"<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf"><dc:identifier id="id" opf:scheme="uuid">urn:uuid:12345678-1234-1234-1234-123456789abc</dc:identifier><dc:title>Broken</dc:title><dc:creator opf:role="aut">A. Author</dc:creator><dc:language>en</dc:language></metadata><manifest><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/><item id="p" href="p.png" media-type="image/png"/></manifest><spine toc="ncx"><itemref idref="c1"/></spine></package>"#);
        add("OEBPS/toc.ncx", br#"<?xml version="1.0" encoding="UTF-8"?><ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head><meta name="dtb:uid" content="urn:uuid:12345678-1234-1234-1234-123456789abc"/></head><docTitle><text>Broken</text></docTitle><navMap><navPoint id="n1" playOrder="1"><navLabel><text>One</text></navLabel><content src="c1.xhtml"/></navPoint></navMap></ncx>"#);
        add("OEBPS/c1.xhtml", br#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd"><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p><a href="gone.xhtml">There</a></p><div><img src="p.png"/></div></body></html>"#);
        let png = {
            let mut v = Vec::new();
            image::RgbImage::new(2, 2)
                .write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png)
                .unwrap();
            v
        };
        add("OEBPS/p.png", &png);
        z.finish().unwrap();
        path
    }

    #[test]
    fn a_book_with_errors_goes_on_only_if_no_kind_grows() {
        let d = tmp("notworse");
        let book = epub2_with_errors(&d);
        let before = epubveri::validate_path(&book).unwrap();
        assert!(
            before.errors() + before.fatals() > 0,
            "the book has its own error"
        );
        let opts = Choice {
            v34: false,
            images: 0,
            quality: 80,
            smallest: false,
            subset_fonts: false,
        }
        .options();
        // Held to "valid", it is refused: its error stays.
        assert!(matches!(
            preview_with(&book, &opts, Gate::Valid),
            Err(Fail::Worse(_))
        ));
        // Not worse: offered, its own errors left, the alt EPUB 3 asks for named.
        let (pv, _tmp) = preview_with(&book, &opts, Gate::NotWorse).unwrap();
        assert!(pv.errors_after > 0);
        assert_eq!(pv.alt_revealed, 1, "{pv:?}");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn options_follow_the_choice() {
        let o = Choice {
            v34: false,
            images: 2,
            quality: 0,
            smallest: true,
            subset_fonts: true,
        }
        .options();
        assert_eq!(o.quality, 1);
        assert!(o.subset_fonts);
        assert_eq!(o.image_compression, epublift::ImageCompression::Smaller);
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP))
        ));
        let o = Choice {
            v34: true,
            images: 2,
            quality: 80,
            smallest: false,
            subset_fonts: false,
        }
        .options();
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Jxl))
        ));
        let o = Choice {
            v34: true,
            images: 3,
            quality: 80,
            smallest: false,
            subset_fonts: false,
        }
        .options();
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::Avif))
        ));
        let o = Choice {
            v34: false,
            images: 3,
            quality: 80,
            smallest: false,
            subset_fonts: false,
        }
        .options();
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Fixed(epublift::ImageFormat::WebP))
        ));
        let o = Choice {
            v34: true,
            images: 0,
            quality: 80,
            smallest: false,
            subset_fonts: false,
        }
        .options();
        assert!(o.image_policy.is_none());
        assert!(matches!(
            o.image_strategy,
            epublift::ImageStrategy::KeepOriginal
        ));
        let o = Choice {
            v34: false,
            images: 4,
            quality: 80,
            smallest: false,
            subset_fonts: false,
        }
        .options();
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Classic(epublift::ImageFormat::Jpeg))
        ));
        assert!(matches!(o.image_strategy, epublift::ImageStrategy::WebP));
    }

    #[test]
    fn kobo_styles_kept_unless_kepubify_is_asked() {
        assert!(kobo_options(0, 0).wrapper_style_fixes);
        assert!(!kobo_options(0, 1).wrapper_style_fixes);
    }

    #[test]
    fn kobo_images_kept_webp_or_back_to_jpeg() {
        let o = kobo_options(0, 0);
        assert!(o.kepub && !o.kepub_webp && o.image_policy.is_none());
        assert!(matches!(
            o.image_strategy,
            epublift::ImageStrategy::KeepOriginal
        ));
        let o = kobo_options(1, 0);
        assert!(o.kepub && o.kepub_webp && o.image_policy.is_none());
        let o = kobo_options(2, 0);
        assert!(o.kepub && !o.kepub_webp);
        assert!(matches!(
            o.image_policy,
            Some(epublift::FormatPolicy::Classic(epublift::ImageFormat::Jpeg))
        ));
        assert!(matches!(o.image_strategy, epublift::ImageStrategy::WebP));
    }
}
