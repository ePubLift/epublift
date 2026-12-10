//! The Library's Rename files and Edit metadata of N books on screen: the
//! books they take, their form, preview, status line and Undo. The work
//! itself is `bulk.rs`.

use super::*;
use crate::bulk::{self, Changes, Number, Saved, Set, Subjects};
use crate::naming::Naming;

/// The forms read so far: (book's place, its form when readable).
/// A status-line key: (action, label, primary).
pub(crate) type LineKey = (&'static str, String, bool);

type Forms = Arc<Mutex<Vec<(usize, Option<MetaForm>)>>>;

/// Rename files or Edit metadata of N books, from asked to undone.
pub(crate) enum Bulk {
    /// Reading the books' metadata (worker threads); `edit`: for the
    /// metadata form, else for Rename.
    Reading {
        books: Vec<PathBuf>,
        got: Forms,
        run: batch::Run,
        edit: bool,
    },
    /// Rename's preview.
    Names {
        books: Vec<(PathBuf, Option<bulk::Names>)>,
        naming: Naming,
        plan: bulk::RenamePlan,
    },
    /// The metadata form, and its preview once asked.
    Form {
        books: Vec<(PathBuf, Option<MetaForm>)>,
        form: Box<FormUi>,
        preview: Option<Preview>,
    },
    Saving {
        total: usize,
        got: Arc<Mutex<Vec<(PathBuf, Saved)>>>,
        run: batch::Run,
        root: PathBuf,
        /// Rename files too: the naming, and each book's new values.
        rename: Option<(Naming, Vec<(PathBuf, bulk::Names)>)>,
    },
    /// What it did; Undo reverses all of it.
    Done(Box<Outcome>),
    /// Undo's outcome: books put back, and the first refusal.
    Undone(usize, Option<String>),
}

pub(crate) struct Outcome {
    saved: Vec<(PathBuf, Saved)>,
    root: Option<PathBuf>,
    moves: Vec<batch::Move>,
    failed: Vec<String>,
    stopped: bool,
}

/// The form's rows: a choice per field and its text.
#[derive(Clone, Default)]
pub(crate) struct FormUi {
    choice: [usize; FIELDS.len()],
    text: [String; FIELDS.len()],
    rename: bool,
}

/// Each row: its label key and its choices (the first is Keep).
const FIELDS: [(&str, &[&str]); 10] = [
    ("f-author", &["bulk-keep", "bulk-set"]),
    ("f-sort-as", &["bulk-keep", "bulk-set"]),
    ("f-series", &["bulk-keep", "bulk-set", "bulk-clear"]),
    (
        "f-series-number",
        &["bulk-keep", "bulk-number", "bulk-clear"],
    ),
    ("f-publisher", &["bulk-keep", "bulk-set", "bulk-clear"]),
    ("f-language", &["bulk-keep", "bulk-set"]),
    (
        "f-subjects",
        &["bulk-keep", "bulk-add", "bulk-remove", "bulk-replace"],
    ),
    ("f-translator", &["bulk-keep", "bulk-set", "bulk-clear"]),
    ("f-editor", &["bulk-keep", "bulk-set", "bulk-clear"]),
    ("f-illustrator", &["bulk-keep", "bulk-set", "bulk-clear"]),
];

impl FormUi {
    fn new() -> Self {
        let mut f = FormUi::default();
        f.text[3] = "1".into();
        f
    }

    /// Whether row `k`'s choice takes text.
    fn wants_text(&self, k: usize) -> bool {
        !matches!(FIELDS[k].1[self.choice[k]], "bulk-keep" | "bulk-clear")
    }

    /// The changes the form asks for, or the key of what is wrong.
    fn changes(&self) -> Result<Changes, &'static str> {
        let set = |k: usize| -> Result<Set, &'static str> {
            match FIELDS[k].1[self.choice[k]] {
                "bulk-keep" => Ok(Set::Keep),
                "bulk-clear" => Ok(Set::Clear),
                _ if self.text[k].trim().is_empty() => Err("bulk-empty"),
                _ => Ok(Set::To(self.text[k].trim().to_string())),
            }
        };
        let number = match FIELDS[3].1[self.choice[3]] {
            "bulk-keep" => Number::Keep,
            "bulk-clear" => Number::Clear,
            _ => Number::From(self.text[3].trim().parse().map_err(|_| "bulk-bad-number")?),
        };
        let language = set(5)?;
        if let Set::To(l) = &language
            && !crate::langtags::well_formed(l)
        {
            return Err("bulk-bad-language");
        }
        let s = self.text[6].trim().to_string();
        let subjects = match FIELDS[6].1[self.choice[6]] {
            "bulk-keep" => Subjects::Keep,
            _ if s.is_empty() => return Err("bulk-empty"),
            "bulk-add" => Subjects::Add(s),
            "bulk-remove" => Subjects::Remove(s),
            _ => Subjects::Replace(s),
        };
        Ok(Changes {
            author: set(0)?,
            sort_as: set(1)?,
            series: set(2)?,
            number,
            publisher: set(4)?,
            language,
            subjects,
            translators: set(7)?,
            editors: set(8)?,
            illustrators: set(9)?,
        })
    }
}

