//! Font subsetting (`--subset-fonts`): each embedded TrueType/OpenType font is
//! cut down to the characters the book uses, with skera (fontations, the Rust
//! port of HarfBuzz's subsetter).
//!
//! Never make a book worse: every cut font is checked against the original —
//! each character the book uses that the font had still maps to a glyph with
//! the same outline and advance, and the layout tables (GSUB, GPOS, GDEF,
//! kern) stay. A font that fails is cut again keeping its glyph ids and the
//! tables skera does not subset (the legacy `kern` table stays valid that
//! way); a font that fails again, is not smaller, forbids subsetting (OS/2
//! fsType bit 8), or cannot be read is kept as it is.
//!
//! Obfuscated fonts (IDPF and Adobe, keyed on the unique identifier) are
//! de-obfuscated, cut and obfuscated again with the same key.

use crate::opf::ManifestItem;
use crate::util::{parse_xml_with_dtd, unquote};
use anyhow::Result;
use read_fonts::collections::IntSet;
use read_fonts::types::{GlyphId, NameId, Tag};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;

const IDPF: &str = "http://www.idpf.org/2008/embedding";
const ADOBE: &str = "http://ns.adobe.com/pdf/enc#RC";

/// What happened to one font.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontOutcome {
    /// Cut to the book's characters.
    Subset,
    /// Kept as it is, and why.
    Kept(&'static str),
}

/// One embedded font, before and after.
#[derive(Debug, Clone)]
pub struct FontMetric {
    /// The font's file name.
    pub name: String,
    /// Bytes before.
    pub original_size: u64,
    /// Bytes after (the same when kept).
    pub new_size: u64,
    pub outcome: FontOutcome,
}

fn is_sfnt_font(item: &ManifestItem) -> bool {
    let mt = item.media_type.to_ascii_lowercase();
    let href = item.href.to_ascii_lowercase();
    matches!(
        mt.as_str(),
        "font/ttf"
            | "font/otf"
            | "font/sfnt"
            | "application/font-sfnt"
            | "application/vnd.ms-opentype"
            | "application/x-font-ttf"
            | "application/x-font-truetype"
            | "application/x-font-otf"
            | "application/x-font-opentype"
            | "application/x-truetype-font"
    ) || href.ends_with(".ttf")
        || href.ends_with(".otf")
}

/// Characters a reader may draw with a book font without them being in the
/// text: list numbers and bullets, hyphenation, quotes from `<q>`, ellipsis.
fn always_kept() -> impl Iterator<Item = char> {
    (0x20u32..=0x7e)
        .chain([
            0xa0, 0xad, 0xb7, 0x2010, 0x2011, 0x2012, 0x2013, 0x2014, 0x2015, 0x2018, 0x2019,
            0x201a, 0x201c, 0x201d, 0x201e, 0x2022, 0x2026, 0x2039, 0x203a, 0xab, 0xbb, 0x25aa,
            0x25cf, 0x25e6,
        ])
        .filter_map(char::from_u32)
}

/// Strings in CSS that render as text: `content:` and `quotes:` values.
fn css_strings(css: &str, out: &mut BTreeSet<char>) {
    let lower = css.to_ascii_lowercase();
    for prop in ["content", "quotes"] {
        let mut from = 0;
        while let Some(i) = lower[from..].find(prop) {
            let start = from + i + prop.len();
            from = start;
            let rest = &css[start..];
            let Some(rest) = rest.trim_start().strip_prefix(':') else {
                continue;
            };
            let end = rest.find([';', '}']).unwrap_or(rest.len());
            css_quoted(&rest[..end], out);
        }
    }
}

/// The characters inside the quoted strings of a CSS value, escapes decoded.
fn css_quoted(value: &str, out: &mut BTreeSet<char>) {
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '"' && c != '\'' {
            continue;
        }
        let quote = c;
        while let Some(c) = chars.next() {
            if c == quote {
                break;
            }
            if c != '\\' {
                out.insert(c);
                continue;
            }
            let mut hex = String::new();
            while hex.len() < 6 && chars.peek().is_some_and(|h| h.is_ascii_hexdigit()) {
                hex.push(chars.next().unwrap());
            }
            if hex.is_empty() {
                if let Some(c) = chars.next() {
                    out.insert(c);
                }
            } else {
                if chars.peek() == Some(&' ') {
                    chars.next();
                }
                if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    out.insert(c);
                }
            }
        }
    }
}

