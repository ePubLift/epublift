//! Repair, the desktop's way: epubsana's `repair()`, the function the CLI
//! and the web page run, in two steps. `plan` lists the fixes without
//! applying any (a dry run); `apply` runs the same plan again with the fixes
//! the user ticked approved, writes the result and reports each fix's
//! outcome. Plans are deterministic, and `apply` checks that the plan it
//! approves is the one that was shown.
//!
//! Everything here runs on a worker thread and hands back plain data.

use std::path::{Path, PathBuf};

/// One proposed fix, as the list shows it. Title, rationale and changes are
/// epubsana's own words (English), as on the web page.
#[derive(Debug, Clone)]
pub struct FixView {
    pub title: String,
    pub rationale: String,
    pub changes: Vec<String>,
    /// The one file all its edits touch, when there is one.
    pub location: Option<String>,
    /// Safe: exactly one correct fix. Otherwise it needs a decision.
    pub safe: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Counts {
    pub fatals: usize,
    pub errors: usize,
    pub warnings: usize,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub fixes: Vec<FixView>,
    pub before: Counts,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FixOutcome {
    Applied,
    Skipped,
    /// Applied, then undone because it raised this finding (`RSC-005`, or
    /// `RSC-005/rule`).
    Undone(String),
}

#[derive(Debug, Clone)]
pub struct Done {
    pub outcomes: Vec<FixOutcome>,
    pub after: Counts,
    /// Findings that were always in the book and appeared only once a fix let
    /// the validator in: planning again on the result can fix some of them.
    pub revealed: usize,
    /// No fatal error and no error remains.
    pub valid: bool,
    /// The repaired book, when a fix was applied; nothing is written otherwise.
    pub written: Option<PathBuf>,
}

/// Where the repaired book goes.
#[derive(Debug, Clone)]
pub enum Out {
    /// `<name>_repaired.epub` beside the book (or in this folder); `-2`, `-3`
    /// … when the name is taken.
    Copy(Option<PathBuf>),
    /// Over the open book: used for the copy this session wrote, when a further
    /// round of fixes is applied to it.
    Replace,
}

fn load(path: &Path) -> Result<epubsana::Workspace, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    epubsana::Workspace::load(&bytes).map_err(|e| e.to_string())
}

/// List the fixes for the book at `path`, applying none.
pub fn plan(path: &Path) -> Result<Plan, String> {
    struct Decline;
    impl epubsana::Confirmer for Decline {
        fn decide(&mut self, _: &epubsana::ProposedFix) -> epubsana::Decision {
            epubsana::Decision::Reject
        }
    }
    let mut ws = load(path)?;
    let r = epubsana::repair(
        &mut ws,
        epubsana::Goal::Valid,
        epubsana::Policy::DryRun,
        &mut Decline,
    )
    .map_err(|e| e.to_string())?;
    Ok(Plan {
        fixes: r
            .fixes
            .iter()
            .map(|f| FixView {
                title: f.title.clone(),
                rationale: f.rationale.clone(),
                changes: f.changes.iter().map(|c| c.note.clone()).collect(),
                location: f.location.clone(),
                safe: f.tier == epubsana::Tier::AutoSafe,
            })
            .collect(),
        before: Counts {
            fatals: r.fatals_before,
            errors: r.errors_before,
            warnings: r.warnings_before,
        },
    })
}

/// Apply the fixes of `plan` whose `chosen` is true to the book at `path`,
/// and write the result per `out` when one was applied. A fix that makes the
/// book worse is undone by epubsana and reported as such.
pub fn apply(path: &Path, plan: &Plan, chosen: &[bool], out: Out) -> Result<Done, String> {
    /// Approves the ticked fixes, matching each one asked about with the
    /// plan the user saw, in order.
    struct Pick<'a> {
        plan: &'a [FixView],
        chosen: &'a [bool],
        next: usize,
        differs: bool,
    }
    impl epubsana::Confirmer for Pick<'_> {
        fn decide(&mut self, fix: &epubsana::ProposedFix) -> epubsana::Decision {
            let i = self.next;
            self.next += 1;
            match self.plan.get(i) {
                Some(f) if f.title == fix.title => {
                    if self.chosen.get(i).copied().unwrap_or(false) {
                        epubsana::Decision::Approve
                    } else {
                        epubsana::Decision::Reject
                    }
                }
                _ => {
                    self.differs = true;
                    epubsana::Decision::Reject
                }
            }
        }
    }
    let mut ws = load(path)?;
    let mut pick = Pick {
        plan: &plan.fixes,
        chosen,
        next: 0,
        differs: false,
    };
    // Every fix is asked about, safe ones too: the user's ticks decide.
    let r = epubsana::repair(
        &mut ws,
        epubsana::Goal::Valid,
        epubsana::Policy::AskEach,
        &mut pick,
    )
    .map_err(|e| e.to_string())?;
    if pick.differs || pick.next != plan.fixes.len() {
        return Err("the book changed since its fixes were listed; find fixes again".into());
    }
    let written = if r.changed() {
        let bytes = ws.serialize().map_err(|e| e.to_string())?;
        Some(write(path, &bytes, out)?)
    } else {
        None
    };
    Ok(Done {
        outcomes: r
            .fixes
            .iter()
            .map(|f| match f.outcome {
                epubsana::Outcome::Applied => FixOutcome::Applied,
                epubsana::Outcome::Reverted => FixOutcome::Undone(match f.reverted_for {
                    Some((id, Some(rule))) => format!("{id}/{rule}"),
                    Some((id, None)) => id.to_string(),
                    None => String::new(),
                }),
                _ => FixOutcome::Skipped,
            })
            .collect(),
        after: Counts {
            fatals: r.fatals_after,
            errors: r.errors_after,
            warnings: r.warnings_after,
        },
        revealed: r.revealed,
        valid: r.fatals_after == 0 && r.errors_after == 0,
        written,
    })
}