/// What Save would do, book by book.
pub(crate) struct Preview {
    planned: Vec<bulk::Planned>,
    /// (book, field label, now, new): one row per value that changes.
    rows: Vec<[String; 4]>,
    change: usize,
    same: usize,
    refused: usize,
    unreadable: usize,
    renames: Option<(Naming, bulk::RenamePlan)>,
    /// Every readable book's values once saved: what Rename files too uses.
    names: Vec<(PathBuf, bulk::Names)>,
}

/// An empty value as a dash.
fn dash(s: String) -> String {
    if s.is_empty() { "–".into() } else { s }
}

fn file_name(p: &std::path::Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl App {
    /// The books a Library job takes: the selected rows (one or more), in
    /// the table's order, else every row the table shows.
    pub(crate) fn bulk_books(&self) -> Vec<PathBuf> {
        let shown: Vec<PathBuf> = self
            .v
            .order
            .iter()
            .filter_map(|&i| self.v.paths.get(i).cloned())
            .collect();
        if self.v.chosen.is_empty() {
            return shown;
        }
        let mut books: Vec<PathBuf> = shown
            .into_iter()
            .filter(|p| self.v.chosen.contains(p))
            .collect();
        // Selected, then hidden by a new search: still taken, last.
        let mut hidden: Vec<PathBuf> = self
            .v
            .chosen
            .iter()
            .filter(|p| !books.contains(p) && self.v.paths.contains(p))
            .cloned()
            .collect();
        hidden.sort();
        books.extend(hidden);
        books
    }

    /// A Library job of this kind is under way.
    pub(crate) fn bulk_busy(&self) -> bool {
        matches!(self.bulk, Some(Bulk::Reading { .. } | Bulk::Saving { .. }))
    }

    /// Read the books' metadata, for Rename (`edit` false) or the form.
    pub(crate) fn bulk_start(&mut self, books: Vec<PathBuf>, edit: bool, ctx: &egui::Context) {
        if books.is_empty() || self.lib_busy() {
            return;
        }
        // Another job's Undo would point at books this one changes.
        self.bat = None;
        self.org = None;
        self.bulk_msg = None;
        // Nothing selected: the job takes every book shown, and says so.
        self.bulk_all = self.v.chosen.is_empty() && books.len() > 1;
        let got = Arc::new(Mutex::new(Vec::new()));
        let (g, c) = (got.clone(), ctx.clone());
        let run = batch::run(
            books.clone(),
            self.s.cores,
            |b: &PathBuf| engine::read_form(b).ok(),
            move |i, f| {
                g.lock().unwrap().push((i, f));
                c.request_repaint();
            },
        );
        self.bulk = Some(Bulk::Reading {
            books,
            got,
            run,
            edit,
        });
    }

    pub(crate) fn bulk_poll(&mut self, ctx: &egui::Context) {
        match &self.bulk {
            Some(Bulk::Reading { run, .. }) if run.ended() => {
                let Some(Bulk::Reading {
                    books, got, edit, ..
                }) = self.bulk.take()
                else {
                    return;
                };
                let got = std::mem::take(&mut *got.lock().unwrap());
                if got.len() < books.len() {
                    return; // cancelled
                }
                let mut forms = vec![None; books.len()];
                for (i, f) in got {
                    forms[i] = f;
                }
                let books: Vec<_> = books.into_iter().zip(forms).collect();
                self.bulk = Some(if edit {
                    Bulk::Form {
                        books,
                        form: Box::new(FormUi::new()),
                        preview: None,
                    }
                } else {
                    let books: Vec<_> = books
                        .into_iter()
                        .map(|(p, f)| (p, f.as_ref().map(bulk::Names::of)))
                        .collect();
                    let naming = bulk::rename_naming(self.s.naming());
                    let plan = bulk::rename_plan(&books, naming);
                    Bulk::Names {
                        books,
                        naming,
                        plan,
                    }
                });
            }
            Some(Bulk::Saving { run, .. }) if run.ended() => {
                let Some(Bulk::Saving {
                    total,
                    got,
                    root,
                    rename,
                    ..
                }) = self.bulk.take()
                else {
                    return;
                };
                let saved = std::mem::take(&mut *got.lock().unwrap());
                for (p, s) in &saved {
                    if matches!(s, Saved::Done { .. }) {
                        self.marks.push((p.clone(), "metadata"));
                    }
                }
                self.apply_marks();
                let stopped = saved.len() < total;
                // Rename files too: the books written, or already so, by
                // their new values.
                let (mut moves, mut failed) = (vec![], vec![]);
                if let (Some((naming, names)), Some(dir), false) =
                    (rename, self.v.folder.clone(), stopped)
                {
                    let ok: Vec<(PathBuf, Option<bulk::Names>)> = names
                        .into_iter()
                        // A book whose save was refused keeps its name.
                        .filter(|(p, _)| {
                            saved.iter().all(|(q, s)| {
                                q != p || matches!(s, Saved::Done { .. } | Saved::Same)
                            })
                        })
                        .map(|(p, n)| (p, Some(n)))
                        .collect();
                    let plan = bulk::rename_plan(&ok, naming);
                    let (done, refused) = batch::apply(&dir, &plan.moves);
                    moves = done;
                    failed = refused.into_iter().map(|(_, e)| e).collect();
                }
                self.bulk = Some(Bulk::Done(Box::new(Outcome {
                    saved,
                    root: Some(root),
                    moves: moves.clone(),
                    failed,
                    stopped,
                })));
                if moves.is_empty() {
                    self.rescan(ctx);
                } else {
                    self.org_moved(&moves, false, ctx);
                }
            }
            _ => {}
        }
    }

    /// SPIKE_BATCH's next step, once the books are read.
    pub(crate) fn bulk_auto_step(&mut self, ctx: &egui::Context) {
        let Some(h) = self.bulk_auto.clone() else {
            return;
        };
        match (&mut self.bulk, h.as_str()) {
            (Some(Bulk::Reading { .. } | Bulk::Saving { .. }), _) => return,
            (Some(Bulk::Names { .. }), "rename-go") => self.bulk_rename(ctx),
            (Some(Bulk::Done(_)), "undo") => self.bulk_undo(ctx),
            (Some(Bulk::Form { form, .. }), "edit-preview" | "edit-save" | "edit-undo") => {
                form.choice[2] = 1;
                form.text[2] = "Test Saga".into();
                form.choice[3] = 1;
                form.rename = true;
                let _ = self.bulk_preview();
                if h != "edit-preview" {
                    self.bulk_save(ctx);
                    self.bulk_auto = Some(if h == "edit-undo" { "undo" } else { "saving" }.into());
                    return;
                }
            }
            _ => {}
        }
        self.bulk_auto = None;
    }

    /// Redo the preview from the form, or say what is wrong with it.
    fn bulk_preview(&mut self) -> Result<(), &'static str> {
        let Some(Bulk::Form {
            books,
            form,
            preview,
        }) = &mut self.bulk
        else {
            return Ok(());
        };
        let ch = form.changes()?;
        if ch.is_empty() && !form.rename {
            return Err("bulk-nothing-chosen");
        }
        let mut p = Preview {
            planned: vec![],
            rows: vec![],
            change: 0,
            same: 0,
            refused: 0,
            unreadable: 0,
            renames: None,
            names: vec![],
        };
        let mut names = vec![];
        let mut k = 0;
        for (path, f) in books.iter() {
            let Some(orig) = f else {
                p.unreadable += 1;
                continue;
            };
            let now = bulk::apply(orig, &ch, k);
            k += 1;
            names.push((path.clone(), Some(bulk::Names::of(&now))));
            p.names.push((path.clone(), bulk::Names::of(&now)));
            let d = bulk::diff(orig, &now);
            if d.is_empty() {
                p.same += 1;
                continue;
            }
            let book = if orig.title.trim().is_empty() {
                file_name(path)
            } else {
                orig.title.clone()
            };
            if let Err(e) = engine::update_from(orig, &now) {
                p.refused += 1;
                p.rows.push([
                    book,
                    "—".into(),
                    String::new(),
                    format!("✕ {}", self.i18n.t(bulk::refusal_key(&e))),
                ]);
                continue;
            }
            p.change += 1;
            for (key, a, b) in d {
                p.rows
                    .push([book.clone(), self.i18n.t(key), dash(a), dash(b)]);
            }
            p.planned.push(bulk::Planned {
                book: path.clone(),
                orig: orig.clone(),
                now,
            });
        }
        if form.rename {
            let naming = bulk::rename_naming(self.s.naming());
            let plan = bulk::rename_plan(&names, naming);
            for m in &plan.moves {
                let title = books
                    .iter()
                    .find(|(b, _)| *b == m.from)
                    .and_then(|(_, f)| f.as_ref())
                    .map(|f| f.title.clone())
                    .filter(|t| !t.trim().is_empty())
                    .unwrap_or_else(|| file_name(&m.from));
                p.rows.push([
                    title,
                    self.i18n.t("bulk-file-name"),
                    file_name(&m.from),
                    file_name(&m.to),
                ]);
            }
            p.renames = Some((naming, plan));
            // Each book's new name under its other changes: rows sort by
            // the place of their book's first row.
            let label = self.i18n.t("bulk-file-name");
            let mut first: std::collections::HashMap<String, usize> = Default::default();
            for (k, r) in p.rows.iter().enumerate() {
                if r[1] != label {
                    first.entry(r[0].clone()).or_insert(k);
                }
            }
            let mut rows: Vec<(usize, usize, [String; 4])> = p
                .rows
                .drain(..)
                .enumerate()
                .map(|(k, r)| (first.get(&r[0]).copied().unwrap_or(k), k, r))
                .collect();
            rows.sort_by_key(|r| (r.0, r.1));
            p.rows = rows.into_iter().map(|r| r.2).collect();
        }
        *preview = Some(p);
        Ok(())
    }

    /// Save every changed book over itself, on the worker threads.
    fn bulk_save(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.v.folder.clone() else {
            return;
        };
        let Some(Bulk::Form {
            preview: Some(p), ..
        }) = self.bulk.take()
        else {
            return;
        };
        let rename = p
            .renames
            .as_ref()
            .map(|(naming, _)| (*naming, p.names.clone()));
        let root = batch::backup_root(&dir);
        let got = Arc::new(Mutex::new(Vec::new()));
        let (g, c, lib, r) = (got.clone(), ctx.clone(), dir.clone(), root.clone());
        let total = p.planned.len();
        let run = batch::run(
            p.planned,
            self.s.cores,
            move |x: &bulk::Planned| (x.book.clone(), bulk::save_in_place(x, &lib, &r)),
            move |_, out| {
                g.lock().unwrap().push(out);
                c.request_repaint();
            },
        );
        self.bulk = Some(Bulk::Saving {
            total,
            got,
            run,
            root,
            rename,
        });
    }

    /// Rename's moves, made at once (renames in one folder are quick).
    fn bulk_rename(&mut self, ctx: &egui::Context) {
        let (Some(Bulk::Names { plan, .. }), Some(dir)) = (self.bulk.take(), self.v.folder.clone())
        else {
            return;
        };
        let (moves, refused) = batch::apply(&dir, &plan.moves);
        self.bulk = Some(Bulk::Done(Box::new(Outcome {
            saved: vec![],
            root: None,
            moves: moves.clone(),
            failed: refused.into_iter().map(|(_, e)| e).collect(),
            stopped: false,
        })));
        self.org_moved(&moves, false, ctx);
    }

    /// Undo the whole job: names first, then the originals.
    fn bulk_undo(&mut self, ctx: &egui::Context) {
        let (Some(Bulk::Done(o)), Some(dir)) = (self.bulk.take(), self.v.folder.clone()) else {
            return;
        };
        let mut errors = vec![];
        let (mut n, e) = batch::undo(&dir, &o.moves);
        errors.extend(e);
        let back: Vec<batch::Move> = o
            .moves
            .iter()
            .filter(|m| m.from.exists())
            .cloned()
            .collect();
        if !back.is_empty() {
            self.org_moved(&back, true, ctx);
        }
        let mut restored = vec![];
        if let Some(root) = &o.root {
            for (p, s) in &o.saved {
                match bulk::put_back(p, s, root) {
                    Ok(true) => restored.push(p.clone()),
                    Ok(false) => {}
                    Err(e) => errors.push(e),
                }
            }
        }
        {
            let mut sh = self.v.shared.lock().unwrap();
            for r in sh.results.iter_mut().flatten() {
                if restored.contains(&r.path) {
                    r.done.retain(|k| k != "metadata");
                }
            }
            sh.dirty = true;
        }
        // A book renamed and saved counts once.
        n = n.max(restored.len());
        self.bulk = Some(Bulk::Undone(n, errors.into_iter().next()));
        self.rescan(ctx);
    }

    /// The status line while a job of this kind is on: its text and keys.
    pub(crate) fn bulk_line(
        &self,
        cx: &Ctx,
        bar: &mut (usize, usize),
    ) -> Option<(String, Vec<LineKey>)> {
        let n = |k: &str, v: usize| cx.ta(k, &[("n", Arg::N(v as i64))]);
        // Nothing was selected: the line opens with "every book shown".
        let all = match self.bulk.as_ref()? {
            Bulk::Names { books, .. } if self.bulk_all => Some(books.len()),
            Bulk::Form { books, .. } if self.bulk_all => Some(books.len()),
            _ => None,
        };
        let (text, keys) = self.bulk_line_inner(cx, bar)?;
        Some(match all {
            Some(t) => (format!("{} · {}", n("bulk-scope-all", t), text), keys),
            None => (text, keys),
        })
    }

    fn bulk_line_inner(
        &self,
        cx: &Ctx,
        bar: &mut (usize, usize),
    ) -> Option<(String, Vec<LineKey>)> {
        let n = |k: &str, v: usize| cx.ta(k, &[("n", Arg::N(v as i64))]);
        let cancel = || ("bulk-cancel", cx.t("lib-cancel"), false);
        Some(match self.bulk.as_ref()? {
            Bulk::Reading { books, got, .. } => {
                let d = got.lock().unwrap().len();
                *bar = (d, books.len());
                (
                    cx.ta(
                        "bulk-reading",
                        &[
                            ("done", Arg::N(d as i64)),
                            ("total", Arg::N(books.len() as i64)),
                        ],
                    ),
                    vec![cancel()],
                )
            }
            Bulk::Names { plan, .. } => {
                let mut parts = vec![];
                if !plan.moves.is_empty() {
                    parts.push(n("bulk-rename-plan", plan.moves.len()));
                }
                if plan.same > 0 {
                    parts.push(n("bulk-same-name", plan.same));
                }
                if plan.no_title > 0 {
                    parts.push(n("bulk-no-title", plan.no_title));
                }
                if plan.unreadable > 0 {
                    parts.push(n("bulk-unreadable", plan.unreadable));
                }
                let mut keys = vec![cancel()];
                if plan.moves.is_empty() {
                    parts.insert(0, cx.t("bulk-rename-nothing"));
                } else {
                    keys.push((
                        "bulk-rename-go",
                        n("bulk-rename-go", plan.moves.len()),
                        true,
                    ));
                }
                (parts.join(" · "), keys)
            }
            Bulk::Form {
                books,
                form,
                preview: None,
            } => {
                let text = match form.changes() {
                    Err(k) if k != "bulk-empty" => cx.t(k),
                    _ => n("bulk-form", books.len()),
                };
                (
                    text,
                    vec![cancel(), ("bulk-preview", cx.t("bulk-preview"), true)],
                )
            }
            Bulk::Form {
                preview: Some(p), ..
            } => {
                let mut parts = vec![];
                if p.change > 0 {
                    parts.push(n("bulk-change", p.change));
                }
                if let Some((_, plan)) = &p.renames
                    && !plan.moves.is_empty()
                {
                    parts.push(n("bulk-rename-plan", plan.moves.len()));
                }
                if p.same > 0 {
                    parts.push(n("bulk-same", p.same));
                }
                if p.refused > 0 {
                    parts.push(n("bulk-refused-n", p.refused));
                }
                if p.unreadable > 0 {
                    parts.push(n("bulk-unreadable", p.unreadable));
                }
                let renames = p.renames.as_ref().map_or(0, |(_, r)| r.moves.len());
                let mut keys = vec![("bulk-back", cx.t("bulk-back"), false), cancel()];
                if p.change == 0 && renames == 0 {
                    parts.insert(0, cx.t("bulk-nothing"));
                } else {
                    if p.change > 0 {
                        parts.push(cx.ta("bulk-backup", &[("folder", Arg::S(batch::BACKUP_DIR))]));
                    }
                    keys.push(("bulk-save", n("bulk-save", p.change.max(renames)), true));
                }
                (parts.join(" · "), keys)
            }
            Bulk::Saving { total, got, .. } => {
                let d = got.lock().unwrap().len();
                *bar = (d, *total);
                (
                    cx.ta(
                        "bulk-saving",
                        &[("done", Arg::N(d as i64)), ("total", Arg::N(*total as i64))],
                    ),
                    vec![("bulk-stop", cx.t("stop"), false)],
                )
            }
            Bulk::Done(o) => {
                let count = |f: fn(&Saved) -> bool| o.saved.iter().filter(|(_, s)| f(s)).count();
                let done = count(|s| matches!(s, Saved::Done { .. }));
                let worse = count(|s| matches!(s, Saved::Worse | Saved::Refused(_)));
                let failed: Vec<&String> = o
                    .saved
                    .iter()
                    .filter_map(|(_, s)| match s {
                        Saved::Failed(e) => Some(e),
                        _ => None,
                    })
                    .chain(o.failed.iter())
                    .collect();
                let mut parts = vec![];
                if o.root.is_some() {
                    parts.push(n("bulk-saved", done));
                }
                if !o.moves.is_empty() || o.root.is_none() {
                    parts.push(n("bulk-renamed", o.moves.len()));
                }
                if worse > 0 {
                    parts.push(n("bulk-worse", worse));
                }
                if let Some(e) = failed.first() {
                    parts.push(cx.ta(
                        "bat-failed",
                        &[("n", Arg::N(failed.len() as i64)), ("reason", Arg::S(e))],
                    ));
                }
                if o.stopped {
                    parts.push(cx.t("bat-stopped"));
                }
                let mut keys = vec![];
                if done > 0 {
                    keys.push(("bulk-show", cx.t("bat-show"), false));
                }
                if done > 0 || !o.moves.is_empty() {
                    keys.push(("bulk-undo", cx.t("undo"), false));
                }
                keys.push(("bulk-ok", cx.t("ok"), false));
                (parts.join(" · "), keys)
            }
            Bulk::Undone(k, err) => {
                let mut t = n("bulk-undone", *k);
                if let Some(e) = err {
                    t = format!(
                        "{t} · {}",
                        cx.ta("put-back-failed", &[("reason", Arg::S(e))])
                    );
                }
                (t, vec![("bulk-ok", cx.t("ok"), false)])
            }
        })
    }

    /// A key of [`Self::bulk_line`] was pressed.
    pub(crate) fn bulk_act(&mut self, id: &str, ctx: &egui::Context) {
        match id {
            "bulk-cancel" | "bulk-ok" => {
                if let Some(Bulk::Reading { run, .. }) = &self.bulk {
                    run.job.cancel();
                }
                self.bulk = None;
            }
            "bulk-preview" => {
                if let Err(k) = self.bulk_preview() {
                    self.bulk_msg = Some(k);
                } else {
                    self.bulk_msg = None;
                }
            }
            "bulk-back" => {
                if let Some(Bulk::Form { preview, .. }) = &mut self.bulk {
                    *preview = None;
                }
            }
            "bulk-save" => self.bulk_save(ctx),
            "bulk-rename-go" => self.bulk_rename(ctx),
            "bulk-stop" => {
                if let Some(Bulk::Saving { run, .. }) = &self.bulk {
                    run.job.cancel();
                }
            }
            "bulk-show" => {
                if let Some(Bulk::Done(o)) = &self.bulk
                    && let Some(r) = &o.root
                {
                    reveal(r);
                }
            }
            "bulk-undo" => self.bulk_undo(ctx),
            _ => {}
        }
    }

    /// Whether the job offers Undo now (⌘Z does it).
    pub(crate) fn bulk_can_undo(&self) -> bool {
        matches!(&self.bulk, Some(Bulk::Done(o))
            if !o.moves.is_empty() || o.saved.iter().any(|(_, s)| matches!(s, Saved::Done { .. })))
    }

    /// In the search's place: Rename's two orders of title and author.
    /// Returns whether it drew there.
    pub(crate) fn bulk_top(&mut self, ui: &mut egui::Ui, cx: &Ctx, sr: Rect) -> bool {
        let naming = match &self.bulk {
            Some(Bulk::Names { naming, .. }) => naming,
            // The books are fixed until the job ends: no search meanwhile.
            Some(Bulk::Reading { .. } | Bulk::Form { .. } | Bulk::Saving { .. }) => return true,
            _ => return false,
        };
        let by = naming.by;
        let half = (sr.width() - 8.0) / 2.0;
        let mut pick = None;
        for (k, (id, label)) in [
            ("bulk-by-title", cx.t("bulk-by-title")),
            ("bulk-by-author", cx.t("bulk-by-author")),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::from_min_size(
                pos2(sr.left() + k as f32 * (half + 8.0), sr.top()),
                vec2(half, 30.0),
            );
            let on = by == k + 1;
            if key(ui, cx, r, id, &label, KeyKind::Plain, on, Lead::None, false).clicked() && !on {
                pick = Some(k + 1);
            }
        }
        if let (
            Some(by),
            Some(Bulk::Names {
                books,
                naming,
                plan,
            }),
        ) = (pick, &mut self.bulk)
        {
            naming.by = by;
            *plan = bulk::rename_plan(books, *naming);
        }
        true
    }

    /// In the table's place: Rename's moves, the form, or its preview.
    /// Returns whether it drew there.
    pub(crate) fn bulk_area(&mut self, ui: &mut egui::Ui, cx: &Ctx, area: Rect) -> bool {
        match &mut self.bulk {
            Some(Bulk::Names { plan, .. }) => {
                let lib = self.v.folder.clone();
                let rel = |p: &std::path::Path| -> String {
                    let r = lib
                        .as_deref()
                        .and_then(|l| p.parent()?.strip_prefix(l).ok())
                        .map(|r| r.display().to_string())
                        .unwrap_or_default();
                    if r.is_empty() { "–".into() } else { r }
                };
                let rows: Vec<[String; 3]> = plan
                    .moves
                    .iter()
                    .map(|m| [file_name(&m.to), file_name(&m.from), rel(&m.from)])
                    .collect();
                list_table(
                    ui,
                    cx,
                    area,
                    "bulk-names",
                    &[cx.t("col-new-name"), cx.t("col-now"), cx.t("col-folder")],
                    &[0.4, 0.4, 0.2],
                    rows.len(),
                    |k| rows[k].to_vec(),
                );
                true
            }
            Some(Bulk::Form {
                preview: Some(p), ..
            }) => {
                let rows = &p.rows;
                list_table(
                    ui,
                    cx,
                    area,
                    "bulk-preview",
                    &[
                        cx.t("col-book"),
                        cx.t("col-field"),
                        cx.t("col-now"),
                        cx.t("col-new"),
                    ],
                    &[0.3, 0.14, 0.28, 0.28],
                    rows.len(),
                    |k| rows[k].to_vec(),
                );
                true
            }
            Some(Bulk::Form {
                form,
                preview: None,
                books,
            }) => {
                let n = books.len();
                form_panel(ui, cx, area, form, n, self.bulk_msg);
                true
            }
            _ => false,
        }
    }
}

