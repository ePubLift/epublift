//! Where a table of contents can point. EPUB 2 validators never followed the
//! links of `toc.ncx`, so many books carry dead ones: a file an editor renamed
//! or split, an anchor it dropped. Copied into the navigation document the
//! upgrade writes, each is an error in EPUB 3 and a dead tap in a reader.
//!
//! Nothing is guessed. A link to a file that exists without the anchor goes to
//! the file. A link to a file that does not exist goes to the one document
//! whose own title or heading is the entry's label, letter for letter; with no
//! such document, or several, the entry has nowhere to go.

use regex::Regex;
use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::cover::{relative, resolve};
use crate::util;

/// What became of the links that led nowhere.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Mended {
    /// Now the start of the file: the anchor is not in it.
    pub to_file: usize,
    /// Now the document with the entry's label as its title.
    pub by_label: usize,
    /// Left out, or kept as a heading above its own entries.
    pub dropped: usize,
}

/// The book's files, for checking links against.
pub struct Targets {
    root: PathBuf,
    /// Every file's archive name.
    names: HashSet<String>,
    /// The package document's folder, where the navigation document goes.
    package_dir: String,
    /// The reading order's documents (`linear="no"` left out).
    spine: Vec<String>,
    ids: RefCell<HashMap<String, Option<Rc<HashSet<String>>>>>,
    labels: OnceCell<Vec<Label>>,
}

struct Label {
    doc: String,
    title: String,
    heading: String,
}

impl Targets {
    /// `names` are the archive's files, unpacked under `root`; `opf_name` is
    /// the package document's.
    pub fn new(root: &Path, names: HashSet<String>, opf_name: &str, opf_xml: &str) -> Self {
        let package_dir = opf_name.rsplit_once('/').map_or("", |(d, _)| d).to_string();
        let mut t = Targets {
            root: root.to_path_buf(),
            names,
            package_dir,
            spine: Vec::new(),
            ids: RefCell::default(),
            labels: OnceCell::new(),
        };
        t.spine = t.read_spine(opf_xml).unwrap_or_default();
        t
    }

    fn read_spine(&self, opf_xml: &str) -> Option<Vec<String>> {
        let doc = util::parse_xml(opf_xml).ok()?;
        let items: HashMap<&str, &str> = doc
            .descendants()
            .filter(|n| n.is_element() && n.tag_name().name() == "item")
            .filter_map(|n| Some((n.attribute("id")?, n.attribute("href")?)))
            .collect();
        Some(
            doc.descendants()
                .filter(|n| n.is_element() && n.tag_name().name() == "itemref")
                .filter(|n| n.attribute("linear") != Some("no"))
                .filter_map(|n| items.get(n.attribute("idref")?))
                .filter_map(|href| self.file(&resolve(&self.package_dir, href)?))
                .collect(),
        )
    }

    pub fn package_dir(&self) -> &str {
        &self.package_dir
    }

    /// `name` as the archive spells it: exactly, or the only file that differs
    /// from it in case alone.
    fn file(&self, name: &str) -> Option<String> {
        if self.names.contains(name) {
            return Some(name.to_string());
        }
        let lower = name.to_lowercase();
        let mut same = self.names.iter().filter(|n| n.to_lowercase() == lower);
        match (same.next(), same.next()) {
            (Some(n), None) => Some(n.clone()),
            _ => None,
        }
    }