/// Every character the book can draw with its fonts: the text of its content
/// documents and SVG, CSS strings, their upper- and lower-case forms
/// (`text-transform`), and [`always_kept`]. `None` when a document cannot
/// be read: then no font is cut.
fn book_characters(package_dir: &Path, items: &[ManifestItem]) -> Option<BTreeSet<char>> {
    let mut chars: BTreeSet<char> = always_kept().collect();
    for item in items {
        let mt = item.media_type.as_str();
        let path = package_dir.join(unquote(&item.href));
        match mt {
            "application/xhtml+xml" | "image/svg+xml" | "text/html" => {
                let text = fs::read_to_string(&path).ok()?;
                let doc = parse_xml_with_dtd(&text).ok()?;
                for node in doc.descendants() {
                    if node.is_text() {
                        let skip = node.ancestors().any(|a| {
                            matches!(a.tag_name().name(), "script" | "head")
                                && a.tag_name().namespace() != Some("http://www.w3.org/2000/svg")
                        });
                        if !skip && let Some(t) = node.text() {
                            chars.extend(t.chars());
                        }
                    } else if node.tag_name().name() == "style"
                        && let Some(t) = node.text()
                    {
                        css_strings(t, &mut chars);
                    }
                    if let Some(s) = node.attribute("style") {
                        css_strings(s, &mut chars);
                    }
                }
            }
            "text/css" => {
                let text = fs::read_to_string(&path).ok()?;
                css_strings(&text, &mut chars);
            }
            _ => {}
        }
    }
    let cased: Vec<char> = chars
        .iter()
        .flat_map(|c| c.to_uppercase().chain(c.to_lowercase()))
        .collect();
    chars.extend(cased);
    chars.retain(|c| !matches!(c, '\n' | '\r' | '\t'));
    Some(chars)
}

/// The key that (de)obfuscates the book's fonts, by algorithm.
fn obfuscation_key(algorithm: &str, unique_id: &str) -> Option<(Vec<u8>, usize)> {
    use sha1::{Digest, Sha1};
    match algorithm {
        IDPF => {
            let id: String = unique_id
                .chars()
                .filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n'))
                .collect();
            Some((Sha1::digest(id.as_bytes()).to_vec(), 1040))
        }
        ADOBE => {
            let hex: String = unique_id
                .trim()
                .trim_start_matches("urn:uuid:")
                .chars()
                .filter(|c| c.is_ascii_hexdigit())
                .collect();
            if hex.len() != 32 {
                return None;
            }
            let key = (0..16)
                .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
                .collect::<Option<Vec<u8>>>()?;
            Some((key, 1024))
        }
        _ => None,
    }
}

fn xor_head(data: &mut [u8], key: &[u8], n: usize) {
    for (i, b) in data.iter_mut().take(n).enumerate() {
        *b ^= key[i % key.len()];
    }
}

/// `META-INF/encryption.xml`'s entries: path from the container root →
/// algorithm. A font listed with anything but obfuscation is not touched.
fn encryption(root: &Path) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Ok(text) = fs::read_to_string(root.join("META-INF/encryption.xml")) else {
        return out;
    };
    let Ok(doc) = crate::util::parse_xml(&text) else {
        return out;
    };
    for data in doc
        .descendants()
        .filter(|n| n.tag_name().name() == "EncryptedData")
    {
        let alg = data
            .descendants()
            .find(|n| n.tag_name().name() == "EncryptionMethod")
            .and_then(|n| n.attribute("Algorithm"));
        let uri = data
            .descendants()
            .find(|n| n.tag_name().name() == "CipherReference")
            .and_then(|n| n.attribute("URI"));
        if let (Some(alg), Some(uri)) = (alg, uri) {
            out.insert(unquote(uri), alg.to_string());
        }
    }
    out
}

#[derive(Default)]
struct Pen(Vec<i32>);

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.extend([1, x.to_bits() as i32, y.to_bits() as i32]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.extend([2, x.to_bits() as i32, y.to_bits() as i32]);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.extend(
            [3, a.to_bits() as i32, b.to_bits() as i32]
                .into_iter()
                .chain([x.to_bits() as i32, y.to_bits() as i32]),
        );
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.extend([
            4,
            a.to_bits() as i32,
            b.to_bits() as i32,
            c.to_bits() as i32,
            d.to_bits() as i32,
            x.to_bits() as i32,
            y.to_bits() as i32,
        ]);
    }
    fn close(&mut self) {
        self.0.push(5);
    }
}