/// The metadata form: a row per field, its choices as keys, its text.
fn form_panel(
    ui: &mut egui::Ui,
    cx: &Ctx,
    area: Rect,
    form: &mut FormUi,
    books: usize,
    msg: Option<&'static str>,
) {
    let p = cx.p;
    let painter = ui.painter().clone();
    panel(&painter, p, area);
    let inner = area.shrink(20.0);
    // The line above the rows: what Keep means, or what is wrong.
    let head = match msg {
        Some(k) => cx.t(k),
        None => cx.ta("bulk-form-hint", &[("n", Arg::N(books as i64))]),
    };
    draw::text_clip(
        &painter,
        pos2(inner.left(), inner.top() + 8.0),
        &head,
        cx.f(12.0, Weight::Regular),
        if msg.is_some() {
            c(p.warn_text)
        } else {
            c(p.muted)
        },
        inner.width(),
    );
    let lab_w = FIELDS
        .iter()
        .map(|(k, _)| caps_w(ui, cx, &cx.t(k)))
        .fold(80.0f32, f32::max);
    let choice_w = |k: &str| key_w(ui, cx, &cx.t(k), 10.0, false);
    // Every row's keys line up: each column as wide as its widest.
    let mut cols = [0.0f32; 4];
    for (_, ch) in FIELDS {
        for (j, k) in ch.iter().enumerate() {
            cols[j] = cols[j].max(choice_w(k));
        }
    }
    let row_h = 38.0;
    let body = Rect::from_min_max(pos2(inner.left(), inner.top() + 28.0), inner.max);
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(body).id_salt("bulk-form"),
        |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let top = ui.max_rect().top();
                    let x0 = body.left();
                    for (k, (label, choices)) in FIELDS.iter().enumerate() {
                        let y = top + k as f32 * row_h;
                        caps(
                            ui,
                            cx,
                            pos2(x0, y + 15.0),
                            &cx.t(label),
                            Align2::LEFT_CENTER,
                        );
                        let mut x = x0 + lab_w + 16.0;
                        for (j, ck) in choices.iter().enumerate() {
                            let r = Rect::from_min_size(pos2(x, y), vec2(cols[j], 30.0));
                            let on = form.choice[k] == j;
                            if key(
                                ui,
                                cx,
                                r,
                                ("bulk-choice", k, j),
                                &cx.t(ck),
                                KeyKind::Plain,
                                on,
                                Lead::None,
                                false,
                            )
                            .clicked()
                            {
                                form.choice[k] = j;
                            }
                            x += cols[j] + 6.0;
                        }
                        let tx = x0 + lab_w + 16.0 + cols.iter().sum::<f32>() + 6.0 * 4.0 + 10.0;
                        let tr =
                            Rect::from_min_max(pos2(tx, y), pos2(body.right() - 4.0, y + 30.0));
                        if form.wants_text(k) && tr.width() > 40.0 {
                            let painter = ui.painter().clone();
                            well(&painter, p, tr, 6.0, c(p.field));
                            painter.rect_stroke(
                                tr,
                                6,
                                Stroke::new(1.0, c(p.key_edge)),
                                StrokeKind::Inside,
                            );
                            let hint = match *label {
                                "f-subjects" => cx.t("bulk-hint-list"),
                                "f-language" => cx.t("bulk-hint-language"),
                                _ => String::new(),
                            };
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(Rect::from_center_size(
                                        tr.center(),
                                        vec2(tr.width() - 20.0, 18.0 * cx.scale),
                                    ))
                                    .id_salt(("bulk-text", k))
                                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                                |ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut form.text[k])
                                            .frame(egui::Frame::NONE)
                                            .hint_text(hint)
                                            .font(cx.f(12.0, Weight::Regular))
                                            .text_color(c(p.ink))
                                            .desired_width(tr.width() - 20.0),
                                    );
                                },
                            );
                        }
                    }
                    // Rename files too, under the rows.
                    let y = top + FIELDS.len() as f32 * row_h + 8.0;
                    let label = cx.t("bulk-rename-too");
                    let w = key_w(ui, cx, &label, 14.0, false);
                    let r = Rect::from_min_size(pos2(x0 + lab_w + 16.0, y), vec2(w, 30.0));
                    if key(
                        ui,
                        cx,
                        r,
                        "bulk-rename-too",
                        &label,
                        KeyKind::Plain,
                        form.rename,
                        Lead::None,
                        false,
                    )
                    .clicked()
                    {
                        form.rename = !form.rename;
                    }
                    ui.allocate_rect(
                        Rect::from_min_max(pos2(x0, top), pos2(body.right(), y + 40.0)),
                        Sense::hover(),
                    );
                });
        },
    );
}

