// A release build on Windows is a window, not a console program (a debug
// build keeps its console for the measurement output).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! ePubLift desktop app (egui): Validate, Metadata, Repair, Optimize,
//! eReader, Archive and Settings over the epublift library.
//!
//! Measurement hooks (env):
//!   SPIKE_BENCH=<dir>  load <dir> at start and validate it at once
//!   SPIKE_EXIT=1       quit when that run is done, after printing the numbers

mod archive;
mod batch;
mod bulk;
mod bulk_ui;
mod dates;
mod diag;
mod draw;
mod engine;
mod i18n;
mod install;
mod langtags;
mod library;
mod naming;
mod optimize;
mod prefs;
mod repair;
mod temp;
mod trash;
mod update;
mod update_ui;

use crate::engine::{BookResult, MetaForm, Palette, Status};
use bulk_ui::Bulk;
use draw::{Ctx, KeyKind, Lead, Weight, c, caps, caps_w, key, key_w, lamp, lcd, panel, ring, well};
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, TextureHandle, pos2, vec2};
use i18n::{Arg, I18n};
use prefs::Prefs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const NAV_W: f32 = 200.0;
const TITLE_H: f32 = 44.0;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Library,
    Validate,
    Repair,
    Metadata,
    Optimize,
    EReader,
    Archive,
    Settings,
}

/// The workflow's steps in order (the eReader copy last), then the
/// standalone tools.
///
/// Create EPUB (`mode-import`) is left out until the PDF importer is good
/// enough (Baris, 2026-12-02); when it and other tools come, it goes back
/// after Archive, with the gap after the workflow restored (see `nav`).
const MODES: [(Mode, &str); 7] = [
    (Mode::Library, "mode-library"),
    (Mode::Validate, "mode-validate"),
    (Mode::Metadata, "mode-metadata"),
    (Mode::Repair, "mode-repair"),
    (Mode::Optimize, "mode-optimize"),
    (Mode::EReader, "mode-ereader"),
    (Mode::Archive, "mode-archive"),
];

/// Repair's state for the open book.
#[derive(Default)]
struct RepState {
    path: Option<PathBuf>,
    plan: Option<repair::Plan>,
    /// The ticked fixes, by plan position.
    chosen: Vec<bool>,
    /// The fix whose reasons and edits are shown.
    open_row: Option<usize>,
    done: Option<repair::Done>,
    /// The counts of the book as opened, kept across "Find more fixes".
    first: Option<repair::Counts>,
    /// `path` is the copy this session saved: a further Save replaces it.
    own_copy: bool,
    /// The repaired book waiting for Save or Cancel; further rounds of fixes
    /// work on it.
    temp: Option<temp::TempBook>,
    /// Where Save put it, or why it could not.
    saved: Option<Result<PathBuf, String>>,
    job: Option<std::sync::mpsc::Receiver<RepJob>>,
    err: Option<String>,
}

impl RepState {
    /// The book the next plan or round of fixes works on: the unsaved repair
    /// when there is one, else the book on disk.
    fn work(&self) -> Option<PathBuf> {
        self.temp
            .as_ref()
            .map(|t| t.path().to_path_buf())
            .or_else(|| self.path.clone())
    }
}

/// Validate's state: one book, checked on its own and never remembered
/// (books to keep belong in the Library).
#[derive(Default)]
struct OneState {
    path: Option<PathBuf>,
    result: Option<BookResult>,
    job: Option<std::sync::mpsc::Receiver<BookResult>>,
    /// Report filter: 0 all, 1 errors, 2 warnings.
    filter: usize,
    /// Kinds opened to show every place.
    open: std::collections::HashSet<usize>,
    msg: Option<(Lamp, String)>,
    /// Several files or a folder were dropped: Validate takes one book, so it
    /// asks which way to go.
    many: Option<Vec<PathBuf>>,
}

/// Settings › Report a problem.
#[derive(Default)]
struct ReportState {
    note: String,
    /// The book's file name goes in the report too.
    with_name: bool,
    /// The last run's crash, when the screen was opened for it.
    crash: Option<String>,
    /// Gathered once, when the screen opens.
    facts: Option<diag::Facts>,
    book: Option<PathBuf>,
    copied: Option<Instant>,
}

/// A mode's name in a report (English, whatever the UI language); None for
/// Settings, where reports are made.
fn mode_name(m: Mode) -> Option<&'static str> {
    Some(match m {
        Mode::Library => "Library",
        Mode::Validate => "Validate",
        Mode::Repair => "Repair",
        Mode::Metadata => "Metadata",
        Mode::Optimize => "Optimize",
        Mode::EReader => "eReader",
        Mode::Archive => "Archive",
        Mode::Settings => return None,
    })
}

/// Optimize's state for the open book.
#[derive(Default)]
struct OptState {
    path: Option<PathBuf>,
    /// The book as validated before anything is done to it, and, for a book
    /// with errors and its core metadata, how many fixes Repair has for it.
    check: Option<BookResult>,
    fixable: Option<usize>,
    /// The preview: what the optimized book would be, or why there is none.
    done: Option<Result<optimize::Preview, optimize::Fail>>,
    /// The optimized book waiting for Save or Cancel, and the choice it was
    /// made with (Settings may change meanwhile).
    temp: Option<temp::TempBook>,
    opts: Option<epublift::Options>,
    /// Where Save put it, or why it could not.
    saved: Option<Result<PathBuf, String>>,
    job: Option<std::sync::mpsc::Receiver<OptJob>>,
    /// While the optimizer runs: its Stop, and how far its images are.
    stop: Option<epublift::Cancel>,
    progress: Option<std::sync::Arc<epublift::ImageProgress>>,
}

/// Optimize and eReader share a screen; this says which one is drawing.
#[derive(Clone, Copy, PartialEq)]
enum Lane {
    Optimize,
    EReader,
}

impl Lane {
    fn mode(self) -> Mode {
        match self {
            Lane::Optimize => Mode::Optimize,
            Lane::EReader => Mode::EReader,
        }
    }
}

enum OptJob {
    Checked(Box<BookResult>, Option<usize>),
    Done(Result<(optimize::Preview, temp::TempBook), optimize::Fail>),
}

/// Archive's state: one book into a `.eparc`, or one `.eparc` back.
struct ArcState {
    path: Option<PathBuf>,
    /// The way the start screen's Open looks (a file opened sets it).
    seg: archive::Dir,
    done: Option<Result<archive::Done, String>>,
    temp: Option<temp::TempBook>,
    saved: Option<Result<PathBuf, String>>,
    job: Option<std::sync::mpsc::Receiver<Result<(archive::Done, temp::TempBook), String>>>,
}

impl Default for ArcState {
    fn default() -> Self {
        ArcState {
            path: None,
            seg: archive::Dir::Archive,
            done: None,
            temp: None,
            saved: None,
            job: None,
        }
    }
}

enum RepJob {
    Planned(Result<repair::Plan, String>),
    Applied(Result<(repair::Done, Option<temp::TempBook>), String>),
}

/// A status lamp's colour.
#[derive(Clone, Copy)]
enum Lamp {
    Ok,
    Warn,
    Err,
}

#[derive(Default)]
struct Shared {
    results: Vec<Option<BookResult>>,
    done: usize,
    /// Books the running job looks at (all of them, or only what changed).
    tasks: usize,
    finished_at: Option<Instant>,
    /// The job checks every book from scratch (the Validate key).
    full: bool,
    /// What a library rescan found and checked.
    new: usize,
    changed: usize,
    moved: usize,
    removed: usize,
    /// New and changed books of the last rescan: shown with a mark, and the
    /// summary's filter.
    fresh: std::collections::HashSet<usize>,
    /// Results changed since the library was last saved.
    dirty: bool,
    /// Books being validated again, one by one.
    rechecking: std::collections::HashSet<usize>,
    /// Done marks waiting for their book's next result (a row being checked
    /// again, a book checked from scratch).
    marks: std::collections::HashMap<PathBuf, Vec<String>>,
    /// The job whose results these are: a job stopped for another may still
    /// finish the book it had, and that result is not this table's.
    job: u64,
    /// Books the background is still asking Repair about.
    asking: usize,
}

/// Each check of the library gets the next number (see `Shared::job`).
static JOB_IDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Shared {
    /// Put a fresh result in row `i`, keeping what was done to the book:
    /// the result's own record, the row's previous one (the same book), and
    /// any marks waiting for it.
    fn settle(&mut self, i: usize, mut r: BookResult) {
        let mut done = std::mem::take(&mut r.done);
        let old = self
            .results
            .get(i)
            .and_then(|o| o.as_ref())
            .filter(|o| o.path == r.path)
            .map(|o| o.done.clone())
            .unwrap_or_default();
        let waiting = self.marks.remove(&r.path).unwrap_or_default();
        for k in old.into_iter().chain(waiting) {
            if !done.contains(&k) {
                done.push(k);
            }
        }
        r.done = done;
        // The same bytes: what Repair can do for them still holds.
        if r.fixes.is_none()
            && !r.hash.is_empty()
            && let Some(Some(o)) = self.results.get(i)
            && o.hash == r.hash
        {
            r.fixes.clone_from(&o.fixes);
        }
        if let Some(slot) = self.results.get_mut(i) {
            *slot = Some(r);
        }
    }
}

/// What a row's context menu asked for.
#[derive(Clone, Copy, PartialEq)]
enum RowAct {
    Reveal,
    Revalidate,
    Report,
    Metadata,
    Repair,
    Optimize,
    EReader,
    Archive,
    Trash,
    /// Rename files / Edit metadata: the selection the row is in, or the row.
    Rename,
    EditMany,
}

/// What the last Move to Trash did, on the Library's status line.
enum BinNote {
    /// In the Trash; Undo puts it back with its record (what was done to it).
    Moved {
        t: trash::Trashed,
        record: Option<Box<BookResult>>,
        title: String,
        at: Instant,
    },
    /// Not moved, or not put back (the message's key, the system's reason).
    Failed(&'static str, String, Instant),
}

/// Repair all, on the Library's status line: asked, running, done.
enum Bat {
    /// The books it would repair, waiting for the user's OK.
    Ask(Vec<PathBuf>),
    Running {
        total: usize,
        /// Every fix, decisions taken by epubsana (else the safe ones).
        all: bool,
        root: PathBuf,
        got: Arc<Mutex<Vec<(PathBuf, batch::Repaired)>>>,
        run: batch::Run,
    },
    /// What it did; Undo puts the originals back.
    Done {
        all: bool,
        root: PathBuf,
        got: Vec<(PathBuf, batch::Repaired)>,
        /// Stopped before every book was done.
        stopped: bool,
    },
    /// Undo's outcome: books put back, and the first refusal.
    Undone(usize, Option<String>),
}

/// Organize by author: the authors read, the moves shown, then made.
enum Org {
    Reading {
        books: Vec<PathBuf>,
        got: Arc<Mutex<Vec<(usize, batch::Author)>>>,
        run: batch::Run,
    },
    Preview {
        books: Vec<(PathBuf, batch::Author)>,
        style: batch::Style,
        plan: batch::OrgPlan,
    },
    Moving(std::sync::mpsc::Receiver<batch::Applied>),
    Done {
        moves: Vec<batch::Move>,
        failed: Vec<(batch::Move, String)>,
    },
    Undone(usize, Option<String>),
}

struct Validate {
    folder: Option<PathBuf>,
    paths: Vec<PathBuf>,
    shared: Arc<Mutex<Shared>>,
    job: Option<engine::Job>,
    selected: Option<usize>,
    /// The rows ⌘-click and Shift-click chose (two or more: what Rename and
    /// Edit metadata take).
    chosen: std::collections::HashSet<PathBuf>,
    /// Counter tile used as a filter: 0 all, 1 ready, 2 needs metadata,
    /// 3 needs repair, 4 new or changed in the last rescan.
    show: usize,
    /// Sorted column and whether its natural order is reversed.
    sort: Option<(usize, bool)>,
    /// Title / file search.
    query: String,
    /// The books the table showed last, in its order (its filter, search and
    /// sort applied): what Metadata steps through.
    order: Vec<usize>,
    /// A folder (remembered, rescanned) rather than picked files.
    library: bool,
    /// Rules changed in a large library: every book waits for the user's OK.
    pending_rules: Option<Vec<library::Task>>,
}

struct Stats {
    started: Instant,
    first_frame: Option<f64>,
    frame_ms: Vec<f64>,
    bench_printed: bool,
}

struct App {
    mode: Mode,
    v: Validate,
    meta: Option<MetaForm>,
    meta_path: Option<PathBuf>,
    meta_err: Option<String>,
    cover_tex: Option<TextureHandle>,
    s: Prefs,
    /// What is on disk; `s` is written when it differs.
    saved: Prefs,
    api_key: String,
    i18n: Rc<I18n>,
    lang_open: bool,
    /// The unique-identifier list is open under its key.
    uid_open: Option<Rect>,
    /// The sort name was typed in: it no longer follows the first author.
    sort_edited: bool,
    /// "Fill gaps" is waiting for the catalogues (a worker thread).
    enrich_rx: Option<std::sync::mpsc::Receiver<engine::Filled>>,
    /// The book-language list is open under its key, and its filter text.
    blang_open: Option<Rect>,
    blang_filter: String,
    /// The Published calendar is open under its key; the month it shows and
    /// the year as typed in its header.
    date_open: Option<Rect>,
    cal_view: (i32, u32),
    cal_year: String,
    /// SPIKE_DATE_OPEN=1: open the calendar once (measurement).
    date_open_pending: bool,
    /// SPIKE_BLANG=<filter>: open the language list once with it (measurement).
    blang_open_pending: Option<String>,
    /// SPIKE_UID_OPEN=1: open the identifier list once (measurement).
    uid_open_pending: bool,
    /// The form as read from the book: a save writes only what differs.
    meta_orig: Option<MetaForm>,
    /// A cover picked with "Replace cover…", not yet saved, and its label.
    new_cover: Option<(Vec<u8>, String)>,
    /// The last save's outcome: (lamp, message).
    meta_msg: Option<(Lamp, String)>,
    pending_report: Option<usize>,
    /// SPIKE_TRASH=<i>: move the library's book i to the Trash once it is
    /// checked (measurement; use it on a copy).
    pending_trash: Option<usize>,
    /// SPIKE_BATCH=ask|repair|repair-all|organize|choose|rename|rename-go|
    /// edit|edit-preview|edit-save|edit-undo: once the library is checked, ask Repair
    /// all, run it, open Organize's preview, choose the first three rows, or
    /// run Rename / Edit metadata that far (measurement; use it on a copy).
    batch_hook: Option<String>,
    /// The step of Rename / Edit metadata SPIKE_BATCH still has to take.
    bulk_auto: Option<String>,
    /// The window had focus last frame: coming back rescans the library.
    was_focused: bool,
    /// Each one-book mode's open book as it was on disk when the mode read or
    /// wrote it (see [`App::reread_changed`]).
    stamps: std::collections::HashMap<&'static str, Stamp>,
    /// The mode of the last frame, and whether its book is still to be
    /// compared with the disk.
    last_mode: Mode,
    reread_due: bool,
    /// The book Repair will work on (from Validate, or Metadata's last save).
    repair_input: Option<PathBuf>,
    /// Repair: the open book, its fixes, the user's ticks and the outcome.
    rep: RepState,
    /// Settings shows About instead: 0 the page, 1 the license, 2 the
    /// third-party licenses.
    about: Option<u8>,
    /// Settings › Report a problem, while it is open.
    report: Option<ReportState>,
    /// Started with a SPIKE_ switch: settings are never saved.
    measuring: bool,
    /// Optimize: the open book, its check and the outcome.
    opt: OptState,
    optimize_input: Option<PathBuf>,
    /// eReader: the same screen as Optimize with its own state, swapped in
    /// while it draws (see `ereader_screen`).
    ere: OptState,
    ere_input: Option<PathBuf>,
    ere_pick: Option<PathBuf>,
    arc: ArcState,
    arc_input: Option<PathBuf>,
    arc_pick: Option<PathBuf>,
    /// SPIKE_ARCHIVE_RUN=1: archive or restore once opened (measurement).
    arc_auto: bool,
    /// Updates: the check or download running and what it found.
    upd: update_ui::UpdState,
    /// Which of the two the shared screen is drawing.
    lane: Lane,
    /// SPIKE_OPTIMIZE_RUN=1: optimize a valid book once checked (measurement).
    opt_auto: bool,
    opt_run_pending: bool,
    /// The Validate selection Repair, Metadata and Optimize last took.
    opt_pick: Option<PathBuf>,
    /// The Library's selection when Optimize last saved: while it is the
    /// same, the eReader key takes the saved book instead.
    opt_saved_sel: Option<PathBuf>,
    rep_pick: Option<PathBuf>,
    meta_pick: Option<PathBuf>,
    /// Books another mode just wrote (a repaired copy, a saved one): the
    /// Library shows their new state at once instead of at its next rescan.
    written: Vec<PathBuf>,
    /// What a mode just did to a book, for the Library's Done column:
    /// (the book, `repaired` / `optimized` / `metadata` / `kobo`).
    marks: Vec<(PathBuf, &'static str)>,
    /// Validate's one book, the book it opens next, and the Library
    /// selection it took last.
    one: OneState,
    one_input: Option<PathBuf>,
    one_pick: Option<PathBuf>,
    bin: Option<BinNote>,
    /// The Library's Repair all and Organize by author.
    bat: Option<Bat>,
    org: Option<Org>,
    /// The Library's Rename files and Edit metadata of N books.
    bulk: Option<Bulk>,
    /// What is wrong with that form, when Preview was pressed.
    bulk_msg: Option<&'static str>,
    /// The Library job under way was started with nothing selected, so it
    /// takes every book shown.
    bulk_all: bool,
    /// SPIKE_REPAIR_APPLY=1: apply the ticked fixes once they are listed
    /// (measurement).
    rep_auto_apply: bool,
    rep_apply_pending: bool,
    /// The book Metadata last saved: "Continue in Repair" opens it.
    meta_saved: Option<PathBuf>,
    /// The open book is the copy this session's Save made: later saves
    /// update it instead of making another.
    meta_is_copy: bool,
    /// Every such copy of this session: coming back to one updates it, too.
    meta_copies: std::collections::HashSet<PathBuf>,
    /// The books Previous and Next step through: Validate's table as it was
    /// when a book was opened from it (empty for a book opened by itself),
    /// and the open book's place in it. A copy Save made takes its
    /// original's place.
    meta_list: Vec<PathBuf>,
    meta_at: usize,
    /// The palette egui's own widgets (menus, text selection) were last set to
    /// (light/dark and body colour: the light themes differ only in colour).
    visuals_for: Option<(bool, engine::Rgba)>,
    grain: Option<(bool, TextureHandle)>,
    stats: Stats,
    bench: Option<PathBuf>,
    exit_after: bool,
    /// SPIKE_SHOT=<png>: screenshot once ready, then quit.
    shot: Option<PathBuf>,
    shot_state: u32,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, started: Instant) -> Self {
        // What an interrupted update left beside the app.
        std::thread::spawn(install::cleanup);
        let mut fonts = egui::FontDefinitions::default();
        for (name, bytes) in [
            ("inter", engine::FONT_REGULAR),
            ("inter-medium", engine::FONT_MEDIUM),
            ("inter-semibold", engine::FONT_SEMIBOLD),
        ] {
            fonts
                .font_data
                .insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
        }
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "inter".into());
        fonts.families.insert(
            egui::FontFamily::Name("medium".into()),
            vec!["inter-medium".into()],
        );
        fonts.families.insert(
            egui::FontFamily::Name("semibold".into()),
            vec!["inter-semibold".into()],
        );
        cc.egui_ctx.set_fonts(fonts);
        let s = Prefs::load();
        let code = std::env::var("SPIKE_LANG").unwrap_or_else(|_| lang_code(&s).to_string());
        let i18n = Rc::new(I18n::new(&code));
        // Glyphs Inter lacks (CJK titles, a Japanese UI) come from the system's
        // own fonts, found on demand; nothing extra is bundled.
        cc.egui_ctx.add_font_provider(Arc::new(
            egui_system_font_provider::SystemFontProvider::new().with_locale(Some(i18n.code)),
        ));
        let bench = std::env::var_os("SPIKE_BENCH").map(PathBuf::from);
        let mut app = App {
            mode: Mode::Library,
            v: Validate {
                folder: None,
                paths: vec![],
                shared: Arc::default(),
                job: None,
                selected: None,
                chosen: Default::default(),
                show: 0,
                sort: None,
                query: String::new(),
                order: vec![],
                library: false,
                pending_rules: None,
            },
            meta: None,
            meta_path: None,
            meta_err: None,
            cover_tex: None,
            saved: s.clone(),
            s,
            api_key: String::new(),
            i18n,
            // SPIKE_LANG_OPEN=1: the language list open (measurement).
            lang_open: std::env::var_os("SPIKE_LANG_OPEN").is_some(),
            uid_open: None,
            blang_open: None,
            enrich_rx: None,
            sort_edited: false,
            blang_filter: String::new(),
            date_open: None,
            cal_view: (2000, 1),
            cal_year: String::new(),
            date_open_pending: std::env::var_os("SPIKE_DATE_OPEN").is_some(),
            blang_open_pending: std::env::var("SPIKE_BLANG").ok(),
            uid_open_pending: std::env::var_os("SPIKE_UID_OPEN").is_some(),
            meta_orig: None,
            new_cover: None,
            meta_msg: None,
            pending_report: None,
            pending_trash: None,
            batch_hook: None,
            bulk_auto: None,
            was_focused: true,
            stamps: Default::default(),
            last_mode: Mode::Library,
            reread_due: false,
            repair_input: None,
            rep: RepState::default(),
            written: Vec::new(),
            marks: Vec::new(),
            one: OneState::default(),
            one_input: None,
            one_pick: None,
            bin: None,
            bat: None,
            org: None,
            bulk: None,
            bulk_msg: None,
            bulk_all: false,
            about: None,
            report: None,
            rep_pick: None,
            opt: OptState::default(),
            optimize_input: None,
            ere: OptState::default(),
            ere_input: None,
            ere_pick: None,
            arc: ArcState::default(),
            arc_input: None,
            arc_pick: None,
            arc_auto: std::env::var_os("SPIKE_ARCHIVE_RUN").is_some(),
            upd: Default::default(),
            lane: Lane::Optimize,
            opt_auto: std::env::var_os("SPIKE_OPTIMIZE_RUN").is_some(),
            opt_run_pending: false,
            opt_pick: None,
            opt_saved_sel: None,
            meta_pick: None,
            measuring: std::env::vars_os().any(|(k, _)| k.to_string_lossy().starts_with("SPIKE_")),
            rep_auto_apply: std::env::var_os("SPIKE_REPAIR_APPLY").is_some(),
            rep_apply_pending: false,
            meta_saved: None,
            meta_is_copy: false,
            meta_copies: Default::default(),
            meta_list: vec![],
            meta_at: 0,
            visuals_for: None,
            grain: None,
            stats: Stats {
                started,
                first_frame: None,
                frame_ms: vec![],
                bench_printed: false,
            },
            bench: bench.clone(),
            exit_after: std::env::var_os("SPIKE_EXIT").is_some(),
            shot: std::env::var_os("SPIKE_SHOT").map(PathBuf::from),
            shot_state: 0,
        };
        if let Some(dir) = bench {
            app.v.paths = engine::scan(&dir);
            app.v.folder = Some(dir);
            app.reset_results();
            app.start(&cc.egui_ctx);
        } else if !app.s.last_folder.is_empty() {
            // Where the user left off: the last folder and its results.
            let dir = PathBuf::from(&app.s.last_folder);
            if dir.is_dir() {
                app.open_library(dir, &cc.egui_ctx, None);
            }
        }
        match std::env::var("SPIKE_THEME").as_deref() {
            Ok("light") => app.s.theme = 1,
            Ok("dark") => app.s.theme = 2,
            Ok("rosegold") => app.s.theme = 3,
            Ok("gold") => app.s.theme = 4,
            _ => {}
        }
        if let Ok(i) = std::env::var("SPIKE_SELECT")
            && let Ok(i) = i.parse()
        {
            app.v.selected = Some(i);
        }
        if let Some(m) = std::env::var_os("SPIKE_META") {
            app.open_meta(PathBuf::from(m));
        }
        // SPIKE_SAVE_TITLE=<text>[|<text>…]: set the title and save, once per
        // text (measurement).
        if let Ok(ts) = std::env::var("SPIKE_SAVE_TITLE") {
            for t in ts.split('|') {
                if let Some(m) = app.meta.as_mut() {
                    m.title = t.to_string();
                    let i = app.i18n.clone();
                    app.save_meta(&i);
                    if let Some((_, msg)) = &app.meta_msg {
                        eprintln!("save: {msg}");
                    }
                }
            }
        }
        // SPIKE_REPORT=<i>: open the Library's book i in Validate once the
        // Library is checked; SPIKE_OPEN_ALL=1 opens every kind in its report.
        app.batch_hook = std::env::var("SPIKE_BATCH").ok();
        app.pending_trash = std::env::var("SPIKE_TRASH")
            .ok()
            .and_then(|v| v.parse().ok());
        app.pending_report = std::env::var("SPIKE_REPORT")
            .ok()
            .and_then(|v| v.parse().ok());
        // SPIKE_SHOW=<tile>, SPIKE_SORT=<col>[r], SPIKE_QUERY=<text>: table state.
        if let Ok(v) = std::env::var("SPIKE_SHOW")
            && let Ok(v) = v.parse()
        {
            app.v.show = v;
        }
        if let Ok(v) = std::env::var("SPIKE_SORT")
            && let Ok(c) = v.trim_end_matches('r').parse()
        {
            app.v.sort = Some((c, v.ends_with('r')));
        }
        if let Ok(v) = std::env::var("SPIKE_QUERY") {
            app.v.query = v;
        }
        app.saved = app.s.clone();
        // SPIKE_LIBRARY=<dir>: open that folder in Validate instead of the
        // last one; not remembered (measurement).
        if let Some(d) = std::env::var_os("SPIKE_LIBRARY") {
            let keep = app.s.last_folder.clone();
            app.open_library(PathBuf::from(d), &cc.egui_ctx, None);
            app.s.last_folder = keep;
        }
        // Previews a quit left behind (see `temp::sweep_stale`).
        let swept = temp::sweep_stale();
        if swept > 0 {
            eprintln!("previews left by earlier runs, deleted: {swept}");
        }
        // The last run ended in a crash: offer to report it, once.
        // SPIKE_PROBLEM=1|crash: Settings opens on the report (measurement).
        let crash = match std::env::var("SPIKE_PROBLEM").as_deref() {
            Ok("crash") => Some(
                "ePubLift 0.8.0 panicked in thread main: example\nat src/main.rs:1\nmode: Optimize\n"
                    .to_string(),
            ),
            Ok(_) => None,
            Err(_) => diag::take_crash(),
        };
        if crash.is_some() || std::env::var_os("SPIKE_PROBLEM").is_some() {
            app.report = Some(ReportState {
                crash,
                ..Default::default()
            });
        }
        // SPIKE_ABOUT=0|1|2: Settings opens on About, its license or its
        // third-party licenses (measurement).
        app.about = std::env::var("SPIKE_ABOUT")
            .ok()
            .and_then(|v| v.parse().ok());
        // SPIKE_EREADER=<book>: open eReader on it (measurement).
        if let Some(b) = std::env::var_os("SPIKE_EREADER") {
            app.ere_input = Some(PathBuf::from(b));
        }
        // SPIKE_ARCHIVE_SEG=restore: Archive's start screen set to Restore.
        if std::env::var("SPIKE_ARCHIVE_SEG").as_deref() == Ok("restore") {
            app.arc.seg = archive::Dir::Restore;
        }
        // SPIKE_ARCHIVE=<book or .eparc>: open Archive on it (measurement).
        if let Some(b) = std::env::var_os("SPIKE_ARCHIVE") {
            app.arc_input = Some(PathBuf::from(b));
        }
        // SPIKE_OPTIMIZE=<book>: open Optimize on it (measurement).
        if let Some(b) = std::env::var_os("SPIKE_OPTIMIZE") {
            app.optimize_input = Some(PathBuf::from(b));
        }
        // SPIKE_REPAIR=<book>: open Repair on it (measurement).
        if let Some(b) = std::env::var_os("SPIKE_REPAIR") {
            app.repair_input = Some(PathBuf::from(b));
        }
        // SPIKE_META_AT=<i>[,<steps>]: open SPIKE_LIBRARY's book i in Metadata,
        // then step (measurement).
        if let Ok(v) = std::env::var("SPIKE_META_AT") {
            let mut n = v.split(',').map(|x| x.parse::<usize>().unwrap_or(0));
            if let Some(b) = n.next().and_then(|i| app.v.paths.get(i).cloned()) {
                app.open_meta_listed(b);
                for _ in 0..n.next().unwrap_or(0) {
                    app.step_meta(1);
                }
            }
        }
        // SPIKE_META_EMPTY=1: empty the series and the publisher (measurement).
        if std::env::var_os("SPIKE_META_EMPTY").is_some()
            && let Some(m) = app.meta.as_mut()
        {
            m.series.clear();
            m.series_pos.clear();
            m.publisher.clear();
        }
        app.mode = match std::env::var("SPIKE_MODE").as_deref() {
            Ok("metadata") => Mode::Metadata,
            Ok("settings") => Mode::Settings,
            Ok("repair") => Mode::Repair,
            Ok("optimize") => Mode::Optimize,
            Ok("ereader") => Mode::EReader,
            Ok("archive") => Mode::Archive,
            Ok("validate") => Mode::Validate,
            _ if app.report.is_some() => Mode::Settings,
            _ => Mode::Library,
        };
        app
    }

    fn load_folder(&mut self, dir: PathBuf, ctx: &egui::Context) {
        self.open_library(dir, ctx, None);
    }

    /// Open `dir` as the library: scan it, keep every recorded result that
    /// still holds, and check only what is new or changed. `memory` is the
    /// table as it is (a rescan); else the record on disk is read.
    fn open_library(&mut self, dir: PathBuf, ctx: &egui::Context, memory: Option<Vec<BookResult>>) {
        let scanned = engine::scan(&dir);
        let profile = engine::PROFILES[self.s.profile].map(str::to_string);
        let (recorded, reuse, had) = match memory {
            Some(m) => (m, true, true),
            None => match library::load(&dir) {
                Some(c) => {
                    // A record from before languages were kept is checked
                    // again (once), so the Lang column is filled.
                    let ok = c.epubveri == engine::EPUBVERI_VERSION
                        && c.profile == profile
                        && c.books.iter().all(|b| b.language.is_some());
                    (c.books, ok, true)
                }
                None => (vec![], true, false),
            },
        };
        // The old results stay on screen even when the rules changed: the
        // books are then checked again (or wait for the user's OK).
        let plan = library::plan(scanned, &recorded, true);
        let keep_sel = self.v.selected.and_then(|i| self.v.paths.get(i).cloned());
        if let Some(j) = self.v.job.take() {
            j.cancel();
        }
        self.v.library = true;
        self.v.folder = Some(dir.clone());
        self.v.paths = plan.paths;
        self.v.order.clear();
        self.v.selected = keep_sel.and_then(|p| self.v.paths.iter().position(|x| *x == p));
        let present: std::collections::HashSet<&PathBuf> = self.v.paths.iter().collect();
        self.v.chosen.retain(|p| present.contains(p));
        *self.v.shared.lock().unwrap() = Shared {
            results: plan.results,
            ..Default::default()
        };
        self.s.last_folder = dir.display().to_string();
        self.v.pending_rules = None;
        if reuse {
            self.run_tasks(plan.tasks, false, plan.removed, ctx);
        } else {
            let all: Vec<library::Task> = self
                .v
                .paths
                .iter()
                .enumerate()
                .map(|(i, p)| library::Task {
                    index: i,
                    path: p.clone(),
                    prior: None,
                    known: true,
                })
                .collect();
            if had && all.len() > RECHECK_ASK {
                self.v.pending_rules = Some(all);
            } else {
                self.run_tasks(all, true, plan.removed, ctx);
            }
        }
    }

    /// The library's results as they are, `skip` left out: the memory a
    /// rescan starts from.
    fn memory(&self, skip: Option<&std::path::Path>) -> Vec<BookResult> {
        self.v
            .shared
            .lock()
            .unwrap()
            .results
            .iter()
            .flatten()
            .filter(|r| Some(r.path.as_path()) != skip)
            .cloned()
            .collect()
    }

    /// Move the Library's book `i` to the Trash; the row below it (or above,
    /// at the end) is selected next, so duplicates go one key at a time.
    fn trash_book(&mut self, i: usize, ctx: &egui::Context) {
        if self.lib_busy() {
            return;
        }
        let (Some(path), Some(dir)) = (self.v.paths.get(i).cloned(), self.v.folder.clone()) else {
            return;
        };
        let record = self
            .v
            .shared
            .lock()
            .unwrap()
            .results
            .get(i)
            .cloned()
            .flatten();
        let title = record
            .as_ref()
            .map(|r| r.title.clone())
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| {
                path.file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            });
        match trash::to_trash(&path) {
            Ok(t) => {
                let pos = self.v.order.iter().position(|&x| x == i);
                let next = pos.and_then(|k| {
                    self.v
                        .order
                        .get(k + 1)
                        .or_else(|| k.checked_sub(1).and_then(|k| self.v.order.get(k)))
                });
                self.v.selected = next.copied();
                let memory = self.memory(Some(&path));
                self.open_library(dir, ctx, Some(memory));
                self.bin = Some(BinNote::Moved {
                    t,
                    record: record.map(Box::new),
                    title,
                    at: Instant::now(),
                });
            }
            Err(e) => self.bin = Some(BinNote::Failed("trash-failed", e, Instant::now())),
        }
    }

    /// Undo the last Move to Trash: the book comes back with its record.
    fn undo_trash(&mut self, ctx: &egui::Context) {
        let Some(BinNote::Moved { t, record, .. }) = self.bin.take() else {
            return;
        };
        let Some(dir) = self.v.folder.clone() else {
            return;
        };
        match trash::put_back(&t) {
            Ok(()) => {
                let mut memory = self.memory(None);
                memory.extend(record.map(|r| *r));
                self.open_library(dir, ctx, Some(memory));
                self.v.selected = self.v.paths.iter().position(|p| *p == t.original);
            }
            Err(e) => self.bin = Some(BinNote::Failed("put-back-failed", e, Instant::now())),
        }
    }

    /// A Library job of its own (Repair all, Organize) is under way: the
    /// table must not change under it.
    fn lib_busy(&self) -> bool {
        matches!(self.bat, Some(Bat::Running { .. }))
            || matches!(self.org, Some(Org::Reading { .. } | Org::Moving(_)))
            || self.bulk_busy()
    }

    /// Repair `books` with the fixes that need no decision, on the worker
    /// threads; each original is kept in the library's backup folder.
    fn bat_start(&mut self, books: Vec<PathBuf>, all: bool, ctx: &egui::Context) {
        let Some(dir) = self.v.folder.clone() else {
            return;
        };
        let root = batch::backup_root(&dir);
        let got = Arc::new(Mutex::new(Vec::new()));
        let (g, c, lib, r) = (got.clone(), ctx.clone(), dir.clone(), root.clone());
        let total = books.len();
        let run = batch::run(
            books,
            self.s.cores,
            move |b: &PathBuf| (b.clone(), batch::repair_in_place(b, &lib, &r, all)),
            move |_, out| {
                g.lock().unwrap().push(out);
                c.request_repaint();
            },
        );
        self.bat = Some(Bat::Running {
            total,
            all,
            root,
            got,
            run,
        });
    }

    /// A finished Repair all: its books are marked and checked again.
    fn bat_poll(&mut self, ctx: &egui::Context) {
        let Some(Bat::Running { run, .. }) = &self.bat else {
            return;
        };
        if !run.ended() {
            return;
        }
        let Some(Bat::Running {
            total,
            all,
            root,
            got,
            ..
        }) = self.bat.take()
        else {
            return;
        };
        let got = std::mem::take(&mut *got.lock().unwrap());
        for (p, r) in &got {
            if matches!(r, batch::Repaired::Done { .. }) {
                self.marks.push((p.clone(), "repaired"));
            }
        }
        self.apply_marks();
        self.bat = Some(Bat::Done {
            all,
            root,
            stopped: got.len() < total,
            got,
        });
        self.rescan(ctx);
    }

    /// Undo Repair all: every original comes back; the books are checked
    /// again and lose their Repaired mark.
    fn bat_undo(&mut self, ctx: &egui::Context) {
        let Some(Bat::Done { root, got, .. }) = self.bat.take() else {
            return;
        };
        let mut back = Vec::new();
        let mut err = None;
        for (p, r) in &got {
            if let batch::Repaired::Done { backup, .. } = r {
                match batch::put_back(p, backup, &root) {
                    Ok(()) => back.push(p.clone()),
                    Err(e) => {
                        err.get_or_insert(e);
                    }
                }
            }
        }
        {
            let mut sh = self.v.shared.lock().unwrap();
            for r in sh.results.iter_mut().flatten() {
                if back.contains(&r.path) {
                    r.done.retain(|k| k != "repaired");
                }
            }
            sh.dirty = true;
        }
        self.bat = Some(Bat::Undone(back.len(), err));
        self.rescan(ctx);
    }

    /// Rescan the library from the table as it is (only what changed is
    /// checked).
    fn rescan(&mut self, ctx: &egui::Context) {
        if let Some(dir) = self.v.folder.clone() {
            let memory = self.memory(None);
            self.open_library(dir, ctx, Some(memory));
        }
    }

    /// Organize by author: read every book's first author (worker threads).
    fn org_start(&mut self, ctx: &egui::Context) {
        let books = self.v.paths.clone();
        let got = Arc::new(Mutex::new(Vec::new()));
        let (g, c) = (got.clone(), ctx.clone());
        let run = batch::run(
            books.clone(),
            self.s.cores,
            |b: &PathBuf| batch::first_author(b),
            move |i, a| {
                g.lock().unwrap().push((i, a));
                c.request_repaint();
            },
        );
        self.org = Some(Org::Reading { books, got, run });
    }

    fn org_poll(&mut self, ctx: &egui::Context) {
        match &self.org {
            Some(Org::Reading { run, .. }) if run.ended() => {
                let Some(Org::Reading { books, got, run }) = self.org.take() else {
                    return;
                };
                let got = std::mem::take(&mut *got.lock().unwrap());
                // Stopped: nothing to show.
                if got.len() < books.len() {
                    drop(run);
                    return;
                }
                let mut authors = vec![None; books.len()];
                for (i, a) in got {
                    authors[i] = a;
                }
                let books: Vec<_> = books.into_iter().zip(authors).collect();
                let style = self.org_style();
                let Some(dir) = self.v.folder.clone() else {
                    return;
                };
                let plan = batch::plan(&dir, &books, style);
                self.org = Some(Org::Preview { books, style, plan });
            }
            Some(Org::Moving(rx)) => {
                let Ok((moves, failed)) = rx.try_recv() else {
                    return;
                };
                self.org_moved(&moves, false, ctx);
                self.org = Some(Org::Done { moves, failed });
            }
            _ => {}
        }
    }

    fn org_style(&self) -> batch::Style {
        if self.s.organize_sort {
            batch::Style::Sort
        } else {
            batch::Style::Name
        }
    }

    /// Make the moves shown, in the background.
    fn org_apply(&mut self) {
        let (Some(Org::Preview { plan, .. }), Some(dir)) = (self.org.take(), self.v.folder.clone())
        else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(batch::apply(&dir, &plan.moves));
        });
        self.org = Some(Org::Moving(rx));
    }

    /// The table follows books that moved (`back`: Undo's way): each record
    /// keeps its result under the new path, so nothing is checked again.
    fn org_moved(&mut self, moves: &[batch::Move], back: bool, ctx: &egui::Context) {
        let pairs: Vec<(PathBuf, PathBuf)> = moves
            .iter()
            .map(|m| {
                if back {
                    (m.to.clone(), m.from.clone())
                } else {
                    (m.from.clone(), m.to.clone())
                }
            })
            .collect();
        let map: std::collections::HashMap<&PathBuf, &PathBuf> =
            pairs.iter().map(|(a, b)| (a, b)).collect();
        {
            let mut sh = self.v.shared.lock().unwrap();
            for r in sh.results.iter_mut().flatten() {
                if let Some(to) = map.get(&r.path) {
                    r.path = (*to).clone();
                }
            }
            sh.dirty = true;
        }
        for (a, b) in &pairs {
            if self.v.chosen.remove(a) {
                self.v.chosen.insert(b.clone());
            }
            self.repath(a, b);
        }
        self.rescan(ctx);
    }

    fn org_undo(&mut self, ctx: &egui::Context) {
        let (Some(Org::Done { moves, .. }), Some(dir)) = (self.org.take(), self.v.folder.clone())
        else {
            return;
        };
        let (n, errors) = batch::undo(&dir, &moves);
        // Only the books that went back follow (a refused one stays moved).
        let back: Vec<batch::Move> = moves.into_iter().filter(|m| m.from.exists()).collect();
        self.org_moved(&back, true, ctx);
        self.org = Some(Org::Undone(n, errors.into_iter().next()));
    }

    fn reset_results(&mut self) {
        if let Some(j) = self.v.job.take() {
            j.cancel();
        }
        *self.v.shared.lock().unwrap() = Shared {
            results: vec![None; self.v.paths.len()],
            ..Default::default()
        };
        self.v.selected = None;
        self.v.order.clear();
    }

    /// Check every book from scratch (the Check all key); what was done to
    /// each book is kept.
    fn start(&mut self, ctx: &egui::Context) {
        let marks: std::collections::HashMap<PathBuf, Vec<String>> = self
            .v
            .shared
            .lock()
            .unwrap()
            .results
            .iter()
            .flatten()
            .filter(|r| !r.done.is_empty())
            .map(|r| (r.path.clone(), r.done.clone()))
            .collect();
        self.reset_results();
        self.v.shared.lock().unwrap().marks = marks;
        let all: Vec<library::Task> = self
            .v
            .paths
            .iter()
            .enumerate()
            .map(|(i, p)| library::Task {
                index: i,
                path: p.clone(),
                prior: None,
                known: true,
            })
            .collect();
        self.run_tasks(all, true, 0, ctx);
    }

    /// Run `tasks` in the background; results land in the table as they come.
    fn run_tasks(
        &mut self,
        tasks: Vec<library::Task>,
        full: bool,
        removed: usize,
        ctx: &egui::Context,
    ) {
        if let Some(j) = self.v.job.take() {
            j.cancel();
        }
        let total = tasks.len();
        let job = JOB_IDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        {
            let mut s = self.v.shared.lock().unwrap();
            s.job = job;
            s.asking = 0;
            s.done = 0;
            s.tasks = total;
            s.full = full;
            s.new = 0;
            s.changed = 0;
            s.moved = 0;
            s.removed = removed;
            s.fresh.clear();
            s.dirty |= removed > 0;
            s.finished_at = (total == 0).then(Instant::now);
        }
        if total == 0 {
            self.v.job = Some(engine::Job::new(Default::default()));
            return;
        }
        let shared = self.v.shared.clone();
        let ctx = ctx.clone();
        self.v.job = Some(library::run(
            tasks,
            self.s.cores,
            engine::PROFILES[self.s.profile],
            move |r, origin| {
                let mut s = shared.lock().unwrap();
                if s.job != job {
                    return;
                }
                let i = r.index;
                s.settle(i, r);
                match origin {
                    library::Origin::New => {
                        s.new += 1;
                        s.fresh.insert(i);
                    }
                    library::Origin::Changed => {
                        s.changed += 1;
                        if !s.full {
                            s.fresh.insert(i);
                        }
                    }
                    library::Origin::Moved => s.moved += 1,
                    library::Origin::Same => {}
                }
                s.dirty = true;
                s.done += 1;
                if s.done == total {
                    s.finished_at = Some(Instant::now());
                }
                drop(s);
                ctx.request_repaint();
            },
        ));
    }

    /// Once the books are checked, ask Repair in the background what it can
    /// do for those with problems, on half the cores: a book it has no fix
    /// for is not offered Repair. Asked once per book and epubsana version.
    fn ask_repair(&mut self, ctx: &egui::Context) {
        if !self.v.library || self.lib_busy() {
            return;
        }
        let mut s = self.v.shared.lock().unwrap();
        // (A check stopped half-way has no end: what it found is asked about.)
        if s.asking > 0
            || (s.finished_at.is_none() && self.v.job.is_some())
            || !s.rechecking.is_empty()
        {
            return;
        }
        let todo: Vec<(usize, PathBuf, String)> = s
            .results
            .iter()
            .enumerate()
            .filter_map(|(i, r)| Some((i, r.as_ref()?)))
            .filter(|(_, r)| next_step(r) == Some(Mode::Repair) && r.fixes_known().is_none())
            .map(|(i, r)| (i, r.path.clone(), r.hash.clone()))
            .collect();
        if todo.is_empty() {
            return;
        }
        s.asking = todo.len();
        let job = s.job;
        drop(s);
        let workers = (self.s.cores / 2).clamp(1, todo.len());
        let todo = Arc::new(Mutex::new(todo.into_iter()));
        for _ in 0..workers {
            let (todo, shared, ctx) = (todo.clone(), self.v.shared.clone(), ctx.clone());
            std::thread::spawn(move || {
                loop {
                    // Another check of the library: its own asking follows.
                    if shared.lock().unwrap().job != job {
                        return;
                    }
                    let Some((i, path, hash)) = todo.lock().unwrap().next() else {
                        return;
                    };
                    // A book Repair cannot even open has no fix either.
                    let n = repair::plan(&path).map_or(0, |p| p.fixes.len());
                    let mut s = shared.lock().unwrap();
                    if s.job != job {
                        return;
                    }
                    if let Some(Some(r)) = s.results.get_mut(i)
                        && r.path == path
                        && r.hash == hash
                    {
                        r.fixes = Some((epubsana::VERSION.to_string(), n));
                    }
                    s.asking -= 1;
                    // Saved once, when all have answered.
                    s.dirty |= s.asking == 0;
                    drop(s);
                    ctx.request_repaint();
                }
            });
        }
    }

    /// Keep the library's results on disk (in the background), once a job
    /// is done and something changed.
    fn save_library(&mut self) {
        // Nor the library record: a measurement leaves the user's data alone.
        if !self.v.library || self.bench.is_some() || self.measuring {
            return;
        }
        let Some(folder) = self.v.folder.clone() else {
            return;
        };
        let mut s = self.v.shared.lock().unwrap();
        if !s.dirty || s.finished_at.is_none() || !s.rechecking.is_empty() {
            return;
        }
        s.dirty = false;
        let books: Vec<BookResult> = s.results.iter().flatten().cloned().collect();
        drop(s);
        let cache = library::Cache {
            folder,
            epubveri: engine::EPUBVERI_VERSION.to_string(),
            profile: engine::PROFILES[self.s.profile].map(str::to_string),
            books,
        };
        let save = move || {
            if let Err(e) = library::save(&cache) {
                eprintln!("library not saved: {e}");
            }
        };
        // Measurement runs quit right after: save before that.
        if self.exit_after {
            save();
        } else {
            std::thread::spawn(save);
        }
    }

    fn palette(&self, ctx: &egui::Context) -> Palette {
        let system_dark = ctx
            .system_theme()
            .map(|t| t == egui::Theme::Dark)
            .unwrap_or(true);
        Palette::for_theme(self.s.theme, system_dark)
    }

    fn open_meta(&mut self, path: PathBuf) {
        self.blang_open = None;
        self.uid_open = None;
        self.date_open = None;
        // A lookup still running was for the book that was open.
        self.enrich_rx = None;
        self.sort_edited = false;
        match engine::read_form(&path) {
            Ok(f) => {
                self.meta_orig = Some(f.clone());
                self.meta = Some(f);
                self.meta_err = None;
            }
            Err(e) => {
                self.meta = None;
                self.meta_err = Some(e);
            }
        }
        self.cover_tex = None;
        self.new_cover = None;
        self.meta_msg = None;
        self.meta_saved = None;
        self.meta_is_copy = self.meta_copies.contains(&path);
        self.stamp(Mode::Metadata, &path);
        self.meta_path = Some(path);
    }

    /// Note how `path`, the book `m` has open, is on disk now.
    fn stamp(&mut self, m: Mode, path: &std::path::Path) {
        let Some(k) = mode_name(m) else {
            return;
        };
        match stamp_of(path) {
            Some(s) => self.stamps.insert(k, s),
            None => self.stamps.remove(k),
        };
    }

    /// A one-book mode opens its book again when the file changed since:
    /// another mode, Repair all or another program wrote over it. Looked at
    /// when the mode is entered and when the window gets the focus back, so a
    /// page never shows, nor a preview saves, what the book was before.
    fn reread_changed(&mut self, focus_back: bool) {
        self.reread_due |= focus_back || self.mode != self.last_mode;
        self.last_mode = self.mode;
        if !self.reread_due {
            return;
        }
        let m = self.mode;
        let (path, busy) = match m {
            Mode::Metadata => (&self.meta_path, false),
            Mode::Validate => (&self.one.path, self.one.job.is_some()),
            Mode::Repair => (&self.rep.path, self.rep.job.is_some()),
            Mode::Optimize => (&self.opt.path, self.opt.job.is_some()),
            Mode::EReader => (&self.ere.path, self.ere.job.is_some()),
            Mode::Archive => (&self.arc.path, self.arc.job.is_some()),
            Mode::Library | Mode::Settings => (&None, false),
        };
        if busy {
            return; // once its work on the old file ends
        }
        self.reread_due = false;
        let (Some(path), Some(k)) = (path.clone(), mode_name(m)) else {
            return;
        };
        if !changed_since(self.stamps.get(k), stamp_of(&path).as_ref()) {
            return;
        }
        match m {
            Mode::Metadata if self.meta_dirty() => {
                // The edits stay: Save writes only them, into the book as it
                // is now. What the form may offer follows the new file.
                if let Ok(f) = engine::read_form(&path) {
                    for m in [&mut self.meta, &mut self.meta_orig].into_iter().flatten() {
                        m.epub_version.clone_from(&f.epub_version);
                        m.size = f.size;
                    }
                }
                self.stamp(m, &path);
            }
            Mode::Metadata => self.open_meta(path),
            // A book just chosen for the mode goes first.
            Mode::Validate => _ = self.one_input.get_or_insert(path),
            Mode::Repair => _ = self.repair_input.get_or_insert(path),
            Mode::Optimize => _ = self.optimize_input.get_or_insert(path),
            Mode::EReader => _ = self.ere_input.get_or_insert(path),
            Mode::Archive => _ = self.arc_input.get_or_insert(path),
            Mode::Library | Mode::Settings => {}
        }
    }

    /// Whether opening `path` would lose edits not saved yet. They stay, and
    /// the form says why it did not move.
    fn holds_edits(&mut self, path: &std::path::Path) -> bool {
        let held = self.meta_dirty();
        if held && self.meta_path.as_deref() != Some(path) {
            self.meta_msg = Some((Lamp::Warn, self.i18n.t("step-unsaved")));
        }
        held
    }

    /// Open a book by itself (Open book…, a drop): no list to step through.
    fn open_meta_alone(&mut self, path: PathBuf) {
        if self.holds_edits(&path) {
            return;
        }
        self.meta_list.clear();
        self.open_meta(path);
    }

    /// Open a book from Validate's table, and keep the table as the list
    /// Previous and Next step through.
    fn open_meta_listed(&mut self, path: PathBuf) {
        if self.holds_edits(&path) {
            return;
        }
        let shown: Vec<PathBuf> = self
            .v
            .order
            .iter()
            .filter_map(|&i| self.v.paths.get(i).cloned())
            .collect();
        // A selection the filter hides: the whole library.
        let list = if shown.contains(&path) {
            shown
        } else {
            self.v.paths.clone()
        };
        match list.iter().position(|p| *p == path) {
            Some(at) => {
                self.meta_at = at;
                self.meta_list = list;
            }
            None => self.meta_list.clear(),
        }
        self.meta_pick = Some(path.clone());
        self.open_meta(path);
    }

    /// Previous (-1) or next (1) book of the list. Edits not saved yet stay:
    /// the form says so and does not move.
    fn step_meta(&mut self, d: isize) {
        let Some((at, path)) = self
            .meta_at
            .checked_add_signed(d)
            .and_then(|at| Some((at, self.meta_list.get(at)?.clone())))
        else {
            return;
        };
        if self.holds_edits(&path) {
            return;
        }
        self.meta_at = at;
        // Validate follows, so going back there shows this book.
        if let Some(sel) = self.v.paths.iter().position(|p| *p == path) {
            self.v.selected = Some(sel);
        }
        self.meta_pick = Some(path.clone());
        self.open_meta(path);
    }

    /// The Metadata form holds edits not saved yet (a field or a new cover).
    fn meta_dirty(&self) -> bool {
        if self.new_cover.is_some() {
            return true;
        }
        match (&self.meta_orig, &self.meta) {
            (Some(o), Some(n)) => engine::update_from(o, n).map_or(true, |u| !u.is_empty()),
            _ => false,
        }
    }

    /// Save the edited metadata (see `engine::save_form`). Keeping the
    /// original, the first save writes `<stem>_meta.epub` and the form moves
    /// to it, so later saves update that copy; overwriting, every save
    /// replaces the open book. Either way the form is read back afterwards.
    fn save_meta(&mut self, i: &I18n) {
        let (Some(path), Some(orig), Some(now)) = (&self.meta_path, &self.meta_orig, &self.meta)
        else {
            return;
        };
        let out_dir = (self.s.save_to == 1 && !self.s.out_dir.is_empty())
            .then(|| PathBuf::from(&self.s.out_dir));
        let to = if self.s.meta_save == 1 || self.meta_is_copy {
            engine::SaveTo::Replace
        } else {
            engine::SaveTo::Copy(self.s.naming(), out_dir.as_deref())
        };
        let cover = self.new_cover.as_ref().map(|(b, _)| b.as_slice());
        let path = path.clone();
        let over = self.s.meta_save == 1;
        let msg = match engine::save_form(&path, orig, now, cover, to) {
            Ok(mut saved) => {
                if over {
                    saved.path = self.rename_over(&saved.path);
                }
                let file = saved
                    .path
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                // Saved; amber when the book still has errors to repair.
                let lamp = if saved.errors_after == 0 {
                    Lamp::Ok
                } else {
                    Lamp::Warn
                };
                let key = if to == engine::SaveTo::Replace {
                    "save-updated"
                } else {
                    "save-done"
                };
                if matches!(to, engine::SaveTo::Copy(..)) {
                    self.meta_copies.insert(saved.path.clone());
                    if let Some(p) = self.meta_list.get_mut(self.meta_at) {
                        *p = saved.path.clone();
                    }
                }
                self.written.push(saved.path.clone());
                self.marks.push((saved.path.clone(), "metadata"));
                self.open_meta(saved.path.clone());
                self.meta_saved = Some(saved.path);
                (lamp, i.ta(key, &[("file", Arg::S(&file))]))
            }
            Err(engine::SaveError::Nothing) => {
                // No edit, but the file may still want its new name.
                let named = if over {
                    self.rename_over(&path)
                } else {
                    path.clone()
                };
                if named == path {
                    (Lamp::Warn, i.t("save-nothing"))
                } else {
                    let file = named
                        .file_name()
                        .map(|f| f.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    self.written.push(named);
                    (Lamp::Ok, i.ta("save-renamed", &[("file", Arg::S(&file))]))
                }
            }
            Err(engine::SaveError::Required(k)) => (
                Lamp::Err,
                i.ta("save-required", &[("field", Arg::S(&i.t(k)))]),
            ),
            Err(engine::SaveError::IsbnIsIdentifier) => (Lamp::Err, i.t("save-isbn-uid")),
            Err(engine::SaveError::BadIsbn(None)) => (Lamp::Err, i.t("save-bad-isbn")),
            Err(engine::SaveError::BadIsbn(Some(d))) => (
                Lamp::Err,
                i.ta("save-isbn-digit", &[("digit", Arg::S(&d.to_string()))]),
            ),
            Err(engine::SaveError::BadSeries) => (Lamp::Err, i.t("save-bad-series")),
            Err(engine::SaveError::BadCover(_)) => (Lamp::Err, i.t("save-bad-cover")),
            Err(engine::SaveError::Worse { .. }) => (Lamp::Err, i.t("save-worse")),
            Err(engine::SaveError::Failed(e)) => {
                (Lamp::Err, i.ta("save-failed", &[("reason", Arg::S(&e))]))
            }
        };
        self.meta_msg = Some(msg);
    }

    /// "Fill gaps": look the form's ISBN up in the catalogues Settings turns
    /// on (Open Library first), on a worker thread; the result fills empty
    /// fields only and is saved with Save, never on its own.
    /// Google Books is asked only while it is shown (see `GOOGLE_BOOKS`).
    fn google_books(&self) -> bool {
        GOOGLE_BOOKS && self.s.google_books
    }

    fn start_fill(&mut self, ctx: &egui::Context, i: &I18n) {
        let Some(form) = self.meta.clone() else {
            return;
        };
        let mut providers = vec![];
        if self.s.open_library {
            providers.push("openlibrary");
        }
        if self.google_books() {
            providers.push("google");
        }
        if providers.is_empty() {
            self.meta_msg = Some((Lamp::Warn, i.t("enrich-off")));
            return;
        }
        let Some(isbn) = epublift::unique_id::isbn13(&form.isbn) else {
            self.meta_msg = Some(match epublift::unique_id::isbn_check_digit(&form.isbn) {
                Some(d) => (
                    Lamp::Warn,
                    i.ta("enrich-isbn-digit", &[("digit", Arg::S(&d.to_string()))]),
                ),
                None => (Lamp::Warn, i.t("enrich-no-isbn")),
            });
            return;
        };
        let key = Some(self.api_key.trim().to_string()).filter(|k| !k.is_empty());
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let filled = engine::fill_gaps(&form, &providers, key.as_deref());
            let _ = tx.send(filled);
            ctx.request_repaint();
        });
        self.enrich_rx = Some(rx);
        self.meta_msg = Some((Lamp::Warn, i.ta("enrich-busy", &[("isbn", Arg::S(&isbn))])));
    }

    /// Take a finished lookup into the form and say what it did.
    fn poll_fill(&mut self, i: &I18n) {
        let Some(rx) = &self.enrich_rx else {
            return;
        };
        let filled = match rx.try_recv() {
            Ok(f) => f,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => engine::Filled {
                error: Some("the lookup stopped".into()),
                ..Default::default()
            },
        };
        self.enrich_rx = None;
        let Some(m) = self.meta.as_mut() else {
            return;
        };
        let n = engine::apply_filled(m, &filled);
        let names = filled
            .providers
            .iter()
            .map(|p| engine::provider_name(p))
            .collect::<Vec<_>>()
            .join(", ");
        let mut msg = match (&filled.error, n) {
            (Some(e), 0) => (Lamp::Err, i.ta("enrich-failed", &[("reason", Arg::S(e))])),
            (_, 0) => (
                Lamp::Warn,
                i.ta("enrich-nothing", &[("provider", Arg::S(&names))]),
            ),
            _ => {
                let mut seen = vec![];
                for (k, _) in &filled.fields {
                    if !seen.contains(k) {
                        seen.push(*k);
                    }
                }
                let fields = seen.iter().map(|k| i.t(k)).collect::<Vec<_>>().join(", ");
                (
                    Lamp::Ok,
                    i.ta(
                        "enrich-done",
                        &[("provider", Arg::S(&names)), ("fields", Arg::S(&fields))],
                    ),
                )
            }
        };
        if filled.other_language {
            msg.1 = format!("{} · {}", msg.1, i.t("enrich-lang"));
        }
        self.meta_msg = Some(msg);
    }

    /// "Replace cover…": pick a JPEG or PNG; it shows at once and is written
    /// on Save (the library checks it then).
    fn pick_cover(&mut self, i: &I18n) {
        let Some(f) = rfd::FileDialog::new()
            .add_filter("JPEG / PNG", &["jpg", "jpeg", "png"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read(&f) {
            Ok(bytes) => {
                let name = f
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let label = i.ta(
                    "cover-new",
                    &[
                        ("file", Arg::S(&engine::short_name(&name, 18))),
                        ("kb", Arg::S(&(bytes.len() / 1024).to_string())),
                    ],
                );
                self.new_cover = Some((bytes, label));
                self.cover_tex = None;
                self.meta_msg = None;
            }
            Err(e) => {
                self.meta_msg = Some((
                    Lamp::Err,
                    i.ta("save-failed", &[("reason", Arg::S(&e.to_string()))]),
                ))
            }
        }
    }
}

impl eframe::App for App {
    /// SPIKE_POINTER=<x>,<y>[,click]: hold the pointer there, and click once
    /// (measurement).
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Ok(v) = std::env::var("SPIKE_POINTER") else {
            return;
        };
        let mut n = v.split(',');
        let mut xy = || n.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
        let pos = pos2(xy(), xy());
        raw.events.retain(|e| {
            !matches!(
                e,
                egui::Event::PointerMoved(_)
                    | egui::Event::PointerGone
                    | egui::Event::PointerButton { .. }
            )
        });
        raw.events.push(egui::Event::PointerMoved(pos));
        let frame = ctx.cumulative_frame_nr();
        if v.ends_with(",click") && (frame == 3 || frame == 4) {
            raw.events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: frame == 3,
                modifiers: Default::default(),
            });
        }
        ctx.request_repaint();
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }

    /// Unsaved previews (Repair, Optimize) are deleted when the app closes.
    fn on_exit(&mut self) {
        diag::clean_exit();
        self.rep.temp = None;
        self.opt.temp = None;
        self.ere.temp = None;
        self.arc.temp = None;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let t0 = Instant::now();
        let ctx = ui.ctx().clone();
        let p = self.palette(&ctx);
        let scale = [0.92, 1.0, 1.12][self.s.size];
        // Language: follow Settings (or the system) live; persist changes.
        let want = std::env::var("SPIKE_LANG").unwrap_or_else(|_| lang_code(&self.s).to_string());
        if want != self.i18n.code {
            self.i18n = Rc::new(I18n::new(&want));
        }
        // A measurement run (any SPIKE_ switch) changes settings for itself
        // only: nothing it does is written to the user's settings.
        if self.s != self.saved && !self.measuring {
            if let Err(e) = self.s.save() {
                eprintln!("settings not saved: {e}");
            }
            self.saved = self.s.clone();
        }
        let i18n = self.i18n.clone();
        // egui's own widgets (the row menu, text selection) in our palette.
        if self.visuals_for != Some((p.dark, p.body_top)) {
            let mut v = if p.dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            v.window_fill = c(p.body_top);
            v.panel_fill = c(p.body_bottom);
            v.window_stroke = Stroke::new(1.0, c(p.line));
            v.window_corner_radius = 8.into();
            v.menu_corner_radius = 8.into();
            v.override_text_color = Some(c(p.ink));
            v.widgets.hovered.weak_bg_fill = c(p.sel);
            v.widgets.hovered.bg_fill = c(p.sel);
            v.widgets.active.weak_bg_fill = c(p.sel);
            v.selection.bg_fill = c(p.accent).gamma_multiply(0.35);
            v.selection.stroke = Stroke::new(1.0, c(p.accent));
            ctx.set_visuals(v);
            self.visuals_for = Some((p.dark, p.body_top));
        }

        // Dropped files / folders.
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        let one_epub = dropped.len() == 1
            && dropped[0].is_file()
            && dropped[0]
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("epub"));
        if self.mode == Mode::Metadata && one_epub {
            // Metadata works on one book: it opens here.
            self.open_meta_alone(dropped[0].clone());
        } else if self.mode == Mode::Repair && one_epub {
            self.repair_input = Some(dropped[0].clone());
        } else if self.mode == Mode::Optimize && one_epub {
            self.optimize_input = Some(dropped[0].clone());
        } else if self.mode == Mode::EReader && one_epub {
            self.ere_input = Some(dropped[0].clone());
        } else if self.mode == Mode::Archive
            && dropped.len() == 1
            && dropped[0].is_file()
            && archive::direction(&dropped[0]).is_some()
        {
            // Archive takes one book, or one .eparc back.
            self.arc_input = Some(dropped[0].clone());
        } else if self.mode == Mode::Library && dropped.len() == 1 && dropped[0].is_dir() {
            // The Library is a folder.
            self.load_folder(dropped[0].clone(), &ctx);
        } else if !dropped.is_empty() {
            // Anything else goes to Validate: one book is checked there; more
            // files or a folder make it ask (one at a time, or the Library).
            self.one_take(dropped);
            self.mode = Mode::Validate;
        }

        for w in std::mem::take(&mut self.written) {
            self.note_written(&w, &ctx);
        }
        let focus_back = !self.was_focused && ctx.input(|i| i.viewport().focused.unwrap_or(true));
        self.reread_changed(focus_back);
        self.apply_marks();
        // Repair all and Organize run on in any mode; their ends are seen
        // here (a worker's last result can come before it stops).
        self.bat_poll(&ctx);
        self.org_poll(&ctx);
        self.bulk_poll(&ctx);
        self.bulk_auto_step(&ctx);
        if self.lib_busy() {
            ctx.request_repaint_after(Duration::from_millis(150));
        }

        let full = ui.max_rect();
        let painter = ui.painter().clone();
        // Body: anodized gradient + bead-blasted grain.
        draw::gradient_rect(&painter, full, 0.0, c(p.body_top), c(p.body_bottom));
        if self.grain.as_ref().map(|g| g.0) != Some(p.dark) {
            let raw = engine::grain_rgba(256, 0.85, 0.5, p.dark);
            let img = egui::ColorImage::from_rgba_unmultiplied([256, 256], &raw);
            let tex = ctx.load_texture(
                "grain",
                img,
                egui::TextureOptions {
                    magnification: egui::TextureFilter::Nearest,
                    minification: egui::TextureFilter::Nearest,
                    wrap_mode: egui::TextureWrapMode::Repeat,
                    mipmap_mode: None,
                },
            );
            self.grain = Some((p.dark, tex));
        }
        if let Some((_, tex)) = &self.grain {
            let ppp = ctx.pixels_per_point();
            let uv = Rect::from_min_max(
                pos2(0.0, 0.0),
                pos2(full.width() * ppp / 256.0, full.height() * ppp / 256.0),
            );
            painter.image(tex.id(), full, uv, Color32::WHITE);
        }

        let cx = Ctx {
            p: &p,
            scale,
            i: &i18n,
        };

        // Title bar (drag region; the traffic lights are the system's).
        let tb = Rect::from_min_size(full.min, vec2(full.width(), TITLE_H));
        let drag = ui.interact(tb, ui.scope_id().with("titlebar"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        painter.text(
            tb.center(),
            Align2::CENTER_CENTER,
            cx.t("app-title"),
            cx.f(12.0, Weight::Semibold),
            c(p.ink),
        );
        self.upd_tick(&ctx);
        self.upd_bar(ui, &cx, tb);

        // Navigation.
        let nav = Rect::from_min_max(pos2(full.left(), tb.bottom()), pos2(NAV_W, full.bottom()));
        self.nav(ui, &cx, nav);

        let main = Rect::from_min_max(pos2(nav.right(), tb.bottom()), full.max).shrink(24.0);
        if let Some(m) = mode_name(self.mode) {
            diag::set_mode(m);
        }
        match self.mode {
            Mode::Library => self.library_screen(ui, &cx, main),
            Mode::Validate => self.one_screen(ui, &cx, main),
            Mode::Metadata => self.meta_screen(ui, &cx, main),
            Mode::Repair => self.repair_screen(ui, &cx, main),
            Mode::Optimize => self.optimize_screen(ui, &cx, main),
            Mode::EReader => self.ereader_screen(ui, &cx, main),
            Mode::Archive => self.archive_screen(ui, &cx, main),
            Mode::Settings if self.report.is_some() => self.report_screen(ui, &cx, main),
            Mode::Settings if self.about.is_some() => self.about_screen(ui, &cx, main),
            Mode::Settings => self.settings_screen(ui, &cx, main),
        }
        self.upd_notes(ui, &cx, main);

        if let Some(i) = self.pending_report
            && self.v.shared.lock().unwrap().finished_at.is_some()
        {
            self.pending_report = None;
            if i < self.v.paths.len() {
                self.go_to(Mode::Validate, i);
            }
        }
        if let Some(i) = self.pending_trash
            && self.v.shared.lock().unwrap().finished_at.is_some()
            && !self.v.order.is_empty()
        {
            self.pending_trash = None;
            self.trash_book(i, &ctx);
        }
        if self.batch_hook.is_some()
            && self.v.shared.lock().unwrap().finished_at.is_some()
            && !self.v.order.is_empty()
            && let Some(h) = self.batch_hook.take()
        {
            let books: Vec<PathBuf> = {
                let sh = self.v.shared.lock().unwrap();
                sh.results
                    .iter()
                    .flatten()
                    .filter(|r| matches!(next_step(r), Some(m) if m != Mode::Metadata))
                    .map(|r| r.path.clone())
                    .collect()
            };
            match h.as_str() {
                "organize" => self.org_start(&ctx),
                "choose" => {
                    self.v.chosen = self
                        .v
                        .order
                        .iter()
                        .take(3)
                        .map(|&i| self.v.paths[i].clone())
                        .collect();
                }
                "rename" | "rename-go" | "edit" | "edit-preview" | "edit-save" | "edit-undo" => {
                    let books = self.bulk_books();
                    self.bulk_start(books, h.starts_with("edit"), &ctx);
                    self.bulk_auto = Some(h);
                }
                "ask" => {
                    self.v.show = 3;
                    self.bat = Some(Bat::Ask(books));
                }
                _ => {
                    self.v.show = 3;
                    self.bat_start(books, h == "repair-all", &ctx);
                }
            }
        }
        if std::env::var_os("SPIKE_OPEN_ALL").is_some() && self.one.result.is_some() {
            self.one.open = (0..16).collect();
        }

        // Coming back to the window rescans the library: books added or
        // changed meanwhile are found and checked without being asked.
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let idle = self.v.shared.lock().unwrap().finished_at.is_some() || self.v.job.is_none();
        if focused
            && !self.was_focused
            && self.v.library
            && idle
            && self.v.pending_rules.is_none()
            && !self.lib_busy()
            && !matches!(self.org, Some(Org::Preview { .. }))
            && let Some(dir) = self.v.folder.clone()
        {
            let memory: Vec<BookResult> = self
                .v
                .shared
                .lock()
                .unwrap()
                .results
                .iter()
                .flatten()
                .cloned()
                .collect();
            self.open_library(dir, &ctx, Some(memory));
        }
        self.was_focused = focused;
        self.ask_repair(&ctx);
        self.save_library();
        // SPIKE_EXIT=1 without SPIKE_BENCH: report the library run and quit.
        if self.exit_after && self.bench.is_none() && self.v.library && self.shot.is_none() {
            let sh = self.v.shared.lock().unwrap();
            if sh.finished_at.is_some() && !sh.dirty {
                eprintln!(
                    "library: {} books, {} looked at, new {}, changed {}, moved {}, gone {}, ms {:.0}",
                    sh.results.len(),
                    sh.tasks,
                    sh.new,
                    sh.changed,
                    sh.moved,
                    sh.removed,
                    self.v
                        .job
                        .as_ref()
                        .map(|j| j.started.elapsed().as_secs_f64() * 1000.0)
                        .unwrap_or(0.0)
                );
                drop(sh);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        // Screenshot hook.
        if let Some(path) = self.shot.clone() {
            // Not while Repair is still working (a measurement waits for it).
            let ready = (self.bench.is_none()
                || self.v.shared.lock().unwrap().finished_at.is_some())
                && self.rep.job.is_none()
                && self.repair_input.is_none()
                && self.one.job.is_none()
                && self.one_input.is_none()
                && self.opt.job.is_none()
                && self.optimize_input.is_none()
                && self.ere.job.is_none()
                && self.ere_input.is_none()
                && self.arc.job.is_none()
                && self.arc_input.is_none()
                && !self.upd_busy()
                && !self.opt_run_pending
                && !self.rep_auto_apply
                && !self.rep_apply_pending
                && self.v.shared.lock().unwrap().rechecking.is_empty()
                && self.batch_hook.is_none()
                && self.pending_trash.is_none()
                && self.pending_report.is_none()
                && self.bulk_auto.is_none()
                && !self.lib_busy()
                // Nor while the Library is still checking its books, or asking
                // which of them Repair can fix.
                && (self.v.job.is_none() || self.v.shared.lock().unwrap().finished_at.is_some())
                && !(self.v.library
                    && self.v.shared.lock().unwrap().results.iter().flatten().any(|r| {
                        next_step(r) == Some(Mode::Repair) && r.fixes_known().is_none()
                    }))
                && (!matches!(self.bat, Some(Bat::Done { .. }))
                    || self.v.shared.lock().unwrap().finished_at.is_some())
                && (!matches!(self.bulk, Some(Bulk::Done(_) | Bulk::Undone(..)))
                    || self.v.shared.lock().unwrap().finished_at.is_some());
            if ready {
                self.shot_state += 1;
                if self.shot_state == 6 {
                    let ctx2 = ctx.clone();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::ScreenshotCallback::new(move |img: Arc<egui::ColorImage>| {
                            let [w, h] = img.resolution();
                            let raw: Vec<u8> =
                                img.pixels().iter().flat_map(|c| c.to_array()).collect();
                            match engine::save_png(&path, w as u32, h as u32, raw) {
                                Ok(()) => eprintln!("screenshot {w}x{h} → {}", path.display()),
                                Err(e) => eprintln!("screenshot failed: {e}"),
                            }
                            ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
                        }),
                    ));
                }
                ctx.request_repaint();
            }
        }

        // Stats.
        let work = t0.elapsed().as_secs_f64() * 1000.0;
        if self.stats.first_frame.is_none() {
            let ms = self.stats.started.elapsed().as_secs_f64() * 1000.0;
            self.stats.first_frame = Some(ms);
            eprintln!("first frame after {ms:.0} ms");
        }
        let finished = self.v.shared.lock().unwrap().finished_at;
        if self.v.job.is_some() && finished.is_none() {
            self.stats.frame_ms.push(work);
        }
        if let (Some(job), Some(fin)) = (&self.v.job, finished)
            && self.bench.is_some()
            && !self.stats.bench_printed
        {
            self.stats.bench_printed = true;
            let wall = fin.duration_since(job.started).as_secs_f64();
            let mut f = self.stats.frame_ms.clone();
            f.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let q = |x: f64| {
                f.get(((f.len() as f64 - 1.0).max(0.0) * x) as usize)
                    .copied()
                    .unwrap_or(0.0)
            };
            eprintln!(
                "bench: {} books, {} workers, wall {:.2} s; ui frames during run {} \
                 (work ms median {:.2} p99 {:.2} max {:.2})",
                self.v.paths.len(),
                self.s.cores,
                wall,
                f.len(),
                q(0.5),
                q(0.99),
                f.last().copied().unwrap_or(0.0)
            );
            let rs = self.v.shared.lock().unwrap();
            let (mut to_meta, mut to_repair, mut done) = (0, 0, 0);
            for b in rs.results.iter().flatten() {
                match next_step(b) {
                    Some(Mode::Metadata) => to_meta += 1,
                    Some(_) => to_repair += 1,
                    None => done += 1,
                }
            }
            drop(rs);
            eprintln!("next step: metadata {to_meta}, repair {to_repair}, none {done}");
            if self.exit_after {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

impl App {
    fn nav(&mut self, ui: &mut egui::Ui, cx: &Ctx, nav: Rect) {
        let p = cx.p;
        let x0 = nav.left() + 16.0;
        let w = nav.width() - 32.0;
        let mut y = nav.top() + 24.0;
        caps(
            ui,
            cx,
            pos2(x0 + 12.0, y + 6.0),
            &cx.t("nav-modes"),
            Align2::LEFT_CENTER,
        );
        y += 22.0;
        for (i, (m, label)) in MODES.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x0, y), vec2(w, 36.0));
            let on = self.mode == *m;
            let lead = Lead::Lamp(if on { Some(c(p.accent)) } else { None });
            if key(
                ui,
                cx,
                r,
                ("mode", i),
                &cx.t(label),
                KeyKind::Plain,
                on,
                lead,
                true,
            )
            .clicked()
            {
                self.mode = *m;
                // A one-book mode opens the book selected in the Library when
                // that selection is new to it: not the book it has open, not
                // the one it last took from Validate. It keeps its book while
                // Repair is working or Metadata holds unsaved edits.
                let mut pick = self.selected_path();
                // eReader goes on with the book Optimize just saved, also
                // when that is not in the Library.
                if *m == Mode::EReader
                    && let Some(Ok(w)) = &self.opt.saved
                    && pick == self.opt_saved_sel
                    && w.is_file()
                {
                    pick = Some(w.clone());
                }
                if let Some(pick) = pick {
                    if *m == Mode::Validate
                        && self.one.job.is_none()
                        && takes_selection(&pick, self.one.path.as_ref(), self.one_pick.as_ref())
                    {
                        self.one_pick = Some(pick.clone());
                        self.one_input = Some(pick.clone());
                    }
                    if *m == Mode::Repair
                        && self.rep.job.is_none()
                        && takes_selection(&pick, self.rep.path.as_ref(), self.rep_pick.as_ref())
                    {
                        self.rep_pick = Some(pick.clone());
                        self.repair_input = Some(pick.clone());
                    }
                    if *m == Mode::Optimize
                        && self.opt.job.is_none()
                        && takes_selection(&pick, self.opt.path.as_ref(), self.opt_pick.as_ref())
                    {
                        self.opt_pick = Some(pick.clone());
                        self.optimize_input = Some(pick.clone());
                    }
                    if *m == Mode::EReader
                        && self.ere.job.is_none()
                        && takes_selection(&pick, self.ere.path.as_ref(), self.ere_pick.as_ref())
                    {
                        self.ere_pick = Some(pick.clone());
                        self.ere_input = Some(pick.clone());
                    }
                    if *m == Mode::Archive
                        && self.arc.job.is_none()
                        && takes_selection(&pick, self.arc.path.as_ref(), self.arc_pick.as_ref())
                    {
                        self.arc_pick = Some(pick.clone());
                        self.arc_input = Some(pick.clone());
                    }
                    if *m == Mode::Metadata
                        && !self.meta_dirty()
                        && takes_selection(&pick, self.meta_path.as_ref(), self.meta_pick.as_ref())
                    {
                        self.open_meta_listed(pick);
                    }
                }
            }
            y += 46.0;
            // No gap for now: with Create EPUB hidden, Archive is the only
            // tool, and a gap for one key looked like a mistake (Baris,
            // 2026-12-02). With more tools, a 12-point gap after eReader
            // (the fifth key) sets them apart again.
        }
        // Bottom: dot grid, Settings key, the app's version (the engines'
        // versions are in About).
        let vy = nav.bottom() - 24.0;
        ui.painter().text(
            pos2(x0 + 12.0, vy),
            Align2::LEFT_BOTTOM,
            format!("ePubLift {}", env!("CARGO_PKG_VERSION")),
            cx.f(10.0, Weight::Regular),
            c(p.muted),
        );
        let sr = Rect::from_min_size(pos2(x0, vy - 14.0 - 10.0 - 36.0), vec2(w, 36.0));
        let on = self.mode == Mode::Settings;
        if key(
            ui,
            cx,
            sr,
            "settings",
            &cx.t("nav-settings"),
            KeyKind::Plain,
            on,
            Lead::Icon(&draw::gear),
            true,
        )
        .clicked()
        {
            self.mode = Mode::Settings;
        }
        let gy = sr.top() - 16.0 - (5.0 * 6.0 + 4.0 * 8.0);
        let painter = ui.painter();
        for row in 0..5 {
            for col in 0..9 {
                let ctr = pos2(
                    x0 + 12.0 + 3.0 + col as f32 * 14.0,
                    gy + 3.0 + row as f32 * 14.0,
                );
                lamp(painter, ctr, 6.0, c(p.dot));
            }
        }
    }

    /// The Library: a folder of books, remembered; what changed is checked
    /// on its own, and each book shows its next step and what was done to it.
    fn library_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        let p = cx.p;
        let ctx = ui.ctx().clone();
        let y = main.top();
        let mut xr = main.right();
        let busy = self.v.job.is_some() && self.v.shared.lock().unwrap().finished_at.is_none();
        let (lv, ls) = (cx.t("check-all"), cx.t("stop"));
        let vlabel = if busy { &ls } else { &lv };
        let vw = key_w(ui, cx, &lv, 20.0, true).max(key_w(ui, cx, &ls, 20.0, true));
        let vr = Rect::from_min_size(pos2(xr - vw, y), vec2(vw, 36.0));
        if key(
            ui,
            cx,
            vr,
            "validate",
            vlabel,
            KeyKind::Primary,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            if busy {
                if let Some(j) = self.v.job.take() {
                    j.cancel();
                }
            } else if !self.v.paths.is_empty() && !self.lib_busy() {
                self.start(&ctx);
            }
        }
        xr = vr.left() - 12.0;
        let lc = cx.t("choose-folder");
        let cw = key_w(ui, cx, &lc, 14.0, false);
        let cr = Rect::from_min_size(pos2(xr - cw, y), vec2(cw, 36.0));
        if key(
            ui,
            cx,
            cr,
            "choose",
            &lc,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
            && !self.lib_busy()
            && let Some(dir) = rfd::FileDialog::new().pick_folder()
        {
            self.bat = None;
            self.org = None;
            self.bulk = None;
            self.v.chosen.clear();
            self.load_folder(dir, &ctx);
        }
        // Organize by author: a preview first, then the moves.
        let mut well_right = cr.left() - 12.0;
        if self.v.library && !self.v.paths.is_empty() {
            // Rename files and Edit metadata take the selected books, else
            // every book the table shows.
            let scope = cx.ta(
                if self.v.chosen.is_empty() {
                    "bulk-scope-shown"
                } else {
                    "bulk-scope-chosen"
                },
                &[("n", Arg::N(self.bulk_books().len() as i64))],
            );
            // Right to left.
            let tools = [
                ("organize", self.org.is_some()),
                ("bulk-rename-key", self.bulk_kind() == Some(false)),
                ("bulk-edit-key", self.bulk_kind() == Some(true)),
            ]
            .map(|(id, on)| (id, cx.t(id), on));
            let all: f32 = tools
                .iter()
                .map(|(_, l, _)| key_w(ui, cx, l, 14.0, false) + 12.0)
                .sum();
            let mut picked = None;
            if well_right - all - main.left() >= FOLDER_MIN {
                for (id, l, on) in &tools {
                    let w = key_w(ui, cx, l, 14.0, false);
                    let r = Rect::from_min_size(pos2(well_right - w, y), vec2(w, 36.0));
                    let mut resp = key(ui, cx, r, *id, l, KeyKind::Plain, *on, Lead::None, false);
                    if *id != "organize" {
                        resp = resp.on_hover_text(&scope);
                    }
                    if resp.clicked() {
                        picked = Some(*id);
                    }
                    well_right = r.left() - 12.0;
                }
            } else {
                // Too narrow for them beside the folder: one key, with a menu.
                let r = Rect::from_min_size(pos2(well_right - 40.0, y), vec2(40.0, 36.0));
                let on = tools.iter().any(|t| t.2);
                let resp = key(
                    ui,
                    cx,
                    r,
                    "lib-tools",
                    "",
                    KeyKind::Plain,
                    on,
                    Lead::None,
                    false,
                );
                let down = on || resp.is_pointer_button_down_on();
                let mid = r.center() + vec2(0.0, if down { 2.0 } else { 0.0 });
                for dx in [-6.0, 0.0, 6.0] {
                    ui.painter()
                        .circle_filled(mid + vec2(dx, 0.0), 1.75, c(p.ink));
                }
                egui::Popup::menu(&resp).show(|ui| {
                    for (id, l, _) in tools.iter().rev() {
                        let mut item = ui.button(l);
                        if *id != "organize" {
                            item = item.on_hover_text(&scope);
                        }
                        if item.clicked() {
                            picked = Some(*id);
                        }
                    }
                });
                well_right = r.left() - 12.0;
            }
            match picked {
                Some("organize") if !busy && !self.lib_busy() && self.org.is_none() => {
                    // Its moves would leave Repair all's Undo pointing nowhere.
                    self.bat = None;
                    self.bulk = None;
                    self.org_start(&ctx);
                }
                Some(id) if id != "organize" && !busy && self.bulk.is_none() => {
                    let books = self.bulk_books();
                    self.bulk_start(books, id == "bulk-edit-key", &ctx);
                }
                _ => {}
            }
        }
        let wr = Rect::from_min_max(pos2(main.left(), y), pos2(well_right, y + 36.0));
        let painter = ui.painter().clone();
        well(&painter, p, wr, 6.0, c(p.well));
        draw::folder_icon(
            &painter,
            Rect::from_center_size(pos2(wr.left() + 20.0, wr.center().y), vec2(16.0, 16.0)),
            c(p.ink),
        );
        let folder = self
            .v
            .folder
            .as_ref()
            .map(|f| tilde(f))
            .unwrap_or_else(|| cx.t("no-folder"));
        // A long path is cut to the well; the hint follows it if there is room.
        let fmax = wr.width() - 48.0;
        let fw = draw::text_width(ui, &folder, cx.f(12.0, Weight::Regular)).min(fmax);
        draw::text_clip(
            &painter,
            pos2(wr.left() + 36.0, wr.center().y),
            &folder,
            cx.f(12.0, Weight::Regular),
            c(p.ink),
            fmax,
        );
        let fr_right = wr.left() + 36.0 + fw;
        let hint_w = wr.right() - fr_right - 16.0;
        draw::text_clip(
            &painter,
            pos2(fr_right + 6.0, wr.center().y),
            &if self.v.folder.is_some() && hint_w >= 40.0 {
                cx.ta("lib-hint", &[("n", Arg::N(self.v.paths.len() as i64))])
            } else {
                String::new()
            },
            cx.f(12.0, Weight::Regular),
            c(p.muted),
            hint_w,
        );

        // No library yet: the start panel asks for the books' folder.
        if self.v.folder.is_none() && self.v.paths.is_empty() {
            let area = Rect::from_min_max(pos2(main.left(), y + 52.0), main.max);
            let (open, _) = start_card_as(
                ui,
                cx,
                area.center(),
                "lib-start",
                "choose-folder",
                false,
                &cx.t("lib-start-hint"),
            );
            if open && let Some(dir) = rfd::FileDialog::new().pick_folder() {
                self.load_folder(dir, &ctx);
            }
            return;
        }

        // Snapshot of the shared results.
        let shared = self.v.shared.lock().unwrap();
        let (mut ready, mut to_meta, mut to_repair) = (0, 0, 0);
        let (mut by_hand, mut asked) = (0, 0);
        for r in shared.results.iter().flatten() {
            match next_step(r) {
                None if r.by_hand() => by_hand += 1,
                None => ready += 1,
                Some(Mode::Metadata) => to_meta += 1,
                Some(_) if r.fixes_known().is_none() => asked += 1,
                Some(_) => to_repair += 1,
            }
        }
        let done = shared.done;
        let finished = shared.finished_at;
        let rows: Vec<Option<BookResult>> = shared.results.clone();
        let rechecking = shared.rechecking.clone();
        let fresh = shared.fresh.clone();
        let tasks = shared.tasks;
        let full_run = shared.full;
        let (n_new, n_changed, n_moved, n_removed) =
            (shared.new, shared.changed, shared.moved, shared.removed);
        drop(shared);
        let total = self.v.paths.len();

        // Counters.
        let ty = y + 36.0 + 16.0;
        let tw = (main.width() - 48.0) / 5.0;
        // The check's own numbers never go back: ready and with problems make
        // all books. Metadata and Repair split those with problems; Repair's
        // two lines count up as the background learns what it can fix.
        let tiles = [
            ("tile-books", None, total, 0),
            ("tile-ready", Some(p.ok), ready, 1),
            (
                "tile-problems",
                Some(p.err),
                to_meta + asked + to_repair + by_hand,
                PROBLEMS,
            ),
            ("mode-metadata", Some(p.warn), to_meta, 2),
        ];
        for (i, (label, col, n, show)) in tiles.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(main.left() + i as f32 * (tw + 12.0), ty),
                vec2(tw, 90.0),
            );
            panel(&painter, p, r);
            // A tile is also a key: it shows only those books.
            let tresp = ui
                .interact(r, ui.scope_id().with(("tile", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if tresp.clicked() {
                self.v.show = *show;
            }
            if self.v.show == *show && i != 0 {
                painter.rect_stroke(r, 8, Stroke::new(1.5, c(p.accent)), StrokeKind::Inside);
            }
            let mut lx = r.left() + 14.0;
            if let Some(col) = col {
                lamp(&painter, pos2(lx + 4.0, r.top() + 20.0), 8.0, c(*col));
                lx += 14.0;
            }
            caps(
                ui,
                cx,
                pos2(lx, r.top() + 20.0),
                &cx.t(label),
                Align2::LEFT_CENTER,
            );
            lcd(
                &painter,
                cx,
                Rect::from_min_max(
                    pos2(r.left() + 14.0, r.top() + 36.0),
                    pos2(r.right() - 14.0, r.bottom() - 12.0),
                ),
                &n.to_string(),
                28.0,
            );
        }
        {
            let r = Rect::from_min_size(pos2(main.left() + 4.0 * (tw + 12.0), ty), vec2(tw, 90.0));
            panel(&painter, p, r);
            // Lit while the background is asking.
            let at = pos2(r.left() + 18.0, r.top() + 20.0);
            let asking = asked > 0 || busy;
            if asking {
                lamp(&painter, at, 8.0, c(p.accent));
                ui.interact(
                    Rect::from_min_max(r.min, pos2(r.right(), r.top() + 32.0)),
                    ui.scope_id().with("asking"),
                    Sense::hover(),
                )
                .on_hover_text(cx.t("status-checking"));
            } else {
                ring(&painter, at, 8.0, c(p.muted), 1.5);
            }
            caps(
                ui,
                cx,
                pos2(r.left() + 28.0, r.top() + 20.0),
                &cx.t("tile-repair"),
                Align2::LEFT_CENTER,
            );
            for (k, (label, n, show, tip)) in [
                ("repair-auto", to_repair, 3, "repair-auto-tip"),
                ("repair-manual", by_hand, BY_HAND, "by-hand-tip"),
            ]
            .into_iter()
            .enumerate()
            {
                let lr = Rect::from_min_size(
                    pos2(r.left() + 14.0, r.top() + 32.0 + k as f32 * 25.0),
                    vec2(tw - 28.0, 22.0),
                );
                lcd(&painter, cx, lr, &n.to_string(), 14.0);
                let digits = draw::text_width(ui, &n.to_string(), cx.f(14.0, Weight::Medium));
                // A long word beside a long number gets smaller, not cut.
                let (word, room) = (cx.t(label), lr.width() - 22.0 - digits);
                let full = draw::text_width(ui, &word, cx.f(11.0, Weight::Medium));
                let size = (11.0 * room / full).clamp(8.0, 11.0);
                draw::text_clip(
                    &painter,
                    pos2(lr.left() + 8.0, lr.center().y),
                    &word,
                    cx.f(size, Weight::Medium),
                    c(p.lcd_ink),
                    room + 1.0,
                );
                if ui
                    .interact(lr, ui.scope_id().with(label), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(cx.t(tip))
                    .clicked()
                {
                    self.v.show = show;
                }
                if self.v.show == show {
                    painter.rect_stroke(lr, 4, Stroke::new(1.5, c(p.accent)), StrokeKind::Outside);
                }
            }
        }

        // Progress.
        let py = ty + 90.0 + 16.0;
        let ptext = match (finished, &self.v.job) {
            _ if self.v.pending_rules.is_some() => cx.ta(
                "rules-changed",
                &[
                    ("version", Arg::S(engine::EPUBVERI_VERSION)),
                    ("n", Arg::N(total as i64)),
                    (
                        "secs",
                        Arg::S(&format!(
                            "{:.0}",
                            total as f64 * 0.0065 * 8.0 / self.s.cores.max(1) as f64
                        )),
                    ),
                ],
            ),
            // A library rescan: what it found, or that nothing changed.
            (Some(_), Some(_)) if self.v.library && !full_run => {
                let mut parts = vec![];
                if n_new + n_changed > 0 {
                    parts.push(cx.ta(
                        "summary-checked",
                        &[
                            ("n", Arg::N((n_new + n_changed) as i64)),
                            ("new", Arg::N(n_new as i64)),
                            ("changed", Arg::N(n_changed as i64)),
                        ],
                    ));
                }
                if n_moved > 0 {
                    parts.push(cx.ta("summary-moved", &[("n", Arg::N(n_moved as i64))]));
                }
                if n_removed > 0 {
                    parts.push(cx.ta("summary-gone", &[("n", Arg::N(n_removed as i64))]));
                }
                if parts.is_empty() {
                    cx.ta("up-to-date", &[("total", Arg::N(total as i64))])
                } else {
                    parts.join(" · ")
                }
            }
            (Some(f), Some(j)) => cx.ta(
                "progress-done",
                &[
                    ("total", Arg::N(tasks as i64)),
                    (
                        "secs",
                        Arg::S(&cx.i.dec(f.duration_since(j.started).as_secs_f64(), 1)),
                    ),
                ],
            ),
            (None, Some(_)) => cx.ta(
                "progress-checking",
                &[
                    ("done", Arg::N(done as i64)),
                    ("total", Arg::N(tasks as i64)),
                ],
            ),
            _ => cx.t("progress-ready"),
        };
        // Which books the table shows: the tile filter and the search.
        let q = self.v.query.trim().to_lowercase();
        let file_of = |i: usize| {
            self.v.paths[i]
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        let hand = |i: usize| rows[i].as_ref().is_some_and(BookResult::by_hand);
        let mut order: Vec<usize> = (0..rows.len())
            .filter(|&i| {
                let next = rows[i].as_ref().map(next_step);
                let keep = match self.v.show {
                    1 => next == Some(None) && !hand(i),
                    PROBLEMS => next.is_some_and(|n| n.is_some()) || hand(i),
                    2 => next == Some(Some(Mode::Metadata)),
                    3 => {
                        matches!(next, Some(Some(m)) if m != Mode::Metadata)
                            && rows[i].as_ref().is_some_and(|r| r.fixes_known().is_some())
                    }
                    4 => fresh.contains(&i),
                    BY_HAND => next == Some(None) && hand(i),
                    _ => true,
                };
                keep && (q.is_empty()
                    || file_of(i).to_lowercase().contains(&q)
                    || rows[i].as_ref().is_some_and(|r| {
                        r.title.to_lowercase().contains(&q) || r.authors.to_lowercase().contains(&q)
                    }))
            })
            .collect();
        if let Some((col, rev)) = self.v.sort {
            order.sort_by(|&a, &b| {
                let o = compare(col, &rows[a], &rows[b], &file_of(a), &file_of(b));
                if rev { o.reverse() } else { o }
            });
        }
        self.v.order.clone_from(&order);
        self.choose_keys(&ctx, &order);
        let ptext = if self.s.profile > 0 {
            format!(
                "{} · {}",
                cx.ta(
                    "profile-on",
                    &[("name", Arg::S(&cx.t(PROFILE_KEYS[self.s.profile])))]
                ),
                ptext
            )
        } else {
            ptext
        };
        // The selection, ahead of the rest of the line.
        let ptext = if self.v.chosen.is_empty() || self.bulk.is_some() {
            ptext
        } else {
            format!(
                "{} · {}",
                cx.ta("chosen-count", &[("n", Arg::N(self.v.chosen.len() as i64))]),
                ptext
            )
        };
        let ptext = if order.len() != total {
            format!(
                "{} · {}",
                cx.ta(
                    "shown",
                    &[
                        ("shown", Arg::N(order.len() as i64)),
                        ("total", Arg::N(total as i64))
                    ]
                ),
                ptext
            )
        } else {
            ptext
        };
        // As wide as the Books tile above it; wider where Organize's or
        // Rename's choices take the search's place.
        let sw = if self.bulk.is_some() || matches!(self.org, Some(Org::Preview { .. })) {
            (main.width() - 36.0) / 4.0
        } else {
            tw
        };
        let sr = Rect::from_min_size(pos2(main.left(), py), vec2(sw, 30.0));
        // Organize's preview: how author folders are named, in the
        // search's place.
        let previewing = matches!(self.org, Some(Org::Preview { .. }));
        if previewing {
            let half = (sr.width() - 8.0) / 2.0;
            let sort = self.s.organize_sort;
            for (k, (id, label, on)) in [
                ("org-name", cx.t("org-style-name"), !sort),
                ("org-sort", cx.t("org-style-sort"), sort),
            ]
            .into_iter()
            .enumerate()
            {
                let r = Rect::from_min_size(
                    pos2(sr.left() + k as f32 * (half + 8.0), py),
                    vec2(half, 30.0),
                );
                if key(ui, cx, r, id, &label, KeyKind::Plain, on, Lead::None, false).clicked()
                    && !on
                {
                    self.s.organize_sort = !sort;
                    if let (Some(Org::Preview { books, style, plan }), Some(dir)) =
                        (&mut self.org, &self.v.folder)
                    {
                        *style = if sort {
                            batch::Style::Name
                        } else {
                            batch::Style::Sort
                        };
                        *plan = batch::plan(dir, books, *style);
                    }
                }
            }
        }
        let previewing = previewing || self.bulk_top(ui, cx, sr);
        if !previewing {
            well(&painter, p, sr, 6.0, c(p.field));
            painter.rect_stroke(sr, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
            let room = clear_room(&self.v.query);
            let field = ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_center_size(
                        sr.center() - vec2(room / 2.0, 0.0),
                        vec2(sr.width() - 20.0 - room, 18.0),
                    ))
                    .id_salt("search")
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.v.query)
                            .frame(egui::Frame::NONE)
                            .hint_text(cx.t("search-hint"))
                            .font(cx.f(12.0, Weight::Regular))
                            .text_color(c(p.ink))
                            .desired_width(sr.width() - 20.0 - room),
                    )
                },
            );
            let field = field.inner;
            // Esc in the box clears it too (egui has let go of the focus).
            let esc = field.lost_focus()
                && !self.v.query.is_empty()
                && ui.input(|i| i.key_pressed(egui::Key::Escape));
            if clear_key(ui, cx, sr, "search-clear", &self.v.query) || esc {
                self.v.query.clear();
                field.request_focus();
            }
        }
        let mut right = main.right();
        if self.v.pending_rules.is_some() {
            let (ll, lr) = (cx.t("later"), cx.t("recheck-all"));
            let lw = key_w(ui, cx, &ll, 12.0, false);
            let rw = key_w(ui, cx, &lr, 14.0, true);
            let rr = Rect::from_min_size(pos2(right - rw, py), vec2(rw, 30.0));
            let lrr = Rect::from_min_size(pos2(rr.left() - 8.0 - lw, py), vec2(lw, 30.0));
            if key(
                ui,
                cx,
                rr,
                "recheck",
                &lr,
                KeyKind::Primary,
                false,
                Lead::None,
                false,
            )
            .clicked()
                && let Some(t) = self.v.pending_rules.take()
            {
                let ctx = ui.ctx().clone();
                self.run_tasks(t, true, 0, &ctx);
            }
            if key(
                ui,
                cx,
                lrr,
                "later",
                &ll,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked()
            {
                self.v.pending_rules = None;
            }
            right = lrr.left() - 12.0;
        }
        // The last Move to Trash, for a minute: what went, and Undo.
        if self.bin.as_ref().is_some_and(|b| match b {
            BinNote::Moved { at, .. } | BinNote::Failed(_, _, at) => at.elapsed() > BIN_NOTE,
        }) {
            self.bin = None;
        }
        let mut undo = false;
        let ptext = match &self.bin {
            Some(BinNote::Moved { title, .. }) => {
                let uw = key_w(ui, cx, &cx.t("undo"), 12.0, false);
                let ur = Rect::from_min_size(pos2(right - uw, py), vec2(uw, 30.0));
                if key(
                    ui,
                    cx,
                    ur,
                    "undo",
                    &cx.t("undo"),
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    undo = true;
                }
                right = ur.left() - 12.0;
                ctx.request_repaint_after(BIN_NOTE);
                cx.ta(
                    if cfg!(windows) { "binned" } else { "trashed" },
                    &[("file", Arg::S(title))],
                )
            }
            Some(BinNote::Failed(k, e, _)) => {
                ctx.request_repaint_after(BIN_NOTE);
                cx.ta(k, &[("reason", Arg::S(e))])
            }
            None => ptext,
        };
        // ⌘Z (Ctrl+Z elsewhere) does what the Undo key does, while it shows
        // (not while the search is being typed in: there it undoes typing).
        if !undo
            && matches!(self.bin, Some(BinNote::Moved { .. }))
            && !ctx.egui_wants_keyboard_input()
        {
            undo = ctx.input_mut(|inp| {
                !inp.modifiers.shift && inp.consume_key(egui::Modifiers::COMMAND, egui::Key::Z)
            });
        }
        // ⌘Z also undoes the last Library job while its Undo shows.
        if !undo && self.bin.is_none() && !ctx.egui_wants_keyboard_input() {
            let job = if self.bulk_can_undo() {
                Some("bulk-undo")
            } else if matches!(&self.org, Some(Org::Done { moves, .. }) if !moves.is_empty()) {
                Some("org-undo")
            } else if matches!(&self.bat, Some(Bat::Done { got, .. })
                if got.iter().any(|(_, r)| matches!(r, batch::Repaired::Done { .. })))
            {
                Some("bat-undo")
            } else {
                None
            };
            if let Some(id) = job
                && ctx.input_mut(|inp| {
                    !inp.modifiers.shift && inp.consume_key(egui::Modifiers::COMMAND, egui::Key::Z)
                })
            {
                self.lib_act(id, vec![], &ctx);
                return;
            }
        }
        // The table changes under this frame: it is drawn again next frame.
        if undo {
            self.undo_trash(&ctx);
            return;
        }
        // Repair all and Organize by author: their question, progress or
        // outcome, with their keys (in place of the status line's own).
        let mut bar_of = (done, tasks);
        let repairable: Vec<PathBuf> = if self.v.show == 3 {
            order
                .iter()
                .filter(|&&i| {
                    rows[i]
                        .as_ref()
                        .is_some_and(|r| matches!(next_step(r), Some(m) if m != Mode::Metadata))
                })
                .map(|&i| self.v.paths[i].clone())
                .collect()
        } else {
            vec![]
        };
        let idle = !busy && !self.lib_busy() && self.v.pending_rules.is_none();
        let (line, keys) = match self.bulk_line(cx, &mut bar_of) {
            Some((l, k)) => (Some(l), k),
            None => self.lib_line(cx, &repairable, idle, &mut bar_of),
        };
        let ptext = line.unwrap_or(ptext);
        let mut act_key = None;
        for (id, label, primary) in keys.iter().rev() {
            let w = key_w(ui, cx, label, 12.0, *primary);
            let r = Rect::from_min_size(pos2(right - w, py), vec2(w, 30.0));
            if key(
                ui,
                cx,
                r,
                *id,
                label,
                if *primary {
                    KeyKind::Primary
                } else {
                    KeyKind::Plain
                },
                false,
                Lead::None,
                false,
            )
            .clicked()
            {
                act_key = Some(*id);
            }
            right = r.left() - 8.0;
        }
        if !keys.is_empty() {
            right -= 4.0;
        }
        if let Some(id) = act_key {
            self.lib_act(id, repairable, &ctx);
            return;
        }
        let (done, tasks) = bar_of;
        // A long line (a system's reason why a book was not moved) is cut at
        // the end to the room right of the search field; the whole of it is
        // in the tooltip.
        let pf = cx.f(11.0, Weight::Regular);
        let room = (right - sr.right() - 16.0 - 20.0 - 12.0).max(0.0);
        let full = ptext;
        let mut ptext = full.clone();
        let mut end = full.len();
        while end > 0 && draw::text_width(ui, &ptext, pf.clone()) > room {
            end = full.floor_char_boundary(end - 1);
            ptext = format!("{}…", full[..end].trim_end());
        }
        let ptw = draw::text_width(ui, &ptext, pf.clone());
        let bar = Rect::from_min_size(
            pos2(sr.right() + 16.0, py + 12.0),
            vec2((right - ptw - 12.0 - sr.right() - 16.0).max(20.0), 6.0),
        );
        well(&painter, p, bar, 3.0, c(p.well));
        if tasks > 0 {
            let fill =
                Rect::from_min_size(bar.min, vec2(bar.width() * done as f32 / tasks as f32, 6.0));
            painter.rect_filled(fill, 3, c(p.ink));
        }
        let pr = painter.text(
            pos2(right, bar.center().y),
            Align2::RIGHT_CENTER,
            &ptext,
            pf,
            if fresh.is_empty() {
                c(p.muted)
            } else {
                c(p.ink)
            },
        );
        if ptext != full {
            ui.interact(pr, ui.scope_id().with("status-full"), Sense::hover())
                .on_hover_text(&full);
        }
        // The rescan summary filters the table to what it found.
        if !fresh.is_empty()
            && ui
                .interact(pr, ui.scope_id().with("summary"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
        {
            self.v.show = 4;
        }

        // Rename's moves, the metadata form or its preview, in the table's
        // place.
        if self.bulk_area(
            ui,
            cx,
            Rect::from_min_max(pos2(main.left(), py + 30.0 + 16.0), main.max),
        ) {
            return;
        }
        // Organize by author: the moves it would make, in the table's place.
        if let Some(Org::Preview { plan, .. }) = &self.org {
            let area = Rect::from_min_max(pos2(main.left(), py + 30.0 + 16.0), main.max);
            org_table(ui, cx, area, plan, self.v.folder.as_deref());
            return;
        }

        // Table.
        let detail_h = 136.0;
        let dr = Rect::from_min_max(pos2(main.left(), main.bottom() - detail_h), main.max);
        let tr = Rect::from_min_max(
            pos2(main.left(), py + 30.0 + 16.0),
            pos2(main.right(), dr.top() - 16.0),
        );
        panel(&painter, p, tr);
        // The status is a lamp (its word is in the tooltip); the heading of
        // its column is left blank.
        let heads = [
            "",
            "col-title",
            "col-author",
            "col-lang",
            "col-format",
            "col-next",
            "col-done",
            "col-size",
        ]
        .map(|k| if k.is_empty() { String::new() } else { cx.t(k) });
        let status_words = [
            "status-valid",
            "status-warnings",
            "status-errors",
            "status-unreadable",
            "status-checking",
            "status-not-checked",
        ]
        .map(|k| cx.t(k));
        let next_words = [
            cx.t("tile-ready"),
            cx.t("mode-metadata"),
            cx.t("mode-repair"),
            cx.t("next-by-hand"),
        ];
        let hand_tip = cx.t("by-hand-tip");
        let done_word = |k: &str| match k {
            "repaired" => cx.t("done-repaired"),
            "optimized" => cx.t("done-optimized"),
            "metadata" => cx.t("done-metadata"),
            other => other.to_string(),
        };
        let f12 = cx.f(12.0, Weight::Regular);
        let fit = |k: usize, min: f32| min.max(caps_w(ui, cx, &heads[k]) + 12.0);
        let next_w = next_words
            .iter()
            .enumerate()
            // The last is never a key: no room for a key's sides.
            .map(|(k, w)| {
                let (weight, sides) = if k == 3 {
                    (Weight::Regular, 0.0)
                } else {
                    (Weight::Semibold, 20.0)
                };
                draw::text_width(ui, w, cx.f(12.0, weight)) + sides + NEXT_GAP
            })
            .fold(fit(5, 72.0) + 10.0, f32::max);
        // Room for the heading with its sort arrow.
        let format_w = (fit(4, 48.0) + 10.0)
            .max(draw::text_width(ui, "KEPUB 3.0", cx.f(12.0, Weight::Semibold)) + 14.0);
        let done_w = fit(6, 96.0).max(
            draw::text_width(
                ui,
                &format!("{} · {}", done_word("repaired"), done_word("optimized")),
                cx.f(11.0, Weight::Regular),
            ) + 12.0,
        );
        let cols = col_layout(
            tr,
            [
                26.0,
                fit(3, 44.0),
                format_w,
                next_w,
                done_w.min(200.0),
                fit(7, 64.0),
            ],
        );
        let hy = tr.top() + 18.0;
        for (i, name) in heads.iter().enumerate() {
            let (x0, x1, right) = cols[i];
            let (x, al) = if right {
                (x1, Align2::RIGHT_CENTER)
            } else {
                (x0, Align2::LEFT_CENTER)
            };
            let lr = caps(ui, cx, pos2(x, hy), name, al);
            // A header is a key: first click sorts in its natural order
            // (errors first, A to Z, most first), the next reverses it.
            let hit = Rect::from_x_y_ranges(x0..=x1, tr.top()..=tr.top() + 36.0);
            if ui
                .interact(hit, ui.scope_id().with(("sort", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.v.sort = match self.v.sort {
                    Some((c, rev)) if c == i => Some((i, !rev)),
                    _ => Some((i, false)),
                };
            }
            if let Some((sc, rev)) = self.v.sort
                && sc == i
            {
                // Up when the column reads ascending (A to Z, small to large).
                let up = natural_ascending(i) != rev;
                let tx = if right {
                    lr.left() - 9.0
                } else {
                    lr.right() + 9.0
                };
                let ctr = pos2(tx, hy);
                let pts = if up {
                    vec![
                        ctr + vec2(-4.0, 2.5),
                        ctr + vec2(4.0, 2.5),
                        ctr + vec2(0.0, -3.5),
                    ]
                } else {
                    vec![
                        ctr + vec2(-4.0, -2.5),
                        ctr + vec2(4.0, -2.5),
                        ctr + vec2(0.0, 3.5),
                    ]
                };
                ui.painter()
                    .add(egui::Shape::convex_polygon(pts, c(p.accent), Stroke::NONE));
            }
        }
        // The tick over the table: every book shown, or none.
        {
            let shown = order
                .iter()
                .filter(|&&i| self.v.chosen.contains(&self.v.paths[i]));
            let n = shown.count();
            let all = n > 0 && n == order.len();
            let tip = if all {
                cx.t("tick-none")
            } else {
                cx.t("tick-all")
            };
            if tick(
                ui,
                cx,
                pos2(tr.left() + TICK_X, hy),
                "tick-all",
                all,
                n > 0,
                &tip,
            ) && self.bulk.is_none()
            {
                self.tick_all(&order);
            }
        }
        let body = Rect::from_min_max(
            pos2(tr.left() + 1.0, tr.top() + 36.0),
            pos2(tr.right() - 1.0, tr.bottom() - 1.0),
        );
        let row_h = 30.0;
        let mut ticked = None;
        let tick_tip = cx.t("tick-row");
        let next_tips = [cx.t("open-in-metadata"), cx.t("open-in-repair")];
        // While a Library job writes to the books, no row opens one.
        let lib_busy = self.lib_busy();
        let mut clicked = None;
        let mut double = None;
        let mut act: Option<(usize, RowAct)> = None;
        let selected = self.v.selected;
        let running = self.v.job.is_some();
        let paths = &self.v.paths;
        let chosen = &self.v.chosen;
        let mut lamp_tips: Vec<(Rect, String)> = Vec::new();
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(body).id_salt("table"),
            |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_rows(ui, row_h, order.len(), |ui, range| {
                        for li in range {
                            let i = order[li];
                            let (rr, resp) =
                                ui.allocate_exact_size(vec2(body.width(), row_h), Sense::click());
                            if resp.clicked() {
                                clicked = Some(i);
                            }
                            if resp.double_clicked() && rows[i].is_some() {
                                double = Some(i);
                            }
                            resp.context_menu(|ui| {
                                let mut item = |ui: &mut egui::Ui, label: String, a: RowAct| {
                                    if ui.button(label).clicked() {
                                        act = Some((i, a));
                                        ui.close();
                                    }
                                };
                                item(ui, cx.t(reveal_label()), RowAct::Reveal);
                                item(ui, cx.t("revalidate"), RowAct::Revalidate);
                                if let Some(b) = &rows[i] {
                                    item(
                                        ui,
                                        cx.ta(
                                            "all-findings",
                                            &[("n", Arg::N(engine::total_findings(b) as i64))],
                                        ),
                                        RowAct::Report,
                                    );
                                }
                                item(ui, cx.t("open-in-metadata"), RowAct::Metadata);
                                item(ui, cx.t("open-in-repair"), RowAct::Repair);
                                item(ui, cx.t("open-in-optimize"), RowAct::Optimize);
                                item(ui, cx.t("open-in-ereader"), RowAct::EReader);
                                item(ui, cx.t("open-in-archive"), RowAct::Archive);
                                ui.separator();
                                // In a selection of several: all of them.
                                let many = if chosen.contains(&paths[i]) {
                                    chosen.len()
                                } else {
                                    1
                                };
                                let n = [("n", Arg::N(many as i64))];
                                item(ui, cx.ta("bulk-rename-menu", &n), RowAct::Rename);
                                if many > 1 {
                                    item(ui, cx.ta("bulk-edit-menu", &n), RowAct::EditMany);
                                }
                                ui.separator();
                                item(ui, cx.t(trash_label()), RowAct::Trash);
                            });
                            let painter = ui.painter();
                            painter.hline(
                                rr.x_range(),
                                rr.top() + 0.5,
                                Stroke::new(1.0, c(p.line)),
                            );
                            if selected == Some(i) || chosen.contains(&paths[i]) {
                                painter.rect_filled(rr.shrink2(vec2(0.0, 0.5)), 0, c(p.sel));
                            } else if resp.hovered() {
                                painter.rect_filled(
                                    rr,
                                    0,
                                    Color32::from_white_alpha(if p.dark { 6 } else { 40 }),
                                );
                            }
                            let cy = rr.center().y;
                            let f = f12.clone();
                            let name = paths[i]
                                .file_name()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            // Being validated again: shown as checking.
                            let again = rechecking.contains(&i);
                            let (x0, _, _) = cols[0];
                            let lx = pos2(x0 + 5.0, cy);
                            // New or changed in the last rescan: a ring round
                            // the lamp.
                            if fresh.contains(&i) {
                                ring(painter, lx, 16.0, c(p.accent), 1.5);
                            }
                            let status = rows[i].as_ref().map(|r| r.status).filter(|_| !again);
                            match status {
                                Some(Status::Valid) => lamp(painter, lx, 10.0, c(p.ok)),
                                Some(Status::Warnings) => lamp(painter, lx, 10.0, c(p.warn)),
                                Some(_) => lamp(painter, lx, 10.0, c(p.err)),
                                None => ring(painter, lx, 10.0, c(p.muted), 1.5),
                            }
                            let slabel = match status {
                                Some(Status::Valid) => &status_words[0],
                                Some(Status::Warnings) => &status_words[1],
                                Some(Status::Errors) => &status_words[2],
                                Some(Status::Unreadable) => &status_words[3],
                                None if running || again => &status_words[4],
                                None => &status_words[5],
                            };
                            lamp_tips.push((
                                Rect::from_center_size(lx, vec2(18.0, 18.0)),
                                slabel.clone(),
                            ));
                            let cell = |k: usize, s: &str, col: Color32, fnt: egui::FontId| {
                                let (a, b, right) = cols[k];
                                if right {
                                    painter.text(pos2(b, cy), Align2::RIGHT_CENTER, s, fnt, col);
                                } else {
                                    draw::text_clip(painter, pos2(a, cy), s, fnt, col, b - a - 8.0);
                                }
                            };
                            let mut next_mode = None;
                            match &rows[i] {
                                Some(r) => {
                                    cell(1, &r.title, c(p.ink), cx.f(12.0, Weight::Medium));
                                    // A gap in the metadata shows as a dash in
                                    // the warning colour.
                                    let gap = |k: &str| r.missing.iter().any(|m| m == k);
                                    if r.authors.trim().is_empty() || gap("f-author") {
                                        cell(2, "—", c(p.warn_text), f.clone());
                                    } else {
                                        cell(2, &r.authors, c(p.ink), f.clone());
                                    }
                                    match r.language.as_deref() {
                                        Some(l) if !l.is_empty() && !gap("f-language") => {
                                            cell(3, l, c(p.ink), f.clone())
                                        }
                                        _ => cell(3, "—", c(p.warn_text), f.clone()),
                                    }
                                    // A Kobo copy stands out from the EPUB it came
                                    // from, which has the same title.
                                    let weight = if r.is_kepub() {
                                        Weight::Semibold
                                    } else {
                                        Weight::Regular
                                    };
                                    cell(4, &r.format(), c(p.ink), cx.f(12.0, weight));
                                    // The next step is a key (drawn below);
                                    // plain words while it cannot be pressed.
                                    match next_step(r) {
                                        None if r.by_hand() => {
                                            cell(5, &next_words[3], c(p.muted), f.clone());
                                            let (x0, x1, _) = cols[5];
                                            lamp_tips.push((
                                                Rect::from_x_y_ranges(
                                                    x0..=x1 - NEXT_GAP,
                                                    rr.y_range(),
                                                ),
                                                hand_tip.clone(),
                                            ));
                                        }
                                        None => cell(5, &next_words[0], c(p.muted), f.clone()),
                                        // Repair is still being asked: no key
                                        // that might have to go again.
                                        Some(Mode::Repair)
                                            if self.v.library && r.fixes_known().is_none() =>
                                        {
                                            cell(5, "…", c(p.muted), f.clone())
                                        }
                                        Some(m) if again || lib_busy => cell(
                                            5,
                                            &next_words[if m == Mode::Metadata { 1 } else { 2 }],
                                            c(p.muted),
                                            f.clone(),
                                        ),
                                        Some(m) => next_mode = Some(m),
                                    }
                                    let done: Vec<String> =
                                        r.done.iter().map(|k| done_word(k)).collect();
                                    cell(
                                        6,
                                        &if done.is_empty() {
                                            "–".to_string()
                                        } else {
                                            done.join(" · ")
                                        },
                                        c(p.muted),
                                        cx.f(11.0, Weight::Regular),
                                    );
                                    cell(
                                        7,
                                        &cx.ta(
                                            "size-mb",
                                            &[("mb", Arg::S(&cx.i.dec(r.size as f64 / 1e6, 2)))],
                                        ),
                                        c(p.muted),
                                        f.clone(),
                                    );
                                }
                                None => {
                                    cell(
                                        1,
                                        name.trim_end_matches(".epub"),
                                        c(p.ink),
                                        cx.f(12.0, Weight::Medium),
                                    );
                                }
                            }
                            // The next step's key opens the book there; like
                            // the tick, it takes the click from its row.
                            if let Some(m) = next_mode {
                                let (k, a) = if m == Mode::Metadata {
                                    (0, RowAct::Metadata)
                                } else {
                                    (1, RowAct::Repair)
                                };
                                let (x0, x1, _) = cols[5];
                                let kr = Rect::from_min_max(
                                    pos2(x0, cy - 11.0),
                                    pos2(x1 - NEXT_GAP, cy + 9.0),
                                );
                                if key(
                                    ui,
                                    cx,
                                    kr,
                                    ("next", i),
                                    &next_words[k + 1],
                                    KeyKind::Plain,
                                    false,
                                    Lead::None,
                                    false,
                                )
                                .on_hover_text(&next_tips[k])
                                .clicked()
                                {
                                    act = Some((i, a));
                                }
                            }
                            // The tick: drawn last, so it takes the click
                            // from its row.
                            if tick(
                                ui,
                                cx,
                                pos2(tr.left() + TICK_X, cy),
                                ("tick", i),
                                chosen.contains(&paths[i]),
                                false,
                                &tick_tip,
                            ) {
                                ticked = Some(i);
                            }
                        }
                    });
            },
        );
        // The status word of the lamp under the pointer.
        if let Some(pos) = ui.ctx().pointer_hover_pos()
            && body.contains(pos)
            && let Some((r, t)) = lamp_tips.iter().find(|(r, _)| r.contains(pos))
        {
            ui.interact(*r, ui.scope_id().with("lamptip"), Sense::hover())
                .on_hover_text(t.as_str());
        }
        if let Some(i) = ticked {
            self.tick_row(i, &order, ctx.input(|inp| inp.modifiers.shift));
        } else if let Some(i) = clicked {
            self.click_row(i, &order, ctx.input(|inp| inp.modifiers));
        }
        if let Some(i) = double {
            self.go_to(Mode::Validate, i);
            return;
        }
        if let Some((i, a)) = act {
            self.v.selected = Some(i);
            match a {
                RowAct::Reveal => reveal(&self.v.paths[i]),
                RowAct::Revalidate => self.revalidate(i, &ctx),
                RowAct::Report => {
                    self.go_to(Mode::Validate, i);
                    return;
                }
                RowAct::Metadata => {
                    self.go_to(Mode::Metadata, i);
                    return;
                }
                RowAct::Repair => {
                    self.go_to(Mode::Repair, i);
                    return;
                }
                RowAct::Optimize => {
                    self.go_to(Mode::Optimize, i);
                    return;
                }
                RowAct::EReader => {
                    self.go_to(Mode::EReader, i);
                    return;
                }
                RowAct::Archive => {
                    self.go_to(Mode::Archive, i);
                    return;
                }
                RowAct::Trash => {
                    self.trash_book(i, &ctx);
                    return;
                }
                RowAct::Rename | RowAct::EditMany => {
                    let path = self.v.paths[i].clone();
                    let books = if self.v.chosen.contains(&path) {
                        self.bulk_books()
                    } else {
                        vec![path]
                    };
                    if self.bulk.is_none() {
                        self.bulk_start(books, a == RowAct::EditMany, &ctx);
                    }
                }
            }
        }
        // The selected book to the Trash: ⌘⌫ on macOS, Delete elsewhere (not
        // while the search is being typed in).
        let del = !ui.ctx().egui_wants_keyboard_input()
            && ui.ctx().input_mut(|inp| {
                if cfg!(target_os = "macos") {
                    inp.consume_key(egui::Modifiers::COMMAND, egui::Key::Backspace)
                } else {
                    inp.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
                }
            });
        if del && let Some(i) = self.v.selected {
            self.trash_book(i, &ctx);
            return;
        }

        // Detail: one line per kind of problem, the full report one key away.
        panel(&painter, p, dr);
        let sel = self.v.selected.and_then(|i| rows.get(i).cloned().flatten());
        // Metadata and Repair are keys in the book's row; only a ready book,
        // whose row has none, gets one here: Optimize.
        let ready = sel.as_ref().and_then(next_key) == Some(Mode::Optimize);
        let lr = cx.t("open-in-optimize");
        let rw = if ready {
            key_w(ui, cx, &lr, 14.0, false)
        } else {
            0.0
        };
        let mut open_report = false;
        let mut to_optimize = false;
        match &sel {
            Some(b) => {
                let la = cx.ta(
                    "all-findings",
                    &[("n", Arg::N(engine::total_findings(b) as i64))],
                );
                let aw = key_w(ui, cx, &la, 14.0, false);
                let kw = aw.max(rw);
                let ar = Rect::from_min_size(
                    pos2(dr.right() - 14.0 - kw, dr.top() + 12.0),
                    vec2(kw, 32.0),
                );
                let rr = Rect::from_min_size(pos2(ar.left(), ar.bottom() + 10.0), vec2(kw, 32.0));
                let head = painter.text(
                    pos2(dr.left() + 14.0, dr.top() + 22.0),
                    Align2::LEFT_CENTER,
                    &b.title,
                    cx.f(12.0, Weight::Semibold),
                    c(p.ink),
                );
                // The author after the title: why a search found this book.
                let head = if b.authors.is_empty() {
                    head
                } else {
                    painter.text(
                        pos2(head.right() + 6.0, head.center().y),
                        Align2::LEFT_CENTER,
                        format!("· {}", b.authors),
                        cx.f(12.0, Weight::Regular),
                        c(p.ink),
                    )
                };
                let head = painter.text(
                    pos2(head.right() + 6.0, head.center().y),
                    Align2::LEFT_CENTER,
                    cx.ta(
                        "detail-counts",
                        &[
                            ("errors", Arg::N(b.errors as i64)),
                            ("warnings", Arg::N(b.warnings as i64)),
                            ("ms", Arg::S(&format!("{:.0}", b.millis))),
                        ],
                    ),
                    cx.f(12.0, Weight::Regular),
                    c(p.muted),
                );
                if !b.missing.is_empty() {
                    let fields: Vec<String> = b.missing.iter().map(|k| cx.t(k)).collect();
                    draw::text_clip(
                        &painter,
                        pos2(head.right() + 6.0, head.center().y),
                        &format!(
                            "· {}",
                            cx.ta("missing-fields", &[("fields", Arg::S(&fields.join(", ")))])
                        ),
                        cx.f(12.0, Weight::Regular),
                        c(p.warn_text),
                        (ar.left() - 16.0 - head.right() - 6.0).max(1.0),
                    );
                }
                // Its file, inside the library folder: what tells two copies
                // of a book apart (shortened at the front, where they agree).
                let rel = self
                    .v
                    .folder
                    .as_ref()
                    .and_then(|f| b.path.strip_prefix(f).ok())
                    .unwrap_or(&b.path)
                    .display()
                    .to_string();
                let ff = cx.f(11.0, Weight::Regular);
                let room = ar.left() - 16.0 - dr.left() - 14.0;
                let mut shown = rel.clone();
                let mut cut = 0;
                while draw::text_width(ui, &shown, ff.clone()) > room && cut < rel.len() {
                    cut = rel.ceil_char_boundary(cut + 1);
                    shown = format!("…{}", &rel[cut..]);
                }
                let fy = dr.top() + 42.0;
                painter.text(
                    pos2(dr.left() + 14.0, fy),
                    Align2::LEFT_CENTER,
                    shown,
                    ff,
                    c(p.muted),
                );
                let groups = engine::group_book(b);
                for (k, g) in groups.iter().take(3).enumerate() {
                    let yy = dr.top() + 62.0 + k as f32 * 18.0;
                    group_line(
                        &painter,
                        cx,
                        &b.findings,
                        g,
                        dr.left() + 14.0,
                        yy,
                        ar.left() - 16.0,
                    );
                }
                if groups.len() > 3 {
                    painter.text(
                        pos2(dr.left() + 14.0, dr.top() + 62.0 + 3.0 * 18.0),
                        Align2::LEFT_CENTER,
                        cx.ta("more-kinds", &[("n", Arg::N(groups.len() as i64 - 3))]),
                        cx.f(11.0, Weight::Regular),
                        c(p.muted),
                    );
                }
                if b.findings.is_empty() {
                    painter.text(
                        pos2(dr.left() + 14.0, dr.top() + 68.0),
                        Align2::LEFT_CENTER,
                        cx.t("detail-none"),
                        cx.f(12.0, Weight::Regular),
                        c(p.muted),
                    );
                } else {
                    open_report = key(
                        ui,
                        cx,
                        ar,
                        "allfindings",
                        &la,
                        KeyKind::Plain,
                        false,
                        Lead::None,
                        false,
                    )
                    .clicked();
                    to_optimize = ready
                        && key(
                            ui,
                            cx,
                            rr,
                            "optimize",
                            &lr,
                            KeyKind::Plain,
                            false,
                            Lead::None,
                            false,
                        )
                        .clicked();
                }
            }
            None => {
                painter.text(
                    pos2(dr.left() + 14.0, dr.center().y),
                    Align2::LEFT_CENTER,
                    cx.t("detail-empty"),
                    cx.f(12.0, Weight::Regular),
                    c(p.muted),
                );
            }
        }
        if open_report && let Some(i) = self.v.selected {
            self.go_to(Mode::Validate, i);
            return;
        }
        if to_optimize && let Some(i) = self.v.selected {
            self.go_to(Mode::Optimize, i);
        }
    }

    /// The status line of Repair all and Organize by author: its text (None:
    /// the line's own) and keys (action, label, primary). `bar` is set to
    /// their progress while they run. `repairable`: the books the Needs
    /// repair filter shows, which Repair all would take.
    fn lib_line(
        &self,
        cx: &Ctx,
        repairable: &[PathBuf],
        idle: bool,
        bar: &mut (usize, usize),
    ) -> (Option<String>, Vec<(&'static str, String, bool)>) {
        let n = |k: &str, v: usize| cx.ta(k, &[("n", Arg::N(v as i64))]);
        match (&self.org, &self.bat) {
            (Some(Org::Reading { books, got, .. }), _) => {
                let d = got.lock().unwrap().len();
                *bar = (d, books.len());
                (
                    Some(cx.ta(
                        "org-reading",
                        &[
                            ("done", Arg::N(d as i64)),
                            ("total", Arg::N(books.len() as i64)),
                        ],
                    )),
                    vec![("org-cancel", cx.t("lib-cancel"), false)],
                )
            }
            (Some(Org::Preview { plan, .. }), _) => {
                let mut parts = vec![];
                if !plan.moves.is_empty() {
                    parts.push(cx.ta(
                        "org-plan",
                        &[
                            ("n", Arg::N(plan.moves.len() as i64)),
                            ("folders", Arg::N(plan.folders as i64)),
                        ],
                    ));
                }
                if plan.in_place > 0 {
                    parts.push(n("org-in-place", plan.in_place));
                }
                if plan.no_author > 0 {
                    parts.push(n("org-no-author", plan.no_author));
                }
                let mut keys = vec![("org-cancel", cx.t("lib-cancel"), false)];
                if plan.moves.is_empty() {
                    parts.insert(0, cx.t("org-nothing"));
                } else {
                    keys.push(("org-go", n("org-go", plan.moves.len()), true));
                }
                (Some(parts.join(" · ")), keys)
            }
            (Some(Org::Moving(_)), _) => (Some(cx.t("org-moving")), vec![]),
            (Some(Org::Done { moves, failed }), _) => {
                let mut parts = vec![n("org-moved", moves.len())];
                if let Some((_, e)) = failed.first() {
                    parts.push(cx.ta(
                        "org-failed",
                        &[("n", Arg::N(failed.len() as i64)), ("reason", Arg::S(e))],
                    ));
                }
                let mut keys = vec![];
                if !moves.is_empty() {
                    keys.push(("org-undo", cx.t("undo"), false));
                }
                keys.push(("org-ok", cx.t("ok"), false));
                (Some(parts.join(" · ")), keys)
            }
            (Some(Org::Undone(k, err)), _) => {
                let mut t = n("org-undone", *k);
                if let Some(e) = err {
                    t = format!(
                        "{t} · {}",
                        cx.ta("put-back-failed", &[("reason", Arg::S(e))])
                    );
                }
                (Some(t), vec![("org-ok", cx.t("ok"), false)])
            }
            (None, Some(Bat::Ask(books))) => (
                Some(cx.ta(
                    "bat-ask",
                    &[
                        ("n", Arg::N(books.len() as i64)),
                        ("folder", Arg::S(batch::BACKUP_DIR)),
                    ],
                )),
                vec![
                    ("bat-cancel", cx.t("lib-cancel"), false),
                    ("bat-go-all", cx.t("bat-go-all"), false),
                    ("bat-go", cx.t("bat-go"), true),
                ],
            ),
            (None, Some(Bat::Running { total, got, .. })) => {
                let d = got.lock().unwrap().len();
                *bar = (d, *total);
                (
                    Some(cx.ta(
                        "bat-running",
                        &[("done", Arg::N(d as i64)), ("total", Arg::N(*total as i64))],
                    )),
                    vec![("bat-stop", cx.t("stop"), false)],
                )
            }
            (
                None,
                Some(Bat::Done {
                    got, stopped, all, ..
                }),
            ) => {
                let (mut fixed, mut left, mut untouched, mut failed) = (0, 0, 0, 0);
                let mut reason = None;
                for (_, r) in got {
                    match r {
                        batch::Repaired::Done { valid, .. } => {
                            fixed += 1;
                            if !valid {
                                left += 1;
                            }
                        }
                        batch::Repaired::Untouched | batch::Repaired::Worse => untouched += 1,
                        batch::Repaired::Failed(e) => {
                            failed += 1;
                            reason.get_or_insert(e.as_str());
                        }
                    }
                }
                let mut parts = vec![n("bat-repaired", fixed)];
                if left > 0 {
                    parts.push(n("bat-left", left));
                }
                if untouched > 0 {
                    parts.push(n(
                        if *all {
                            "bat-unchanged"
                        } else {
                            "bat-untouched"
                        },
                        untouched,
                    ));
                }
                if let Some(e) = reason {
                    parts.push(cx.ta(
                        "bat-failed",
                        &[("n", Arg::N(failed as i64)), ("reason", Arg::S(e))],
                    ));
                }
                if *stopped {
                    parts.push(cx.t("bat-stopped"));
                }
                let mut keys = vec![];
                if fixed > 0 {
                    keys.push(("bat-show", cx.t("bat-show"), false));
                    keys.push(("bat-undo", cx.t("undo"), false));
                }
                keys.push(("bat-ok", cx.t("ok"), false));
                (Some(parts.join(" · ")), keys)
            }
            (None, Some(Bat::Undone(k, err))) => {
                let mut t = n("bat-undone", *k);
                if let Some(e) = err {
                    t = format!(
                        "{t} · {}",
                        cx.ta("put-back-failed", &[("reason", Arg::S(e))])
                    );
                }
                (Some(t), vec![("bat-ok", cx.t("ok"), false)])
            }
            (None, None) if idle && !repairable.is_empty() => (
                None,
                vec![("bat-ask", n("bat-key", repairable.len()), false)],
            ),
            _ => (None, vec![]),
        }
    }

    /// A key of [`Self::lib_line`] was pressed.
    fn lib_act(&mut self, id: &str, repairable: Vec<PathBuf>, ctx: &egui::Context) {
        match id {
            "bat-ask" => {
                self.org = None;
                self.bulk = None;
                self.bat = Some(Bat::Ask(repairable));
            }
            "bat-go" | "bat-go-all" => {
                if let Some(Bat::Ask(books)) = self.bat.take() {
                    self.bat_start(books, id == "bat-go-all", ctx);
                }
            }
            "bat-stop" => {
                if let Some(Bat::Running { run, .. }) = &self.bat {
                    run.job.cancel();
                }
            }
            "bat-show" => {
                if let Some(Bat::Done { root, .. }) = &self.bat {
                    reveal(root);
                }
            }
            "bat-undo" => self.bat_undo(ctx),
            "bat-cancel" | "bat-ok" => self.bat = None,
            "org-go" => self.org_apply(),
            "org-undo" => self.org_undo(ctx),
            id if id.starts_with("bulk-") => self.bulk_act(id, ctx),
            "org-cancel" | "org-ok" => {
                if let Some(Org::Reading { run, .. }) = &self.org {
                    run.job.cancel();
                }
                self.org = None;
            }
            _ => {}
        }
    }

    /// The book selected in the Library.
    fn selected_path(&self) -> Option<PathBuf> {
        self.v.selected.and_then(|i| self.v.paths.get(i).cloned())
    }

    /// Open the Library's book `i` in another mode (its report in Validate,
    /// its next step).
    fn go_to(&mut self, m: Mode, i: usize) {
        let path = self.v.paths[i].clone();
        if m == Mode::Metadata {
            self.open_meta_listed(path);
        } else if m == Mode::Validate {
            self.one_pick = Some(path.clone());
            self.one_input = Some(path);
        } else if m == Mode::Optimize {
            self.opt_pick = Some(path.clone());
            self.optimize_input = Some(path);
        } else if m == Mode::EReader {
            self.ere_pick = Some(path.clone());
            self.ere_input = Some(path);
        } else if m == Mode::Archive {
            self.arc_pick = Some(path.clone());
            self.arc_input = Some(path);
        } else {
            self.rep_pick = Some(path.clone());
            self.repair_input = Some(path);
        }
        self.mode = m;
    }

    /// The book at `path` was just written over: give it the name Settings ›
    /// Output asks for, and tell every mode that holds it. When the system
    /// refuses, the book stays, saved, under its old name.
    fn rename_over(&mut self, path: &std::path::Path) -> PathBuf {
        let to = self.s.naming().over(path);
        if to == path || std::fs::rename(path, &to).is_err() {
            return path.to_path_buf();
        }
        self.repath(path, &to);
        to
    }

    /// The book at `path` is now at `to`: every mode that holds it follows.
    fn repath(&mut self, path: &std::path::Path, to: &std::path::Path) {
        let to = to.to_path_buf();
        for p in [
            &mut self.meta_path,
            &mut self.meta_pick,
            &mut self.meta_saved,
            &mut self.rep.path,
            &mut self.rep_pick,
            &mut self.repair_input,
            &mut self.opt.path,
            &mut self.opt_pick,
            &mut self.optimize_input,
            &mut self.ere.path,
            &mut self.ere_pick,
            &mut self.ere_input,
            &mut self.arc.path,
            &mut self.arc_pick,
            &mut self.arc_input,
        ]
        .into_iter()
        .flatten()
        .chain(&mut self.meta_list)
        .chain(&mut self.v.paths)
        {
            if p == path {
                p.clone_from(&to);
            }
        }
        for r in self.v.shared.lock().unwrap().results.iter_mut().flatten() {
            if r.path == path {
                r.path.clone_from(&to);
            }
        }
        if self.meta_copies.remove(path) {
            self.meta_copies.insert(to.clone());
        }
        if self.meta_path.as_ref() == Some(&to)
            && let (Some(m), Some(n)) = (&mut self.meta, to.file_name())
        {
            m.file_name = n.to_string_lossy().into_owned();
        }
    }

    /// A book another mode just wrote: when it lies in Validate's library,
    /// its row is checked again now (a book written over) or added and
    /// checked (a new copy, selected, so Validate opens on it).
    fn note_written(&mut self, path: &std::path::Path, ctx: &egui::Context) {
        let Some(folder) = self.v.folder.clone().filter(|_| self.v.library) else {
            return;
        };
        let canon = |p: &std::path::Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        let (path_c, folder_c) = (canon(path), canon(&folder));
        if !path_c.starts_with(&folder_c) {
            return;
        }
        let i = match self.v.paths.iter().position(|p| canon(p) == path_c) {
            Some(i) => i,
            None => {
                self.v.paths.push(path.to_path_buf());
                let mut sh = self.v.shared.lock().unwrap();
                sh.results.push(None);
                let i = sh.results.len() - 1;
                sh.fresh.insert(i);
                drop(sh);
                self.v.selected = Some(i);
                i
            }
        };
        self.revalidate(i, ctx);
    }

    /// Record what a mode just did to books of the library (the Done column):
    /// at once on a row that has its result, else when the result comes.
    fn apply_marks(&mut self) {
        let marks = std::mem::take(&mut self.marks);
        if marks.is_empty() || !self.v.library {
            return;
        }
        let canon = |p: &std::path::Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        let mut sh = self.v.shared.lock().unwrap();
        for (path, kind) in marks {
            let pc = canon(&path);
            let Some(i) = self.v.paths.iter().position(|p| canon(p) == pc) else {
                continue;
            };
            let row = self.v.paths[i].clone();
            match sh.results.get_mut(i).and_then(|r| r.as_mut()) {
                Some(r) => {
                    if !r.done.iter().any(|k| k == kind) {
                        r.done.push(kind.to_string());
                    }
                }
                None => {
                    let w = sh.marks.entry(row).or_default();
                    if !w.iter().any(|k| k == kind) {
                        w.push(kind.to_string());
                    }
                }
            }
            sh.dirty = true;
        }
    }

    /// Validate one book again in the background (after a repair, say); its
    /// row shows "checking" until the new result replaces the old one.
    fn revalidate(&mut self, i: usize, ctx: &egui::Context) {
        let path = self.v.paths[i].clone();
        let profile = engine::PROFILES[self.s.profile];
        let shared = self.v.shared.clone();
        let job = {
            let mut s = shared.lock().unwrap();
            if !s.rechecking.insert(i) {
                return;
            }
            s.job
        };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut r = engine::validate_one(i, &path, profile);
            engine::cap_findings(&mut r);
            let mut s = shared.lock().unwrap();
            // The table was made again meanwhile: row i is another book.
            if s.job != job {
                return;
            }
            s.settle(i, r);
            s.rechecking.remove(&i);
            s.dirty = true;
            drop(s);
            ctx.request_repaint();
        });
    }

    /// Validate takes what was dropped: one book is opened; several files or
    /// a folder make it ask (it checks one book at a time).
    fn one_take(&mut self, dropped: Vec<PathBuf>) {
        let one_epub = dropped.len() == 1
            && dropped[0].is_file()
            && dropped[0]
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("epub"));
        if one_epub {
            self.one_input = dropped.into_iter().next();
        } else {
            self.one.many = Some(dropped);
        }
    }

    /// Check `path` on its own, in the background, in full (nothing capped:
    /// the report lists every place).
    fn one_open(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.stamp(Mode::Validate, &path);
        self.one = OneState {
            path: Some(path.clone()),
            ..Default::default()
        };
        let profile = engine::PROFILES[self.s.profile];
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(engine::validate_one(0, &path, profile));
            ctx.request_repaint();
        });
        self.one.job = Some(rx);
    }

    /// The check's result; a book of the Library gets it in its row too.
    fn one_poll(&mut self) {
        let Some(rx) = &self.one.job else {
            return;
        };
        let Ok(mut r) = rx.try_recv() else {
            return;
        };
        self.one.job = None;
        if let Some(i) = self.one_row() {
            let mut row = r.clone();
            row.index = i;
            row.path.clone_from(&self.v.paths[i]);
            engine::cap_findings(&mut row);
            let mut sh = self.v.shared.lock().unwrap();
            sh.settle(i, row);
            sh.dirty = true;
            r.fixes = sh.results[i].as_ref().and_then(|x| x.fixes.clone());
        }
        self.one.result = Some(r);
    }

    /// The Library row of Validate's book: the same file, or the same bytes
    /// elsewhere in the library.
    fn one_row(&self) -> Option<usize> {
        let path = self.one.path.as_ref()?;
        let folder = self.v.folder.as_ref().filter(|_| self.v.library)?;
        let canon = |p: &std::path::Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        let pc = canon(path);
        if pc.starts_with(canon(folder))
            && let Some(i) = self.v.paths.iter().position(|p| canon(p) == pc)
        {
            return Some(i);
        }
        let hash = self.one.result.as_ref().map(|r| r.hash.as_str())?;
        if hash.is_empty() {
            return None;
        }
        self.v
            .shared
            .lock()
            .unwrap()
            .results
            .iter()
            .position(|r| r.as_ref().is_some_and(|r| r.hash == hash))
    }

    /// Copy Validate's book into the library folder (never moved: the
    /// original stays where the user keeps it). A name already taken gets
    /// " (2)", " (3)"…
    fn one_copy(&mut self, cx: &Ctx) {
        let (Some(src), Some(folder)) = (
            self.one.path.clone(),
            self.v.folder.clone().filter(|_| self.v.library),
        ) else {
            return;
        };
        let stem = src
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "book".into());
        let mut dest = folder.join(format!("{stem}.epub"));
        let mut n = 2;
        while dest.exists() {
            dest = folder.join(format!("{stem} ({n}).epub"));
            n += 1;
        }
        self.one.msg = Some(match std::fs::copy(&src, &dest) {
            Ok(_) => {
                let file = dest
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.written.push(dest);
                (
                    Lamp::Ok,
                    cx.ta("copied-to-library", &[("file", Arg::S(&file))]),
                )
            }
            Err(e) => (
                Lamp::Err,
                cx.ta("save-failed", &[("reason", Arg::S(&e.to_string()))]),
            ),
        });
    }

    /// Validate: one book, its counts and its full report. Nothing is kept
    /// after it; a book to keep goes to the Library (Copy to library).
    fn one_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        if let Some(path) = self.one_input.take() {
            self.one.many = None;
            self.one_open(path, ui.ctx());
        }
        self.one_poll();
        let p = cx.p;
        let ctx = ui.ctx().clone();
        let painter = ui.painter().clone();
        let y = main.top();
        let busy = self.one.job.is_some();

        // Row 1: the book, Open book…, Validate; or, after a drop of several
        // files or a folder, the question.
        let wr_right;
        if let Some(many) = self.one.many.clone() {
            // The folder the drop came from, when there is one.
            let dir = if many.len() == 1 && many[0].is_dir() {
                Some(many[0].clone())
            } else {
                let first = many.first().and_then(|f| f.parent().map(PathBuf::from));
                first.filter(|d| many.iter().all(|f| f.parent() == Some(d.as_path())))
            };
            let first_book = many.iter().find_map(|f| {
                if f.is_dir() {
                    engine::scan(f).into_iter().next()
                } else {
                    f.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("epub"))
                        .then(|| f.clone())
                }
            });
            let mut xr = main.right();
            let lf = cx.t("check-first");
            if first_book.is_some() {
                let fw = key_w(ui, cx, &lf, 14.0, dir.is_none());
                let fr = Rect::from_min_size(pos2(xr - fw, y), vec2(fw, 36.0));
                if key(
                    ui,
                    cx,
                    fr,
                    "one-first",
                    &lf,
                    if dir.is_none() {
                        KeyKind::Primary
                    } else {
                        KeyKind::Plain
                    },
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                    && let Some(b) = first_book.clone()
                {
                    self.one_input = Some(b);
                }
                xr = fr.left() - 12.0;
            }
            if let Some(d) = &dir {
                let ll = cx.t("open-in-library");
                let lw = key_w(ui, cx, &ll, 16.0, true);
                let lr = Rect::from_min_size(pos2(xr - lw, y), vec2(lw, 36.0));
                if key(
                    ui,
                    cx,
                    lr,
                    "one-library",
                    &ll,
                    KeyKind::Primary,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    self.one.many = None;
                    self.load_folder(d.clone(), &ctx);
                    self.mode = Mode::Library;
                    return;
                }
                xr = lr.left() - 12.0;
            }
            let wr = Rect::from_min_max(pos2(main.left(), y), pos2(xr, y + 36.0));
            well(&painter, p, wr, 6.0, c(p.well));
            draw::file_icon(
                &painter,
                Rect::from_center_size(pos2(wr.left() + 20.0, wr.center().y), vec2(16.0, 16.0)),
                c(p.warn),
            );
            draw::text_clip(
                &painter,
                pos2(wr.left() + 36.0, wr.center().y),
                &cx.ta("val-many", &[("n", Arg::N(many.len() as i64))]),
                cx.f(12.0, Weight::Regular),
                c(p.ink),
                wr.width() - 48.0,
            );
            wr_right = wr.right();
        } else {
            let (lv, lo) = (cx.t("validate"), cx.t("open-book"));
            let vw = key_w(ui, cx, &lv, 20.0, true);
            let vr = Rect::from_min_size(pos2(main.right() - vw, y), vec2(vw, 36.0));
            if key(
                ui,
                cx,
                vr,
                "one-validate",
                &lv,
                KeyKind::Primary,
                busy,
                Lead::None,
                false,
            )
            .clicked()
                && !busy
                && let Some(path) = self.one.path.clone()
            {
                self.one_open(path, &ctx);
            }
            let ow = key_w(ui, cx, &lo, 14.0, false);
            let orr = Rect::from_min_size(pos2(vr.left() - 12.0 - ow, y), vec2(ow, 36.0));
            if key(
                ui,
                cx,
                orr,
                "one-open",
                &lo,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked()
                && let Some(f) = rfd::FileDialog::new()
                    .add_filter("EPUB", &["epub"])
                    .pick_file()
            {
                self.one_open(f, &ctx);
            }
            let wr = Rect::from_min_max(pos2(main.left(), y), pos2(orr.left() - 12.0, y + 36.0));
            well(&painter, p, wr, 6.0, c(p.well));
            draw::file_icon(
                &painter,
                Rect::from_center_size(pos2(wr.left() + 20.0, wr.center().y), vec2(16.0, 16.0)),
                c(p.ink),
            );
            match &self.one.path {
                Some(path) => {
                    let name = path
                        .file_name()
                        .map(|f| f.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let fmax = wr.width() - 48.0;
                    let f12 = cx.f(12.0, Weight::Regular);
                    let nw = draw::text_width(ui, &name, f12.clone()).min(fmax);
                    draw::text_clip(
                        &painter,
                        pos2(wr.left() + 36.0, wr.center().y),
                        &name,
                        f12.clone(),
                        c(p.ink),
                        fmax,
                    );
                    let mut info = String::new();
                    if let Some(d) = path.parent() {
                        info.push_str(&format!("· {} ", tilde(d)));
                    }
                    if let Some(r) = &self.one.result {
                        info.push_str(&format!(
                            "· {} ",
                            cx.ta(
                                "size-mb",
                                &[("mb", Arg::S(&cx.i.dec(r.size as f64 / 1e6, 2)))]
                            )
                        ));
                    }
                    info.push_str(&cx.t("val-hint"));
                    draw::text_clip(
                        &painter,
                        pos2(wr.left() + 36.0 + nw + 6.0, wr.center().y),
                        &info,
                        f12,
                        c(p.muted),
                        (wr.right() - (wr.left() + 36.0 + nw + 6.0) - 12.0).max(1.0),
                    );
                }
                None => {
                    painter.text(
                        pos2(wr.left() + 36.0, wr.center().y),
                        Align2::LEFT_CENTER,
                        cx.t("val-empty"),
                        cx.f(12.0, Weight::Regular),
                        c(p.muted),
                    );
                }
            }
            wr_right = wr.right();
        }
        let _ = wr_right;

        // No book yet: the start panel.
        let Some(path) = self.one.path.clone() else {
            let area = Rect::from_min_max(pos2(main.left(), y + 52.0), main.max);
            let (open, to_library) = start_card(ui, cx, area.center(), &cx.t("val-start-hint"));
            if open
                && let Some(f) = rfd::FileDialog::new()
                    .add_filter("EPUB", &["epub"])
                    .pick_file()
            {
                self.one.many = None;
                self.one_open(f, &ctx);
            }
            if to_library {
                self.mode = Mode::Library;
            }
            return;
        };
        let b = self.one.result.clone();

        // Row 2: the book's counts.
        let ty = y + 36.0 + 16.0;
        let tw = (main.width() - 36.0) / 4.0;
        let dash = "–".to_string();
        let tiles = [
            (
                "tile-epub",
                None,
                b.as_ref().map_or(dash.clone(), |b| b.epub_version.clone()),
            ),
            (
                "tile-errors",
                Some(p.err),
                b.as_ref().map_or(dash.clone(), |b| b.errors.to_string()),
            ),
            (
                "tile-warnings",
                Some(p.warn),
                b.as_ref().map_or(dash.clone(), |b| b.warnings.to_string()),
            ),
            (
                "tile-missing",
                Some(p.muted),
                b.as_ref()
                    .map_or(dash.clone(), |b| b.missing.len().to_string()),
            ),
        ];
        for (k, (label, col, v)) in tiles.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(main.left() + k as f32 * (tw + 12.0), ty),
                vec2(tw, 90.0),
            );
            panel(&painter, p, r);
            let mut lx = r.left() + 14.0;
            if let Some(col) = col {
                lamp(&painter, pos2(lx + 4.0, r.top() + 20.0), 8.0, c(*col));
                lx += 14.0;
            }
            caps(
                ui,
                cx,
                pos2(lx, r.top() + 20.0),
                &cx.t(label),
                Align2::LEFT_CENTER,
            );
            lcd(
                &painter,
                cx,
                Rect::from_min_max(
                    pos2(r.left() + 14.0, r.top() + 36.0),
                    pos2(r.right() - 14.0, r.bottom() - 12.0),
                ),
                v,
                28.0,
            );
        }

        // Row 4 (bottom): a note or the last message, and the book's keys.
        let by = main.bottom() - 36.0;
        let mut xr = main.right();
        let next = b.as_ref().and_then(next_key);
        let mut go_next = false;
        if let Some(m) = next {
            let ln = cx.t(match m {
                Mode::Metadata => "open-in-metadata",
                Mode::Optimize => "open-in-optimize",
                _ => "open-in-repair",
            });
            let nw = key_w(ui, cx, &ln, 16.0, true);
            let nr = Rect::from_min_size(pos2(xr - nw, by), vec2(nw, 36.0));
            go_next = key(
                ui,
                cx,
                nr,
                "one-next",
                &ln,
                KeyKind::Primary,
                false,
                Lead::None,
                false,
            )
            .clicked();
            xr = nr.left() - 12.0;
        }
        // The Library key: copy the book in, or show it there, or choose the
        // library's folder first.
        let row = b.as_ref().and(self.one_row());
        let has_library = self.v.library && self.v.folder.is_some();
        let ll = cx.t(match (row, has_library) {
            (Some(_), _) => "in-library",
            (None, true) => "copy-to-library",
            (None, false) => "choose-library",
        });
        let lw = key_w(ui, cx, &ll, 14.0, false);
        let lr = Rect::from_min_size(pos2(xr - lw, by), vec2(lw, 36.0));
        let lib_click = b.is_some()
            && key(
                ui,
                cx,
                lr,
                "one-lib",
                &ll,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked();
        xr = lr.left() - 12.0;
        let ls = cx.t("save-report");
        let sw = key_w(ui, cx, &ls, 14.0, false);
        let sr = Rect::from_min_size(pos2(xr - sw, by), vec2(sw, 36.0));
        let save = b.is_some()
            && key(
                ui,
                cx,
                sr,
                "one-save",
                &ls,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked();
        let note_w = (sr.left() - 16.0 - main.left()).max(1.0);
        match &self.one.msg {
            Some((kind, text)) => {
                let col = match kind {
                    Lamp::Ok => p.ok,
                    Lamp::Warn => p.warn,
                    Lamp::Err => p.err,
                };
                lamp(&painter, pos2(main.left() + 4.0, by + 18.0), 8.0, c(col));
                draw::text_clip(
                    &painter,
                    pos2(main.left() + 14.0, by + 18.0),
                    text,
                    cx.f(11.0, Weight::Regular),
                    c(p.muted),
                    note_w - 14.0,
                );
            }
            None => draw::text_clip(
                &painter,
                pos2(main.left(), by + 18.0),
                &cx.t("library-note"),
                cx.f(11.0, Weight::Regular),
                c(p.muted),
                note_w,
            ),
        }

        // Row 3: the report.
        let body = Rect::from_min_max(
            pos2(main.left(), ty + 90.0 + 16.0),
            pos2(main.right(), by - 16.0),
        );
        panel(&painter, p, body);
        let mut toggle = None;
        match &b {
            None => {
                painter.text(
                    pos2(body.left() + 14.0, body.top() + 22.0),
                    Align2::LEFT_CENTER,
                    cx.t("status-checking"),
                    cx.f(12.0, Weight::Regular),
                    c(p.muted),
                );
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            Some(b) => {
                // Header: title and author; the next step; the filter.
                let opts = ["filter-all", "filter-errors", "filter-warnings"].map(|k| cx.t(k));
                let mut fx = body.right() - 14.0;
                for (k, o) in opts.iter().enumerate().rev() {
                    let w = key_w(ui, cx, o, 9.0, true) + 14.0;
                    fx -= w;
                    let on = self.one.filter == k;
                    let lead = Lead::Lamp(Some(if on { c(p.accent) } else { c(p.lamp_off) }));
                    if key(
                        ui,
                        cx,
                        Rect::from_min_size(pos2(fx, body.top() + 12.0), vec2(w, 30.0)),
                        ("one-filter", k),
                        o,
                        KeyKind::Plain,
                        on,
                        lead,
                        false,
                    )
                    .clicked()
                    {
                        self.one.filter = k;
                    }
                    fx -= 6.0;
                }
                let hx = body.left() + 14.0;
                let hmax = (fx - 12.0 - hx).max(1.0);
                let title = if b.authors.is_empty() {
                    b.title.clone()
                } else {
                    format!("{} · {}", b.title, b.authors)
                };
                draw::text_clip(
                    &painter,
                    pos2(hx, body.top() + 20.0),
                    &title,
                    cx.f(13.0, Weight::Semibold),
                    c(p.ink),
                    hmax,
                );
                let mut line = match next {
                    Some(m) => cx.ta(
                        "val-next",
                        &[(
                            "mode",
                            Arg::S(&cx.t(match m {
                                Mode::Metadata => "mode-metadata",
                                Mode::Optimize => "mode-optimize",
                                _ => "mode-repair",
                            })),
                        )],
                    ),
                    None => cx.t("detail-none"),
                };
                if !b.missing.is_empty() {
                    let fields: Vec<String> = b.missing.iter().map(|k| cx.t(k)).collect();
                    line.push_str(&format!(
                        " · {}",
                        cx.ta("missing-fields", &[("fields", Arg::S(&fields.join(", ")))])
                    ));
                }
                draw::text_clip(
                    &painter,
                    pos2(hx, body.top() + 38.0),
                    &line,
                    cx.f(11.0, Weight::Regular),
                    c(p.muted),
                    hmax,
                );
                let list = Rect::from_min_max(
                    pos2(body.left() + 1.0, body.top() + 54.0),
                    pos2(body.right() - 1.0, body.bottom() - 6.0),
                );
                painter.hline(
                    list.x_range(),
                    list.top() - 0.5,
                    Stroke::new(1.0, c(p.line)),
                );
                let groups = engine::group_book(b);
                toggle = findings_list(ui, cx, list, b, &groups, self.one.filter, &self.one.open);
            }
        }
        if let Some(gi) = toggle
            && !self.one.open.remove(&gi)
        {
            self.one.open.insert(gi);
        }
        if go_next && let Some(m) = next {
            match m {
                Mode::Metadata => self.open_meta_alone(path.clone()),
                Mode::Optimize => {
                    self.opt_pick = Some(path.clone());
                    self.optimize_input = Some(path.clone());
                }
                _ => {
                    self.rep_pick = Some(path.clone());
                    self.repair_input = Some(path.clone());
                }
            }
            self.mode = m;
        }
        if lib_click {
            match (row, has_library) {
                (Some(i), _) => {
                    self.v.selected = Some(i);
                    self.mode = Mode::Library;
                }
                (None, true) => self.one_copy(cx),
                (None, false) => {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.load_folder(dir, &ctx);
                    }
                }
            }
        }
        if save {
            let stem = epublift::output_stem(&path, false);
            if let Some(out) = rfd::FileDialog::new()
                .set_file_name(format!("{stem}_report.json"))
                .add_filter("JSON", &["json"])
                .add_filter("Text", &["txt"])
                .save_file()
            {
                let name = out
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.one.msg = Some(
                    match engine::write_report(&path, &out, engine::PROFILES[self.s.profile]) {
                        Ok(()) => (Lamp::Ok, cx.ta("report-saved", &[("file", Arg::S(&name))])),
                        Err(e) => (Lamp::Err, cx.ta("save-failed", &[("reason", Arg::S(&e))])),
                    },
                );
            }
        }
    }

    fn meta_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        let p = cx.p;
        let painter = ui.painter().clone();
        let y = main.top();
        let lo = cx.t("open-book");
        let ow = key_w(ui, cx, &lo, 14.0, false);
        let orr = Rect::from_min_size(pos2(main.right() - ow, y), vec2(ow, 36.0));
        if key(
            ui,
            cx,
            orr,
            "openbook",
            &lo,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
            && let Some(f) = rfd::FileDialog::new()
                .add_filter("EPUB", &["epub"])
                .pick_file()
        {
            self.open_meta_alone(f);
        }
        // Previous and Next, for a book that came from Validate's table.
        let mut bar_right = orr.left() - 12.0;
        let n_list = self.meta_list.len();
        if n_list > 1 {
            let mut step = 0;
            for (d, id, label, tip) in [
                (1, "meta-next", "›", "next-book"),
                (-1, "meta-prev", "‹", "prev-book"),
            ] {
                let kr = Rect::from_min_size(pos2(bar_right - 36.0, y), vec2(36.0, 36.0));
                // At the list's end the key is down: nothing further.
                let end = if d > 0 {
                    self.meta_at + 1 >= n_list
                } else {
                    self.meta_at == 0
                };
                let resp = key(
                    ui,
                    cx,
                    kr,
                    id,
                    label,
                    KeyKind::Plain,
                    end,
                    Lead::None,
                    false,
                )
                .on_hover_text(cx.t(tip));
                if resp.clicked() && !end {
                    step = d;
                }
                bar_right = kr.left() - if d > 0 { 6.0 } else { 12.0 };
            }
            if step != 0 {
                self.step_meta(step);
            }
        }
        let wr = Rect::from_min_max(pos2(main.left(), y), pos2(bar_right, y + 36.0));
        well(&painter, p, wr, 6.0, c(p.well));
        draw::file_icon(
            &painter,
            Rect::from_center_size(pos2(wr.left() + 20.0, wr.center().y), vec2(16.0, 16.0)),
            c(p.ink),
        );
        let count_left = if n_list > 1 {
            painter
                .text(
                    pos2(wr.right() - 14.0, wr.center().y),
                    Align2::RIGHT_CENTER,
                    format!("{} / {n_list}", self.meta_at + 1),
                    cx.f(12.0, Weight::Medium),
                    c(p.muted),
                )
                .left()
        } else {
            wr.right()
        };
        if self.cover_tex.is_none()
            && let Some(m) = &self.meta
            && let Some(bytes) = self.new_cover.as_ref().map(|(b, _)| b).or(m.cover.as_ref())
            && let Some((w, h, px)) = engine::decode_rgba(bytes)
        {
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px);
            self.cover_tex = Some(ui.ctx().load_texture(
                "cover",
                img,
                egui::TextureOptions::LINEAR,
            ));
        }
        self.poll_fill(cx.i);
        let cover = self.cover_tex.clone();
        let new_cover_label = self.new_cover.as_ref().map(|(_, l)| l.clone());
        let msg = self.meta_msg.clone();
        let Some(m) = self.meta.as_mut() else {
            painter.text(
                pos2(wr.left() + 36.0, wr.center().y),
                Align2::LEFT_CENTER,
                self.meta_err.clone().unwrap_or_else(|| cx.t("meta-empty")),
                cx.f(12.0, Weight::Regular),
                c(p.muted),
            );
            self.meta_start(ui, cx, main, y + 36.0 + 16.0);
            return;
        };
        // A long file name gives way to the version, the size and the place.
        let info = cx.ta(
            "meta-file",
            &[
                ("version", Arg::S(&m.epub_version)),
                ("mb", Arg::S(&cx.i.dec(m.size as f64 / 1e6, 2))),
            ],
        );
        let info_w = draw::text_width(ui, &info, cx.f(12.0, Weight::Regular));
        let name_max = (count_left - 14.0 - info_w - 6.0 - wr.left() - 36.0).max(40.0);
        let name = middle_cut(&m.file_name, name_max, |t| {
            draw::text_width(ui, t, cx.f(12.0, Weight::Regular))
        });
        let fr = painter.text(
            pos2(wr.left() + 36.0, wr.center().y),
            Align2::LEFT_CENTER,
            name,
            cx.f(12.0, Weight::Regular),
            c(p.ink),
        );
        painter.text(
            pos2(fr.right() + 6.0, wr.center().y),
            Align2::LEFT_CENTER,
            info,
            cx.f(12.0, Weight::Regular),
            c(p.muted),
        );

        let top = y + 36.0 + 16.0;
        let bottom = main.bottom() - 36.0 - 16.0;
        // Cover column.
        let cr = Rect::from_min_size(pos2(main.left(), top), vec2(216.0, 324.0));
        panel(&painter, p, cr);
        let inner = cr.shrink(10.0);
        well(&painter, p, inner, 3.0, c(p.well));
        if let Some(t) = &cover {
            let sz = t.resolution_vec2();
            let k = (inner.width() / sz.x).min(inner.height() / sz.y);
            let r = Rect::from_center_size(inner.center(), sz * k);
            painter.image(
                t.id(),
                r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            painter.text(
                inner.center(),
                Align2::CENTER_CENTER,
                cx.t("no-cover"),
                cx.f(12.0, Weight::Regular),
                c(p.muted),
            );
        }
        // Never wider than the cover's column.
        draw::text_clip(
            &painter,
            pos2(cr.left(), cr.bottom() + 18.0),
            new_cover_label.as_deref().unwrap_or(&m.cover_label),
            cx.f(11.0, Weight::Regular),
            c(p.muted),
            cr.width(),
        );
        let lrc = cx.t("replace-cover");
        let rw = key_w(ui, cx, &lrc, 14.0, false);
        let pick_cover = key(
            ui,
            cx,
            Rect::from_min_size(pos2(cr.left(), cr.bottom() + 36.0), vec2(rw, 32.0)),
            "replace",
            &lrc,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked();

        // Form.
        let frm = Rect::from_min_max(pos2(cr.right() + 24.0, top), pos2(main.right(), bottom));
        panel(&painter, p, frm);
        let lab_w = |ids: &[&str]| {
            ids.iter()
                .map(|k| caps_w(ui, cx, &cx.t(k)))
                .fold(80.0f32, f32::max)
        };
        // The ISBN label may carry a lamp: 14 px more.
        let lw1 = lab_w(&[
            "f-title",
            "f-subtitle",
            "f-author",
            "f-translator",
            "f-illustrator",
            "f-language",
            "f-subjects",
            "f-description",
        ])
        .max(caps_w(ui, cx, &cx.t("f-isbn")) + 14.0);
        let lw2 = lab_w(&[
            "f-series",
            "f-sort-as",
            "f-editor",
            "f-publisher",
            "f-published",
            "f-identifier",
        ]);
        let gap = 16.0;
        let inner = frm.shrink(20.0);
        let half = (inner.width() - lw1 - lw2 - 3.0 * gap) / 2.0;
        let x_l1 = inner.left();
        let x_i1 = x_l1 + lw1 + gap;
        let x_l2 = x_i1 + half + gap;
        let x_i2 = x_l2 + lw2 + gap;
        let mut yy = inner.top();
        let (row, pitch) = meta_rows(inner.height());
        let missing_isbn = m.isbn.trim().is_empty();
        let uid_menu_open = self.uid_open.is_some();
        let mut toggle_uid = false;
        let blang_menu_open = self.blang_open.is_some();
        let mut toggle_blang = false;
        let date_menu_open = self.date_open.is_some();
        let mut toggle_date = false;
        // Returns whether its × emptied it.
        let input =
            |ui: &mut egui::Ui, r: Rect, s: &mut String, id: &str, mono: bool, multi: bool| {
                let painter = ui.painter().clone();
                // A × at the right while the pointer is on a filled field
                // (not the title's: EPUB requires one).
                let can_clear = id != "title" && !s.is_empty() && ui.rect_contains_pointer(r);
                let clear_w = if can_clear && !multi { 16.0 } else { 0.0 };
                well(&painter, p, r, 6.0, c(p.field));
                painter.rect_stroke(r, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
                let f = if mono {
                    egui::FontId::monospace(11.0 * cx.scale)
                } else {
                    cx.f(12.0, Weight::Regular)
                };
                let te = if multi {
                    egui::TextEdit::multiline(s)
                } else {
                    egui::TextEdit::singleline(s)
                };
                let editable = true;
                let te = te
                    .id_salt(id)
                    .interactive(editable)
                    .frame(egui::Frame::NONE)
                    .font(f)
                    .text_color(if editable { c(p.ink) } else { c(p.muted) })
                    .desired_width(r.width() - 20.0 - clear_w);
                let inner = if multi {
                    r.shrink2(vec2(10.0, 8.0))
                } else {
                    let mut i =
                        Rect::from_center_size(r.center(), vec2(r.width() - 20.0, 18.0 * cx.scale));
                    i.max.x -= clear_w;
                    i
                };
                let layout = if multi {
                    egui::Layout::top_down(egui::Align::Min)
                } else {
                    egui::Layout::left_to_right(egui::Align::Center)
                };
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(inner)
                        .id_salt(id)
                        .layout(layout),
                    |ui| {
                        if multi {
                            // Long text scrolls inside its well, never past it.
                            ui.set_clip_rect(inner);
                            egui::ScrollArea::vertical()
                                .id_salt(id)
                                .max_height(inner.height())
                                .auto_shrink([false, false])
                                .show(ui, |ui| ui.add(te));
                        } else {
                            ui.add(te);
                        }
                    },
                );
                if !can_clear {
                    return false;
                }
                let k = Rect::from_center_size(
                    pos2(
                        r.right() - 13.0,
                        if multi { r.top() + 15.0 } else { r.center().y },
                    ),
                    vec2(20.0, 20.0),
                );
                let resp = ui
                    .interact(k, ui.scope_id().with((id, "clear")), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(cx.t("date-clear"));
                if multi {
                    // Over the text: on the field's own colour.
                    painter.rect_filled(k, 4, c(p.field));
                }
                let ink = if resp.hovered() { c(p.ink) } else { c(p.muted) };
                let (m, a) = (k.center(), 3.5);
                for d in [vec2(a, a), vec2(a, -a)] {
                    painter.line_segment([m - d, m + d], Stroke::new(1.5, ink));
                }
                if resp.clicked() {
                    s.clear();
                }
                resp.clicked()
            };
        let lab = |ui: &egui::Ui, x: f32, y: f32, id: &str| {
            caps(
                ui,
                cx,
                pos2(x, y + row / 2.0),
                &cx.t(id),
                Align2::LEFT_CENTER,
            );
        };
        lab(ui, x_l1, yy, "f-title");
        input(
            ui,
            Rect::from_min_size(pos2(x_i1, yy), vec2(inner.right() - x_i1, row)),
            &mut m.title,
            "title",
            false,
            false,
        );
        yy += pitch;
        lab(ui, x_l1, yy, "f-subtitle");
        let sub_r = Rect::from_min_size(pos2(x_i1, yy), vec2(half, row));
        if m.has_subtitle_field() {
            input(ui, sub_r, &mut m.subtitle, "subtitle", false, false);
        } else {
            // EPUB 2 has no subtitle: an outline that says so.
            painter.rect_stroke(
                sub_r,
                6,
                Stroke::new(1.0, c(p.key_edge)),
                StrokeKind::Inside,
            );
            draw::text_clip(
                &painter,
                pos2(sub_r.left() + 10.0, sub_r.center().y),
                &cx.t("subtitle-epub3"),
                cx.f(12.0, Weight::Regular),
                c(p.muted),
                sub_r.width() - 20.0,
            );
        }
        // Series and the book's number in it ("#" before the number).
        lab(ui, x_l2, yy, "f-series");
        let pos_w = 56f32.min((inner.right() - x_i2 - 22.0) * 0.4);
        let series_gone = input(
            ui,
            Rect::from_min_size(
                pos2(x_i2, yy),
                vec2(inner.right() - x_i2 - pos_w - 22.0, row),
            ),
            &mut m.series,
            "series",
            false,
            false,
        );
        if series_gone {
            m.series_pos.clear(); // a number means nothing without its series
        }
        painter.text(
            pos2(inner.right() - pos_w - 11.0, yy + row / 2.0),
            Align2::CENTER_CENTER,
            "#",
            cx.f(12.0, Weight::Regular),
            c(p.muted),
        );
        input(
            ui,
            Rect::from_min_size(pos2(inner.right() - pos_w, yy), vec2(pos_w, row)),
            &mut m.series_pos,
            "seriespos",
            false,
            false,
        );
        yy += pitch;
        lab(ui, x_l1, yy, "f-author");
        input(
            ui,
            Rect::from_min_size(pos2(x_i1, yy), vec2(half, row)),
            &mut m.author,
            "author",
            false,
            false,
        );
        // Until the sort name is edited, it follows the first author: the
        // book's own for its own first author, else "Surname, Name".
        if !self.sort_edited
            && let Some(orig) = &self.meta_orig
        {
            let first = |a: &str| a.split(';').next().unwrap_or("").trim().to_string();
            let now_first = first(&m.author);
            m.sort_as = if now_first == first(&orig.author) {
                orig.sort_as.clone()
            } else {
                engine::sort_name_for(&now_first)
            };
        }
        lab(ui, x_l2, yy, "f-sort-as");
        let sort_before = m.sort_as.clone();
        input(
            ui,
            Rect::from_min_size(pos2(x_i2, yy), vec2(inner.right() - x_i2, row)),
            &mut m.sort_as,
            "sort",
            false,
            false,
        );
        if m.sort_as != sort_before {
            self.sort_edited = true;
        }
        yy += pitch;
        lab(ui, x_l1, yy, "f-translator");
        input(
            ui,
            Rect::from_min_size(pos2(x_i1, yy), vec2(half, row)),
            &mut m.translators,
            "translators",
            false,
            false,
        );
        lab(ui, x_l2, yy, "f-editor");
        input(
            ui,
            Rect::from_min_size(pos2(x_i2, yy), vec2(inner.right() - x_i2, row)),
            &mut m.editors,
            "editors",
            false,
            false,
        );
        yy += pitch;
        lab(ui, x_l1, yy, "f-illustrator");
        input(
            ui,
            Rect::from_min_size(pos2(x_i1, yy), vec2(half, row)),
            &mut m.illustrators,
            "illustrators",
            false,
            false,
        );
        lab(ui, x_l2, yy, "f-publisher");
        input(
            ui,
            Rect::from_min_size(pos2(x_i2, yy), vec2(inner.right() - x_i2, row)),
            &mut m.publisher,
            "pub",
            false,
            false,
        );
        yy += pitch;
        // The book's language: a key opening the list of tags (see
        // `langtags`); a value the list does not know is shown as it is.
        lab(ui, x_l1, yy, "f-language");
        let br = Rect::from_min_size(pos2(x_i1, yy), vec2(half, row));
        if key(
            ui,
            cx,
            br,
            "blangkey",
            "",
            KeyKind::Plain,
            blang_menu_open,
            Lead::None,
            true,
        )
        .clicked()
        {
            toggle_blang = true;
        }
        let dy = if blang_menu_open { 2.0 } else { 0.0 };
        let (bname, btag) = match langtags::find(&m.language) {
            Some(b) => (b.name.to_string(), b.tag),
            None if m.language.trim().is_empty() => (cx.t("blang-none"), ""),
            None => (m.language.trim().to_string(), ""),
        };
        let tag_w = if btag.is_empty() {
            0.0
        } else {
            painter
                .text(
                    pos2(br.right() - 30.0, br.center().y + dy),
                    Align2::RIGHT_CENTER,
                    btag,
                    egui::FontId::monospace(11.0 * cx.scale),
                    c(p.muted),
                )
                .width()
                + 10.0
        };
        draw::text_clip(
            &painter,
            pos2(br.left() + 10.0, br.center().y + dy),
            &bname,
            cx.f(12.0, Weight::Regular),
            if m.language.trim().is_empty() {
                c(p.muted)
            } else {
                c(p.ink)
            },
            br.width() - 46.0 - tag_w,
        );
        painter.text(
            pos2(br.right() - 14.0, br.center().y + dy),
            Align2::CENTER_CENTER,
            "▾",
            cx.f(12.0, Weight::Regular),
            c(p.muted),
        );
        let blang_anchor = br;
        // Published: shown with its month in words; a key opening
        // the calendar. A value that is not a date is shown as it is.
        lab(ui, x_l2, yy, "f-published");
        let dr = Rect::from_min_size(pos2(x_i2, yy), vec2(inner.right() - x_i2, row));
        if key(
            ui,
            cx,
            dr,
            "datekey",
            "",
            KeyKind::Plain,
            date_menu_open,
            Lead::None,
            true,
        )
        .clicked()
        {
            toggle_date = true;
        }
        let dy = if date_menu_open { 2.0 } else { 0.0 };
        let dtext = date_label(cx, &m.date);
        draw::text_clip(
            &painter,
            pos2(dr.left() + 10.0, dr.center().y + dy),
            &dtext,
            cx.f(12.0, Weight::Regular),
            if m.date.trim().is_empty() {
                c(p.muted)
            } else {
                c(p.ink)
            },
            dr.width() - 40.0,
        );
        draw::calendar_glyph(
            &painter,
            pos2(dr.right() - 16.0, dr.center().y + dy),
            c(p.muted),
        );
        let date_anchor = dr;
        yy += pitch;
        let lx = if missing_isbn {
            lamp(&painter, pos2(x_l1 + 4.0, yy + row / 2.0), 8.0, c(p.warn));
            x_l1 + 14.0
        } else {
            x_l1
        };
        lab(ui, lx, yy, "f-isbn");
        input(
            ui,
            Rect::from_min_size(pos2(x_i1, yy), vec2(half, row)),
            &mut m.isbn,
            "isbn",
            false,
            false,
        );
        // The unique identifier: a key listing the book's identifiers and
        // "make a new one". A book without one gets an amber lamp.
        let uid_missing = m.identifier.trim().is_empty() && m.uid == engine::UidChoice::Keep;
        let lx2 = if uid_missing {
            lamp(&painter, pos2(x_l2 + 4.0, yy + row / 2.0), 8.0, c(p.warn));
            x_l2 + 14.0
        } else {
            x_l2
        };
        lab(ui, lx2, yy, "f-identifier");
        let ur = Rect::from_min_size(pos2(x_i2, yy), vec2(inner.right() - x_i2, row));
        let uid_text = match &m.uid {
            engine::UidChoice::Keep if m.identifier.is_empty() => cx.t("uid-none"),
            engine::UidChoice::Keep => m.identifier.clone(),
            engine::UidChoice::Existing(v) => v.clone(),
            engine::UidChoice::New => engine::new_uid_preview(m)
                .map(|v| format!("{} {v}", cx.t("uid-new-short")))
                .unwrap_or_else(|| cx.t("uid-new-random")),
        };
        if key(
            ui,
            cx,
            ur,
            "uidkey",
            "",
            KeyKind::Plain,
            uid_menu_open,
            Lead::None,
            true,
        )
        .clicked()
        {
            toggle_uid = true;
        }
        let dy = if uid_menu_open { 2.0 } else { 0.0 };
        draw::text_clip(
            &painter,
            pos2(ur.left() + 10.0, ur.center().y + dy),
            &uid_text,
            egui::FontId::monospace(11.0 * cx.scale),
            if m.uid == engine::UidChoice::Keep {
                c(p.ink)
            } else {
                c(p.accent)
            },
            ur.width() - 36.0,
        );
        painter.text(
            pos2(ur.right() - 14.0, ur.center().y + dy),
            Align2::CENTER_CENTER,
            "▾",
            cx.f(12.0, Weight::Regular),
            c(p.muted),
        );
        let uid_anchor = ur;
        yy += pitch;
        lab(ui, x_l1, yy, "f-subjects");
        input(
            ui,
            Rect::from_min_size(pos2(x_i1, yy), vec2(inner.right() - x_i1, row)),
            &mut m.subjects,
            "subj",
            false,
            false,
        );
        yy += pitch;
        caps(
            ui,
            cx,
            pos2(x_l1, yy + 16.0),
            &cx.t("f-description"),
            Align2::LEFT_CENTER,
        );
        let dh = (inner.bottom() - yy).max(60.0);
        input(
            ui,
            Rect::from_min_size(pos2(x_i1, yy), vec2(inner.right() - x_i1, dh)),
            &mut m.description,
            "desc",
            false,
            true,
        );
        // The book's description has italic, bold, links …: the form shows
        // it as plain text, and an edit writes it so. Amber once edited.
        if m.description_rich {
            let edited = self
                .meta_orig
                .as_ref()
                .is_some_and(|o| o.description.trim() != m.description.trim());
            let g = painter.layout_job(egui::text::LayoutJob::simple(
                cx.t("desc-rich-note"),
                cx.f(10.0, Weight::Regular),
                if edited { c(p.warn_text) } else { c(p.muted) },
                x_i1 - x_l1 - gap,
            ));
            painter.galley(pos2(x_l1, yy + 36.0), g, c(p.muted));
        }

        // Bottom row.
        let by = main.bottom() - 36.0;
        let missing = m.missing();
        // Written over, the file may get a new name, too.
        let renames = self
            .meta_path
            .as_ref()
            .filter(|_| self.s.meta_save == 1)
            .and_then(|b| {
                let to = self.s.naming().over_of(b, &m.title, &m.author, &m.isbn);
                (to != *b).then(|| to.file_name().map(|f| f.to_string_lossy().into_owned()))?
            });
        // Emptied fields: what Save would take out, or may not.
        let gone = self
            .meta_orig
            .as_ref()
            .map(|o| engine::emptied(o, m))
            .unwrap_or_default();
        // Named after the catalogue asked first.
        let lf = if !self.s.open_library && self.google_books() {
            cx.t("fill-gaps-google")
        } else {
            cx.t("fill-gaps")
        };
        let fw = key_w(ui, cx, &lf, 14.0, false);
        let filling = self.enrich_rx.is_some();
        let do_fill = key(
            ui,
            cx,
            Rect::from_min_size(pos2(main.left(), by), vec2(fw, 36.0)),
            "fill",
            &lf,
            KeyKind::Plain,
            filling,
            Lead::None,
            false,
        )
        .clicked()
            && !filling;
        // The last save's outcome, else how many fields are empty.
        let mut tx = main.left() + fw + 12.0;
        let msg = match msg {
            None | Some((Lamp::Ok, _)) if !gone.is_empty() => {
                match gone
                    .iter()
                    .find(|k| matches!(**k, "f-title" | "f-language"))
                {
                    Some(k) => Some((
                        Lamp::Err,
                        cx.ta("save-required", &[("field", Arg::S(&cx.t(k)))]),
                    )),
                    None => {
                        let names: Vec<String> = gone.iter().map(|k| cx.t(k)).collect();
                        Some((
                            Lamp::Warn,
                            cx.ta("save-removes", &[("fields", Arg::S(&names.join(", ")))]),
                        ))
                    }
                }
            }
            msg => msg,
        };
        let line = match &msg {
            Some((kind, text)) => {
                let col = match kind {
                    Lamp::Ok => p.ok,
                    Lamp::Warn => p.warn,
                    Lamp::Err => p.err,
                };
                lamp(&painter, pos2(tx + 4.0, by + 18.0), 8.0, c(col));
                tx += 14.0;
                text.clone()
            }
            None if self.s.meta_save == 1 => format!(
                "{} · {}",
                cx.ta("missing", &[("n", Arg::N(missing as i64))]),
                match &renames {
                    Some(f) => cx.ta("save-over-name", &[("file", Arg::S(f))]),
                    None => cx.t("save-over-note"),
                }
            ),
            None => cx.ta("missing", &[("n", Arg::N(missing as i64))]),
        };
        let lsv = cx.t("save");
        let sw = key_w(ui, cx, &lsv, 20.0, true);
        let sr = Rect::from_min_size(pos2(main.right() - sw, by), vec2(sw, 36.0));
        let do_save = key(
            ui,
            cx,
            sr,
            "save",
            &lsv,
            KeyKind::Primary,
            false,
            Lead::None,
            false,
        )
        .clicked();
        let lrv = cx.t("revert");
        let rvw = key_w(ui, cx, &lrv, 14.0, false);
        let revert = key(
            ui,
            cx,
            Rect::from_min_size(pos2(sr.left() - 12.0 - rvw, by), vec2(rvw, 36.0)),
            "revert",
            &lrv,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked();
        // After a save, the chain goes on: Repair works on the saved book.
        let mut text_end = sr.left() - 12.0 - rvw - 12.0;
        let mut go_repair = false;
        if self.meta_saved.is_some() {
            let lg = cx.t("go-repair");
            let gw = key_w(ui, cx, &lg, 14.0, false);
            let gr = Rect::from_min_size(pos2(text_end - gw, by), vec2(gw, 36.0));
            go_repair = key(
                ui,
                cx,
                gr,
                "gorepair",
                &lg,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked();
            text_end = gr.left() - 12.0;
        }
        draw::text_clip(
            &painter,
            pos2(tx, by + 18.0),
            &line,
            cx.f(11.0, Weight::Regular),
            c(p.muted),
            (text_end - tx).max(1.0),
        );
        // Cut short (a low window, a long list): the whole line on hover.
        if draw::text_width(ui, &line, cx.f(11.0, Weight::Regular)) > text_end - tx {
            let r = Rect::from_min_max(pos2(tx, by), pos2(text_end.max(tx + 1.0), by + 36.0));
            ui.interact(r, ui.scope_id().with("meta-line"), Sense::hover())
                .on_hover_text(&line);
        }
        if go_repair {
            self.repair_input = self.meta_saved.clone();
            self.mode = Mode::Repair;
        }
        if revert && let Some(path) = self.meta_path.clone() {
            self.open_meta(path);
        }
        if pick_cover {
            self.pick_cover(cx.i);
        }
        if do_save {
            self.save_meta(cx.i);
        }
        if do_fill {
            self.start_fill(ui.ctx(), cx.i);
        }
        if self.uid_open_pending {
            self.uid_open_pending = false;
            toggle_uid = true;
        }
        if toggle_uid {
            self.uid_open = if self.uid_open.is_some() {
                None
            } else {
                self.blang_open = None;
                self.date_open = None;
                Some(uid_anchor)
            };
        }
        if let Some(anchor) = self.uid_open {
            self.uid_menu(ui, cx, anchor);
        }
        if self.date_open_pending {
            self.date_open_pending = false;
            toggle_date = true;
        }
        if toggle_date {
            self.date_open = if self.date_open.is_some() {
                None
            } else {
                self.uid_open = None;
                self.blang_open = None;
                let (ty, tm, _) = dates::today();
                self.cal_view = match self.meta.as_ref().and_then(|m| dates::parse(&m.date)) {
                    Some(dates::Date::Day(y, m, _) | dates::Date::Month(y, m)) => (y, m),
                    Some(dates::Date::Year(y)) => (y, 1),
                    None => (ty, tm),
                };
                self.cal_year = self.cal_view.0.to_string();
                Some(date_anchor)
            };
        }
        if let Some(anchor) = self.date_open {
            self.date_menu(ui, cx, anchor);
        }
        let pending = self.blang_open_pending.take();
        if toggle_blang || pending.is_some() {
            self.blang_filter = pending.unwrap_or_default();
            self.blang_open = if self.blang_open.is_some() {
                None
            } else {
                self.uid_open = None;
                self.date_open = None;
                Some(blang_anchor)
            };
        }
        if let Some(anchor) = self.blang_open {
            self.blang_menu(ui, cx, anchor);
        }
    }

    /// Metadata with no book: the form's faint outline, so the screen says
    /// what it is for and does not move when a book opens, and a start panel
    /// (drop an EPUB, open one, or pick one in Validate).
    fn meta_start(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect, top: f32) {
        let p = cx.p;
        let bottom = main.bottom() - 36.0 - 16.0;
        let mut ghost = ui.painter().clone();
        ghost.multiply_opacity(0.45);
        // Cover column.
        let cr = Rect::from_min_size(pos2(main.left(), top), vec2(216.0, 324.0));
        panel(&ghost, p, cr);
        well(&ghost, p, cr.shrink(10.0), 3.0, c(p.well));
        // Form: the same rows as with a book, labels and empty wells.
        let frm = Rect::from_min_max(pos2(cr.right() + 24.0, top), pos2(main.right(), bottom));
        panel(&ghost, p, frm);
        let inner = frm.shrink(20.0);
        let label = |k: &str| cx.i.upper(&cx.t(k));
        let lw = |ks: &[&str]| {
            ks.iter()
                .map(|k| draw::text_width(ui, &label(k), cx.f(10.0, Weight::Medium)) + 8.0)
                .fold(80.0f32, f32::max)
        };
        let lw1 = lw(&[
            "f-title",
            "f-subtitle",
            "f-author",
            "f-translator",
            "f-illustrator",
            "f-language",
            "f-isbn",
            "f-subjects",
            "f-description",
        ]);
        let lw2 = lw(&[
            "f-series",
            "f-sort-as",
            "f-editor",
            "f-publisher",
            "f-published",
            "f-identifier",
        ]);
        let gap = 16.0;
        let half = (inner.width() - lw1 - lw2 - 3.0 * gap) / 2.0;
        let x_i1 = inner.left() + lw1 + gap;
        let x_l2 = x_i1 + half + gap;
        let x_i2 = x_l2 + lw2 + gap;
        let (row, pitch) = meta_rows(inner.height());
        let rows: [(&str, Option<&str>); META_ROWS] = [
            ("f-title", None),
            ("f-subtitle", Some("f-series")),
            ("f-author", Some("f-sort-as")),
            ("f-translator", Some("f-editor")),
            ("f-illustrator", Some("f-publisher")),
            ("f-language", Some("f-published")),
            ("f-isbn", Some("f-identifier")),
            ("f-subjects", None),
        ];
        let mut yy = inner.top();
        let lab = |x: f32, y: f32, k: &str| {
            ghost.text(
                pos2(x, y + row / 2.0),
                Align2::LEFT_CENTER,
                label(k),
                cx.f(10.0, Weight::Medium),
                c(p.muted),
            );
        };
        let field = |r: Rect| {
            well(&ghost, p, r, 6.0, c(p.field));
            ghost.rect_stroke(r, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
        };
        for (l, r) in rows {
            lab(inner.left(), yy, l);
            match r {
                Some(r) => {
                    field(Rect::from_min_size(pos2(x_i1, yy), vec2(half, row)));
                    lab(x_l2, yy, r);
                    field(Rect::from_min_max(
                        pos2(x_i2, yy),
                        pos2(inner.right(), yy + row),
                    ));
                }
                None => field(Rect::from_min_max(
                    pos2(x_i1, yy),
                    pos2(inner.right(), yy + row),
                )),
            }
            yy += pitch;
        }
        lab(inner.left(), yy, "f-description");
        field(Rect::from_min_max(
            pos2(x_i1, yy),
            pos2(inner.right(), inner.bottom()),
        ));

        // Centred on the whole area under the bar, as in the other modes.
        let area = Rect::from_min_max(pos2(main.left(), top), main.max);
        let (open, to_validate) = start_card(ui, cx, area.center(), &cx.t("meta-start-hint"));
        if open
            && let Some(f) = rfd::FileDialog::new()
                .add_filter("EPUB", &["epub"])
                .pick_file()
        {
            self.open_meta_alone(f);
        }
        if to_validate {
            self.mode = Mode::Library;
        }
    }

    /// What a report holds besides the note, gathered when it opens: the
    /// mode last worked in, its book, the settings that shape the result.
    fn report_facts(&self) -> (diag::Facts, Option<PathBuf>) {
        let mode = diag::mode();
        let (book, checked): (Option<PathBuf>, Option<&BookResult>) = match mode {
            "Validate" => (self.one.path.clone(), self.one.result.as_ref()),
            "Repair" => (self.rep.path.clone(), None),
            "Metadata" => (self.meta_path.clone(), None),
            "Optimize" => (self.opt.path.clone(), self.opt.check.as_ref()),
            "eReader" => (self.ere.path.clone(), self.ere.check.as_ref()),
            "Archive" => (self.arc.path.clone(), None),
            _ => (None, None),
        };
        // Errors some screens show without a reason argument.
        for (k, e) in [
            ("repair-error", &self.rep.err),
            ("metadata-error", &self.meta_err),
        ] {
            if let Some(e) = e {
                diag::error(k, e);
            }
        }
        let s = &self.s;
        let images = ["keep", "WebP", "JPEG XL", "AVIF", "JPEG"]
            .get(s.images)
            .copied()
            .unwrap_or("?");
        let kobo = ["keep", "WebP", "JPEG"]
            .get(s.kobo_images)
            .copied()
            .unwrap_or("?");
        let kobo_styles = if s.kobo_styles == 1 {
            "as kepubify"
        } else {
            "kept"
        };
        let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
        let settings = format!(
            "target {}, images {images}, quality {}, fonts {}, save {}, Kobo images {kobo}, \
             Kobo styles {kobo_styles}, \
             cores {} of {cores}, profile {}, update channel {}",
            if s.target == 1 { "3.4" } else { "3.3" },
            s.quality,
            if s.fonts == 1 { "cut" } else { "keep" },
            if s.optimize_save == 1 {
                "over the original"
            } else {
                "copy"
            },
            s.cores,
            engine::PROFILES
                .get(s.profile)
                .map_or("?", |p| p.unwrap_or("default")),
            ["by version", "Stable", "Beta"]
                .get(s.channel)
                .copied()
                .unwrap_or("?"),
        );
        let facts = diag::Facts {
            app: format!("ePubLift {} (desktop)", env!("CARGO_PKG_VERSION")),
            system: diag::system(),
            language: self.i18n.code.to_string(),
            mode,
            settings,
            book: book.as_deref().and_then(|b| diag::book(b, checked)),
            errors: diag::errors(),
            crash: self.report.as_ref().and_then(|r| r.crash.clone()),
        };
        (facts, book)
    }

    /// Settings › Report a problem: the person's note, and everything that
    /// goes with it shown in full before it leaves (on GitHub, or copied).
    fn report_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        let p = cx.p;
        let painter = ui.painter().clone();
        if self.report.as_ref().is_some_and(|r| r.facts.is_none()) {
            let (facts, book) = self.report_facts();
            let r = self.report.as_mut().expect("open");
            r.facts = Some(facts);
            r.book = book;
        }
        let back = cx.t("about-back");
        let bw = key_w(ui, cx, &back, 14.0, false);
        if key(
            ui,
            cx,
            Rect::from_min_size(main.min, vec2(bw, 30.0)),
            "rp-back",
            &back,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            self.report = None;
            return;
        }
        painter.text(
            pos2(main.left() + bw + 20.0, main.top() + 15.0),
            Align2::LEFT_CENTER,
            cx.t("rp-title"),
            cx.f(15.0, Weight::Semibold),
            c(p.ink),
        );
        let library = (!self.s.last_folder.is_empty()).then(|| PathBuf::from(&self.s.last_folder));
        let r = self.report.as_mut().expect("open");
        let body = Rect::from_min_max(pos2(main.left(), main.top() + 46.0), main.max);
        panel(&painter, p, body);
        let x = body.left() + 28.0;
        let w = (body.width() - 56.0).min(820.0);
        let mut y = body.top() + 24.0;
        let para = |t: String, y: f32, col: Color32| -> f32 {
            let g = painter.layout_job(egui::text::LayoutJob::simple(
                t,
                cx.f(12.0, Weight::Regular),
                col,
                w,
            ));
            let h = g.size().y;
            painter.galley(pos2(x, y), g, col);
            h
        };
        if r.crash.is_some() {
            y += para(cx.t("rp-crash"), y, c(p.warn_text)) + 10.0;
        }
        y += para(cx.t("rp-intro"), y, c(p.muted)) + 14.0;
        caps(
            ui,
            cx,
            pos2(x, y + 6.0),
            &cx.t("rp-note"),
            Align2::LEFT_CENTER,
        );
        y += 16.0;
        let nr = Rect::from_min_size(pos2(x, y), vec2(w, 96.0));
        well(&painter, p, nr, 6.0, c(p.field));
        painter.rect_stroke(nr, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(nr.shrink2(vec2(10.0, 8.0))),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("rp-note-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut r.note)
                                .id_salt("rp-note")
                                .frame(egui::Frame::NONE)
                                .font(cx.f(12.0, Weight::Regular))
                                .text_color(c(p.ink))
                                .hint_text(cx.t("rp-note-hint"))
                                .desired_width(nr.width() - 20.0)
                                .desired_rows(4),
                        );
                    });
            },
        );
        y += 96.0 + 12.0;
        let tl = cx.t("rp-with-name");
        if tick(
            ui,
            cx,
            pos2(x + 11.0, y + 11.0),
            "rp-with-name",
            r.with_name,
            false,
            &tl,
        ) {
            r.with_name = !r.with_name;
        }
        painter.text(
            pos2(x + 30.0, y + 11.0),
            Align2::LEFT_CENTER,
            &tl,
            cx.f(12.0, Weight::Regular),
            c(p.ink),
        );
        y += 34.0;
        let facts = r.facts.as_ref().expect("gathered");
        let text = diag::redact(
            &diag::report(&r.note, facts, r.with_name),
            r.book.as_deref(),
            library.as_deref(),
            r.with_name,
        );
        caps(
            ui,
            cx,
            pos2(x, y + 6.0),
            &cx.t("rp-sent"),
            Align2::LEFT_CENTER,
        );
        y += 16.0;
        let keys_h = 32.0;
        let pr = Rect::from_min_max(
            pos2(x, y),
            pos2(x + w, body.bottom() - 24.0 - keys_h - 14.0),
        );
        well(&painter, p, pr, 6.0, c(p.well));
        let font = egui::FontId::monospace(11.0 * cx.scale);
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(pr.shrink(10.0))
                .id_salt("rp-sent"),
            |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(&text).font(font).color(c(p.ink)));
                    });
            },
        );
        let ky = pr.bottom() + 14.0;
        let gh = cx.t("rp-github");
        let gw = key_w(ui, cx, &gh, 14.0, true);
        if key(
            ui,
            cx,
            Rect::from_min_size(pos2(x, ky), vec2(gw, keys_h)),
            "rp-github",
            &gh,
            KeyKind::Primary,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            let title = format!(
                "Problem report: {} (ePubLift {})",
                facts.mode,
                env!("CARGO_PKG_VERSION")
            );
            open_url(&diag::issue_url(
                &title,
                &text,
                "Shortened to fit; the app's Copy has the whole report.",
            ));
        }
        let cl = cx.t("rp-copy");
        let cw = key_w(ui, cx, &cl, 14.0, false);
        if key(
            ui,
            cx,
            Rect::from_min_size(pos2(x + gw + 10.0, ky), vec2(cw, keys_h)),
            "rp-copy",
            &cl,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            ui.ctx().copy_text(text.clone());
            r.copied = Some(Instant::now());
        }
        let note = if r
            .copied
            .is_some_and(|t| t.elapsed() < Duration::from_secs(4))
        {
            cx.t("rp-copied")
        } else {
            cx.t("rp-public")
        };
        painter.text(
            pos2(x + gw + 10.0 + cw + 16.0, ky + keys_h / 2.0),
            Align2::LEFT_CENTER,
            note,
            cx.f(11.0, Weight::Regular),
            c(p.muted),
        );
        if r.copied.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
    }

    /// About: what ePubLift is, its license (AGPL-3.0-or-later, the notices
    /// GPLv3 §5(d) asks an interactive program to show), the third-party
    /// licenses, the source, privacy, and support.
    fn about_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        let p = cx.p;
        let painter = ui.painter().clone();
        let back = cx.t("about-back");
        let bw = key_w(ui, cx, &back, 14.0, false);
        if key(
            ui,
            cx,
            Rect::from_min_size(pos2(main.left(), main.top()), vec2(bw, 30.0)),
            "about-back",
            &back,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            self.about = if self.about == Some(0) { None } else { Some(0) };
            return;
        }
        let view = self.about.unwrap_or(0);
        painter.text(
            pos2(main.left() + bw + 20.0, main.top() + 15.0),
            Align2::LEFT_CENTER,
            cx.t(match view {
                1 => "about-license-text",
                2 => "about-third-party",
                _ => "about",
            }),
            cx.f(15.0, Weight::Semibold),
            c(p.ink),
        );
        let body = Rect::from_min_max(pos2(main.left(), main.top() + 46.0), main.max);
        if view != 0 {
            // A long text, drawn a screenful at a time.
            panel(&painter, p, body);
            let text: &'static str = if view == 1 {
                include_str!("../../LICENSE")
            } else {
                include_str!("../assets/THIRD-PARTY-LICENSES.txt")
            };
            let lines: Vec<&str> = text.lines().collect();
            let font = egui::FontId::monospace(11.0 * cx.scale);
            let row_h = ui.fonts_mut(|f| f.row_height(&font));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(body.shrink(16.0))
                    .id_salt(("about-text", view)),
                |ui| {
                    egui::ScrollArea::both()
                        .auto_shrink([false, false])
                        .show_rows(ui, row_h, lines.len(), |ui, range| {
                            for l in &lines[range] {
                                ui.label(
                                    egui::RichText::new(*l).font(font.clone()).color(c(p.ink)),
                                );
                            }
                        });
                },
            );
            return;
        }

        panel(&painter, p, body);
        let x = body.left() + 28.0;
        let w = (body.width() - 56.0).min(760.0);
        let mut y = body.top() + 28.0;
        let para = |t: String, y: f32, col: Color32, size: f32| -> f32 {
            let g = painter.layout_job(egui::text::LayoutJob::simple(
                t,
                cx.f(size, Weight::Regular),
                col,
                w,
            ));
            let h = g.size().y;
            painter.galley(pos2(x, y), g, col);
            h
        };
        painter.text(
            pos2(x, y + 12.0),
            Align2::LEFT_CENTER,
            "ePubLift",
            cx.f(22.0, Weight::Semibold),
            c(p.ink),
        );
        y += 34.0;
        y += para(
            format!("{} {}", cx.t("about-desktop"), env!("CARGO_PKG_VERSION")),
            y,
            c(p.muted),
            12.0,
        ) + 10.0;
        y += para(cx.t("about-what"), y, c(p.ink), 13.0) + 18.0;
        // The legal notices.
        y += para("© 2026 ePubLift contributors".into(), y, c(p.ink), 13.0) + 2.0;
        y += para("Baris Kayadelen".into(), y, c(p.muted), 12.0) + 10.0;
        y += para(cx.t("about-license"), y, c(p.ink), 12.0) + 14.0;
        let mut kx = x;
        let mut act = None;
        for (id, label, kind) in [
            ("ab-license", cx.t("about-license-text"), KeyKind::Plain),
            (
                "ab-third",
                cx.ta(
                    "about-third-party-n",
                    &[("n", Arg::N(THIRD_PARTY_COUNT as i64))],
                ),
                KeyKind::Plain,
            ),
            ("ab-source", cx.t("about-source"), KeyKind::Plain),
        ] {
            let kw = key_w(ui, cx, &label, 14.0, false);
            if key(
                ui,
                cx,
                Rect::from_min_size(pos2(kx, y), vec2(kw, 32.0)),
                id,
                &label,
                kind,
                false,
                Lead::None,
                false,
            )
            .clicked()
            {
                act = Some(id);
            }
            kx += kw + 12.0;
        }
        y += 32.0 + 28.0;
        // The family's engines the app runs on: name (to its page), version
        // (the one built in), what it does here.
        painter.text(
            pos2(x, y + 8.0),
            Align2::LEFT_CENTER,
            cx.t("about-engines-h"),
            cx.f(13.0, Weight::Semibold),
            c(p.ink),
        );
        y += 26.0;
        let engines = [
            ("epubveri", engine::EPUBVERI_VERSION, "eng-epubveri"),
            ("epubsana", epubsana::VERSION, "eng-epubsana"),
            ("imagoverto", imagoverto::VERSION, "eng-imagoverto"),
            ("kepubverto", kepubverto::VERSION, "eng-kepubverto"),
        ];
        let name_w = engines
            .iter()
            .map(|(n, _, _)| key_w(ui, cx, n, 14.0, false))
            .fold(0.0, f32::max);
        for (name, ver, role) in engines {
            if key(
                ui,
                cx,
                Rect::from_min_size(pos2(x, y), vec2(name_w, 28.0)),
                ("ab-engine", name),
                name,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked()
            {
                open_url(&format!("https://github.com/veripublica/{name}"));
            }
            painter.text(
                pos2(x + name_w + 12.0, y + 14.0),
                Align2::LEFT_CENTER,
                ver,
                egui::FontId::monospace(11.0 * cx.scale),
                c(p.muted),
            );
            draw::text_clip(
                &painter,
                pos2(x + name_w + 80.0, y + 14.0),
                &cx.t(role),
                cx.f(12.0, Weight::Regular),
                c(p.ink),
                (w - name_w - 80.0).max(1.0),
            );
            y += 34.0;
        }
        y += 20.0;
        // Privacy.
        painter.text(
            pos2(x, y + 8.0),
            Align2::LEFT_CENTER,
            cx.t("about-privacy-h"),
            cx.f(13.0, Weight::Semibold),
            c(p.ink),
        );
        y += 24.0;
        y += para(
            cx.t(if install::from_store() {
                "about-privacy-store"
            } else {
                "about-privacy"
            }),
            y,
            c(p.muted),
            12.0,
        ) + 24.0;
        // Support.
        painter.text(
            pos2(x, y + 8.0),
            Align2::LEFT_CENTER,
            cx.t("about-support-h"),
            cx.f(13.0, Weight::Semibold),
            c(p.ink),
        );
        y += 24.0;
        y += para(cx.t("about-support"), y, c(p.muted), 12.0) + 12.0;
        let mut kx = x;
        for (id, label) in [
            ("ab-bmc", "Buy Me a Coffee"),
            ("ab-sponsors", "GitHub Sponsors"),
        ] {
            let kw = key_w(ui, cx, label, 14.0, false);
            if key(
                ui,
                cx,
                Rect::from_min_size(pos2(kx, y), vec2(kw, 32.0)),
                id,
                label,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked()
            {
                act = Some(id);
            }
            kx += kw + 12.0;
        }
        match act {
            Some("ab-license") => self.about = Some(1),
            Some("ab-third") => self.about = Some(2),
            Some("ab-source") => open_url("https://github.com/ePubLift/epublift"),
            Some("ab-bmc") => open_url("https://buymeacoffee.com/kayadelenium"),
            Some("ab-sponsors") => open_url("https://github.com/sponsors/bariskayadelen"),
            _ => {}
        }
    }

    /// The choice Settings › Optimize holds.
    fn opt_choice(&self) -> optimize::Choice {
        optimize::Choice {
            v34: self.s.target == 1,
            images: self.s.images,
            quality: self.s.quality,
            smallest: self.s.compression == 1,
            subset_fonts: self.s.fonts == 1,
        }
    }

    /// Open a book in Optimize: check it first (only a valid book goes in).
    fn open_optimize(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.stamp(self.lane.mode(), &path);
        self.opt = OptState {
            path: Some(path.clone()),
            ..Default::default()
        };
        let profile = engine::PROFILES[self.s.profile];
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = engine::validate_one(0, &path, profile);
            // Errors and nothing missing: does Repair still have fixes for it?
            let fixable = (r.errors > 0 && r.missing.is_empty())
                .then(|| repair::plan(&path).ok().map(|p| p.fixes.len()))
                .flatten();
            let _ = tx.send(OptJob::Checked(Box::new(r), fixable));
            ctx.request_repaint();
        });
        self.opt.job = Some(rx);
    }

    fn opt_run(&mut self, ctx: &egui::Context) {
        let Some(path) = self.opt.path.clone() else {
            return;
        };
        // Optimize as Settings › Optimize says; eReader as its target needs.
        // The images are encoded on as many cores as Settings gives the app.
        let mut opts = match self.lane {
            Lane::Optimize => self.opt_choice().options(),
            Lane::EReader => optimize::kobo_options(self.s.kobo_images, self.s.kobo_styles),
        };
        opts.image_workers = Some(self.s.cores.max(1));
        let stop = epublift::Cancel::new();
        let progress = std::sync::Arc::new(epublift::ImageProgress::default());
        opts.cancel = Some(stop.clone());
        opts.image_progress = Some(progress.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        let o = opts.clone();
        // A valid book must stay valid; one Repair cannot fix must not get worse.
        let gate = if self.opt.check.as_ref().is_some_and(|b| b.errors > 0) {
            optimize::Gate::NotWorse
        } else {
            optimize::Gate::Valid
        };
        std::thread::spawn(move || {
            let _ = tx.send(OptJob::Done(optimize::preview_with(&path, &o, gate)));
            ctx.request_repaint();
        });
        self.opt.job = Some(rx);
        self.opt.stop = Some(stop);
        self.opt.progress = Some(progress);
        // The token and the counter stay out of the options kept for Save.
        opts.cancel = None;
        opts.image_progress = None;
        self.opt.opts = Some(opts);
        self.opt.done = None;
        self.opt.temp = None;
        self.opt.saved = None;
    }

    /// Where Optimize's Save puts the book, as Settings › Optimize says.
    fn opt_out(&self) -> optimize::Out {
        // An eReader copy is never written over the book.
        if self.lane == Lane::Optimize && self.s.optimize_save == 1 {
            optimize::Out::Replace
        } else {
            optimize::Out::Copy(
                self.s.naming(),
                (self.s.save_to == 1 && !self.s.out_dir.is_empty())
                    .then(|| PathBuf::from(&self.s.out_dir)),
            )
        }
    }

    /// Save the preview where Settings says: a new copy, or over the book.
    fn opt_save(&mut self) {
        let (Some(path), Some(opts), Some(t)) = (
            self.opt.path.clone(),
            self.opt.opts.clone(),
            self.opt.temp.take(),
        ) else {
            return;
        };
        let out = self.opt_out();
        let mut dest = optimize::destination_with(&path, t.path(), &opts, &out);
        self.opt.saved = Some(match t.save(&dest) {
            Ok(()) => {
                if matches!(out, optimize::Out::Replace) {
                    dest = self.rename_over(&dest);
                    self.stamp(self.lane.mode(), &dest);
                }
                self.written.push(dest.clone());
                if self.lane == Lane::Optimize {
                    self.opt_saved_sel = self.selected_path();
                }
                // A Kobo copy leaves no mark on the book it came from: that
                // file is still an EPUB. The copy's Format says KEPUB.
                if self.lane == Lane::Optimize {
                    self.marks.push((dest.clone(), "optimized"));
                }
                Ok(dest)
            }
            Err(e) => Err(e),
        });
    }

    /// Drop the preview: nothing was written; the book can be optimized again.
    fn opt_cancel(&mut self) {
        self.opt.temp = None;
        self.opt.done = None;
        self.opt.saved = None;
    }

    fn opt_poll(&mut self) {
        let Some(rx) = &self.opt.job else {
            return;
        };
        let job = match rx.try_recv() {
            Ok(j) => j,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                OptJob::Done(Err(optimize::Fail::Other("the optimizer stopped".into())))
            }
        };
        self.opt.job = None;
        self.opt.stop = None;
        self.opt.progress = None;
        match job {
            OptJob::Checked(b, fixable) => {
                if std::mem::take(&mut self.opt_auto) && (b.errors == 0 || fixable == Some(0)) {
                    self.opt_run_pending = true;
                }
                self.opt.check = Some(*b);
                self.opt.fixable = fixable;
            }
            OptJob::Done(r) => {
                let optimize = self.lane == Lane::Optimize;
                self.opt.done = Some(r.map(|(mut pv, t)| {
                    // Already optimized: there is nothing to save. A Kobo
                    // copy is wanted whatever it changes.
                    pv.unchanged &= optimize;
                    if pv.unchanged {
                        pv.after = pv.before;
                    } else {
                        self.opt.temp = Some(t);
                    }
                    pv
                }));
            }
        }
    }

    /// Optimize: a valid book upgraded as Settings › Optimize says; a book
    /// with errors is sent to Metadata or Repair first.
    fn optimize_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        self.lane = Lane::Optimize;
        self.upgrade_screen(ui, cx, main);
    }

    /// eReader: a copy for a reading device or app (Kobo first), on
    /// Optimize's screen with its own state.
    fn ereader_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        std::mem::swap(&mut self.opt, &mut self.ere);
        std::mem::swap(&mut self.optimize_input, &mut self.ere_input);
        std::mem::swap(&mut self.opt_pick, &mut self.ere_pick);
        self.lane = Lane::EReader;
        self.upgrade_screen(ui, cx, main);
        self.lane = Lane::Optimize;
        std::mem::swap(&mut self.opt, &mut self.ere);
        std::mem::swap(&mut self.optimize_input, &mut self.ere_input);
        std::mem::swap(&mut self.opt_pick, &mut self.ere_pick);
    }

    /// Open a book (to archive) or a `.eparc` (to restore) in Archive.
    fn arc_open(&mut self, path: PathBuf, ctx: &egui::Context) {
        let Some(d) = archive::direction(&path) else {
            return;
        };
        self.stamp(Mode::Archive, &path);
        self.arc = ArcState {
            path: Some(path),
            seg: d,
            ..Default::default()
        };
        if std::mem::take(&mut self.arc_auto) {
            self.arc_run(ctx);
        }
    }

    fn arc_run(&mut self, ctx: &egui::Context) {
        let Some(path) = self.arc.path.clone() else {
            return;
        };
        let d = self.arc.seg;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = match d {
                archive::Dir::Archive => archive::archive(&path),
                archive::Dir::Restore => archive::restore(&path),
            };
            let _ = tx.send(r);
            ctx.request_repaint();
        });
        self.arc.job = Some(rx);
        self.arc.done = None;
        self.arc.temp = None;
        self.arc.saved = None;
    }

    fn arc_poll(&mut self) {
        let Some(rx) = &self.arc.job else {
            return;
        };
        let r = match rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Err("the archiver stopped".into()),
        };
        self.arc.job = None;
        self.arc.done = Some(r.map(|(d, t)| {
            self.arc.temp = Some(t);
            d
        }));
    }

    /// Save beside the input (or in Settings' folder): always a new file.
    fn arc_save(&mut self) {
        let (Some(path), Some(t)) = (self.arc.path.clone(), self.arc.temp.take()) else {
            return;
        };
        let dir = (self.s.save_to == 1 && !self.s.out_dir.is_empty())
            .then(|| PathBuf::from(&self.s.out_dir));
        let dest = archive::destination(&path, dir.as_deref(), self.arc.seg);
        self.arc.saved = Some(match t.save(&dest) {
            Ok(()) => {
                // A restored book is a book: Validate's library shows it.
                if self.arc.seg == archive::Dir::Restore {
                    self.written.push(dest.clone());
                }
                Ok(dest)
            }
            Err(e) => Err(e),
        });
    }

    /// Archive: one book into a compact `.eparc`, or one `.eparc` back into
    /// its book. The file decides the way; the start screen's switch decides
    /// what Open looks for.
    fn archive_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        if let Some(path) = self.arc_input.take() {
            self.arc_open(path, ui.ctx());
        }
        self.arc_poll();
        let p = cx.p;
        let painter = ui.painter().clone();
        let y = main.top();
        let busy = self.arc.job.is_some();
        let restore = self.arc.seg == archive::Dir::Restore;
        let pick = |restore: bool| {
            let d = rfd::FileDialog::new();
            if restore {
                d.add_filter("ePub Archive (.eparc)", &["eparc"])
            } else {
                d.add_filter("EPUB", &["epub"])
            }
            .pick_file()
        };

        // The file, and Open….
        let lo = cx.t(if restore { "open-archive" } else { "open-book" });
        let ow = key_w(ui, cx, &lo, 14.0, false);
        let orr = Rect::from_min_size(pos2(main.right() - ow, y), vec2(ow, 36.0));
        let mut opened: Option<PathBuf> = None;
        if key(
            ui,
            cx,
            orr,
            "arc-open",
            &lo,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
            && !busy
        {
            opened = pick(restore);
        }
        let wr = Rect::from_min_max(pos2(main.left(), y), pos2(orr.left() - 12.0, y + 36.0));
        well(&painter, p, wr, 6.0, c(p.well));
        draw::file_icon(
            &painter,
            Rect::from_center_size(pos2(wr.left() + 20.0, wr.center().y), vec2(16.0, 16.0)),
            c(p.ink),
        );
        let Some(path) = self.arc.path.clone() else {
            painter.text(
                pos2(wr.left() + 36.0, wr.center().y),
                Align2::LEFT_CENTER,
                cx.t(if restore {
                    "arc-empty-restore"
                } else {
                    "meta-empty"
                }),
                cx.f(12.0, Weight::Regular),
                c(p.muted),
            );
            // The way: Archive | Restore, above the start panel.
            let area = Rect::from_min_max(pos2(main.left(), y + 52.0), main.max);
            let labels = [cx.t("arc-archive"), cx.t("mode-restore")];
            let ws: Vec<f32> = labels
                .iter()
                .map(|l| key_w(ui, cx, l, 16.0, true) + 14.0)
                .collect();
            let total = ws[0] + 6.0 + ws[1];
            let sy = area.center().y - 110.0 - 30.0 - 24.0;
            let mut sx = area.center().x - total / 2.0;
            for (i, l) in labels.iter().enumerate() {
                let r = Rect::from_min_size(pos2(sx, sy), vec2(ws[i], 30.0));
                let on = (i == 1) == restore;
                let lead = Lead::Lamp(Some(if on { c(p.accent) } else { c(p.lamp_off) }));
                if key(
                    ui,
                    cx,
                    r,
                    ("arc-seg", i),
                    l,
                    KeyKind::Plain,
                    on,
                    lead,
                    false,
                )
                .clicked()
                {
                    self.arc.seg = if i == 1 {
                        archive::Dir::Restore
                    } else {
                        archive::Dir::Archive
                    };
                }
                sx += ws[i] + 6.0;
            }
            let (open, to_validate) = start_card_as(
                ui,
                cx,
                area.center(),
                if restore {
                    "arc-drop-restore"
                } else {
                    "meta-drop"
                },
                if restore { "open-archive" } else { "open-book" },
                !restore,
                &cx.t(if restore {
                    "arc-start-hint-restore"
                } else {
                    "arc-start-hint-archive"
                }),
            );
            if open {
                opened = pick(restore);
            }
            if to_validate {
                self.mode = Mode::Library;
            }
            if let Some(f) = opened {
                self.arc_open(f, ui.ctx());
            }
            return;
        };
        draw::text_clip(
            &painter,
            pos2(wr.left() + 36.0, wr.center().y),
            &path
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default(),
            cx.f(12.0, Weight::Regular),
            c(p.ink),
            wr.width() - 48.0,
        );

        // Counters: size before, after, the change.
        let ty = y + 36.0 + 16.0;
        let tw = (main.width() - 24.0) / 3.0;
        let done = self.arc.done.clone();
        let ok = done.as_ref().and_then(|d| d.as_ref().ok());
        let mb = |b: u64| format!("{} MB", cx.i.dec(b as f64 / 1e6, 2));
        let before = std::fs::metadata(&path).map(|m| m.len()).ok();
        let tiles = [
            ("tile-size", before.map_or("–".into(), mb)),
            ("tile-size-after", ok.map_or("–".into(), |d| mb(d.after))),
            (
                "tile-change",
                ok.map_or("–".into(), |d| {
                    let pct = (d.after as f64 - d.before as f64) / d.before.max(1) as f64 * 100.0;
                    format!("{}{} %", if pct > 0.0 { "+" } else { "" }, cx.i.dec(pct, 1))
                }),
            ),
        ];
        for (i, (label, v)) in tiles.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(main.left() + i as f32 * (tw + 12.0), ty),
                vec2(tw, 90.0),
            );
            panel(&painter, p, r);
            caps(
                ui,
                cx,
                pos2(r.left() + 14.0, r.top() + 20.0),
                &cx.t(label),
                Align2::LEFT_CENTER,
            );
            lcd(
                &painter,
                cx,
                Rect::from_min_max(
                    pos2(r.left() + 14.0, r.top() + 36.0),
                    pos2(r.right() - 14.0, r.bottom() - 12.0),
                ),
                v,
                28.0,
            );
        }

        // The middle panel: what will be done, then what came out.
        let by = main.bottom() - 36.0;
        let pr = Rect::from_min_max(
            pos2(main.left(), ty + 90.0 + 16.0),
            pos2(main.right(), by - 16.0),
        );
        panel(&painter, p, pr);
        let cy = pr.center().y - 40.0;
        let dir = (self.s.save_to == 1 && !self.s.out_dir.is_empty())
            .then(|| PathBuf::from(&self.s.out_dir));
        let target = archive::destination(&path, dir.as_deref(), self.arc.seg);
        let name = |q: &std::path::Path| {
            q.file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        let shown = self
            .arc
            .saved
            .as_ref()
            .and_then(|s| s.as_ref().ok())
            .cloned()
            .unwrap_or(target);
        // From, an arrow, to: each on its own line, cut to the panel's width
        // (book names run long).
        let max_w = pr.width() - 80.0;
        // Cut in the middle, so the ending that tells the two apart
        // (`.epub`, `-2.eparc`) stays.
        let centered = |t: &str, y: f32, f: egui::FontId, col: Color32| {
            let t = middle_cut(t, max_w, |s| draw::text_width(ui, s, f.clone()));
            painter.text(pos2(pr.center().x, y), Align2::CENTER_CENTER, t, f, col);
        };
        let cy = cy - 30.0;
        centered(&name(&path), cy, cx.f(14.0, Weight::Semibold), c(p.ink));
        centered("↓", cy + 26.0, cx.f(14.0, Weight::Regular), c(p.muted));
        centered(
            &name(&shown),
            cy + 52.0,
            cx.f(14.0, Weight::Semibold),
            c(p.ink),
        );
        let cy = cy + 52.0;
        let mut lines: Vec<String> = vec![];
        match &done {
            Some(Ok(d)) => {
                lines.push(cx.ta(
                    if restore {
                        "arc-verified-restore"
                    } else {
                        "arc-verified-archive"
                    },
                    &[("n", Arg::N(d.files as i64))],
                ));
                lines.push(cx.t("arc-content-exact"));
                if restore {
                    lines.push(if d.errors > 0 {
                        cx.ta("arc-restored-errors", &[("n", Arg::N(d.errors as i64))])
                    } else {
                        cx.t("arc-restored-valid")
                    });
                }
            }
            _ => lines.push(cx.t(if restore {
                "arc-note-restore"
            } else {
                "arc-note-archive"
            })),
        }
        let g = painter.layout_job(egui::text::LayoutJob::simple(
            lines.join("\n"),
            cx.f(12.0, Weight::Regular),
            c(p.muted),
            (pr.width() - 80.0).min(640.0),
        ));
        painter.galley(
            pos2(pr.center().x - g.size().x / 2.0, cy + 26.0),
            g,
            c(p.muted),
        );

        // Bottom: status, then the keys from the right.
        let (line, lamp_col) = if busy {
            (
                cx.t(if restore {
                    "arc-working-restore"
                } else {
                    "arc-working-archive"
                }),
                Some(p.warn),
            )
        } else {
            match (&done, &self.arc.saved) {
                (_, Some(Ok(w))) => (
                    cx.ta("save-done", &[("file", Arg::S(&name(w)))]),
                    Some(p.ok),
                ),
                (_, Some(Err(e))) => (cx.ta("save-failed", &[("reason", Arg::S(e))]), Some(p.err)),
                (Some(Ok(_)), None) => (cx.t("preview-ready"), Some(p.warn)),
                (Some(Err(e)), None) => {
                    (cx.ta("save-failed", &[("reason", Arg::S(e))]), Some(p.err))
                }
                (None, None) => (String::new(), None),
            }
        };
        let mut right = main.right();
        let (mut run, mut save, mut cancel) = (false, false, false);
        if !busy {
            if done.is_none() {
                let l = cx.t(if restore {
                    "mode-restore"
                } else {
                    "arc-archive"
                });
                let w = key_w(ui, cx, &l, 24.0, true);
                let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "arc-run",
                    &l,
                    KeyKind::Primary,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    run = true;
                }
                right = r.left() - 12.0;
            }
            if self.arc.temp.is_some() {
                let l = cx.t("save-copy");
                let w = key_w(ui, cx, &l, 20.0, true);
                let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "arc-save",
                    &l,
                    KeyKind::Primary,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    save = true;
                }
                right = r.left() - 12.0;
                let l = cx.t("cancel");
                let w = key_w(ui, cx, &l, 14.0, false);
                let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "arc-cancel",
                    &l,
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    cancel = true;
                }
                right = r.left() - 12.0;
            }
            if let Some(Ok(w)) = &self.arc.saved {
                let l = cx.t(reveal_label());
                let kw = key_w(ui, cx, &l, 14.0, false);
                let r = Rect::from_min_size(pos2(right - kw, by), vec2(kw, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "arc-reveal",
                    &l,
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    reveal(w);
                }
                right = r.left() - 12.0;
            }
        }
        let mut tx = main.left();
        if let Some(col) = lamp_col {
            lamp(&painter, pos2(tx + 4.0, by + 18.0), 8.0, c(col));
            tx += 14.0;
        }
        draw::text_clip(
            &painter,
            pos2(tx, by + 18.0),
            &line,
            cx.f(11.0, Weight::Regular),
            c(p.muted),
            (right - tx - 12.0).max(1.0),
        );
        if run {
            self.arc_run(ui.ctx());
        }
        if save {
            self.arc_save();
        }
        if cancel {
            self.arc.temp = None;
            self.arc.done = None;
        }
        if let Some(f) = opened {
            self.arc_open(f, ui.ctx());
        }
    }

    fn upgrade_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        let ere = self.lane == Lane::EReader;
        // A text of this lane: `opt-…` for Optimize, `ere-…` for eReader.
        let lk = |k: &str| {
            if ere {
                k.replacen("opt-", "ere-", 1)
            } else {
                k.to_string()
            }
        };
        if let Some(path) = self.optimize_input.take() {
            self.open_optimize(path, ui.ctx());
        }
        self.opt_poll();
        if std::mem::take(&mut self.opt_run_pending) {
            self.opt_run(ui.ctx());
        }
        let p = cx.p;
        let painter = ui.painter().clone();
        let y = main.top();
        let busy = self.opt.job.is_some();

        // The book, and Open book….
        let lo = cx.t("open-book");
        let ow = key_w(ui, cx, &lo, 14.0, false);
        let orr = Rect::from_min_size(pos2(main.right() - ow, y), vec2(ow, 36.0));
        if key(
            ui,
            cx,
            orr,
            "opt-open",
            &lo,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
            && !busy
            && let Some(f) = rfd::FileDialog::new()
                .add_filter("EPUB", &["epub"])
                .pick_file()
        {
            self.open_optimize(f, ui.ctx());
        }
        let wr = Rect::from_min_max(pos2(main.left(), y), pos2(orr.left() - 12.0, y + 36.0));
        well(&painter, p, wr, 6.0, c(p.well));
        draw::file_icon(
            &painter,
            Rect::from_center_size(pos2(wr.left() + 20.0, wr.center().y), vec2(16.0, 16.0)),
            c(p.ink),
        );
        let Some(path) = self.opt.path.clone() else {
            painter.text(
                pos2(wr.left() + 36.0, wr.center().y),
                Align2::LEFT_CENTER,
                cx.t("meta-empty"),
                cx.f(12.0, Weight::Regular),
                c(p.muted),
            );
            let area = Rect::from_min_max(pos2(main.left(), y + 52.0), main.max);
            let (open, to_validate) =
                start_card(ui, cx, area.center(), &cx.t(&lk("opt-start-hint")));
            if open
                && let Some(f) = rfd::FileDialog::new()
                    .add_filter("EPUB", &["epub"])
                    .pick_file()
            {
                self.open_optimize(f, ui.ctx());
            }
            if to_validate {
                self.mode = Mode::Library;
            }
            return;
        };
        draw::text_clip(
            &painter,
            pos2(wr.left() + 36.0, wr.center().y),
            &path
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default(),
            cx.f(12.0, Weight::Regular),
            c(p.ink),
            wr.width() - 48.0,
        );

        // Counters: size before, after, the change.
        let ty = y + 36.0 + 16.0;
        let tw = (main.width() - 24.0) / 3.0;
        let check = self.opt.check.clone();
        let done = self.opt.done.clone();
        let mb = |b: u64| format!("{} MB", cx.i.dec(b as f64 / 1e6, 2));
        let before = check.as_ref().map(|b| b.size);
        let ok = done.as_ref().and_then(|d| d.as_ref().ok());
        let tiles = [
            ("tile-size", before.map_or("–".into(), mb)),
            ("tile-size-after", ok.map_or("–".into(), |d| mb(d.after))),
            (
                "tile-change",
                ok.map_or("–".into(), |d| {
                    let pct = (d.after as f64 - d.before as f64) / d.before.max(1) as f64 * 100.0;
                    format!("{}{} %", if pct > 0.0 { "+" } else { "" }, cx.i.dec(pct, 1))
                }),
            ),
        ];
        for (i, (label, v)) in tiles.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(main.left() + i as f32 * (tw + 12.0), ty),
                vec2(tw, 90.0),
            );
            panel(&painter, p, r);
            caps(
                ui,
                cx,
                pos2(r.left() + 14.0, r.top() + 20.0),
                &cx.t(label),
                Align2::LEFT_CENTER,
            );
            lcd(
                &painter,
                cx,
                Rect::from_min_max(
                    pos2(r.left() + 14.0, r.top() + 36.0),
                    pos2(r.right() - 14.0, r.bottom() - 12.0),
                ),
                v,
                28.0,
            );
        }

        // The middle panel: why the book cannot go in, or what will be done.
        let by = main.bottom() - 36.0;
        let pr = Rect::from_min_max(
            pos2(main.left(), ty + 90.0 + 16.0),
            pos2(main.right(), by - 16.0),
        );
        panel(&painter, p, pr);
        let mut go: Option<Mode> = None;
        let mut run = false;
        let (mut save, mut cancel) = (false, false);
        let mut to_row: Option<usize> = None;
        let mut to_settings = false;
        let text_w = (pr.width() - 80.0).min(640.0);
        let heading = |t: String, y: f32| {
            painter.text(
                pos2(pr.center().x, y),
                Align2::CENTER_CENTER,
                t,
                cx.f(14.0, Weight::Semibold),
                c(p.ink),
            );
        };
        let body = |t: String, y: f32| -> f32 {
            let g = painter.layout_job(egui::text::LayoutJob::simple(
                t,
                cx.f(12.0, Weight::Regular),
                c(p.muted),
                text_w,
            ));
            let h = g.size().y;
            painter.galley(pos2(pr.center().x - g.size().x / 2.0, y), g, c(p.muted));
            h
        };
        let cy = pr.center().y - 60.0;
        // Errors that only a person can fix (metadata complete, Repair has
        // nothing left): the book may go on, never worse (Baris, 2026-12-02).
        let fixable = self.opt.fixable;
        let errors_stay =
            |b: &BookResult| b.errors > 0 && b.missing.is_empty() && fixable == Some(0);
        match &check {
            None => {}
            Some(b) if b.errors > 0 && !errors_stay(b) => {
                // Not upgraded: converting a broken book can break it more.
                let first = if b.missing.is_empty() {
                    Mode::Repair
                } else {
                    Mode::Metadata
                };
                heading(cx.t(&lk("opt-blocked-h")), cy);
                let h = body(
                    cx.ta(
                        &lk(if first == Mode::Metadata {
                            "opt-blocked-meta"
                        } else {
                            "opt-blocked-repair"
                        }),
                        &[("n", Arg::N(b.errors as i64))],
                    ),
                    cy + 24.0,
                );
                let l = cx.t(if first == Mode::Metadata {
                    "go-metadata"
                } else {
                    "go-repair"
                });
                let kw = key_w(ui, cx, &l, 20.0, true);
                let kr = Rect::from_min_size(
                    pos2(pr.center().x - kw / 2.0, cy + 40.0 + h),
                    vec2(kw, 36.0),
                );
                if key(
                    ui,
                    cx,
                    kr,
                    "opt-go",
                    &l,
                    KeyKind::Primary,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    go = Some(first);
                }
            }
            Some(_) if ok.is_some_and(|d| d.unchanged) => {
                heading(cx.t("opt-nothing-h"), cy);
                body(cx.t("opt-nothing"), cy + 24.0);
            }
            // Done: where the size change came from, largest first.
            Some(_) if ok.is_some_and(|d| !d.why.is_empty()) => {
                let d = ok.expect("checked");
                heading(cx.t("why-h"), cy);
                // KB, or MB from a megabyte on (images can change by many).
                let kb = |b: i64| {
                    let sign = if b > 0 { "+" } else { "−" };
                    let a = b.unsigned_abs() as f64;
                    if a < 52.0 {
                        format!("{sign}{a:.0} B")
                    } else if a >= 1024.0 * 1024.0 {
                        format!("{sign}{} MB", cx.i.dec(a / 1024.0 / 1024.0, 2))
                    } else {
                        format!("{sign}{} KB", cx.i.dec(a / 1024.0, 1))
                    }
                };
                let mut yy = cy + 30.0;
                // A part under 0.1 KB is left out, unless all are that small.
                let least = if d.why.iter().any(|(_, d)| d.abs() >= 52) {
                    52
                } else {
                    1
                };
                let mut rows = vec![];
                for (w, delta) in d.why.iter().filter(|(_, d)| d.abs() >= least) {
                    let names = |v: &Vec<String>| {
                        let mut s = v.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                        if v.len() > 3 {
                            s.push_str(", …");
                        }
                        s
                    };
                    let label = match w {
                        optimize::Why::Images => cx.ta(
                            if self.s.images == 0 {
                                "why-images-kept"
                            } else {
                                "why-images"
                            },
                            &[
                                ("n", Arg::N(d.converted as i64)),
                                ("total", Arg::N(d.images as i64)),
                            ],
                        ),
                        optimize::Why::Added(v) => {
                            cx.ta("why-added", &[("files", Arg::S(&names(v)))])
                        }
                        optimize::Why::Removed(v) => {
                            cx.ta("why-removed", &[("files", Arg::S(&names(v)))])
                        }
                        // On a Kobo copy the change is mostly Kobo's markup.
                        optimize::Why::Changed => cx.t(if ere {
                            "why-changed-kobo"
                        } else {
                            "why-changed"
                        }),
                        optimize::Why::Packaging => cx.t("why-packaging"),
                    };
                    rows.push((*delta, label));
                }
                // As wide as the longest line asks, within the panel.
                let widest = rows
                    .iter()
                    .map(|(_, l)| {
                        painter
                            .layout_no_wrap(l.clone(), cx.f(12.0, Weight::Regular), c(p.ink))
                            .size()
                            .x
                    })
                    .fold(0.0, f32::max);
                let block = (106.0 + widest.ceil() + 1.0)
                    .max(520.0)
                    .min(pr.width() - 32.0);
                let x0 = pr.center().x - block / 2.0;
                for (delta, label) in rows {
                    painter.text(
                        pos2(x0 + 90.0, yy),
                        Align2::RIGHT_CENTER,
                        kb(delta),
                        egui::FontId::monospace(12.0 * cx.scale),
                        if delta > 0 { c(p.warn_text) } else { c(p.ok) },
                    );
                    draw::text_clip(
                        &painter,
                        pos2(x0 + 106.0, yy),
                        &label,
                        cx.f(12.0, Weight::Regular),
                        c(p.ink),
                        block - 106.0,
                    );
                    yy += 26.0;
                }
                // What EPUB 3 newly asks of a book with errors: said once, here.
                if d.alt_revealed > 0 {
                    let g = painter.layout_job(egui::text::LayoutJob::simple(
                        cx.ta("opt-alt-revealed", &[("n", Arg::N(d.alt_revealed as i64))]),
                        cx.f(12.0, Weight::Regular),
                        c(p.muted),
                        520.0,
                    ));
                    painter.galley(pos2(pr.center().x - 260.0, yy + 8.0), g, c(p.muted));
                }
            }
            Some(b) => {
                let c0 = self.opt_choice();
                let images = match (c0.images, c0.v34) {
                    (0, _) => cx.t("img-keep"),
                    (2, true) => format!("JPEG XL · {} %", c0.quality),
                    (3, true) => format!("AVIF · {} %", c0.quality),
                    (4, _) => format!("JPEG · {} %", c0.quality),
                    _ => format!("WebP · {} %", c0.quality),
                };
                heading(
                    if ere {
                        format!(
                            "Kobo · {}: {}",
                            cx.t("s-image-format"),
                            match self.s.kobo_images {
                                1 => "WebP".to_string(),
                                2 => "JPEG".to_string(),
                                _ => cx.t("img-keep"),
                            }
                        )
                    } else {
                        format!(
                            "{} · {}: {}",
                            if c0.v34 { "EPUB 3.4" } else { "EPUB 3.3" },
                            cx.t("s-image-format"),
                            images
                        )
                    },
                    cy,
                );
                let mut lines = vec![cx.t(if ere {
                    "ere-note"
                } else if self.s.optimize_save == 1 {
                    "opt-over-note"
                } else {
                    "opt-copy-note"
                })];
                if errors_stay(b) {
                    lines.insert(
                        0,
                        cx.ta(&lk("opt-errors-stay"), &[("n", Arg::N(b.errors as i64))]),
                    );
                }
                if b.warnings > 0 {
                    lines.push(cx.ta("opt-warnings", &[("n", Arg::N(b.warnings as i64))]));
                }
                if !b.missing.is_empty() {
                    let f = b
                        .missing
                        .iter()
                        .map(|k| cx.t(k))
                        .collect::<Vec<_>>()
                        .join(", ");
                    lines.push(cx.ta(&lk("opt-missing"), &[("fields", Arg::S(&f))]));
                }
                let h = body(lines.join("\n"), cy + 24.0);
                let ls = cx.t("opt-settings");
                let sw = key_w(ui, cx, &ls, 14.0, false);
                let kr = Rect::from_min_size(
                    pos2(pr.center().x - sw / 2.0, cy + 40.0 + h),
                    vec2(sw, 32.0),
                );
                if key(
                    ui,
                    cx,
                    kr,
                    "opt-to-settings",
                    &ls,
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    to_settings = true;
                }
            }
        }

        // Bottom row.
        let mut right = main.right();
        // While images are encoded: how many of how many.
        let images_done = self.opt.progress.as_ref().and_then(|g| {
            let total = g.total.load(std::sync::atomic::Ordering::Relaxed);
            (total > 0).then(|| {
                let done = g.done.load(std::sync::atomic::Ordering::Relaxed);
                (done.min(total), total)
            })
        });
        if busy && self.opt.progress.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
        let (line, lamp_col) = if busy {
            let working = cx.t(if check.is_none() {
                "opt-checking"
            } else {
                if ere { "ere-working" } else { "opt-working" }
            });
            (
                match images_done {
                    Some((n, total)) if check.is_some() => format!(
                        "{working} · {}",
                        cx.ta(
                            "opt-images-progress",
                            &[("n", Arg::N(n as i64)), ("total", Arg::N(total as i64))]
                        )
                    ),
                    _ => working,
                },
                Some(p.warn),
            )
        } else {
            match (&done, &self.opt.saved) {
                (Some(Ok(_)), Some(Ok(w))) => {
                    let file = w
                        .file_name()
                        .map(|f| f.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    (cx.ta("save-done", &[("file", Arg::S(&file))]), Some(p.ok))
                }
                (Some(Ok(_)), Some(Err(e))) => {
                    (cx.ta("save-failed", &[("reason", Arg::S(e))]), Some(p.err))
                }
                (Some(Ok(d)), None) if d.unchanged => (String::new(), None),
                // A preview: what it is, and that nothing is written yet.
                (Some(Ok(d)), None) => {
                    let mut t = cx.t("preview-ready");
                    if d.errors_after > 0 {
                        t = format!(
                            "{t} · {}",
                            cx.ta("opt-errors-left", &[("n", Arg::N(d.errors_after as i64))])
                        );
                    }
                    if d.converted > 0 {
                        t = format!(
                            "{t} · {}",
                            cx.ta(
                                "opt-images",
                                &[
                                    ("n", Arg::N(d.converted as i64)),
                                    ("total", Arg::N(d.images as i64))
                                ]
                            )
                        );
                    }
                    if d.warnings_after > 0 {
                        t = format!(
                            "{t} · {}",
                            cx.ta(
                                "opt-warnings-after",
                                &[("n", Arg::N(d.warnings_after as i64))]
                            )
                        );
                    }
                    (t, Some(p.warn))
                }
                (Some(Err(optimize::Fail::Worse(n))), _) => (
                    cx.ta(&lk("opt-worse"), &[("n", Arg::N(*n as i64))]),
                    Some(p.err),
                ),
                (Some(Err(optimize::Fail::Other(e))), _) => {
                    (cx.ta("save-failed", &[("reason", Arg::S(e))]), Some(p.err))
                }
                (Some(Err(optimize::Fail::Rose(kinds))), _) => (
                    cx.ta(&lk("opt-rose"), &[("kinds", Arg::S(&kinds.join(", ")))]),
                    Some(p.err),
                ),
                (Some(Err(optimize::Fail::Stopped)), _) => (cx.t("opt-stopped"), Some(p.warn)),
                (None, _) => (String::new(), None),
            }
        };
        // Stop: the optimizer ends within moments and writes nothing.
        if busy
            && check.is_some()
            && let Some(stop) = self.opt.stop.clone()
        {
            let l = cx.t("opt-stop");
            let w = key_w(ui, cx, &l, 14.0, false);
            let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
            if key(
                ui,
                cx,
                r,
                "opt-stop",
                &l,
                KeyKind::Plain,
                stop.is_cancelled(),
                Lead::None,
                false,
            )
            .clicked()
            {
                stop.cancel();
            }
            right = r.left() - 12.0;
        }
        if !busy {
            let valid = check.as_ref().is_some_and(|b| b.errors == 0);
            let stays = check.as_ref().is_some_and(errors_stay);
            // After a Stop the book can be optimized again.
            let stopped = matches!(done, Some(Err(optimize::Fail::Stopped)));
            if (valid || stays) && (done.is_none() || stopped) {
                let l = cx.t(match (ere, stays) {
                    (false, false) => "mode-optimize",
                    (false, true) => "opt-run-anyway",
                    (true, false) => "ere-run",
                    (true, true) => "ere-run-anyway",
                });
                let w = key_w(ui, cx, &l, 24.0, true);
                let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "opt-run",
                    &l,
                    KeyKind::Primary,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    run = true;
                }
                right = r.left() - 12.0;
            }
            // The preview: Save (as Settings says) or Cancel.
            if self.opt.temp.is_some() {
                let l = cx.t(if !ere && self.s.optimize_save == 1 {
                    "msave-over"
                } else {
                    "save-copy"
                });
                let w = key_w(ui, cx, &l, 20.0, true);
                let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "opt-save",
                    &l,
                    KeyKind::Primary,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    save = true;
                }
                right = r.left() - 12.0;
                let l = cx.t("cancel");
                let w = key_w(ui, cx, &l, 14.0, false);
                let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "opt-cancel",
                    &l,
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    cancel = true;
                }
                right = r.left() - 12.0;
            }
            // Optimize ends the work on a book (not everyone has a Kobo): the
            // way on is back to the Library, for the next one.
            let finished = match (&self.opt.saved, &done) {
                (Some(Ok(w)), _) => Some(w),
                (None, Some(Ok(d))) if d.unchanged => Some(&path),
                _ => None,
            };
            if !ere
                && let Some(w) = finished
                && self.v.library
                && let Some(i) = self.v.paths.iter().position(|p| p == w)
            {
                let l = cx.t("open-in-library");
                let kw = key_w(ui, cx, &l, 14.0, false);
                let r = Rect::from_min_size(pos2(right - kw, by), vec2(kw, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "opt-library",
                    &l,
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    to_row = Some(i);
                }
                right = r.left() - 12.0;
            }
            if let Some(Ok(w)) = &self.opt.saved {
                let l = cx.t(reveal_label());
                let kw = key_w(ui, cx, &l, 14.0, false);
                let r = Rect::from_min_size(pos2(right - kw, by), vec2(kw, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "opt-reveal",
                    &l,
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    reveal(w);
                }
                right = r.left() - 12.0;
            }
        }
        let mut tx = main.left();
        if let Some(col) = lamp_col {
            lamp(&painter, pos2(tx + 4.0, by + 18.0), 8.0, c(col));
            tx += 14.0;
        }
        draw::text_clip(
            &painter,
            pos2(tx, by + 18.0),
            &line,
            cx.f(11.0, Weight::Regular),
            c(p.muted),
            (right - tx - 12.0).max(1.0),
        );

        if run {
            self.opt_run(ui.ctx());
        }
        if save {
            self.opt_save();
        }
        if let Some(i) = to_row {
            self.v.selected = Some(i);
            self.mode = Mode::Library;
        }
        if cancel {
            self.opt_cancel();
        }
        if to_settings {
            self.mode = Mode::Settings;
        }
        if let Some(m) = go {
            if m == Mode::Metadata {
                self.meta_pick = Some(path.clone());
                self.open_meta_alone(path);
            } else {
                self.rep_pick = Some(path.clone());
                self.repair_input = Some(path);
            }
            self.mode = m;
        }
    }

    /// Open a book in Repair and list its fixes.
    fn open_repair(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.stamp(Mode::Repair, &path);
        self.rep = RepState {
            // Opened again: still the copy this session saved.
            own_copy: self.rep.own_copy && self.rep.path.as_ref() == Some(&path),
            path: Some(path),
            ..Default::default()
        };
        self.rep_plan(ctx);
    }

    /// List the open book's fixes on a worker thread.
    fn rep_plan(&mut self, ctx: &egui::Context) {
        let Some(path) = self.rep.work() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(RepJob::Planned(repair::plan(&path)));
            ctx.request_repaint();
        });
        self.rep.job = Some(rx);
        self.rep.err = None;
    }

    /// Apply the ticked fixes on a worker thread, into a preview the user
    /// then saves or cancels.
    fn rep_apply(&mut self, ctx: &egui::Context) {
        let (Some(path), Some(plan)) = (self.rep.work(), self.rep.plan.clone()) else {
            return;
        };
        let chosen = self.rep.chosen.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(RepJob::Applied(repair::apply(&path, &plan, &chosen)));
            ctx.request_repaint();
        });
        self.rep.job = Some(rx);
        self.rep.err = None;
    }

    /// Save the repaired book where Settings says: a new `_repaired` copy, or
    /// over the book (and over the copy this session saved, once there is one).
    fn rep_save(&mut self) {
        let (Some(path), Some(t)) = (self.rep.path.clone(), self.rep.temp.take()) else {
            return;
        };
        let over = self.rep.own_copy || self.s.repair_save == 1;
        let mut dest = if over {
            path
        } else {
            repair::output_for(
                &path,
                t.path(),
                self.s.naming(),
                (self.s.save_to == 1 && !self.s.out_dir.is_empty())
                    .then(|| std::path::Path::new(&self.s.out_dir)),
            )
        };
        self.rep.saved = Some(match t.save(&dest) {
            Ok(()) => {
                self.rep.own_copy |= !over;
                if self.s.repair_save == 1 {
                    dest = self.rename_over(&dest);
                }
                self.rep.path = Some(dest.clone());
                self.stamp(Mode::Repair, &dest);
                self.written.push(dest.clone());
                self.marks.push((dest.clone(), "repaired"));
                Ok(dest)
            }
            Err(e) => Err(e),
        });
    }

    /// Drop the repair: back to the book's fixes, nothing written.
    fn rep_cancel(&mut self, ctx: &egui::Context) {
        self.rep.temp = None;
        self.rep.saved = None;
        self.rep.done = None;
        self.rep_plan(ctx);
    }

    fn rep_poll(&mut self) {
        let Some(rx) = &self.rep.job else {
            return;
        };
        let job = match rx.try_recv() {
            Ok(j) => j,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                RepJob::Planned(Err("the repair stopped".into()))
            }
        };
        self.rep.job = None;
        match job {
            RepJob::Planned(Ok(plan)) => {
                // Safe fixes come ticked; a fix that needs a decision does not.
                self.rep.chosen = plan.fixes.iter().map(|f| f.safe).collect();
                self.rep.first.get_or_insert(plan.before);
                self.rep.plan = Some(plan);
                self.rep.done = None;
                self.rep.open_row = None;
                if std::mem::take(&mut self.rep_auto_apply) {
                    self.rep_apply_pending = true;
                }
            }
            RepJob::Applied(Ok((done, temp))) => {
                // A new round replaces the previous preview (dropped here).
                if temp.is_some() {
                    self.rep.temp = temp;
                }
                self.rep.saved = None;
                self.rep.done = Some(done);
                // SPIKE_REPAIR_THEN=validate: save, go on to the Library (measurement).
                if std::env::var("SPIKE_REPAIR_THEN").as_deref() == Ok("validate") {
                    self.rep_save();
                    self.mode = Mode::Library;
                }
            }
            RepJob::Planned(Err(e)) | RepJob::Applied(Err(e)) => self.rep.err = Some(e),
        }
    }

    /// Repair: the book's fixes, ticked or not, applied together; then each
    /// fix's outcome, the counts before and after, and the saved book.
    fn repair_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        if let Some(path) = self.repair_input.take() {
            self.open_repair(path, ui.ctx());
        }
        self.rep_poll();
        if std::mem::take(&mut self.rep_apply_pending) {
            self.rep_apply(ui.ctx());
        }
        let p = cx.p;
        let painter = ui.painter().clone();
        let y = main.top();
        let busy = self.rep.job.is_some();

        // The book, and Open book….
        let lo = cx.t("open-book");
        let ow = key_w(ui, cx, &lo, 14.0, false);
        let orr = Rect::from_min_size(pos2(main.right() - ow, y), vec2(ow, 36.0));
        if key(
            ui,
            cx,
            orr,
            "rep-open",
            &lo,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
            && let Some(f) = rfd::FileDialog::new()
                .add_filter("EPUB", &["epub"])
                .pick_file()
        {
            self.open_repair(f, ui.ctx());
        }
        let wr = Rect::from_min_max(pos2(main.left(), y), pos2(orr.left() - 12.0, y + 36.0));
        well(&painter, p, wr, 6.0, c(p.well));
        draw::file_icon(
            &painter,
            Rect::from_center_size(pos2(wr.left() + 20.0, wr.center().y), vec2(16.0, 16.0)),
            c(p.ink),
        );
        let Some(path) = self.rep.path.clone() else {
            painter.text(
                pos2(wr.left() + 36.0, wr.center().y),
                Align2::LEFT_CENTER,
                cx.t("meta-empty"),
                cx.f(12.0, Weight::Regular),
                c(p.muted),
            );
            let area = Rect::from_min_max(pos2(main.left(), y + 52.0), main.max);
            let (open, to_validate) = start_card(ui, cx, area.center(), &cx.t("rep-start-hint"));
            if open
                && let Some(f) = rfd::FileDialog::new()
                    .add_filter("EPUB", &["epub"])
                    .pick_file()
            {
                self.open_repair(f, ui.ctx());
            }
            if to_validate {
                self.mode = Mode::Library;
            }
            return;
        };
        draw::text_clip(
            &painter,
            pos2(wr.left() + 36.0, wr.center().y),
            &path
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default(),
            cx.f(12.0, Weight::Regular),
            c(p.ink),
            wr.width() - 48.0,
        );

        // Counters: before, and before → after once applied.
        let ty = y + 36.0 + 16.0;
        let tw = (main.width() - 24.0) / 3.0;
        let first = self.rep.first.unwrap_or_default();
        let after = self.rep.done.as_ref().map(|d| d.after);
        let shown = |b: usize, a: Option<usize>| match a {
            Some(a) => format!("{b}→{a}"),
            None if self.rep.plan.is_none() => "–".to_string(),
            None => b.to_string(),
        };
        let tiles = [
            (
                "tile-fatal",
                p.err,
                shown(first.fatals, after.map(|a| a.fatals)),
            ),
            (
                "tile-errors",
                p.err,
                shown(first.errors, after.map(|a| a.errors)),
            ),
            (
                "tile-warnings",
                p.warn,
                shown(first.warnings, after.map(|a| a.warnings)),
            ),
        ];
        for (i, (label, col, v)) in tiles.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(main.left() + i as f32 * (tw + 12.0), ty),
                vec2(tw, 90.0),
            );
            panel(&painter, p, r);
            lamp(
                &painter,
                pos2(r.left() + 18.0, r.top() + 20.0),
                8.0,
                c(*col),
            );
            caps(
                ui,
                cx,
                pos2(r.left() + 28.0, r.top() + 20.0),
                &cx.t(label),
                Align2::LEFT_CENTER,
            );
            lcd(
                &painter,
                cx,
                Rect::from_min_max(
                    pos2(r.left() + 14.0, r.top() + 36.0),
                    pos2(r.right() - 14.0, r.bottom() - 12.0),
                ),
                v,
                28.0,
            );
        }

        // The fixes.
        let by = main.bottom() - 36.0;
        let lr = Rect::from_min_max(
            pos2(main.left(), ty + 90.0 + 16.0),
            pos2(main.right(), by - 16.0),
        );
        panel(&painter, p, lr);
        let plan = self.rep.plan.clone();
        let done = self.rep.done.clone();
        match &plan {
            None => {}
            Some(pl) if pl.fixes.is_empty() => {
                let valid = pl.before.fatals == 0 && pl.before.errors == 0;
                painter.text(
                    pos2(lr.center().x, lr.center().y - 14.0),
                    Align2::CENTER_CENTER,
                    cx.t(if valid {
                        "rep-h-nothing-valid"
                    } else {
                        "rep-h-nothing"
                    }),
                    cx.f(14.0, Weight::Semibold),
                    c(p.ink),
                );
                let g = painter.layout_job(egui::text::LayoutJob::simple(
                    cx.t(if valid {
                        "rep-nothing-valid"
                    } else {
                        "rep-nothing"
                    }),
                    cx.f(12.0, Weight::Regular),
                    c(p.muted),
                    (lr.width() - 80.0).min(560.0),
                ));
                painter.galley(
                    pos2(lr.center().x - g.size().x / 2.0, lr.center().y + 6.0),
                    g,
                    c(p.muted),
                );
            }
            Some(pl) => {
                let inner = lr.shrink2(vec2(8.0, 8.0));
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(inner).id_salt("rep-list"),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                for (i, f) in pl.fixes.iter().enumerate() {
                                    self.rep_row(ui, cx, i, f, done.as_ref());
                                }
                            });
                    },
                );
            }
        }

        // Bottom row: the plan's keys and Apply, or the outcome.
        let mut tx = main.left();
        let mut right = main.right();
        let (line, lamp_col) = if busy {
            let k = if self.rep.plan.is_some() && self.rep.done.is_none() {
                "rep-working"
            } else {
                "rep-planning"
            };
            (cx.t(k), Some(p.warn))
        } else if let Some(e) = &self.rep.err {
            (e.clone(), Some(p.err))
        } else if let Some(d) = &done {
            let verdict = cx.t(if d.valid {
                "rep-valid"
            } else {
                "rep-not-valid"
            });
            let (mut t, col) = match (&self.rep.saved, self.rep.temp.is_some()) {
                (Some(Ok(w)), _) => {
                    let file = w
                        .file_name()
                        .map(|f| f.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    (
                        format!(
                            "{} · {verdict}",
                            cx.ta("save-done", &[("file", Arg::S(&file))])
                        ),
                        if d.valid { p.ok } else { p.warn },
                    )
                }
                (Some(Err(e)), _) => (cx.ta("save-failed", &[("reason", Arg::S(e))]), p.err),
                // The preview: what the repair did; nothing is written yet.
                (None, true) => (format!("{verdict} · {}", cx.t("preview-ready")), p.warn),
                (None, false) => (cx.t("rep-none-applied"), p.warn),
            };
            if d.revealed > 0 && d.changed {
                t = format!(
                    "{t} {}",
                    cx.ta("rep-revealed", &[("n", Arg::N(d.revealed as i64))])
                );
            }
            (t, Some(col))
        } else if let Some(pl) = &plan {
            if pl.fixes.is_empty() {
                (String::new(), None)
            } else {
                // Select all / Safe only.
                for (id, k) in [
                    ("rep-all", "rep-select-all"),
                    ("rep-safe", "rep-select-safe"),
                ] {
                    let l = cx.t(k);
                    let w = key_w(ui, cx, &l, 14.0, false);
                    if key(
                        ui,
                        cx,
                        Rect::from_min_size(pos2(tx, by), vec2(w, 36.0)),
                        id,
                        &l,
                        KeyKind::Plain,
                        false,
                        Lead::None,
                        false,
                    )
                    .clicked()
                    {
                        self.rep.chosen =
                            pl.fixes.iter().map(|f| id == "rep-all" || f.safe).collect();
                    }
                    tx += w + 12.0;
                }
                let safe = pl.fixes.iter().filter(|f| f.safe).count();
                let t = cx.ta(
                    "rep-plan",
                    &[
                        ("n", Arg::N(pl.fixes.len() as i64)),
                        ("s", Arg::N(safe as i64)),
                        ("d", Arg::N((pl.fixes.len() - safe) as i64)),
                    ],
                );
                (t, None)
            }
        } else {
            (String::new(), None)
        };
        // Right-hand keys.
        if !busy {
            // Nothing to fix: on to what is left, if anything, or back to the
            // Library.
            if done.is_none()
                && let Some(pl) = plan.as_ref().filter(|pl| pl.fixes.is_empty())
            {
                let row = self
                    .v
                    .paths
                    .iter()
                    .position(|w| *w == path)
                    .filter(|_| self.v.library);
                let left = pl.before.fatals + pl.before.errors + pl.before.warnings;
                let mut keys = vec![];
                if row.is_some() {
                    keys.push(("rep-library", cx.t("open-in-library")));
                }
                if left > 0 {
                    // The Library's number where it has one: it counts notes too.
                    let n = row
                        .and_then(|i| {
                            let sh = self.v.shared.lock().unwrap();
                            sh.results.get(i)?.as_ref().map(engine::total_findings)
                        })
                        .unwrap_or(left);
                    keys.push((
                        "rep-findings",
                        cx.ta("all-findings", &[("n", Arg::N(n as i64))]),
                    ));
                }
                for (id, l) in keys {
                    let kw = key_w(ui, cx, &l, 14.0, false);
                    let r = Rect::from_min_size(pos2(right - kw, by), vec2(kw, 36.0));
                    right = r.left() - 12.0;
                    if !key(ui, cx, r, id, &l, KeyKind::Plain, false, Lead::None, false).clicked() {
                        continue;
                    }
                    if id == "rep-findings" {
                        self.one_pick = Some(path.clone());
                        self.one_input = Some(path.clone());
                        self.mode = Mode::Validate;
                    } else {
                        self.v.selected = row;
                        self.mode = Mode::Library;
                    }
                }
            }
            if done.is_none() && plan.as_ref().is_some_and(|pl| !pl.fixes.is_empty()) {
                let n = self.rep.chosen.iter().filter(|c| **c).count();
                let l = cx.ta("rep-apply", &[("n", Arg::N(n as i64))]);
                let w = key_w(ui, cx, &l, 20.0, true);
                let r = Rect::from_min_size(pos2(right - w, by), vec2(w, 36.0));
                if key(
                    ui,
                    cx,
                    r,
                    "rep-apply",
                    &l,
                    KeyKind::Primary,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                    && n > 0
                {
                    self.rep_apply(ui.ctx());
                }
                right = r.left() - 12.0;
            }
            if let Some(d) = &done {
                let unsaved = self.rep.temp.is_some();
                let saved_to = match &self.rep.saved {
                    Some(Ok(w)) => Some(w.clone()),
                    _ => None,
                };
                let mut keys: Vec<(&str, String, KeyKind)> = vec![];
                if unsaved {
                    let over = self.rep.own_copy || self.s.repair_save == 1;
                    keys.push((
                        "rep-save",
                        cx.t(if over { "msave-over" } else { "save-copy" }),
                        KeyKind::Primary,
                    ));
                }
                if d.revealed > 0 && d.changed && self.rep.saved.as_ref().is_none_or(|r| r.is_ok())
                {
                    keys.push(("rep-again", cx.t("rep-again"), KeyKind::Plain));
                }
                if saved_to.is_some() && d.valid && d.revealed == 0 {
                    keys.push(("rep-go-opt", cx.t("go-optimize"), KeyKind::Primary));
                }
                if saved_to.is_some() {
                    keys.push(("rep-reveal", cx.t(reveal_label()), KeyKind::Plain));
                }
                if self.rep.saved.is_none() {
                    keys.push(("rep-cancel", cx.t("cancel"), KeyKind::Plain));
                }
                let mut act = None;
                for (id, l, kind) in keys {
                    let kw = key_w(
                        ui,
                        cx,
                        &l,
                        if kind == KeyKind::Primary { 20.0 } else { 14.0 },
                        kind == KeyKind::Primary,
                    );
                    let r = Rect::from_min_size(pos2(right - kw, by), vec2(kw, 36.0));
                    if key(ui, cx, r, id, &l, kind, false, Lead::None, false).clicked() {
                        act = Some(id);
                    }
                    right = r.left() - 12.0;
                }
                match act {
                    Some("rep-save") => self.rep_save(),
                    Some("rep-again") => self.rep_plan(ui.ctx()),
                    Some("rep-cancel") => self.rep_cancel(ui.ctx()),
                    Some("rep-reveal") => {
                        if let Some(w) = &saved_to {
                            reveal(w);
                        }
                    }
                    Some("rep-go-opt") => {
                        if let Some(w) = saved_to {
                            self.opt_pick = Some(w.clone());
                            self.optimize_input = Some(w);
                            self.mode = Mode::Optimize;
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(col) = lamp_col {
            lamp(&painter, pos2(tx + 4.0, by + 18.0), 8.0, c(col));
            tx += 14.0;
        }
        draw::text_clip(
            &painter,
            pos2(tx, by + 18.0),
            &line,
            cx.f(11.0, Weight::Regular),
            c(p.muted),
            (right - tx - 12.0).max(1.0),
        );
    }

    /// One fix in Repair's list: a tick (or its outcome), its kind, its
    /// title and file; a click shows why and what it changes.
    fn rep_row(
        &mut self,
        ui: &mut egui::Ui,
        cx: &Ctx,
        i: usize,
        f: &repair::FixView,
        done: Option<&repair::Done>,
    ) {
        let p = cx.p;
        let open = self.rep.open_row == Some(i);
        let w = ui.available_width();
        let row_h = 36.0;
        let details = open.then(|| {
            let mut text = f.rationale.clone();
            for ch in &f.changes {
                text.push_str("\n– ");
                text.push_str(ch);
            }
            if let Some(repair::FixOutcome::Undone(by)) = done.and_then(|d| d.outcomes.get(i)) {
                text = format!(
                    "{}\n{text}",
                    cx.ta("rep-reverted-for", &[("f", Arg::S(by))])
                );
            }
            ui.painter().layout_job(egui::text::LayoutJob::simple(
                text,
                cx.f(11.0, Weight::Regular),
                c(p.muted),
                w - 140.0,
            ))
        });
        let h = row_h + details.as_ref().map_or(0.0, |g| g.size().y + 10.0);
        let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let painter = ui.painter().clone();
        if resp.hovered() || open {
            painter.rect_filled(r, 4, Color32::from_white_alpha(if p.dark { 8 } else { 50 }));
        }
        painter.line_segment(
            [pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())],
            Stroke::new(1.0, c(p.line)),
        );
        let cy = r.top() + row_h / 2.0;
        // The tick, or the outcome's lamp.
        let (tag, tag_col) = match done.and_then(|d| d.outcomes.get(i)) {
            Some(o) => {
                let (k, col) = match o {
                    repair::FixOutcome::Applied => ("rep-out-applied", p.ok),
                    repair::FixOutcome::Skipped => ("rep-out-skipped", p.lamp_off),
                    repair::FixOutcome::Undone(_) => ("rep-out-reverted", p.err),
                };
                lamp(&painter, pos2(r.left() + 20.0, cy), 9.0, c(col));
                (cx.t(k), if col == p.lamp_off { p.muted } else { col })
            }
            None => {
                let on = self.rep.chosen.get(i).copied().unwrap_or(false);
                let kr = Rect::from_center_size(pos2(r.left() + 20.0, cy), vec2(28.0, 24.0));
                let busy = self.rep.job.is_some();
                if key(
                    ui,
                    cx,
                    kr,
                    ("rep-tick", i),
                    "",
                    KeyKind::Plain,
                    on,
                    Lead::None,
                    false,
                )
                .clicked()
                    && !busy
                    && let Some(c) = self.rep.chosen.get_mut(i)
                {
                    *c = !*c;
                }
                lamp(
                    &painter,
                    kr.center() + vec2(0.0, if on { 1.0 } else { 0.0 }),
                    7.0,
                    if on { c(p.accent) } else { c(p.lamp_off) },
                );
                if f.safe {
                    (cx.t("rep-tier-safe"), p.ok)
                } else {
                    (cx.t("rep-tier-decide"), p.warn_text)
                }
            }
        };
        let tg = painter.text(
            pos2(r.left() + 44.0, cy),
            Align2::LEFT_CENTER,
            &tag,
            cx.f(11.0, Weight::Semibold),
            c(tag_col),
        );
        let title_x = (r.left() + 44.0 + 110.0).max(tg.right() + 12.0);
        let loc_w = f.location.as_ref().map_or(0.0, |l| {
            painter
                .text(
                    pos2(r.right() - 10.0, cy),
                    Align2::RIGHT_CENTER,
                    l.rsplit('/').next().unwrap_or(l),
                    egui::FontId::monospace(10.5 * cx.scale),
                    c(p.muted),
                )
                .width()
                + 16.0
        });
        draw::text_clip(
            &painter,
            pos2(title_x, cy),
            &f.title,
            cx.f(12.0, Weight::Regular),
            c(p.ink),
            (r.right() - 10.0 - loc_w - title_x).max(1.0),
        );
        if let Some(g) = details {
            painter.galley(pos2(title_x, r.top() + row_h), g, c(p.muted));
        }
        if resp.clicked() {
            self.rep.open_row = if open { None } else { Some(i) };
        }
    }

    /// The Published calendar: month and year (typed) with steps, a month
    /// grid, then "Year only", "Month only" and "Clear". A picked day is
    /// written `YYYY-MM-DD`, a month `YYYY-MM`; nothing changes until
    /// something is picked.
    fn date_menu(&mut self, ui: &mut egui::Ui, cx: &Ctx, anchor: Rect) {
        let p = cx.p;
        let Some(m) = self.meta.as_ref() else {
            self.date_open = None;
            return;
        };
        let cur = dates::parse(&m.date);
        let today = dates::today();
        let months: Vec<String> = cx.t("cal-months").split(' ').map(str::to_string).collect();
        let wds: Vec<String> = cx
            .t("cal-weekdays")
            .split(' ')
            .map(str::to_string)
            .collect();
        // Weeks start on Sunday where the UI language's readers expect it.
        let sunday_first = matches!(cx.i.code, "en" | "ja" | "ko");
        let (vy, vm) = self.cal_view;
        let cell = vec2(38.0, 30.0);
        let gap = 4.0;
        let grid_w = 7.0 * cell.x + 6.0 * gap;
        let size = vec2(
            grid_w + 24.0,
            12.0 + 30.0 + 10.0 + 18.0 + 6.0 * (cell.y + gap) + 8.0 + 30.0 + 12.0,
        );
        let mut view = (vy, vm);
        let mut picked: Option<String> = None;
        let year_text = &mut self.cal_year;
        let area = egui::Area::new(ui.scope_id().with("date-menu"))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .fixed_pos(pos2(anchor.right() - size.x, anchor.bottom() + 8.0))
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let painter = ui.painter().clone();
                painter.add(
                    egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(if p.dark { 140 } else { 50 }),
                    }
                    .as_shape(rect, 8),
                );
                draw::gradient_rect(&painter, rect, 8.0, c(p.body_top), c(p.body_bottom));
                painter.rect_stroke(rect, 8, Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
                let x0 = rect.left() + 12.0;
                let mut y = rect.top() + 12.0;
                // Header: ‹  Month [year]  ›
                let step = |(y, m): (i32, u32), d: i32| {
                    let n = y * 12 + m as i32 - 1 + d;
                    (n.div_euclid(12), n.rem_euclid(12) as u32 + 1)
                };
                let prev = Rect::from_min_size(pos2(x0, y), vec2(30.0, 30.0));
                if key(
                    ui,
                    cx,
                    prev,
                    "cal-prev",
                    "‹",
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    view = step(view, -1);
                }
                let next = Rect::from_min_size(pos2(x0 + grid_w - 30.0, y), vec2(30.0, 30.0));
                if key(
                    ui,
                    cx,
                    next,
                    "cal-next",
                    "›",
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    view = step(view, 1);
                }
                let yr = Rect::from_min_size(pos2(next.left() - 8.0 - 64.0, y), vec2(64.0, 30.0));
                well(&painter, p, yr, 6.0, c(p.field));
                painter.rect_stroke(yr, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(Rect::from_center_size(
                            yr.center(),
                            vec2(yr.width() - 16.0, 18.0),
                        ))
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    |ui| {
                        let r = ui.add(
                            egui::TextEdit::singleline(year_text)
                                .id_salt("cal-year")
                                .char_limit(4)
                                .frame(egui::Frame::NONE)
                                .font(cx.f(12.0, Weight::Medium))
                                .text_color(c(p.ink))
                                .align(Align2::CENTER_CENTER)
                                .desired_width(yr.width() - 16.0),
                        );
                        if r.changed() {
                            year_text.retain(|ch| ch.is_ascii_digit());
                            if year_text.len() == 4
                                && let Ok(v) = year_text.parse()
                            {
                                view.0 = v;
                            }
                        }
                    },
                );
                let mut month_name = months.get(view.1 as usize - 1).cloned().unwrap_or_default();
                if let Some(f) = month_name.chars().next() {
                    month_name = f.to_uppercase().collect::<String>() + &month_name[f.len_utf8()..];
                }
                draw::text_clip(
                    &painter,
                    pos2(prev.right() + 12.0, y + 15.0),
                    &month_name,
                    cx.f(13.0, Weight::Semibold),
                    c(p.ink),
                    yr.left() - prev.right() - 20.0,
                );
                y += 30.0 + 10.0;
                // Weekday initials.
                for col in 0..7 {
                    let wd = if sunday_first { (col + 6) % 7 } else { col };
                    painter.text(
                        pos2(x0 + col as f32 * (cell.x + gap) + cell.x / 2.0, y + 9.0),
                        Align2::CENTER_CENTER,
                        wds.get(wd).map(String::as_str).unwrap_or(""),
                        cx.f(10.0, Weight::Medium),
                        c(p.muted),
                    );
                }
                y += 18.0;
                // The month: six rows, so the window never changes height.
                let first = dates::weekday(view.0, view.1, 1);
                let lead = if sunday_first { (first + 1) % 7 } else { first };
                let n = dates::days_in_month(view.0, view.1);
                for d in 1..=n {
                    let k = lead + d - 1;
                    let (row, col) = (k / 7, k % 7);
                    let r = Rect::from_min_size(
                        pos2(
                            x0 + col as f32 * (cell.x + gap),
                            y + row as f32 * (cell.y + gap),
                        ),
                        cell,
                    );
                    let on = cur == Some(dates::Date::Day(view.0, view.1, d));
                    let label = d.to_string();
                    let resp = key(
                        ui,
                        cx,
                        r,
                        ("cal-day", d),
                        "",
                        KeyKind::Plain,
                        on,
                        Lead::None,
                        false,
                    );
                    let is_today = (view.0, view.1, d) == today;
                    let ty = r.center().y
                        + if on || resp.is_pointer_button_down_on() {
                            1.0
                        } else {
                            0.0
                        };
                    painter.text(
                        pos2(r.center().x, ty),
                        Align2::CENTER_CENTER,
                        &label,
                        cx.f(
                            12.0,
                            if on {
                                Weight::Semibold
                            } else {
                                Weight::Regular
                            },
                        ),
                        if on { c(p.accent) } else { c(p.ink) },
                    );
                    if is_today {
                        painter.circle_filled(
                            pos2(r.center().x, r.bottom() - 5.0),
                            1.6,
                            c(p.accent),
                        );
                    }
                    if resp.clicked() {
                        picked = Some(dates::iso(view.0, view.1, d));
                    }
                }
                y += 6.0 * (cell.y + gap) + 8.0;
                // Footer.
                let ly = cx.t("date-year");
                let yw = key_w(ui, cx, &ly, 12.0, false);
                let yo = Rect::from_min_size(pos2(x0, y), vec2(yw, 30.0));
                let year_on = cur == Some(dates::Date::Year(view.0));
                if key(
                    ui,
                    cx,
                    yo,
                    "cal-yearonly",
                    &ly,
                    KeyKind::Plain,
                    year_on,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    picked = Some(format!("{:04}", view.0));
                }
                let lm = cx.t("date-month-only");
                let mw = key_w(ui, cx, &lm, 12.0, false);
                let month_on = cur == Some(dates::Date::Month(view.0, view.1));
                if key(
                    ui,
                    cx,
                    Rect::from_min_size(pos2(yo.right() + 6.0, y), vec2(mw, 30.0)),
                    "cal-monthonly",
                    &lm,
                    KeyKind::Plain,
                    month_on,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    picked = Some(format!("{:04}-{:02}", view.0, view.1));
                }
                if !m.date.trim().is_empty() {
                    let lc = cx.t("date-clear");
                    let cw = key_w(ui, cx, &lc, 12.0, false);
                    if key(
                        ui,
                        cx,
                        Rect::from_min_size(pos2(x0 + grid_w - cw, y), vec2(cw, 30.0)),
                        "cal-clear",
                        &lc,
                        KeyKind::Plain,
                        false,
                        Lead::None,
                        false,
                    )
                    .clicked()
                    {
                        picked = Some(String::new());
                    }
                }
            })
            .response;
        if view != (vy, vm) {
            if view.0 != vy && self.cal_year.parse() != Ok(view.0) {
                self.cal_year = view.0.to_string();
            }
            self.cal_view = view;
        }
        if let Some(v) = picked {
            if let Some(m) = self.meta.as_mut() {
                m.date = v;
            }
            self.meta_msg = None;
            self.date_open = None;
        } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.date_open = None;
        } else if ui.input(|i| i.pointer.any_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
            && !area.rect.contains(pos)
            && !anchor.contains(pos)
        {
            self.date_open = None;
        }
    }

    /// The book-language list: a filter, then the tags it matches (each in
    /// its own language, tag on the right). A typed well-formed tag the list
    /// lacks can be used as it is.
    fn blang_menu(&mut self, ui: &mut egui::Ui, cx: &Ctx, anchor: Rect) {
        let p = cx.p;
        let Some(m) = self.meta.as_ref() else {
            self.blang_open = None;
            return;
        };
        let cur = m.language.trim().to_string();
        let typed = self.blang_filter.trim().to_string();
        let mut items: Vec<(String, String, &str)> = langtags::matching(&typed)
            .into_iter()
            .map(|b| (b.tag.to_string(), b.name.to_string(), b.tag))
            .collect();
        if langtags::find(&typed).is_none() && langtags::well_formed(&typed) {
            items.insert(
                0,
                (
                    typed.clone(),
                    cx.ta("blang-use", &[("tag", Arg::S(&typed))]),
                    "",
                ),
            );
        }
        let row_h = 28.0;
        let list_h = (items.len().max(1) as f32 * row_h).min(row_h * 11.0);
        let size = vec2(anchor.width().max(360.0), 6.0 + 30.0 + 6.0 + list_h + 6.0);
        let mut picked: Option<String> = None;
        let filter = &mut self.blang_filter;
        let area = egui::Area::new(ui.scope_id().with("blang-menu"))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .fixed_pos(pos2(anchor.left(), anchor.bottom() + 8.0))
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let painter = ui.painter().clone();
                painter.add(
                    egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(if p.dark { 140 } else { 50 }),
                    }
                    .as_shape(rect, 8),
                );
                draw::gradient_rect(&painter, rect, 8.0, c(p.body_top), c(p.body_bottom));
                painter.rect_stroke(rect, 8, Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
                // The filter.
                let fr =
                    Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(rect.width() - 12.0, 30.0));
                well(&painter, p, fr, 6.0, c(p.field));
                painter.rect_stroke(fr, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
                let room = clear_room(filter);
                let field = ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(Rect::from_center_size(
                            fr.center() - vec2(room / 2.0, 0.0),
                            vec2(fr.width() - 20.0 - room, 18.0),
                        ))
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    |ui| {
                        let r = ui.add(
                            egui::TextEdit::singleline(filter)
                                .id_salt("blang-filter")
                                .frame(egui::Frame::NONE)
                                .hint_text(cx.t("search-hint"))
                                .font(cx.f(12.0, Weight::Regular))
                                .text_color(c(p.ink))
                                .desired_width(fr.width() - 20.0 - room),
                        );
                        if !r.has_focus() && !r.lost_focus() {
                            r.request_focus();
                        }
                        // Enter takes the first match.
                        if r.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            && let Some((tag, _, _)) = items.first()
                        {
                            picked = Some(tag.clone());
                        }
                        r
                    },
                );
                if clear_key(ui, cx, fr, "blang-clear", filter) {
                    filter.clear();
                    field.inner.request_focus();
                }
                let lr = Rect::from_min_size(
                    pos2(rect.left() + 6.0, fr.bottom() + 6.0),
                    vec2(rect.width() - 12.0, list_h),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(lr), |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("blang-list")
                        .max_height(list_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // The list's height counts rows without gaps.
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            for (k, (tag, label, shown)) in items.iter().enumerate() {
                                let (rr, resp) = ui.allocate_exact_size(
                                    vec2(lr.width() - 10.0, row_h),
                                    Sense::click(),
                                );
                                let painter = ui.painter();
                                if resp.hovered() {
                                    painter.rect_filled(
                                        rr,
                                        4,
                                        Color32::from_white_alpha(if p.dark { 10 } else { 60 }),
                                    );
                                }
                                let on = tag.eq_ignore_ascii_case(&cur);
                                lamp(
                                    painter,
                                    pos2(rr.left() + 12.0, rr.center().y),
                                    6.0,
                                    if on { c(p.accent) } else { c(p.lamp_off) },
                                );
                                let tw = painter
                                    .text(
                                        pos2(rr.right() - 10.0, rr.center().y),
                                        Align2::RIGHT_CENTER,
                                        *shown,
                                        egui::FontId::monospace(11.0 * cx.scale),
                                        c(p.muted),
                                    )
                                    .width();
                                draw::text_clip(
                                    painter,
                                    pos2(rr.left() + 26.0, rr.center().y),
                                    label,
                                    cx.f(
                                        12.0,
                                        if k == 0 && shown.is_empty() {
                                            Weight::Medium
                                        } else {
                                            Weight::Regular
                                        },
                                    ),
                                    c(p.ink),
                                    rr.width() - 46.0 - tw,
                                );
                                if resp.clicked() {
                                    picked = Some(tag.clone());
                                }
                            }
                        });
                });
            })
            .response;
        if let Some(tag) = picked {
            if let Some(m) = self.meta.as_mut() {
                m.language = tag;
            }
            self.meta_msg = None;
            self.blang_open = None;
        } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.blang_open = None;
        } else if ui.input(|i| i.pointer.any_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
            && !area.rect.contains(pos)
            && !anchor.contains(pos)
        {
            self.blang_open = None;
        }
    }

    /// The unique identifier's choices: the book's identifiers, then a new
    /// one (from the ISBN when the form has a valid one, else random).
    fn uid_menu(&mut self, ui: &mut egui::Ui, cx: &Ctx, anchor: Rect) {
        let p = cx.p;
        let Some(m) = self.meta.as_ref() else {
            self.uid_open = None;
            return;
        };
        let mut items: Vec<(engine::UidChoice, String, bool)> = m
            .identifiers
            .iter()
            .map(|(v, scheme)| {
                let current = match &m.uid {
                    engine::UidChoice::Keep => *v == m.identifier,
                    engine::UidChoice::Existing(x) => x == v,
                    engine::UidChoice::New => false,
                };
                let label = match scheme {
                    Some(s) => format!("{v}  ·  {s}"),
                    None => v.clone(),
                };
                (engine::UidChoice::Existing(v.clone()), label, current)
            })
            .collect();
        let new_label = match engine::new_uid_preview(m) {
            Some(v) => format!("{}: {v}", cx.t("uid-new-isbn")),
            None => cx.t("uid-new-random"),
        };
        items.push((
            engine::UidChoice::New,
            new_label,
            m.uid == engine::UidChoice::New,
        ));
        let row_h = 28.0;
        let size = vec2(anchor.width().max(480.0), items.len() as f32 * row_h + 12.0);
        let mut picked = None;
        let area = egui::Area::new(ui.scope_id().with("uid-menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(anchor.right() - size.x, anchor.bottom() + 8.0))
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let painter = ui.painter();
                painter.add(
                    egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(if p.dark { 140 } else { 50 }),
                    }
                    .as_shape(rect, 8),
                );
                draw::gradient_rect(painter, rect, 8.0, c(p.body_top), c(p.body_bottom));
                painter.rect_stroke(rect, 8, Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
                for (k, (choice, label, on)) in items.iter().enumerate() {
                    let rr = Rect::from_min_size(
                        pos2(rect.left() + 6.0, rect.top() + 6.0 + k as f32 * row_h),
                        vec2(rect.width() - 12.0, row_h),
                    );
                    let resp = ui.interact(rr, ui.scope_id().with(("uid", k)), Sense::click());
                    if resp.hovered() {
                        painter.rect_filled(
                            rr,
                            4,
                            Color32::from_white_alpha(if p.dark { 10 } else { 60 }),
                        );
                    }
                    lamp(
                        painter,
                        pos2(rr.left() + 12.0, rr.center().y),
                        6.0,
                        if *on { c(p.accent) } else { c(p.lamp_off) },
                    );
                    let new = *choice == engine::UidChoice::New;
                    draw::text_clip(
                        painter,
                        pos2(rr.left() + 26.0, rr.center().y),
                        label,
                        if new {
                            cx.f(12.0, Weight::Medium)
                        } else {
                            egui::FontId::monospace(11.0 * cx.scale)
                        },
                        c(p.ink),
                        rr.width() - 34.0,
                    );
                    if resp.clicked() {
                        picked = Some(choice.clone());
                    }
                }
            })
            .response;
        if let Some(choice) = picked {
            if let Some(m) = self.meta.as_mut() {
                m.uid = choice;
            }
            self.meta_msg = None;
            self.uid_open = None;
        } else if ui.input(|i| i.pointer.any_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
            && !area.rect.contains(pos)
            && !anchor.contains(pos)
        {
            self.uid_open = None;
        }
    }

    /// Settings scroll: they outgrow the window as modes add their own.
    fn settings_screen(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(main)
                .id_salt("settings-scroll"),
            |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let r = Rect::from_min_size(ui.max_rect().min, main.size());
                        let bottom = self.settings_body(ui, cx, r);
                        ui.allocate_rect(
                            Rect::from_min_max(r.min, pos2(r.right(), bottom)),
                            Sense::hover(),
                        );
                    });
            },
        );
    }

    /// Lays the settings out from `main`'s top; returns the bottom edge.
    fn settings_body(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) -> f32 {
        let p = cx.p;
        let painter = ui.painter().clone();
        let title = painter.text(
            pos2(main.left(), main.top() + 15.0),
            Align2::LEFT_CENTER,
            cx.t("settings"),
            cx.f(15.0, Weight::Semibold),
            c(p.ink),
        );
        // About: the program, its license, its parts, support.
        let la = cx.t("about");
        let aw = key_w(ui, cx, &la, 14.0, false);
        if key(
            ui,
            cx,
            Rect::from_min_size(pos2(title.right() + 20.0, main.top()), vec2(aw, 30.0)),
            "about",
            &la,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            self.about = Some(0);
        }
        // Report a problem: a note and what the app noticed, for GitHub.
        let lp = cx.t("rp-title");
        let pw = key_w(ui, cx, &lp, 14.0, false);
        if key(
            ui,
            cx,
            Rect::from_min_size(
                pos2(title.right() + 20.0 + aw + 10.0, main.top()),
                vec2(pw, 30.0),
            ),
            "report",
            &lp,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            self.report = Some(ReportState::default());
        }
        let lrd = cx.t("restore-defaults");
        let rw = key_w(ui, cx, &lrd, 14.0, false);
        let rr = Rect::from_min_size(pos2(main.right() - rw, main.top()), vec2(rw, 30.0));
        if key(
            ui,
            cx,
            rr,
            "restore",
            &lrd,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            self.s = Prefs::default();
        }
        // The hint only where it fits between the keys (a narrow window or a
        // long language leaves it out).
        let hint = cx.t("apply-at-once");
        let report_right = title.right() + 20.0 + aw + 10.0 + pw;
        if draw::text_width(ui, &hint, cx.f(11.0, Weight::Regular)) + 24.0
            <= rr.left() - report_right
        {
            painter.text(
                pos2(rr.left() - 12.0, rr.center().y),
                Align2::RIGHT_CENTER,
                hint,
                cx.f(11.0, Weight::Regular),
                c(p.muted),
            );
        }

        let top = main.top() + 30.0 + 16.0;
        let colw = (main.width() - 16.0) / 2.0;
        let lx = main.left();
        let rx = main.left() + colw + 16.0;
        let row = 30.0;
        let g = 12.0;
        let lab = [
            "s-theme",
            "s-text-size",
            "s-language",
            "s-check",
            "s-channel",
            "s-cores",
            "s-save-to",
            "s-folder",
            "s-file-name",
            "f-isbn",
            "s-ascii",
            "s-target",
            "s-image-format",
            "s-book-styles",
            "s-quality",
            "s-on-save",
            "s-open-library",
            "s-google-books",
            "s-api-key",
            "s-profile",
        ]
        .iter()
        .map(|k| caps_w(ui, cx, &cx.t(k)))
        .fold(84.0f32, f32::max);

        let section = |ui: &mut egui::Ui, x: f32, y: f32, rows: usize, extra: f32, id: &str| {
            let h = 16.0 + 18.0 + 12.0 + rows as f32 * (row + g) - g + extra + 16.0;
            let r = Rect::from_min_size(pos2(x, y), vec2(colw, h));
            panel(ui.painter(), p, r);
            ui.painter().text(
                pos2(x + 16.0, y + 16.0 + 6.0),
                Align2::LEFT_CENTER,
                cx.t(id),
                cx.f(12.0, Weight::Semibold),
                c(p.ink),
            );
            r
        };
        let row_y = |sec: Rect, i: usize| sec.top() + 16.0 + 18.0 + 12.0 + i as f32 * (row + g);
        // Text keeps the panel's 16 px inset; a row of keys may use all but 8.
        let lmax = lx + colw - 16.0;
        let lseg = lx + colw - 8.0;
        let rseg = rx + colw - 8.0;
        let note_painter = ui.painter().clone();
        let note = |text: String, width: f32| {
            note_painter.layout_job(egui::text::LayoutJob::simple(
                text,
                cx.f(11.0, Weight::Regular),
                c(p.muted),
                width,
            ))
        };

        #[allow(clippy::too_many_arguments)]
        fn seg(
            ui: &mut egui::Ui,
            cx: &Ctx,
            x: f32,
            y: f32,
            max_x: f32,
            id: &str,
            opts: &[String],
            val: &mut usize,
        ) {
            let mut xx = x;
            let mut yy = y;
            let (pad, per) = seg_fit(ui, cx, x, max_x, opts);
            for (i, o) in opts.iter().enumerate() {
                let w = key_w(ui, cx, o, pad, true) + 14.0;
                if i > 0 && i % per == 0 {
                    xx = x;
                    yy += SEG_LINE;
                }
                let r = Rect::from_min_size(pos2(xx, yy), vec2(w, 30.0));
                let on = *val == i;
                let lead = Lead::Lamp(Some(if on { c(cx.p.accent) } else { c(cx.p.lamp_off) }));
                if key(ui, cx, r, (id, i), o, KeyKind::Plain, on, lead, false).clicked() {
                    *val = i;
                }
                xx += w + 6.0;
            }
            if yy > y && std::env::var_os("SPIKE_FIT").is_some() {
                eprintln!("fit: {id} wraps ({})", cx.i.code);
            }
        }
        fn switch(
            ui: &mut egui::Ui,
            cx: &Ctx,
            x: f32,
            y: f32,
            id: &str,
            label: &str,
            on: &mut bool,
        ) {
            let p = cx.p;
            let r = Rect::from_min_size(pos2(x, y), vec2(54.0, 30.0));
            let resp = ui.interact(r, ui.scope_id().with(id), Sense::click());
            if resp.clicked() {
                *on = !*on;
            }
            let painter = ui.painter();
            well(painter, p, r, 6.0, c(p.well));
            painter.rect_stroke(r, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
            let kx = if *on {
                r.right() - 3.0 - 26.0
            } else {
                r.left() + 3.0
            };
            let mut kr = Rect::from_min_size(pos2(kx, r.top() + 3.0), vec2(26.0, 22.0));
            if resp.is_pointer_button_down_on() {
                kr = kr.translate(vec2(0.0, 1.0));
            }
            painter.add(
                egui::epaint::Shadow {
                    offset: [0, 2],
                    blur: 3,
                    spread: 0,
                    color: Color32::from_black_alpha(p.shadow_alpha),
                }
                .as_shape(kr, 4),
            );
            draw::gradient_rect(painter, kr, 4.0, c(p.key_top), c(p.key_bottom));
            painter.rect_stroke(kr, 4, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
            lamp(
                painter,
                kr.center(),
                6.0,
                if *on { c(p.accent) } else { c(p.lamp_off) },
            );
            painter.text(
                pos2(r.right() + 10.0, r.center().y),
                Align2::LEFT_CENTER,
                label,
                cx.f(12.0, Weight::Regular),
                c(p.ink),
            );
        }

        // Left column.
        let ix_l = lx + 16.0 + lab + 16.0;
        let themes = [
            "theme-system",
            "theme-light",
            "theme-dark",
            "theme-rosegold",
            "theme-gold",
        ]
        .map(|k| cx.t(k));
        // Rows under a wrapped theme row move down by the extra lines.
        let tdy = (seg_lines(ui, cx, ix_l, lseg, &themes) - 1) as f32 * SEG_LINE;
        let a = section(ui, lx, top, 3, tdy, "sec-appearance");
        caps(
            ui,
            cx,
            pos2(lx + 16.0, row_y(a, 0) + 15.0),
            &cx.t("s-theme"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix_l,
            row_y(a, 0),
            lseg,
            "theme",
            &themes,
            &mut self.s.theme,
        );
        caps(
            ui,
            cx,
            pos2(lx + 16.0, row_y(a, 1) + tdy + 15.0),
            &cx.t("s-text-size"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix_l,
            row_y(a, 1) + tdy,
            lseg,
            "size",
            &["size-small", "size-normal", "size-large"].map(|k| cx.t(k)),
            &mut self.s.size,
        );
        caps(
            ui,
            cx,
            pos2(lx + 16.0, row_y(a, 2) + tdy + 15.0),
            &cx.t("s-language"),
            Align2::LEFT_CENTER,
        );
        let cur = if self.s.language.is_empty() {
            system_lang_label(cx)
        } else {
            i18n::name_of(&self.s.language).to_string()
        };
        let lr = Rect::from_min_size(pos2(ix_l, row_y(a, 2) + tdy), vec2(220.0, 30.0));
        if key(
            ui,
            cx,
            lr,
            "lang",
            &cur,
            KeyKind::Plain,
            self.lang_open,
            Lead::None,
            true,
        )
        .clicked()
        {
            self.lang_open = !self.lang_open;
        }
        let dy = if self.lang_open { 2.0 } else { 0.0 };
        ui.painter().text(
            pos2(lr.right() - 16.0, lr.center().y + dy),
            Align2::CENTER_CENTER,
            "▾",
            cx.f(12.0, Weight::Regular),
            c(p.muted),
        );

        let u = if install::from_store() {
            // The Store updates the app: one line instead of the choices.
            let store = note(cx.t("upd-store"), lmax - lx - 16.0);
            let u = section(
                ui,
                lx,
                a.bottom() + 16.0,
                0,
                g + store.size().y,
                "sec-updates",
            );
            painter.galley(pos2(lx + 16.0, row_y(u, 0)), store, c(p.muted));
            u
        } else {
            let upd = ["upd-launch", "upd-daily", "upd-weekly", "upd-never"].map(|k| cx.t(k));
            let upd_lines = seg_lines(ui, cx, ix_l, lseg, &upd);
            let chs = ["upd-ch-build", "upd-ch-stable", "upd-ch-beta"].map(|k| cx.t(k));
            let ch_lines = seg_lines(ui, cx, ix_l, lseg, &chs);
            let upd_note = note(cx.t("upd-note"), lmax - ix_l);
            let wraps = (upd_lines - 1 + ch_lines - 1) as f32 * SEG_LINE;
            let upd_extra = wraps + 8.0 + upd_note.size().y;
            let u = section(ui, lx, a.bottom() + 16.0, 3, upd_extra, "sec-updates");
            caps(
                ui,
                cx,
                pos2(lx + 16.0, row_y(u, 0) + 15.0),
                &cx.t("s-check"),
                Align2::LEFT_CENTER,
            );
            seg(
                ui,
                cx,
                ix_l,
                row_y(u, 0),
                lseg,
                "upd",
                &upd,
                &mut self.s.updates,
            );
            let y1 = row_y(u, 1) + (upd_lines - 1) as f32 * SEG_LINE;
            caps(
                ui,
                cx,
                pos2(lx + 16.0, y1 + 15.0),
                &cx.t("s-channel"),
                Align2::LEFT_CENTER,
            );
            seg(ui, cx, ix_l, y1, lseg, "upd-ch", &chs, &mut self.s.channel);
            let y2 = row_y(u, 2) + wraps;
            self.upd_settings_row(ui, cx, ix_l, y2, lmax);
            painter.galley(pos2(ix_l, y2 + row + 8.0), upd_note, c(p.muted));
            u
        };

        let cores_note = note(cx.t("cores-note"), lmax - ix_l);
        let pr = section(
            ui,
            lx,
            u.bottom() + 16.0,
            1,
            20.0 + cores_note.size().y,
            "sec-processing",
        );
        caps(
            ui,
            cx,
            pos2(lx + 16.0, row_y(pr, 0) + 15.0),
            &cx.t("s-cores"),
            Align2::LEFT_CENTER,
        );
        lcd(
            &painter,
            cx,
            Rect::from_min_size(pos2(ix_l, row_y(pr, 0)), vec2(40.0, 30.0)),
            &self.s.cores.to_string(),
            18.0,
        );
        // SPIKE_CORES_MAX=<n>: draw as on a machine with n cores (measurement).
        let max = std::env::var("SPIKE_CORES_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| {
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(8)
            })
            .max(2);
        let track = Rect::from_min_max(
            pos2(ix_l + 58.0, row_y(pr, 0) + 11.0),
            pos2(pr.right() - 22.0, row_y(pr, 0) + 19.0),
        );
        let tresp = ui.interact(
            track.expand2(vec2(6.0, 12.0)),
            ui.scope_id().with("cores"),
            Sense::click_and_drag(),
        );
        if (tresp.dragged() || tresp.clicked())
            && let Some(pos) = tresp.interact_pointer_pos()
        {
            let k = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
            self.s.cores = 1 + (k * (max - 1) as f32).round() as usize;
        }
        well(&painter, p, track, 4.0, c(p.well));
        // Numbers only as dense as they stay readable (1, then every `step`th,
        // and the last); a notch for every core while notches have room.
        let font = cx.f(10.0, Weight::Regular);
        let label_w = draw::text_width(ui, &max.to_string(), font.clone()) + 10.0;
        let step = core_label_step(max, track.width(), label_w);
        let px = |n: usize| track.left() + track.width() * (n - 1) as f32 / (max - 1) as f32;
        let per_core = track.width() / (max - 1) as f32;
        for n in 1..=max {
            let labelled = n == 1
                || n == max
                || (n % step == 0
                    && (n - 1) as f32 * per_core >= label_w
                    && (max - n) as f32 * per_core >= label_w);
            if labelled {
                painter.text(
                    pos2(px(n), track.bottom() + 14.0),
                    Align2::CENTER_CENTER,
                    n.to_string(),
                    font.clone(),
                    c(p.muted),
                );
            } else if per_core >= 5.0 {
                painter.line_segment(
                    [
                        pos2(px(n), track.bottom() + 5.0),
                        pos2(px(n), track.bottom() + 8.0),
                    ],
                    Stroke::new(1.0, c(p.lamp_off)),
                );
            }
        }
        let k = (self.s.cores - 1) as f32 / (max - 1) as f32;
        let thumb = Rect::from_center_size(
            pos2(track.left() + track.width() * k, track.center().y),
            vec2(12.0, 24.0),
        );
        painter.add(
            egui::epaint::Shadow {
                offset: [0, 2],
                blur: 4,
                spread: 0,
                color: Color32::from_black_alpha(p.shadow_alpha),
            }
            .as_shape(thumb, 3),
        );
        painter.rect_filled(thumb.translate(vec2(0.0, 2.0)), 3, c(p.accent_skirt2));
        draw::gradient_rect(&painter, thumb, 3.0, c(p.accent_top), c(p.accent_bottom));
        painter.rect_stroke(
            thumb,
            3,
            Stroke::new(1.0, c(p.accent_edge)),
            StrokeKind::Inside,
        );
        painter.galley(
            pos2(ix_l, row_y(pr, 0) + row + 20.0),
            cores_note,
            c(p.muted),
        );

        // Output: where new books go, and what they are called.
        let names = ["name-keep", "name-title-author", "name-author-title"].map(|k| cx.t(k));
        let ndy = (seg_lines(ui, cx, ix_l, lseg, &names) - 1) as f32 * SEG_LINE;
        // The ISBN belongs to a name made of metadata.
        let isbn_row = usize::from(self.s.name_by > 0);
        let sample = self.s.naming().stem_of(
            std::path::Path::new("Père Goriot.epub"),
            "Père Goriot",
            "Honoré de Balzac",
            "9782070409341",
        );
        let name_note = note(
            cx.ta(
                "name-example",
                &[("file", Arg::S(&format!("{sample}_v3.3.epub")))],
            ),
            lmax - ix_l,
        );
        let o = section(
            ui,
            lx,
            pr.bottom() + 16.0,
            4 + isbn_row,
            ndy + 8.0 + name_note.size().y,
            "sec-output",
        );
        caps(
            ui,
            cx,
            pos2(lx + 16.0, row_y(o, 2) + 15.0),
            &cx.t("s-file-name"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix_l,
            row_y(o, 2),
            lseg,
            "name-by",
            &names,
            &mut self.s.name_by,
        );
        if isbn_row == 1 {
            let y = row_y(o, 3) + ndy;
            caps(
                ui,
                cx,
                pos2(lx + 16.0, y + 15.0),
                &cx.t("f-isbn"),
                Align2::LEFT_CENTER,
            );
            let l = cx.t("name-isbn");
            switch(ui, cx, ix_l, y, "name-isbn", &l, &mut self.s.name_isbn);
        }
        let y = row_y(o, 3 + isbn_row) + ndy;
        caps(
            ui,
            cx,
            pos2(lx + 16.0, y + 15.0),
            &cx.t("s-ascii"),
            Align2::LEFT_CENTER,
        );
        switch(
            ui,
            cx,
            ix_l,
            y,
            "name-ascii",
            "Işık → Isik",
            &mut self.s.name_ascii,
        );
        painter.galley(pos2(ix_l, y + row + 8.0), name_note, c(p.muted));
        caps(
            ui,
            cx,
            pos2(lx + 16.0, row_y(o, 0) + 15.0),
            &cx.t("s-save-to"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix_l,
            row_y(o, 0),
            lseg,
            "save",
            &["save-next", "save-folder"].map(|k| cx.t(k)),
            &mut self.s.save_to,
        );
        caps(
            ui,
            cx,
            pos2(lx + 16.0, row_y(o, 1) + 15.0),
            &cx.t("s-folder"),
            Align2::LEFT_CENTER,
        );
        let lch = cx.t("choose");
        let cw = key_w(ui, cx, &lch, 14.0, false);
        let fr = Rect::from_min_max(
            pos2(ix_l, row_y(o, 1)),
            pos2(o.right() - 16.0 - cw - 8.0, row_y(o, 1) + row),
        );
        well(&painter, p, fr, 6.0, c(p.well));
        painter.text(
            pos2(fr.left() + 10.0, fr.center().y),
            Align2::LEFT_CENTER,
            if self.s.out_dir.is_empty() {
                cx.t("folder-none")
            } else {
                tilde(std::path::Path::new(&self.s.out_dir))
            },
            cx.f(12.0, Weight::Regular),
            if self.s.save_to == 1 && !self.s.out_dir.is_empty() {
                c(p.ink)
            } else {
                c(p.muted)
            },
        );
        if key(
            ui,
            cx,
            Rect::from_min_size(pos2(o.right() - 16.0 - cw, row_y(o, 1)), vec2(cw, row)),
            "choose2",
            &lch,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
            && let Some(dir) = rfd::FileDialog::new().pick_folder()
        {
            self.s.out_dir = dir.display().to_string();
            self.s.save_to = 1;
        }

        // Right column.
        let ix = rx + 16.0 + lab + 16.0;
        let rmax = rx + colw - 16.0;
        let prof = PROFILE_KEYS.map(|k| cx.t(k));
        let prof_lines = seg_lines(ui, cx, ix, rseg, &prof);
        let prof_note = note(cx.t("profile-note"), rmax - ix);
        let vs = section(
            ui,
            rx,
            top,
            1,
            (prof_lines - 1) as f32 * SEG_LINE + 8.0 + prof_note.size().y,
            "sec-validation",
        );
        caps(
            ui,
            cx,
            pos2(rx + 16.0, row_y(vs, 0) + 15.0),
            &cx.t("s-profile"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix,
            row_y(vs, 0),
            rseg,
            "profile",
            &prof,
            &mut self.s.profile,
        );
        painter.galley(
            pos2(
                ix,
                row_y(vs, 0) + row + 8.0 + (prof_lines - 1) as f32 * SEG_LINE,
            ),
            prof_note,
            c(p.muted),
        );

        let msave = ["msave-keep", "msave-over"].map(|k| cx.t(k));
        // Rows under a wrapped row move down by the extra lines.
        let mdy = (seg_lines(ui, cx, ix, rseg, &msave) - 1) as f32 * SEG_LINE;
        let mrows = if GOOGLE_BOOKS { 4 } else { 2 };
        let mtd = section(ui, rx, vs.bottom() + 16.0, mrows, mdy, "sec-metadata");
        caps(
            ui,
            cx,
            pos2(rx + 16.0, row_y(mtd, 0) + 15.0),
            &cx.t("s-on-save"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix,
            row_y(mtd, 0),
            rseg,
            "msave",
            &msave,
            &mut self.s.meta_save,
        );
        caps(
            ui,
            cx,
            pos2(rx + 16.0, row_y(mtd, 1) + mdy + 15.0),
            &cx.t("s-open-library"),
            Align2::LEFT_CENTER,
        );
        switch(
            ui,
            cx,
            ix,
            row_y(mtd, 1) + mdy,
            "ol",
            &cx.t("look-up"),
            &mut self.s.open_library,
        );
        if GOOGLE_BOOKS {
            caps(
                ui,
                cx,
                pos2(rx + 16.0, row_y(mtd, 2) + mdy + 15.0),
                &cx.t("s-google-books"),
                Align2::LEFT_CENTER,
            );
            switch(
                ui,
                cx,
                ix,
                row_y(mtd, 2) + mdy,
                "gb",
                &cx.t("look-up"),
                &mut self.s.google_books,
            );
            caps(
                ui,
                cx,
                pos2(rx + 16.0, row_y(mtd, 3) + mdy + 15.0),
                &cx.t("s-api-key"),
                Align2::LEFT_CENTER,
            );
            let kr = Rect::from_min_max(
                pos2(ix, row_y(mtd, 3) + mdy),
                pos2(mtd.right() - 16.0, row_y(mtd, 3) + mdy + row),
            );
            well(&painter, p, kr, 6.0, c(p.field));
            painter.rect_stroke(kr, 6, Stroke::new(1.0, c(p.key_edge)), StrokeKind::Inside);
            let b = egui::UiBuilder::new()
                .max_rect(Rect::from_center_size(
                    kr.center(),
                    vec2(kr.width() - 20.0, 18.0),
                ))
                .id_salt("apikey")
                .layout(egui::Layout::left_to_right(egui::Align::Center));
            ui.scope_builder(b, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.api_key)
                        .password(true)
                        .frame(egui::Frame::NONE)
                        .hint_text(cx.t("api-key-hint"))
                        .font(cx.f(12.0, Weight::Regular))
                        .text_color(c(p.ink))
                        .desired_width(kr.width() - 20.0),
                );
            });
        }

        // Repair: how it writes, like Metadata's, set apart from it.
        let rpr = section(ui, rx, mtd.bottom() + 16.0, 1, mdy, "mode-repair");
        caps(
            ui,
            cx,
            pos2(rx + 16.0, row_y(rpr, 0) + 15.0),
            &cx.t("s-on-save"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix,
            row_y(rpr, 0),
            rseg,
            "rsave",
            &msave,
            &mut self.s.repair_save,
        );

        // Optimize: the target, the images, their quality (only when they are
        // converted) and how it writes.
        let v34 = self.s.target == 1;
        // Under 3.3 the third key is JPEG (stored as 4); under 3.4 the third
        // and fourth are JPEG XL and AVIF.
        let mut img_opts = vec![cx.t("img-keep"), "WebP".to_string()];
        if v34 {
            img_opts.push("JPEG XL".to_string());
            img_opts.push("AVIF".to_string());
            if self.s.images == 4 {
                self.s.images = 1; // back to JPEG is offered under 3.3
            }
        } else {
            img_opts.push("JPEG".to_string());
            if matches!(self.s.images, 2 | 3) {
                self.s.images = 1; // JPEG XL and AVIF are EPUB 3.4's
            }
        }
        let idy = (seg_lines(ui, cx, ix, rseg, &img_opts) - 1) as f32 * SEG_LINE;
        let converting = self.s.images != 0;
        let qualities = [70u8, 80, 90, 100];
        let q_opts = qualities.map(|q| q.to_string());
        let note_34 = v34.then(|| note(cx.t("opt-34-note"), rx + colw - 16.0 - ix));
        let note_jpeg =
            (self.s.images == 4).then(|| note(cx.t("img-jpeg-note"), rx + colw - 16.0 - ix));
        let font_opts = [cx.t("img-keep"), cx.t("fonts-cut")];
        let fdy = (seg_lines(ui, cx, ix, rseg, &font_opts) - 1) as f32 * SEG_LINE;
        let note_fonts =
            (self.s.fonts == 1).then(|| note(cx.t("fonts-cut-note"), rx + colw - 16.0 - ix));
        // Compression, for a conversion to a new format (JPEG has none).
        let compressing = converting && self.s.images != 4;
        let comp_opts = [cx.t("comp-balanced"), cx.t("comp-smallest")];
        let cdy = if compressing {
            (seg_lines(ui, cx, ix, rseg, &comp_opts) - 1) as f32 * SEG_LINE
        } else {
            0.0
        };
        let note_comp = (compressing && self.s.compression == 1)
            .then(|| note(cx.t("comp-smallest-note"), rx + colw - 16.0 - ix));
        let opt_rows = 4 + usize::from(converting) + usize::from(compressing);
        let opt_extra = mdy
            + idy
            + fdy
            + cdy
            + note_comp.as_ref().map_or(0.0, |g| g.size().y + 8.0)
            + note_34.as_ref().map_or(0.0, |g| g.size().y + 8.0)
            + note_jpeg.as_ref().map_or(0.0, |g| g.size().y + 8.0)
            + note_fonts.as_ref().map_or(0.0, |g| g.size().y + 8.0);
        let opt = section(
            ui,
            rx,
            rpr.bottom() + 16.0,
            opt_rows,
            opt_extra,
            "mode-optimize",
        );
        let mut oy = row_y(opt, 0);
        caps(
            ui,
            cx,
            pos2(rx + 16.0, oy + 15.0),
            &cx.t("s-target"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix,
            oy,
            rseg,
            "target",
            &["EPUB 3.3".to_string(), "EPUB 3.4".to_string()],
            &mut self.s.target,
        );
        if let Some(g) = note_34 {
            let h = g.size().y;
            painter.galley(pos2(ix, oy + row + 6.0), g, c(p.muted));
            oy += h + 8.0;
        }
        oy += row + 12.0;
        caps(
            ui,
            cx,
            pos2(rx + 16.0, oy + 15.0),
            &cx.t("s-image-format"),
            Align2::LEFT_CENTER,
        );
        let mut ii = if self.s.images == 4 { 2 } else { self.s.images };
        seg(ui, cx, ix, oy, rseg, "imgfmt", &img_opts, &mut ii);
        self.s.images = if !v34 && ii == 2 { 4 } else { ii };
        if let Some(g) = note_jpeg {
            let h = g.size().y;
            painter.galley(pos2(ix, oy + row + idy + 6.0), g, c(p.muted));
            oy += h + 8.0;
        }
        oy += row + 12.0 + idy;
        if converting {
            caps(
                ui,
                cx,
                pos2(rx + 16.0, oy + 15.0),
                &cx.t("s-quality"),
                Align2::LEFT_CENTER,
            );
            let mut qi = qualities
                .iter()
                .position(|q| *q >= self.s.quality)
                .unwrap_or(1);
            seg(ui, cx, ix, oy, rseg, "quality", &q_opts, &mut qi);
            self.s.quality = qualities[qi];
            oy += row + 12.0;
        }
        if compressing {
            caps(
                ui,
                cx,
                pos2(rx + 16.0, oy + 15.0),
                &cx.t("s-compression"),
                Align2::LEFT_CENTER,
            );
            seg(
                ui,
                cx,
                ix,
                oy,
                rseg,
                "compression",
                &comp_opts,
                &mut self.s.compression,
            );
            if let Some(g) = note_comp {
                let h = g.size().y;
                painter.galley(pos2(ix, oy + row + cdy + 6.0), g, c(p.muted));
                oy += h + 8.0;
            }
            oy += row + 12.0 + cdy;
        }
        caps(
            ui,
            cx,
            pos2(rx + 16.0, oy + 15.0),
            &cx.t("s-fonts"),
            Align2::LEFT_CENTER,
        );
        seg(ui, cx, ix, oy, rseg, "fonts", &font_opts, &mut self.s.fonts);
        if let Some(g) = note_fonts {
            let h = g.size().y;
            painter.galley(pos2(ix, oy + row + fdy + 6.0), g, c(p.muted));
            oy += h + 8.0;
        }
        oy += row + 12.0 + fdy;
        caps(
            ui,
            cx,
            pos2(rx + 16.0, oy + 15.0),
            &cx.t("s-on-save"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix,
            oy,
            rseg,
            "osave",
            &msave,
            &mut self.s.optimize_save,
        );

        // eReader: the target (Kobo for now), the book's styles and its images.
        let kobo_styles = [cx.t("kobo-styles-kept"), cx.t("kobo-styles-kepubify")];
        let kobo_imgs = [cx.t("img-keep"), "WebP".to_string(), "JPEG".to_string()];
        let kobo_note = match self.s.kobo_images {
            1 => Some(note(cx.t("kobo-webp-note"), rx + colw - 16.0 - ix)),
            2 => Some(note(cx.t("img-jpeg-note"), rx + colw - 16.0 - ix)),
            _ => None,
        };
        let ere_extra = kobo_note.as_ref().map_or(0.0, |g| g.size().y + 8.0);
        let ers = section(ui, rx, opt.bottom() + 16.0, 3, ere_extra, "mode-ereader");
        caps(
            ui,
            cx,
            pos2(rx + 16.0, row_y(ers, 0) + 15.0),
            &cx.t("s-target"),
            Align2::LEFT_CENTER,
        );
        let mut kobo = 0usize;
        seg(
            ui,
            cx,
            ix,
            row_y(ers, 0),
            rseg,
            "ere-target",
            &["Kobo".to_string()],
            &mut kobo,
        );
        caps(
            ui,
            cx,
            pos2(rx + 16.0, row_y(ers, 1) + 15.0),
            &cx.t("s-book-styles"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix,
            row_y(ers, 1),
            rseg,
            "kobo-styles",
            &kobo_styles,
            &mut self.s.kobo_styles,
        );
        caps(
            ui,
            cx,
            pos2(rx + 16.0, row_y(ers, 2) + 15.0),
            &cx.t("s-image-format"),
            Align2::LEFT_CENTER,
        );
        seg(
            ui,
            cx,
            ix,
            row_y(ers, 2),
            rseg,
            "kobo-img",
            &kobo_imgs,
            &mut self.s.kobo_images,
        );
        if let Some(g) = kobo_note {
            painter.galley(pos2(ix, row_y(ers, 2) + row + 8.0), g, c(p.muted));
        }

        if self.lang_open {
            self.lang_menu(ui, cx, lr);
        }
        o.bottom().max(ers.bottom()) + 8.0
    }

    /// The language list under the Language key: System first, then the 20.
    fn lang_menu(&mut self, ui: &mut egui::Ui, cx: &Ctx, anchor: Rect) {
        let p = cx.p;
        let mut items: Vec<(String, String)> = vec![(String::new(), system_lang_label(cx))];
        items.extend(
            i18n::LANGS
                .iter()
                .map(|l| (l.code.to_string(), l.name.to_string())),
        );
        let row_h = 26.0;
        // As many columns as the window's height needs, each as wide as the
        // longest name; kept inside the window.
        let screen = ui.ctx().content_rect();
        let room = (screen.bottom() - anchor.bottom() - 8.0 - 12.0 - 12.0).max(row_h * 4.0);
        let per_col = ((room / row_h).floor() as usize).max(1);
        let cols = items.len().div_ceil(per_col);
        let rows = items.len().div_ceil(cols);
        let name_w = items
            .iter()
            .map(|(_, n)| draw::text_width(ui, n, cx.f(12.0, Weight::Semibold)))
            .fold(0.0, f32::max);
        let col_w = anchor.width().max(name_w + 26.0 + 16.0);
        let size = vec2(col_w * cols as f32 + 12.0, rows as f32 * row_h + 12.0);
        let left = anchor
            .left()
            .min(screen.right() - 12.0 - size.x)
            .max(screen.left() + 12.0);
        let mut picked = None;
        let area = egui::Area::new(ui.scope_id().with("lang-menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos2(left, anchor.bottom() + 8.0))
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let painter = ui.painter();
                painter.add(
                    egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(if p.dark { 140 } else { 50 }),
                    }
                    .as_shape(rect, 8),
                );
                draw::gradient_rect(painter, rect, 8.0, c(p.body_top), c(p.body_bottom));
                painter.rect_stroke(rect, 8, Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
                for (k, (code, name)) in items.iter().enumerate() {
                    let (col, row) = (k / rows, k % rows);
                    let rr = Rect::from_min_size(
                        pos2(
                            rect.left() + 6.0 + col as f32 * col_w,
                            rect.top() + 6.0 + row as f32 * row_h,
                        ),
                        vec2(col_w, row_h),
                    );
                    let resp = ui.interact(rr, ui.scope_id().with(("lang", k)), Sense::click());
                    let on = &self.s.language == code;
                    if resp.hovered() {
                        painter.rect_filled(
                            rr,
                            4,
                            Color32::from_white_alpha(if p.dark { 10 } else { 60 }),
                        );
                    }
                    lamp(
                        painter,
                        pos2(rr.left() + 12.0, rr.center().y),
                        6.0,
                        if on { c(p.accent) } else { c(p.lamp_off) },
                    );
                    painter.text(
                        pos2(rr.left() + 26.0, rr.center().y),
                        Align2::LEFT_CENTER,
                        name,
                        cx.f(
                            12.0,
                            if on {
                                Weight::Semibold
                            } else {
                                Weight::Regular
                            },
                        ),
                        c(p.ink),
                    );
                    if resp.clicked() {
                        picked = Some(code.clone());
                    }
                }
            })
            .response;
        if let Some(code) = picked {
            self.s.language = code;
            self.lang_open = false;
        } else if ui.input(|i| i.pointer.any_pressed())
            && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
            && !area.rect.contains(pos)
            && !anchor.contains(pos)
        {
            self.lang_open = false;
        }
    }
}

/// The window's icon (the taskbar on Windows and Linux; macOS takes the
/// bundle's AppIcon.icns). Drawn from assets/logo.svg; see assets/README.md.
/// One book's findings: each kind on a line, opening (click) to list its
/// places; virtualised, as a book can carry thousands. Returns the kind
/// clicked.
/// Organize's preview: each move as author folder, file and where the book
/// is now (relative to the library).
fn org_table(
    ui: &mut egui::Ui,
    cx: &Ctx,
    area: Rect,
    plan: &batch::OrgPlan,
    library: Option<&std::path::Path>,
) {
    let p = cx.p;
    let painter = ui.painter().clone();
    panel(&painter, p, area);
    let rel = |path: &std::path::Path| -> String {
        let r = library
            .and_then(|l| path.strip_prefix(l).ok())
            .unwrap_or(path);
        let s = r.display().to_string();
        if s.is_empty() { "–".into() } else { s }
    };
    let w = area.width() - 28.0;
    let x0 = area.left() + 14.0;
    let cols = [
        (x0, w * 0.3),
        (x0 + w * 0.3, w * 0.4),
        (x0 + w * 0.7, w * 0.3),
    ];
    let hy = area.top() + 18.0;
    for (k, head) in ["col-folder", "col-file", "col-now-in"].iter().enumerate() {
        caps(
            ui,
            cx,
            pos2(cols[k].0, hy),
            &cx.t(head),
            Align2::LEFT_CENTER,
        );
    }
    let body = Rect::from_min_max(
        pos2(area.left() + 1.0, area.top() + 36.0),
        pos2(area.right() - 1.0, area.bottom() - 1.0),
    );
    let row_h = 26.0;
    let f = cx.f(12.0, Weight::Regular);
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(body).id_salt("org-table"),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, row_h, plan.moves.len(), |ui, range| {
                    for k in range {
                        let m = &plan.moves[k];
                        let (rr, _) =
                            ui.allocate_exact_size(vec2(body.width(), row_h), Sense::hover());
                        let painter = ui.painter();
                        painter.hline(rr.x_range(), rr.top() + 0.5, Stroke::new(1.0, c(p.line)));
                        let cy = rr.center().y;
                        let folder =
                            m.to.parent()
                                .and_then(|d| d.file_name())
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                        let file =
                            m.to.file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                        let now = m.from.parent().map(rel).unwrap_or_default();
                        for (j, (text, col)) in
                            [(folder, c(p.ink)), (file, c(p.ink)), (now, c(p.muted))]
                                .into_iter()
                                .enumerate()
                        {
                            draw::text_clip(
                                painter,
                                pos2(cols[j].0, cy),
                                &text,
                                f.clone(),
                                col,
                                cols[j].1 - 12.0,
                            );
                        }
                    }
                });
        },
    );
}

fn findings_list(
    ui: &mut egui::Ui,
    cx: &Ctx,
    rect: Rect,
    b: &BookResult,
    groups: &[engine::Group],
    filter: usize,
    open: &std::collections::HashSet<usize>,
) -> Option<usize> {
    let p = cx.p;
    let keep = |g: &engine::Group| match filter {
        1 => g.severity != engine::Severity::Warning,
        2 => g.severity == engine::Severity::Warning,
        _ => true,
    };
    let mut lines: Vec<(usize, Option<usize>)> = Vec::new();
    for (gi, g) in groups.iter().enumerate().filter(|(_, g)| keep(g)) {
        lines.push((gi, None));
        if open.contains(&gi) {
            lines.extend(g.items.iter().map(|fi| (gi, Some(*fi))));
        }
    }
    let inner = rect;
    let row_h = 28.0;
    // Each kind's place column fits its own longest place (at most 240 pt).
    let mono = egui::FontId::monospace(11.0 * cx.scale);
    let loc_ws: Vec<f32> = groups
        .iter()
        .enumerate()
        .map(|(gi, g)| {
            if !open.contains(&gi) {
                return 0.0;
            }
            g.items
                .iter()
                .take(500)
                .map(|fi| draw::text_width(ui, &b.findings[*fi].location, mono.clone()))
                .fold(80.0f32, f32::max)
                .min(240.0)
                + 20.0
        })
        .collect();
    let mut toggle = None;
    ui.scope_builder(
        egui::UiBuilder::new().max_rect(inner).id_salt("one-report"),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, row_h, lines.len(), |ui, range| {
                    for li in range {
                        let (gi, fi) = lines[li];
                        let g = &groups[gi];
                        let (rr, resp) =
                            ui.allocate_exact_size(vec2(inner.width(), row_h), Sense::click());
                        let painter = ui.painter();
                        if li > 0 && fi.is_none() {
                            painter.hline(
                                rr.x_range(),
                                rr.top() + 0.5,
                                Stroke::new(1.0, c(p.line)),
                            );
                        }
                        if resp.hovered() {
                            painter.rect_filled(
                                rr,
                                0,
                                Color32::from_white_alpha(if p.dark { 6 } else { 40 }),
                            );
                        }
                        match fi {
                            None => {
                                let open = open.contains(&gi);
                                // A small painted triangle: the font's arrows are too faint.
                                let ctr = pos2(rr.left() + 20.0, rr.center().y);
                                let pts = if open {
                                    vec![
                                        ctr + vec2(-4.5, -2.5),
                                        ctr + vec2(4.5, -2.5),
                                        ctr + vec2(0.0, 3.5),
                                    ]
                                } else {
                                    vec![
                                        ctr + vec2(-2.5, -4.5),
                                        ctr + vec2(3.5, 0.0),
                                        ctr + vec2(-2.5, 4.5),
                                    ]
                                };
                                painter.add(egui::Shape::convex_polygon(
                                    pts,
                                    c(p.muted),
                                    Stroke::NONE,
                                ));
                                group_line(
                                    painter,
                                    cx,
                                    &b.findings,
                                    g,
                                    rr.left() + 34.0,
                                    rr.center().y,
                                    rr.right() - 14.0,
                                );
                                if resp.clicked() {
                                    toggle = Some(gi);
                                }
                            }
                            Some(fi) => {
                                let f = &b.findings[fi];
                                let lx = rr.left() + 52.0;
                                draw::text_clip(
                                    painter,
                                    pos2(lx, rr.center().y),
                                    &f.location,
                                    egui::FontId::monospace(11.0 * cx.scale),
                                    c(p.muted),
                                    loc_ws[gi] - 10.0,
                                );
                                draw::text_clip(
                                    painter,
                                    pos2(lx + loc_ws[gi], rr.center().y),
                                    &f.text,
                                    cx.f(11.0, Weight::Regular),
                                    c(p.ink),
                                    (rr.right() - 14.0 - lx - loc_ws[gi]).max(1.0),
                                );
                                resp.on_hover_text(format!("{}\n{}", f.location, f.text));
                            }
                        }
                    }
                });
        },
    );
    toggle
}

fn app_icon() -> egui::IconData {
    let img = image::load_from_memory_with_format(
        include_bytes!("../assets/icon-256.png"),
        image::ImageFormat::Png,
    )
    .expect("the built-in icon is a PNG")
    .into_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

/// "Show in Finder" on macOS, "Show in folder" elsewhere.
/// How long the Library's status line tells of the last Move to Trash.
const BIN_NOTE: Duration = Duration::from_secs(60);

fn trash_label() -> &'static str {
    if cfg!(windows) {
        "move-to-bin"
    } else {
        "move-to-trash"
    }
}

fn reveal_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "reveal-finder"
    } else {
        "reveal-folder"
    }
}

/// Show `path` in the system's file manager, selected where it can be.
fn reveal(path: &std::path::Path) {
    use std::process::Command;
    let r = if cfg!(target_os = "macos") {
        Command::new("open").arg("-R").arg(path).spawn()
    } else if cfg!(windows) {
        Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()
    } else {
        Command::new("xdg-open")
            .arg(path.parent().unwrap_or(path))
            .spawn()
    };
    if let Err(e) = r {
        eprintln!("could not show {}: {e}", path.display());
    }
}

/// The step after Validate for a book: Metadata when it has errors and gaps
/// in its core metadata, Repair when it has errors or warnings, none when
/// it is valid or Repair has no fix for it ([`BookResult::by_hand`]).
/// The step Validate offers for a book: [`next_step`], else Optimize for a
/// valid book.
fn next_key(b: &BookResult) -> Option<Mode> {
    next_step(b).or((b.status == Status::Valid).then_some(Mode::Optimize))
}

fn next_step(b: &BookResult) -> Option<Mode> {
    if b.errors > 0 && !b.missing.is_empty() {
        Some(Mode::Metadata)
    } else if b.errors + b.warnings > 0 && !b.by_hand() {
        Some(Mode::Repair)
    } else {
        None
    }
}

/// Whether column `col`'s natural order (its first click) reads ascending:
/// text A to Z yes; status (errors first), next step (most work first), Done
/// (most first) and size (largest first) no.
fn natural_ascending(col: usize) -> bool {
    matches!(col, 1..=4)
}

/// A key that sorts text the way readers expect across languages: letters
/// with marks next to their base letter (Ş with S, Ü with U, é with e), not
/// after z as code points would put them; case ignored; dotless ı as i.
fn sort_key(s: &str) -> String {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ı' { 'i' } else { c })
        .collect()
}

/// Natural order of two table rows by column; unchecked books go last.
fn compare(
    col: usize,
    a: &Option<BookResult>,
    b: &Option<BookResult>,
    fa: &str,
    fb: &str,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        (Some(_), None) => return Ordering::Less,
        (None, Some(_)) => return Ordering::Greater,
        (None, None) => return fa.cmp(fb),
    };
    let rank = |s: Status| match s {
        Status::Unreadable => 0,
        Status::Errors => 1,
        Status::Warnings => 2,
        Status::Valid => 3,
    };
    match col {
        0 => rank(a.status)
            .cmp(&rank(b.status))
            .then(b.errors.cmp(&a.errors)),
        1 => sort_key(&a.title).cmp(&sort_key(&b.title)),
        // Books without an author or a language go last.
        2 => (a.authors.is_empty(), sort_key(&a.authors))
            .cmp(&(b.authors.is_empty(), sort_key(&b.authors))),
        3 => {
            let la = a.language.clone().unwrap_or_default();
            let lb = b.language.clone().unwrap_or_default();
            (la.is_empty(), la).cmp(&(lb.is_empty(), lb))
        }
        // EPUB before KEPUB, then by version.
        4 => (a.is_kepub(), &a.epub_version).cmp(&(b.is_kepub(), &b.epub_version)),
        // Most work first: Metadata, then Repair, then the books only a
        // person can mend, then ready books.
        5 => {
            let w = |r: &BookResult| match next_step(r) {
                Some(Mode::Metadata) => 0,
                Some(_) => 1,
                None if r.by_hand() => 2,
                None => 3,
            };
            w(a).cmp(&w(b)).then(b.errors.cmp(&a.errors))
        }
        6 => b.done.len().cmp(&a.done.len()),
        _ => b.size.cmp(&a.size),
    }
}

/// One kind of problem on one line: severity, id, how many, the first message.
fn group_line(
    painter: &egui::Painter,
    cx: &Ctx,
    findings: &[engine::Finding],
    g: &engine::Group,
    x: f32,
    y: f32,
    max_x: f32,
) {
    let p = cx.p;
    let (word, col) = match g.severity {
        engine::Severity::Fatal => ("sev-fatal", p.err),
        engine::Severity::Error => ("sev-error", p.err),
        engine::Severity::Warning => ("sev-warning", p.warn_text),
    };
    let lamp_col = if g.severity == engine::Severity::Warning {
        p.warn
    } else {
        p.err
    };
    lamp(painter, pos2(x + 4.0, y), 8.0, c(lamp_col));
    painter.text(
        pos2(x + 14.0, y),
        Align2::LEFT_CENTER,
        cx.t(word),
        cx.f(11.0, Weight::Semibold),
        c(col),
    );
    painter.text(
        pos2(x + 100.0, y),
        Align2::LEFT_CENTER,
        &g.id,
        egui::FontId::monospace(11.0 * cx.scale),
        c(p.ink),
    );
    painter.text(
        pos2(x + 182.0, y),
        Align2::LEFT_CENTER,
        format!("×{}", g.total),
        cx.f(11.0, Weight::Semibold),
        c(p.ink),
    );
    let first = &findings[g.items[0]];
    draw::text_clip(
        painter,
        pos2(x + 232.0, y),
        &format!("{} · {}", first.location, first.text),
        cx.f(11.0, Weight::Regular),
        c(p.ink),
        (max_x - x - 232.0).max(1.0),
    );
}

/// Settings' names for `engine::PROFILES`, in the same order.
const PROFILE_KEYS: [&str; 5] = [
    "profile-none",
    "profile-dict",
    "profile-edupub",
    "profile-idx",
    "profile-preview",
];

/// A library this large asks before checking every book again (rules changed).
const RECHECK_ASK: usize = 2000;

/// Vertical step when a row of segment keys wraps.
const SEG_LINE: f32 = 38.0;

/// How a row of segment keys fits between `x` and `max_x`: the side padding
/// to use and how many keys per line. A row that does not fit first tries
/// tighter keys; only then does it wrap, spread evenly (2 + 2, not 3 + 1).
fn seg_fit(ui: &egui::Ui, cx: &Ctx, x: f32, max_x: f32, opts: &[String]) -> (f32, usize) {
    let lines = |pad: f32| {
        let mut xx = x;
        let mut lines = 1;
        for o in opts {
            let w = key_w(ui, cx, o, pad, true) + 14.0;
            if xx > x && xx + w > max_x {
                xx = x;
                lines += 1;
            }
            xx += w + 6.0;
        }
        lines
    };
    if lines(9.0) == 1 {
        return (9.0, opts.len());
    }
    if lines(5.0) == 1 {
        return (5.0, opts.len());
    }
    (9.0, opts.len().div_ceil(lines(9.0)).max(1))
}

/// Lines a row of segment keys takes (see [`seg_fit`]).
fn seg_lines(ui: &egui::Ui, cx: &Ctx, x: f32, max_x: f32, opts: &[String]) -> usize {
    let (_, per) = seg_fit(ui, cx, x, max_x, opts);
    opts.len().div_ceil(per)
}

/// The Published value for the key: a day with its month in words, in the UI
/// language, a month and year, a year, or the text as it is when it is no
/// date.
fn date_label(cx: &Ctx, raw: &str) -> String {
    // `cal-months-day` holds the form a month takes beside a day (the genitive
    // in Czech, Polish, Russian and Ukrainian).
    let month = |id: &str, m: u32| {
        let all = cx.t(id);
        all.split(' ').nth(m as usize - 1).unwrap_or("").to_string()
    };
    match dates::parse(raw) {
        Some(dates::Date::Day(y, m, d)) => cx.ta(
            "date-day",
            &[
                ("d", Arg::S(&d.to_string())),
                ("dd", Arg::S(&format!("{d:02}"))),
                ("m", Arg::S(&m.to_string())),
                ("mm", Arg::S(&format!("{m:02}"))),
                ("month", Arg::S(&month("cal-months-day", m))),
                ("y", Arg::S(&format!("{y:04}"))),
            ],
        ),
        Some(dates::Date::Month(y, m)) => cx.ta(
            "date-month",
            &[
                ("m", Arg::S(&m.to_string())),
                ("month", Arg::S(&month("cal-months", m))),
                ("y", Arg::S(&format!("{y:04}"))),
            ],
        ),
        Some(dates::Date::Year(y)) => format!("{y:04}"),
        None if raw.trim().is_empty() => cx.t("date-none"),
        None => raw.trim().to_string(),
    }
}

/// The start panel a one-book screen shows with no book: drop an EPUB,
/// Open book…, or Choose in Validate, and a hint. Its edge lights while a file
/// is dragged over the window. Returns (open clicked, choose clicked).
/// `s` shortened to `max_w` by taking characters out of its middle: the
/// start and the last 24 characters stay, joined by "…".
fn middle_cut(s: &str, max_w: f32, width: impl Fn(&str) -> f32) -> String {
    if width(s) <= max_w {
        return s.to_string();
    }
    let ch: Vec<char> = s.chars().collect();
    let tail_n = 24.min(ch.len());
    let tail: String = ch[ch.len() - tail_n..].iter().collect();
    let head_max = ch.len() - tail_n;
    // The longest head that fits (widths grow with the head).
    let (mut lo, mut hi) = (0, head_max);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let cand: String = ch[..mid].iter().collect::<String>() + "…" + &tail;
        if width(&cand) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    ch[..lo].iter().collect::<String>().trim_end().to_string() + "…" + &tail
}

/// Metadata's one-line rows above the description.
const META_ROWS: usize = 8;

/// A row's height and the step to the next one in a form `h` high: the usual
/// 34 and 46, closer together in a low window, so that the description keeps
/// about four lines.
fn meta_rows(h: f32) -> (f32, f32) {
    let pitch = ((h - 96.0) / META_ROWS as f32).clamp(35.0, 46.0);
    (34f32.min(pitch - 5.0), pitch)
}

fn start_card(ui: &mut egui::Ui, cx: &Ctx, center: egui::Pos2, hint: &str) -> (bool, bool) {
    start_card_as(ui, cx, center, "meta-drop", "open-book", true, hint)
}

/// The start panel with its own title and Open key (Archive's restore asks
/// for a `.eparc`, not a book).
fn start_card_as(
    ui: &mut egui::Ui,
    cx: &Ctx,
    center: egui::Pos2,
    title: &str,
    open_label: &str,
    // Validate lists books only: no "Pick in Validate" for an archive.
    from_validate: bool,
    hint: &str,
) -> (bool, bool) {
    let p = cx.p;
    // The start panel, over the form; its edge lights while a file is
    // dragged over the window.
    let dragging = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
    let card = Rect::from_center_size(center, vec2(440.0, 220.0));
    let painter = ui.painter().clone();
    painter.add(
        egui::epaint::Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_black_alpha(if p.dark { 140 } else { 50 }),
        }
        .as_shape(card, 10),
    );
    draw::gradient_rect(&painter, card, 10.0, c(p.body_top), c(p.body_bottom));
    painter.rect_stroke(
        card,
        10,
        if dragging {
            Stroke::new(2.0, c(p.accent))
        } else {
            Stroke::new(1.0, c(p.line))
        },
        StrokeKind::Inside,
    );
    draw::file_icon(
        &painter,
        Rect::from_center_size(pos2(card.center().x, card.top() + 40.0), vec2(22.0, 22.0)),
        if dragging { c(p.accent) } else { c(p.muted) },
    );
    painter.text(
        pos2(card.center().x, card.top() + 74.0),
        Align2::CENTER_CENTER,
        cx.t(title),
        cx.f(14.0, Weight::Semibold),
        c(p.ink),
    );
    let lo = cx.t(open_label);
    let lv = cx.t("meta-pick-validate");
    let (ow, vw) = (
        key_w(ui, cx, &lo, 16.0, true),
        if from_validate {
            key_w(ui, cx, &lv, 14.0, false)
        } else {
            0.0
        },
    );
    let kx = if from_validate {
        card.center().x - (ow + 12.0 + vw) / 2.0
    } else {
        card.center().x - ow / 2.0
    };
    let ky = card.top() + 104.0;
    let open = key(
        ui,
        cx,
        Rect::from_min_size(pos2(kx, ky), vec2(ow, 36.0)),
        "start-open",
        &lo,
        KeyKind::Primary,
        false,
        Lead::None,
        false,
    )
    .clicked();
    let to_validate = from_validate
        && key(
            ui,
            cx,
            Rect::from_min_size(pos2(kx + ow + 12.0, ky), vec2(vw, 36.0)),
            "start-validate",
            &lv,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked();
    let hint = painter.layout_job(egui::text::LayoutJob::simple(
        hint.to_string(),
        cx.f(11.0, Weight::Regular),
        c(p.muted),
        card.width() - 48.0,
    ));
    let hx = card.center().x - hint.size().x / 2.0;
    painter.galley(pos2(hx, card.top() + 160.0), hint, c(p.muted));
    (open, to_validate)
}

/// Whether a one-book mode opens Validate's selection `pick`: not when it
/// is the book the mode has open, nor the selection the mode took last time
/// (so a book opened there by other means stays).
fn takes_selection(pick: &PathBuf, open: Option<&PathBuf>, last: Option<&PathBuf>) -> bool {
    open != Some(pick) && last != Some(pick)
}

/// A file's last change and size: enough to see that it was written again.
type Stamp = (std::time::SystemTime, u64);

fn stamp_of(path: &std::path::Path) -> Option<Stamp> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// Whether a file read at `then` is another one `now`. One that is gone, or
/// was never read, is not: there is nothing to read again.
fn changed_since(then: Option<&Stamp>, now: Option<&Stamp>) -> bool {
    matches!((then, now), (Some(a), Some(b)) if a != b)
}

/// The step between numbered cores on the Cores slider: the smallest of 1,
/// 2, 4, 5, 8, 10, 16, 20, 25, 32, 50, 64, 100 … whose numbers stay `label_w`
/// apart on a track `width` wide.
fn core_label_step(max: usize, width: f32, label_w: f32) -> usize {
    let per_core = width / (max.max(2) - 1) as f32;
    [
        1usize, 2, 4, 5, 8, 10, 16, 20, 25, 32, 50, 64, 100, 128, 200, 256,
    ]
    .into_iter()
    .find(|s| *s as f32 * per_core >= label_w)
    .unwrap_or(256)
}

/// How many third-party components the desktop app ships (see
/// `tools/third_party.py`), read from the notices file's header.
const THIRD_PARTY_COUNT: usize = {
    // "Components (N):" on the file's ninth line, parsed at compile time.
    const T: &[u8] = include_bytes!("../assets/THIRD-PARTY-LICENSES.txt");
    let mut i = 0;
    let mut n = 0;
    let mut found = false;
    while i + 12 < T.len() {
        if !found
            && T[i] == b'C'
            && T[i + 1] == b'o'
            && T[i + 2] == b'm'
            && T[i + 3] == b'p'
            && T[i + 10] == b' '
            && T[i + 11] == b'('
        {
            found = true;
            i += 12;
            continue;
        }
        if found {
            if T[i].is_ascii_digit() {
                n = n * 10 + (T[i] - b'0') as usize;
            } else {
                break;
            }
        }
        i += 1;
    }
    n
};
// The header is read: a count that went missing stops the build.
const _: () = assert!(THIRD_PARTY_COUNT > 100);

/// Windows' own opener for web addresses. Not `cmd /C start`: cmd ends the
/// address at its first `&`, so a report reached GitHub without its text.
fn windows_open(url: &str) -> std::process::Command {
    let mut c = std::process::Command::new("rundll32");
    c.arg("url.dll,FileProtocolHandler").arg(url);
    c
}

/// Open a web page in the system's browser.
fn open_url(url: &str) {
    use std::process::Command;
    let r = if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else if cfg!(windows) {
        windows_open(url).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
    if let Err(e) = r {
        eprintln!("could not open {url}: {e}");
    }
}

/// The UI language: the one picked in Settings, else the system's.
fn lang_code(s: &Prefs) -> &str {
    if s.language.is_empty() {
        i18n::system_code()
    } else {
        &s.language
    }
}

/// "System (Türkçe)": the Settings entry that follows the system.
fn system_lang_label(cx: &Ctx) -> String {
    cx.ta(
        "lang-system",
        &[("name", Arg::S(i18n::name_of(i18n::system_code())))],
    )
}

/// Column x ranges inside the Library's table: (left, right,
/// right-aligned). `w` holds the widths of Status, Lang, EPUB, Next step,
/// Done and Size, measured from the language's words; Title and Author share
/// the rest (Title the larger part).
fn col_layout(tr: Rect, w: [f32; 6]) -> [(f32, f32, bool); 8] {
    // The ticks that select rows sit left of the first column.
    let l = tr.left() + 14.0 + TICK_W;
    let r = tr.right() - 14.0;
    let fixed: f32 = w.iter().sum();
    let flex = (r - l - fixed).max(120.0);
    let mut x = l;
    let mut out = [(0.0, 0.0, false); 8];
    for (i, (w, right)) in [
        (w[0], false),
        (flex * 0.58, false),
        (flex * 0.42, false),
        (w[1], false),
        (w[2], false),
        (w[3], false),
        (w[4], false),
        (w[5], true),
    ]
    .iter()
    .enumerate()
    {
        out[i] = (x, x + w, *right);
        x += w;
    }
    out
}

/// The least width of the Library's folder, before its tools fold into a menu.
const FOLDER_MIN: f32 = 200.0;

/// `show`'s value for the books only a person can mend.
const BY_HAND: usize = 5;

/// What a search box leaves free at its right for [`clear_key`].
fn clear_room(text: &str) -> f32 {
    if text.is_empty() { 0.0 } else { 18.0 }
}

/// The × at the right of a search box `r`, there while it holds text.
/// True when pressed.
fn clear_key(ui: &egui::Ui, cx: &Ctx, r: Rect, id: &str, text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    // Pressed anywhere in the box's right end, not only on the mark.
    let hit = Rect::from_min_max(pos2(r.right() - 28.0, r.top()), r.max);
    let resp = ui
        .interact(hit, ui.scope_id().with(id), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(cx.t("search-clear"));
    let col = if resp.hovered() || resp.has_focus() {
        cx.p.ink
    } else {
        cx.p.muted
    };
    let (at, st) = (hit.center(), Stroke::new(1.5, c(col)));
    for d in [vec2(3.5, 3.5), vec2(3.5, -3.5)] {
        ui.painter().line_segment([at - d, at + d], st);
    }
    resp.clicked()
}
/// `show`'s value for every book with problems.
const PROBLEMS: usize = 6;

/// The space right of a next-step key, before the Done column.
const NEXT_GAP: f32 = 14.0;

/// The Library's tick column: its width, and the centre of a tick from the
/// table's left edge.
const TICK_W: f32 = 30.0;
const TICK_X: f32 = 25.0;

/// A tick of the Library: a small key whose lamp is lit when `on`; `some`
/// (the tick over the table, when only some rows are) shows a bar instead.
#[allow(clippy::too_many_arguments)]
fn tick(
    ui: &mut egui::Ui,
    cx: &Ctx,
    center: egui::Pos2,
    id: impl std::hash::Hash + std::fmt::Debug,
    on: bool,
    some: bool,
    tip: &str,
) -> bool {
    let p = cx.p;
    let kr = Rect::from_center_size(center, vec2(22.0, 18.0));
    let clicked = key(ui, cx, kr, id, "", KeyKind::Plain, on, Lead::None, false)
        .on_hover_text(tip)
        .clicked();
    let painter = ui.painter();
    let lc = kr.center() + vec2(0.0, if on { 1.0 } else { 0.0 });
    if some && !on {
        painter.rect_filled(Rect::from_center_size(lc, vec2(8.0, 2.5)), 1, c(p.accent));
    } else {
        lamp(
            painter,
            lc,
            6.0,
            if on { c(p.accent) } else { c(p.lamp_off) },
        );
    }
    clicked
}

fn tilde(p: &std::path::Path) -> String {
    let s = p.display().to_string();
    match std::env::var("HOME") {
        Ok(h) if s.starts_with(&h) => format!("~{}", &s[h.len()..]),
        _ => s,
    }
}

/// Google Books in Fill gaps, and its rows (switch, API key) in Settings ›
/// Metadata. Off until it has been tested in the desktop app (Baris,
/// 2026-12-02): Fill gaps asks Open Library only, whatever the saved
/// setting says, and the setting is kept for when it returns.
const GOOGLE_BOOKS: bool = false;

fn main() -> eframe::Result {
    diag::install_crash_hook();
    // Started by an update (Windows): wait for the old app to end first.
    #[cfg(windows)]
    install::after_update();
    let started = Instant::now();
    // SPIKE_SIZE=<w>x<h>: the window's first size (measurement).
    let size = std::env::var("SPIKE_SIZE")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        })
        .unwrap_or([1280.0f32, 800.0]);
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ePubLift")
            .with_inner_size(size)
            .with_min_inner_size([980.0, 640.0])
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_icon(app_icon()),
        centered: true,
        // The window's last size and place, kept beside settings.toml.
        persist_window: true,
        persistence_path: prefs::path().and_then(|p| p.parent().map(|d| d.join("window.ron"))),
        ..Default::default()
    };
    eframe::run_native(
        "ePubLift",
        opts,
        Box::new(move |cc| Ok(Box::new(App::new(cc, started)))),
    )
}

#[cfg(test)]
mod tests {
    use super::middle_cut;

    /// A report's address holds `&`: it must reach the browser whole, as one
    /// argument, and never through a shell that ends it there.
    #[test]
    fn windows_opens_a_whole_address_without_a_shell() {
        let url = crate::diag::issue_url("Problem: Optimize", "a & b\n100%", "cut");
        assert!(url.contains("&title=") && url.contains("&body="));
        let c = super::windows_open(&url);
        assert_eq!(c.get_program(), "rundll32");
        let args: Vec<_> = c.get_args().collect();
        assert_eq!(args, ["url.dll,FileProtocolHandler", url.as_str()]);
    }

    #[test]
    fn long_names_are_cut_in_the_middle() {
        let w = |s: &str| s.chars().count() as f32;
        assert_eq!(middle_cut("short.epub", 40.0, w), "short.epub");
        let long = format!("{}_v3.3-2.eparc", "Long title ".repeat(10));
        let cut = middle_cut(&long, 40.0, w);
        assert!(w(&cut) <= 40.0, "{cut}");
        assert!(cut.ends_with("_v3.3-2.eparc") && cut.contains('…'), "{cut}");
    }

    #[test]
    fn a_book_written_again_is_seen() {
        let p = std::env::temp_dir().join(format!("epublift-gui-stamp-{}", std::process::id()));
        std::fs::write(&p, "one").unwrap();
        let then = stamp_of(&p);
        assert!(then.is_some());
        assert!(!changed_since(then.as_ref(), stamp_of(&p).as_ref()));
        std::fs::write(&p, "three").unwrap();
        assert!(changed_since(then.as_ref(), stamp_of(&p).as_ref()));
        assert!(!changed_since(None, stamp_of(&p).as_ref()), "never read");
        std::fs::remove_file(&p).unwrap();
        assert!(!changed_since(then.as_ref(), stamp_of(&p).as_ref()), "gone");
    }

    #[test]
    fn core_numbers_thin_out_as_cores_grow() {
        // A track about 470 px wide, numbers about 24 px apart at least.
        assert_eq!(core_label_step(10, 470.0, 24.0), 1);
        assert_eq!(core_label_step(20, 470.0, 24.0), 1);
        assert_eq!(core_label_step(36, 470.0, 24.0), 2);
        assert_eq!(core_label_step(64, 470.0, 24.0), 4);
        assert_eq!(core_label_step(128, 470.0, 28.0), 8);
    }

    #[test]
    fn a_new_validate_selection_reaches_repair_and_metadata() {
        let p = |s: &str| PathBuf::from(s);
        let (brown, repaired, other) = (
            p("/b/brown.epub"),
            p("/b/brown_repaired.epub"),
            p("/b/x.epub"),
        );
        // Nothing open yet: the selection opens.
        assert!(takes_selection(&brown, None, None));
        // Brown repaired: the copy is open and selected; coming back keeps it.
        assert!(!takes_selection(&repaired, Some(&repaired), Some(&brown)));
        // Another book selected in Validate: it opens (the reported bug).
        assert!(takes_selection(&other, Some(&repaired), Some(&brown)));
        // A book opened with Open book… stays while the selection is unchanged.
        assert!(!takes_selection(
            &brown,
            Some(&p("/elsewhere/z.epub")),
            Some(&brown)
        ));
    }
    use super::*;

    fn book(status: Status, title: &str, errors: usize, size: u64) -> Option<BookResult> {
        Some(BookResult {
            index: 0,
            title: title.into(),
            authors: String::new(),
            missing: vec![],
            language: Some("en".into()),
            done: vec![],
            path: PathBuf::new(),
            mtime: 0,
            hash: String::new(),
            kinds: vec![],
            epub_version: "3.0".into(),
            size,
            errors,
            warnings: 0,
            status,
            findings: vec![],
            millis: 0.0,
            fixes: None,
        })
    }

    #[test]
    fn what_was_done_outlives_a_new_check() {
        let mut old = book(Status::Errors, "a", 2, 1).unwrap();
        old.path = PathBuf::from("/lib/a.epub");
        old.done = vec!["repaired".into()];
        let mut sh = Shared {
            results: vec![Some(old)],
            ..Default::default()
        };
        // A mark waiting for the book's next result (optimized while it
        // was being checked again).
        sh.marks.insert(
            PathBuf::from("/lib/a.epub"),
            vec!["optimized".into(), "repaired".into()],
        );
        let mut fresh = book(Status::Valid, "a", 0, 1).unwrap();
        fresh.path = PathBuf::from("/lib/a.epub");
        sh.settle(0, fresh);
        let r = sh.results[0].as_ref().unwrap();
        assert_eq!(r.status, Status::Valid);
        assert_eq!(r.done, ["repaired", "optimized"]);
        assert!(sh.marks.is_empty());
        // Another book in the same row (the library changed) starts clean.
        let mut other = book(Status::Valid, "b", 0, 1).unwrap();
        other.path = PathBuf::from("/lib/b.epub");
        sh.settle(0, other);
        assert!(sh.results[0].as_ref().unwrap().done.is_empty());
    }

    #[test]
    fn natural_orders() {
        use std::cmp::Ordering::*;
        let a = book(Status::Errors, "b", 5, 10);
        let b = book(Status::Valid, "A", 0, 20);
        // Status: errors before valid; numbers: most first; text: A to Z.
        assert_eq!(compare(0, &a, &b, "", ""), Less);
        // Next step: the book with errors (Repair) before the valid one.
        assert_eq!(compare(5, &a, &b, "", ""), Less);
        assert_eq!(compare(7, &a, &b, "", ""), Greater);
        assert_eq!(compare(1, &a, &b, "", ""), Greater);
        // Format: EPUB before KEPUB, whatever the version.
        let mut k = book(Status::Valid, "A", 0, 20).unwrap();
        k.path = PathBuf::from("/lib/a.KEPUB.epub");
        k.epub_version = "2.0".into();
        assert_eq!(k.format(), "KEPUB 2.0");
        assert_eq!(a.as_ref().unwrap().format(), "EPUB 3.0");
        assert_eq!(compare(4, &a, &Some(k), "", ""), Less);
        // Unchecked books go last.
        assert_eq!(compare(5, &None, &a, "", ""), Greater);
        assert!(natural_ascending(1) && natural_ascending(4) && !natural_ascending(5));
        // Next step: Metadata for errors with gaps, Repair otherwise.
        let mut e = book(Status::Errors, "x", 3, 1).unwrap();
        e.missing = vec!["f-isbn".into()];
        assert!(next_step(&e) == Some(Mode::Metadata));
        e.missing.clear();
        assert!(next_step(&e) == Some(Mode::Repair));
        // Repair has no fix: no step, yet not ready; before the ready books.
        e.fixes = Some((epubsana::VERSION.into(), 0));
        assert!(e.by_hand() && next_step(&e).is_none() && next_key(&e).is_none());
        assert_eq!(compare(5, &Some(e.clone()), &b, "", ""), Less);
        assert_eq!(compare(5, &a, &Some(e.clone()), "", ""), Less);
        // Asked of another epubsana: it is asked again.
        e.fixes = Some(("0.1.0".into(), 0));
        assert!(next_step(&e) == Some(Mode::Repair) && e.fixes_known().is_none());
        let v = book(Status::Valid, "y", 0, 1).unwrap();
        assert!(next_step(&v).is_none());
        // Marked letters sit with their base letter, not after z.
        let mut t = ["Zebra", "Şato", "Sahil", "Ölmez", "Orhan", "Ilık", "Işık"];
        t.sort_by_key(|s| sort_key(s));
        assert_eq!(
            t,
            ["Ilık", "Işık", "Ölmez", "Orhan", "Sahil", "Şato", "Zebra"]
        );
    }
}