fn outline(font: &FontRef, gid: skrifa::GlyphId) -> Option<u64> {
    let glyph = font.outline_glyphs().get(gid)?;
    let mut pen = Pen::default();
    glyph
        .draw(
            DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
            &mut pen,
        )
        .ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    pen.0.hash(&mut h);
    Some(h.finish())
}

const LAYOUT: [&[u8; 4]; 4] = [b"GSUB", b"GPOS", b"GDEF", b"kern"];

/// Whether `cut` draws every character of `chars` that `orig` has exactly as
/// `orig` does, and keeps its layout tables.
fn same_for(orig: &[u8], cut: &[u8], chars: &[u32]) -> bool {
    let (Ok(a), Ok(b)) = (FontRef::new(orig), FontRef::new(cut)) else {
        return false;
    };
    for t in LAYOUT {
        let tag = skrifa::Tag::new(t);
        if a.table_data(tag).is_some() && b.table_data(tag).is_none() {
            return false;
        }
    }
    let (ma, mb) = (a.charmap(), b.charmap());
    let ga = a.glyph_metrics(Size::unscaled(), LocationRef::default());
    let gb = b.glyph_metrics(Size::unscaled(), LocationRef::default());
    for &c in chars {
        let Some(x) = ma.map(c).filter(|g| g.to_u32() != 0) else {
            continue;
        };
        let Some(y) = mb.map(c).filter(|g| g.to_u32() != 0) else {
            return false;
        };
        if ga.advance_width(x) != gb.advance_width(y) || outline(&a, x) != outline(&b, y) {
            return false;
        }
    }
    true
}

fn skera_cut(data: &[u8], chars: &[u32], keep_gids: bool) -> Option<Vec<u8>> {
    let font = read_fonts::FontRef::new(data).ok()?;
    let unicodes: IntSet<u32> = chars.iter().copied().collect();
    let mut drop = IntSet::<Tag>::empty();
    drop.insert(Tag::new(b"DSIG"));
    let mut scripts = IntSet::<Tag>::empty();
    scripts.invert();
    let flags = if keep_gids {
        skera::SubsetFlags::SUBSET_FLAGS_RETAIN_GIDS
            | skera::SubsetFlags::SUBSET_FLAGS_PASSTHROUGH_UNRECOGNIZED
    } else {
        skera::SubsetFlags::SUBSET_FLAGS_DEFAULT
    };
    // Every layout feature, script, name record and language: the licence
    // and copyright names stay with the font.
    let plan = skera::Plan::new(
        &IntSet::<GlyphId>::empty(),
        &unicodes,
        &font,
        flags,
        &drop,
        &scripts,
        &IntSet::<Tag>::all(),
        &IntSet::<NameId>::all(),
        &IntSet::<u16>::all(),
    );
    skera::subset_font(&font, &plan).ok()
}

/// One font's bytes cut to `chars`, or why it stays.
fn cut(data: &[u8], chars: &[u32]) -> Result<Vec<u8>, &'static str> {
    let font = FontRef::new(data).map_err(|_| "not a font epublift can read")?;
    if font
        .os2()
        .is_ok_and(|os2| os2.fs_type() & 0x0100 != 0 || os2.fs_type() & 0x0200 != 0)
    {
        return Err("its licence forbids subsetting");
    }
    for keep_gids in [false, true] {
        let attempt = std::panic::catch_unwind(|| skera_cut(data, chars, keep_gids))
            .ok()
            .flatten();
        if let Some(new) = attempt
            && same_for(data, &new, chars)
        {
            return if new.len() < data.len() {
                Ok(new)
            } else {
                Err("not smaller")
            };
        }
    }
    Err("the cut font would draw the book differently")
}