    fn text(&self, name: &str) -> Option<String> {
        let bytes = std::fs::read(self.root.join(name)).ok()?;
        // Not an ASCII-compatible encoding: nothing can be said about it.
        (!bytes.contains(&0)).then(|| String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Whether `doc` has the anchor `fragment` (an `id`, or an old `name`);
    /// yes when the file cannot be read, so that nothing is changed blindly.
    fn has_anchor(&self, doc: &str, fragment: &str) -> bool {
        let ids = self
            .ids
            .borrow_mut()
            .entry(doc.to_string())
            .or_insert_with(|| {
                let re =
                    Regex::new(r#"\s(?:xml:)?(?:id|name)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap();
                let text = self.text(doc)?;
                Some(Rc::new(
                    re.captures_iter(&text)
                        .filter_map(|c| c.get(1).or_else(|| c.get(2)))
                        .map(|m| plain(m.as_str()))
                        .collect(),
                ))
            })
            .clone();
        ids.is_none_or(|ids| {
            ids.contains(fragment.trim()) || ids.contains(util::unquote(fragment).trim())
        })
    }

    /// The title and first heading of every document in reading order.
    fn labels(&self) -> &[Label] {
        self.labels.get_or_init(|| {
            let title = Regex::new(r"(?is)<title\b[^>]*>(.*?)</title\s*>").unwrap();
            let heading = Regex::new(r"(?is)<h[1-6]\b[^>]*>(.*?)</h[1-6]\s*>").unwrap();
            self.spine
                .iter()
                .filter_map(|doc| {
                    let text = self.text(doc)?;
                    let first = |re: &Regex| {
                        re.captures_iter(&text)
                            .map(|c| plain(&c[1]))
                            .find(|t| !t.is_empty())
                            .unwrap_or_default()
                    };
                    Some(Label {
                        doc: doc.clone(),
                        title: first(&title),
                        heading: first(&heading),
                    })
                })
                .collect()
        })
    }

    fn by_label(&self, label: &str) -> Option<&str> {
        let label = plain(label);
        if label.is_empty() {
            return None;
        }
        let mut same = self
            .labels()
            .iter()
            .filter(|l| l.title == label || l.heading == label);
        match (same.next(), same.next()) {
            (Some(l), None) => Some(&l.doc),
            _ => None,
        }
    }

    /// A link to `doc` from the package document's folder.
    fn link(&self, doc: &str) -> String {
        relative(&self.package_dir, doc)
    }

    /// `href`, written in a file in `base`, as a link from the package
    /// document's folder to something that exists; `None` when there is
    /// nothing. An entry with a `label` may be found by it.
    pub fn mend(
        &self,
        base: &str,
        href: &str,
        label: Option<&str>,
        mended: &mut Mended,
    ) -> Option<String> {
        let href = href.trim().replace('\\', "/");
        let (path, fragment) = match href.split_once('#') {
            Some((p, f)) => (p, Some(f)),
            None => (href.as_str(), None),
        };
        // Another site's address is not ours to judge.
        let scheme = path.find(':').filter(|c| !path[..*c].contains('/'));
        if scheme.is_some() {
            return Some(href);
        }
        let Some(name) = resolve(base, path) else {
            return self.relink(label, mended);
        };
        let Some(file) = self.file(&name) else {
            return self.relink(label, mended);
        };
        let fragment = fragment.filter(|f| !f.is_empty());
        let kept = fragment.filter(|f| self.has_anchor(&file, f));
        if kept.is_none() && fragment.is_some() {
            mended.to_file += 1;
        }
        // As written, unless the file is elsewhere or spelled otherwise.
        let path = if base == self.package_dir && file == name {
            path.to_string()
        } else {
            self.link(&file)
        };
        Some(match kept {
            Some(f) => format!("{path}#{f}"),
            None => path,
        })
    }

    fn relink(&self, label: Option<&str>, mended: &mut Mended) -> Option<String> {
        let found = label
            .and_then(|l| self.by_label(l))
            .map(|doc| self.link(doc));
        match found {
            Some(_) => mended.by_label += 1,
            None => mended.dropped += 1,
        }
        found
    }

    /// A table of contents from the documents themselves, for a book whose own
    /// leads nowhere: each one's first heading, else its title when no other
    /// document has the same. `(label, link)` in reading order.
    pub fn contents(&self) -> Vec<(String, String)> {
        let labels = self.labels();
        let mut titles: HashMap<&str, usize> = HashMap::new();
        for l in labels {
            *titles.entry(&l.title).or_default() += 1;
        }
        labels
            .iter()
            .filter_map(|l| {
                let label = if !l.heading.is_empty() {
                    &l.heading
                } else if !l.title.is_empty() && titles[l.title.as_str()] == 1 {
                    &l.title
                } else {
                    return None;
                };
                Some((label.clone(), self.link(&l.doc)))
            })
            .collect()
    }

    /// The book's first document.
    pub fn first(&self) -> Option<String> {
        self.spine.first().map(|d| self.link(d))
    }
}

/// Markup as the text it shows: no tags, references resolved, single spaces.
fn plain(markup: &str) -> String {
    let text = if markup.contains('<') {
        let space = Regex::new(r"(?i)<(?:br|hr|img|p|div)\b[^>]*>").unwrap();
        let tag = Regex::new(r"(?s)<!--.*?-->|<[^>]*>").unwrap();
        tag.replace_all(&space.replace_all(markup, " "), "")
            .into_owned()
    } else {
        markup.to_string()
    };
    let text = if text.contains('&') {
        let text = util::resolve_dtd_entities(&text);
        match quick_xml::escape::unescape(&text) {
            Ok(t) => t.into_owned(),
            Err(_) => text,
        }
    } else {
        text
    };
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book(files: &[(&str, &str)]) -> (tempfile::TempDir, Targets) {
        let dir = tempfile::tempdir().unwrap();
        let mut names = HashSet::new();
        let (mut items, mut refs) = (String::new(), String::new());
        for (i, (name, body)) in files.iter().enumerate() {
            let p = dir.path().join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
            names.insert(name.to_string());
            let href = relative("OEBPS", name);
            items += &format!("<item id='i{i}' href='{href}'/>");
            refs += &format!("<itemref idref='i{i}'/>");
        }
        let opf = format!("<package><manifest>{items}</manifest><spine>{refs}</spine></package>");
        let t = Targets::new(dir.path(), names, "OEBPS/content.opf", &opf);
        (dir, t)
    }

    #[test]
    fn links_are_kept_mended_or_given_up() {
        let (_d, t) = book(&[
            (
                "OEBPS/Text/a b.xhtml",
                "<title>One</title><h1>Bölüm <i>1</i><br/>K&uuml;l</h1><p id='x'/><a name=\"y z\"/>",
            ),
            (
                "OEBPS/Text/Two.xhtml",
                "<title>Same</title><h2>İki &amp; Üç</h2>",
            ),
            ("OEBPS/Text/three.xhtml", "<title>Same</title>"),
        ]);
        let go = |base: &str, href: &str, label: &str| {
            let mut m = Mended::default();
            (t.mend(base, href, Some(label), &mut m), m)
        };
        let same = |href: &str| {
            assert_eq!(
                go("OEBPS", href, "-"),
                (Some(href.to_string()), Mended::default())
            );
        };
        same("Text/a%20b.xhtml");
        same("Text/a b.xhtml#x");
        same("Text/a%20b.xhtml#y%20z");
        same("https://example.org/#x");
        let (to, m) = go("OEBPS", "Text/a%20b.xhtml#gone", "-");
        assert_eq!((to.as_deref(), m.to_file), (Some("Text/a%20b.xhtml"), 1));
        // The case is wrong; the NCX lies elsewhere.
        assert_eq!(
            go("OEBPS", "text/two.xhtml", "-").0.unwrap(),
            "Text/Two.xhtml"
        );
        assert_eq!(
            go("OEBPS/nav", "../Text/Two.xhtml", "-").0.unwrap(),
            "Text/Two.xhtml"
        );
        // A file that is gone: by the label, if one document has it.
        let (to, m) = go("OEBPS", "main-1.xhtml#q", "İki  & Üç");
        assert_eq!((to.as_deref(), m.by_label), (Some("Text/Two.xhtml"), 1));
        assert_eq!(
            go("OEBPS", "main.xhtml", "Bölüm 1 Kül").0.unwrap(),
            "Text/a%20b.xhtml"
        );
        for label in ["Same", "Start", ""] {
            let (to, m) = go("OEBPS", "main.xhtml", label);
            assert_eq!((to, m.dropped), (None, 1), "{label}");
        }
        assert_eq!(
            t.contents(),
            [
                ("Bölüm 1 Kül".to_string(), "Text/a%20b.xhtml".to_string()),
                ("İki & Üç".to_string(), "Text/Two.xhtml".to_string()),
            ]
        );
    }
}