/// The name a repaired copy of `input` gets: `<stem>_repaired.epub`, then
/// `<stem>_repaired-2.epub` … in `dir` (or beside the book).
pub fn output_for(input: &Path, dir: Option<&Path>) -> PathBuf {
    let dir = dir
        .map(Path::to_path_buf)
        .unwrap_or_else(|| input.parent().map(Path::to_path_buf).unwrap_or_default());
    let stem = epublift::output_stem(input, false);
    (1..)
        .map(|n| {
            dir.join(if n == 1 {
                format!("{stem}_repaired.epub")
            } else {
                format!("{stem}_repaired-{n}.epub")
            })
        })
        .find(|p| !p.exists() && p != input)
        .expect("a free name")
}

fn write(input: &Path, bytes: &[u8], out: Out) -> Result<PathBuf, String> {
    match out {
        Out::Copy(dir) => {
            let to = output_for(input, dir.as_deref());
            std::fs::write(&to, bytes).map_err(|e| e.to_string())?;
            Ok(to)
        }
        Out::Replace => {
            // Beside the book, then renamed over it: changed whole or not at all.
            let name = input
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let dir = input.parent().map(Path::to_path_buf).unwrap_or_default();
            let tmp = (1..)
                .map(|n| dir.join(format!(".{name}.epublift-{n}.tmp.epub")))
                .find(|p| !p.exists())
                .expect("a free name");
            std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
            if let Err(e) = std::fs::rename(&tmp, input) {
                let _ = std::fs::remove_file(&tmp);
                return Err(e.to_string());
            }
            Ok(input.to_path_buf())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// A book with an undeclared `&nbsp;` (a safe fix) and a repeated spine
    /// entry (a fix that needs a decision).
    fn broken_book(dir: &Path) -> PathBuf {
        let path = dir.join("broken.epub");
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
            r#"<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:12345678-1234-1234-1234-123456789abc</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language><meta property="dcterms:modified">2026-01-01T00:00:00Z</meta></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/><itemref idref="c1"/></spine></package>"#,
        );
        add(
            "OEBPS/nav.xhtml",
            r#"<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>N</title></head><body><nav epub:type="toc"><ol><li><a href="c1.xhtml">C</a></li></ol></nav></body></html>"#,
        );
        add(
            "OEBPS/c1.xhtml",
            r#"<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>C</title></head><body><p>a&nbsp;b</p></body></html>"#,
        );
        z.finish().unwrap();
        path
    }

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("epublift-gui-repair-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn plan_then_apply_the_ticked_fixes() {
        let d = tmp("apply");
        let book = broken_book(&d);
        let p = plan(&book).unwrap();
        assert!(p.before.fatals + p.before.errors > 0);
        assert!(p.fixes.iter().any(|f| f.safe));
        assert!(p.fixes.iter().any(|f| !f.safe), "{:?}", p.fixes);
        // Safe only: the decision is skipped, the book is written.
        let chosen: Vec<bool> = p.fixes.iter().map(|f| f.safe).collect();
        let done = apply(&book, &p, &chosen, Out::Copy(None)).unwrap();
        let out = done.written.clone().unwrap();
        assert_eq!(out, d.join("broken_repaired.epub"));
        assert!(done.outcomes.contains(&FixOutcome::Skipped));
        assert!(done.outcomes.contains(&FixOutcome::Applied));
        // Every fix on the copy: valid, written over the copy itself.
        let p2 = plan(&out).unwrap();
        let all = vec![true; p2.fixes.len()];
        let done2 = apply(&out, &p2, &all, Out::Replace).unwrap();
        assert_eq!(done2.written.as_deref(), Some(out.as_path()));
        assert!(done2.valid, "{:?}", done2.after);
        // Nothing ticked: nothing written.
        let p3 = plan(&book).unwrap();
        let none = vec![false; p3.fixes.len()];
        assert!(
            apply(&book, &p3, &none, Out::Copy(None))
                .unwrap()
                .written
                .is_none()
        );
        assert!(!d.join("broken_repaired-2.epub").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_plan_that_no_longer_matches_is_refused() {
        let d = tmp("stale");
        let book = broken_book(&d);
        let mut p = plan(&book).unwrap();
        p.fixes[0].title = "something else".into();
        let all = vec![true; p.fixes.len()];
        assert!(apply(&book, &p, &all, Out::Copy(None)).is_err());
        assert!(!d.join("broken_repaired.epub").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