/// Cut every embedded TrueType/OpenType font in the extracted book at `root`
/// (package at `package_dir`) to its characters. `opf` gives the unique
/// identifier obfuscated fonts are keyed on.
pub fn subset_fonts(
    root: &Path,
    package_dir: &Path,
    items: &[ManifestItem],
    opf: &str,
    progress: &dyn Fn(&str),
) -> Result<Vec<FontMetric>> {
    let fonts: Vec<&ManifestItem> = items.iter().filter(|i| is_sfnt_font(i)).collect();
    if fonts.is_empty() {
        return Ok(Vec::new());
    }
    let chars = book_characters(package_dir, items);
    let enc = encryption(root);
    let unique_id = crate::meta::parse_metadata(opf).ok().and_then(|m| {
        m.identifiers
            .into_iter()
            .find(|i| i.unique)
            .map(|i| i.value)
    });
    let mut out = Vec::new();
    for item in fonts {
        let path = package_dir.join(unquote(&item.href));
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Ok(mut data) = fs::read(&path) else {
            continue;
        };
        let original_size = data.len() as u64;
        let kept = |why| FontMetric {
            name: name.clone(),
            original_size,
            new_size: original_size,
            outcome: FontOutcome::Kept(why),
        };
        let Some(chars) = &chars else {
            out.push(kept("a content document could not be read"));
            continue;
        };
        let in_zip = path
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let key = match enc.get(&in_zip) {
            None => None,
            Some(alg) => match unique_id.as_deref().and_then(|id| obfuscation_key(alg, id)) {
                Some(k) => Some(k),
                None => {
                    out.push(kept("encrypted, not only obfuscated"));
                    continue;
                }
            },
        };
        if let Some((k, n)) = &key {
            xor_head(&mut data, k, *n);
        }
        let wanted: Vec<u32> = chars.iter().map(|&c| c as u32).collect();
        match cut(&data, &wanted) {
            Ok(mut new) => {
                if let Some((k, n)) = &key {
                    xor_head(&mut new, k, *n);
                }
                fs::write(&path, &new)?;
                progress(&format!(
                    "  [+] Font {name}: {:.1}KB -> {:.1}KB",
                    original_size as f64 / 1024.0,
                    new.len() as f64 / 1024.0
                ));
                out.push(FontMetric {
                    name: name.clone(),
                    original_size,
                    new_size: new.len() as u64,
                    outcome: FontOutcome::Subset,
                });
            }
            Err(why) => {
                progress(&format!("  [=] Font {name} kept: {why}"));
                out.push(kept(why));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INTER: &[u8] = include_bytes!("../epublift-gui/assets/fonts/Inter-Regular.ttf");

    #[test]
    fn a_font_is_cut_to_the_text_and_draws_it_as_before() {
        let text: Vec<u32> = "Işık, fiyat — “AVA” 123"
            .chars()
            .map(|c| c as u32)
            .collect();
        let new = cut(INTER, &text).unwrap();
        assert!(
            new.len() * 4 < INTER.len(),
            "{} of {}",
            new.len(),
            INTER.len()
        );
        assert!(same_for(INTER, &new, &text));
        // A character the text does not have is gone.
        let z = FontRef::new(&new).unwrap().charmap().map('Z');
        assert!(z.is_none_or(|g| g.to_u32() == 0));
        // Layout (kerning in GPOS, ligatures in GSUB) stays.
        let f = FontRef::new(&new).unwrap();
        assert!(f.gpos().is_ok() && f.gsub().is_ok());
    }

    #[test]
    fn a_font_that_forbids_subsetting_is_kept() {
        let mut data = INTER.to_vec();
        let os2 = FontRef::new(INTER)
            .unwrap()
            .table_data(skrifa::Tag::new(b"OS/2"))
            .unwrap();
        let at = os2.as_bytes().as_ptr() as usize - INTER.as_ptr() as usize + 8;
        data[at] |= 0x01; // fsType bit 8: no subsetting
        let text: Vec<u32> = "abc".chars().map(|c| c as u32).collect();
        assert_eq!(cut(&data, &text), Err("its licence forbids subsetting"));
    }

    #[test]
    fn css_strings_are_read_with_their_escapes() {
        let mut s = BTreeSet::new();
        css_strings(
            r#"q:before { content: "\201C" } li::marker{content:'§ '} p{quotes:"«" "»"}"#,
            &mut s,
        );
        for c in ['\u{201C}', '§', ' ', '«', '»'] {
            assert!(s.contains(&c), "{c}");
        }
    }

    #[test]
    fn obfuscation_is_its_own_inverse_and_keys_as_the_specs_say() {
        let (k, n) = obfuscation_key(IDPF, " urn:uuid:1234\n").unwrap();
        assert_eq!((k.len(), n), (20, 1040));
        assert_eq!(k, obfuscation_key(IDPF, "urn:uuid:1234").unwrap().0);
        let (k, n) = obfuscation_key(ADOBE, "urn:uuid:0123456789abcdef0123456789ABCDEF").unwrap();
        assert_eq!((k[0], k[15], n), (0x01, 0xef, 1024));
        assert!(obfuscation_key(ADOBE, "isbn:123").is_none());
        let orig: Vec<u8> = (0..2000).map(|i| i as u8).collect();
        let mut d = orig.clone();
        xor_head(&mut d, &k, n);
        assert_ne!(d, orig);
        assert_eq!(d[1500..], orig[1500..]);
        xor_head(&mut d, &k, n);
        assert_eq!(d, orig);
    }
}