/// A plain table of text: headings, column widths (fractions of the
/// width) and the cells of row `k`; the last cells are muted when there
/// are three or more.
#[allow(clippy::too_many_arguments)]
fn list_table(
    ui: &mut egui::Ui,
    cx: &Ctx,
    area: Rect,
    id: &str,
    heads: &[String],
    widths: &[f32],
    rows: usize,
    cells: impl Fn(usize) -> Vec<String>,
) {
    let p = cx.p;
    let painter = ui.painter().clone();
    panel(&painter, p, area);
    let w = area.width() - 28.0;
    let mut x = area.left() + 14.0;
    let cols: Vec<(f32, f32)> = widths
        .iter()
        .map(|f| {
            let c = (x, w * f);
            x += w * f;
            c
        })
        .collect();
    let hy = area.top() + 18.0;
    for (k, head) in heads.iter().enumerate() {
        caps(ui, cx, pos2(cols[k].0, hy), head, Align2::LEFT_CENTER);
    }
    let body = Rect::from_min_max(
        pos2(area.left() + 1.0, area.top() + 36.0),
        pos2(area.right() - 1.0, area.bottom() - 1.0),
    );
    let row_h = 26.0;
    let f = cx.f(12.0, Weight::Regular);
    ui.scope_builder(egui::UiBuilder::new().max_rect(body).id_salt(id), |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, row_h, rows, |ui, range| {
                for k in range {
                    let (rr, _) = ui.allocate_exact_size(vec2(body.width(), row_h), Sense::hover());
                    let painter = ui.painter();
                    painter.hline(rr.x_range(), rr.top() + 0.5, Stroke::new(1.0, c(p.line)));
                    let cy = rr.center().y;
                    let row = cells(k);
                    let n = row.len();
                    for (j, text) in row.into_iter().enumerate() {
                        // In a three-column table the last (where it is now)
                        // is muted; in four, the "now" value.
                        let muted = (n == 3 && j == 2) || (n == 4 && j == 2);
                        draw::text_clip(
                            painter,
                            pos2(cols[j].0, cy),
                            &text,
                            f.clone(),
                            if muted { c(p.muted) } else { c(p.ink) },
                            cols[j].1 - 12.0,
                        );
                    }
                }
            });
    });
}

impl App {
    /// Which job is on: `Some(true)` Edit metadata, `Some(false)` Rename.
    pub(crate) fn bulk_kind(&self) -> Option<bool> {
        Some(match self.bulk.as_ref()? {
            Bulk::Reading { edit, .. } => *edit,
            Bulk::Names { .. } => false,
            Bulk::Done(o) => o.root.is_some(),
            _ => true,
        })
    }
}

impl App {
    /// A click on the Library's row `i`: alone, with ⌘ (Ctrl) to add or take
    /// it away, with Shift to choose every row shown from the last one.
    pub(crate) fn click_row(&mut self, i: usize, order: &[usize], m: egui::Modifiers) {
        let path = self.v.paths[i].clone();
        let at = |x: usize| order.iter().position(|&o| o == x);
        if m.shift
            && let Some(a) = self.v.selected.and_then(at)
            && let Some(b) = at(i)
        {
            if !m.command {
                self.v.chosen.clear();
            }
            let (lo, hi) = (a.min(b), a.max(b));
            for &k in &order[lo..=hi] {
                self.v.chosen.insert(self.v.paths[k].clone());
            }
            // The row clicked first stays where a range starts.
            return;
        }
        if m.command {
            if self.v.chosen.is_empty()
                && let Some(s) = self.v.selected
                && s != i
                && let Some(p) = self.v.paths.get(s)
            {
                self.v.chosen.insert(p.clone());
            }
            if !self.v.chosen.remove(&path) {
                self.v.chosen.insert(path);
            }
        } else {
            self.v.chosen.clear();
        }
        self.v.selected = Some(i);
    }

    /// A click on row `i`'s tick: adds the book to the selection or takes it
    /// away, as ⌘-click does; with Shift, every row from the last one.
    pub(crate) fn tick_row(&mut self, i: usize, order: &[usize], shift: bool) {
        let at = |x: usize| order.iter().position(|&o| o == x);
        if shift
            && let Some(a) = self.v.selected.and_then(at)
            && let Some(b) = at(i)
        {
            let (lo, hi) = (a.min(b), a.max(b));
            for &k in &order[lo..=hi] {
                self.v.chosen.insert(self.v.paths[k].clone());
            }
            return;
        }
        let path = self.v.paths[i].clone();
        if !self.v.chosen.remove(&path) {
            self.v.chosen.insert(path);
        }
        self.v.selected = Some(i);
    }

    /// The tick over the table: every row shown, or (when they all are)
    /// none of them.
    pub(crate) fn tick_all(&mut self, order: &[usize]) {
        let shown: Vec<PathBuf> = order
            .iter()
            .filter_map(|&i| self.v.paths.get(i).cloned())
            .collect();
        if !shown.is_empty() && shown.iter().all(|p| self.v.chosen.contains(p)) {
            for p in &shown {
                self.v.chosen.remove(p);
            }
        } else {
            self.v.chosen.extend(shown);
        }
    }

    /// ⌘A chooses every row shown, Escape none (not while typing).
    pub(crate) fn choose_keys(&mut self, ctx: &egui::Context, order: &[usize]) {
        if ctx.egui_wants_keyboard_input() || self.bulk.is_some() {
            return;
        }
        if ctx.input_mut(|inp| inp.consume_key(egui::Modifiers::COMMAND, egui::Key::A)) {
            self.v.chosen = order
                .iter()
                .filter_map(|&i| self.v.paths.get(i).cloned())
                .collect();
        }
        if !self.v.chosen.is_empty()
            && ctx.input_mut(|inp| inp.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.v.chosen.clear();
        }
    }
}
