//! The update notice on screen: the title bar's line, the release notes and
//! Settings › Updates' state. Checking and downloading are `update.rs`,
//! replacing the app is `install.rs`.

use super::*;
use crate::install::{self, Why};
use crate::update::{self, DlError, Offer};
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) enum UpdMsg {
    Checked(Result<Option<Offer>, String>),
    Downloaded(Result<PathBuf, DlError>),
    /// The app was replaced: (the app, where the old one went). Or why not,
    /// and the verified file saved to Downloads instead.
    Installed(Result<(PathBuf, PathBuf), (String, Result<PathBuf, DlError>)>),
}

#[derive(Default)]
pub(crate) struct UpdState {
    job: Option<mpsc::Receiver<UpdMsg>>,
    started: bool,
    checking: bool,
    /// The last check: the offer (None: this is the newest) or why it failed.
    result: Option<Result<Option<Offer>, String>>,
    /// The title bar shows the offer (Later and Skip hide it).
    shown: bool,
    notes: bool,
    downloading: bool,
    /// Downloading to replace the app, not to save the file.
    installing: bool,
    saved: Option<PathBuf>,
    dl_error: Option<DlError>,
    /// Whether the app can replace itself (looked at once, at the start).
    inst: Option<Result<PathBuf, Why>>,
    /// The app could not be replaced: why (the file went to Downloads).
    install_error: Option<String>,
    /// The app was replaced but could not start again by itself.
    restart: bool,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Release notes as GitHub keeps them (Markdown) made plain for the screen.
fn plain_notes(md: &str) -> String {
    md.lines()
        .map(|l| {
            let t = if l.starts_with('#') {
                l.trim_start_matches('#').trim_start()
            } else {
                l
            };
            let t = match t.strip_prefix("- ") {
                Some(rest) => format!("•  {rest}"),
                None => t.to_string(),
            };
            t.replace("**", "").replace('`', "")
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

impl App {
    /// Each frame: at the first, check when Settings say it is due (a
    /// measurement run only with SPIKE_UPDATE_JSON, never the network);
    /// then take what a running check or download sent.
    pub(crate) fn upd_tick(&mut self, ctx: &egui::Context) {
        if !self.upd.started {
            self.upd.started = true;
            // The Store updates its own app: never check, never ask GitHub.
            if install::from_store() {
                self.upd.inst = Some(Err(Why::Unsupported));
                return;
            }
            // A measurement run replaces the app only with SPIKE_UPDATE_INSTALL.
            let test_install = std::env::var_os("SPIKE_UPDATE_INSTALL").is_some();
            self.upd.inst = Some(if self.measuring && !test_install {
                Err(Why::Unsupported)
            } else {
                install::target()
            });
            let allowed = !self.measuring || std::env::var_os("SPIKE_UPDATE_JSON").is_some();
            if allowed && update::due(self.s.updates, self.s.last_check, now()) {
                self.upd_check(ctx, false);
            }
        }
        let Some(rx) = &self.upd.job else { return };
        match rx.try_recv() {
            Ok(UpdMsg::Checked(r)) => {
                self.upd.job = None;
                self.upd.checking = false;
                if r.is_ok() {
                    self.s.last_check = now();
                }
                self.upd.shown = matches!(r, Ok(Some(_)));
                self.upd.saved = None;
                self.upd.dl_error = None;
                self.upd.install_error = None;
                self.upd.result = Some(r);
                // SPIKE_UPDATE_NOTES=1: open the notes; SPIKE_UPDATE_DOWNLOAD=1:
                // download at once; SPIKE_UPDATE_INSTALL=1: update and restart
                // at once (measurement).
                if std::env::var_os("SPIKE_UPDATE_NOTES").is_some() {
                    self.upd.notes = self.upd.shown;
                }
                if self.upd.shown && std::env::var_os("SPIKE_UPDATE_DOWNLOAD").is_some() {
                    self.upd_download(ctx);
                } else if self.upd.shown && std::env::var_os("SPIKE_UPDATE_INSTALL").is_some() {
                    self.upd_get(ctx);
                }
            }
            Ok(UpdMsg::Downloaded(r)) => {
                self.upd.job = None;
                self.upd.downloading = false;
                self.upd.installing = false;
                match r {
                    Ok(p) => self.upd.saved = Some(p),
                    Err(e) => self.upd.dl_error = Some(e),
                }
            }
            Ok(UpdMsg::Installed(r)) => {
                self.upd.job = None;
                self.upd.downloading = false;
                self.upd.installing = false;
                match r {
                    Ok((bundle, old)) => match install::relaunch(&bundle, &old) {
                        Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(_) => self.upd.restart = true,
                    },
                    Err((reason, saved)) => {
                        self.upd.install_error = Some(reason);
                        match saved {
                            Ok(p) => self.upd.saved = Some(p),
                            Err(e) => self.upd.dl_error = Some(e),
                        }
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.upd.job = None;
                self.upd.checking = false;
                self.upd.downloading = false;
                self.upd.installing = false;
            }
        }
    }

    /// Check in the background. `asked`: the user pressed Check now, so a
    /// version they skipped is offered again.
    pub(crate) fn upd_check(&mut self, ctx: &egui::Context, asked: bool) {
        if self.upd.job.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let channel = self.s.channel;
        let skip = if asked {
            String::new()
        } else {
            self.s.skip.clone()
        };
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(UpdMsg::Checked(update::check(channel, &skip)));
            ctx.request_repaint();
        });
        self.upd.job = Some(rx);
        self.upd.checking = true;
    }

    /// A check or download is running (a screenshot waits for it).
    pub(crate) fn upd_busy(&self) -> bool {
        self.upd.job.is_some() || (!self.upd.started && self.measuring)
    }

    fn offer(&self) -> Option<&Offer> {
        self.upd.result.as_ref()?.as_ref().ok()?.as_ref()
    }

    fn upd_download(&mut self, ctx: &egui::Context) {
        let Some(offer) = self.offer().cloned() else {
            return;
        };
        if self.upd.job.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = update::download(&offer, &update::downloads_dir(), &update::key());
            let _ = tx.send(UpdMsg::Downloaded(r));
            ctx.request_repaint();
        });
        self.upd.job = Some(rx);
        self.upd.downloading = true;
        self.upd.dl_error = None;
        self.upd.saved = None;
    }

    /// Download, check and put the new app in place of this one; when that
    /// cannot be done, save the verified file to Downloads instead.
    fn upd_install(&mut self, ctx: &egui::Context, bundle: PathBuf) {
        let Some(offer) = self.offer().cloned() else {
            return;
        };
        if self.upd.job.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let msg = match update::fetch_verified(&offer, &update::key()) {
                Err(e) => UpdMsg::Downloaded(Err(e)),
                Ok((data, name)) => {
                    UpdMsg::Installed(match install::install(&data, &offer.version, &bundle) {
                        Ok(old) => Ok((bundle, old)),
                        Err(reason) => Err((
                            reason,
                            update::save_new(&update::downloads_dir(), &name, &data)
                                .map_err(DlError::Other),
                        )),
                    })
                }
            };
            let _ = tx.send(msg);
            ctx.request_repaint();
        });
        self.upd.job = Some(rx);
        self.upd.downloading = true;
        self.upd.installing = true;
        self.upd.dl_error = None;
        self.upd.install_error = None;
        self.upd.saved = None;
    }

    /// The app this one can be replaced by itself in, if any.
    fn inst_target(&self) -> Option<PathBuf> {
        self.upd.inst.as_ref()?.as_ref().ok().cloned()
    }

    /// Update in place, else download, else the release page when this build
    /// cannot verify a file.
    fn upd_get(&mut self, ctx: &egui::Context) {
        let Some(offer) = self.offer() else { return };
        if update::downloadable(offer) {
            match self.inst_target() {
                Some(bundle) => self.upd_install(ctx, bundle),
                None => self.upd_download(ctx),
            }
        } else {
            open_url(&offer.page.clone());
        }
    }

    fn get_label(&self, cx: &Ctx) -> String {
        match self.offer() {
            Some(o) if update::downloadable(o) => {
                if self.inst_target().is_some() {
                    cx.t("upd-install")
                } else {
                    cx.t("upd-download")
                }
            }
            _ => cx.t("upd-page"),
        }
    }

    fn busy_text(&self, cx: &Ctx) -> String {
        cx.t(if self.upd.installing {
            "upd-installing"
        } else {
            "upd-downloading"
        })
    }

    /// What a saved file means: downloaded as asked, or saved because the app
    /// could not be replaced.
    fn saved_text(&self, cx: &Ctx, saved: &std::path::Path) -> (String, bool) {
        let name = saved
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match &self.upd.install_error {
            Some(reason) => (
                cx.ta(
                    "upd-install-failed",
                    &[("reason", Arg::S(reason)), ("file", Arg::S(&name))],
                ),
                true,
            ),
            None => (cx.ta("upd-downloaded", &[("file", Arg::S(&name))]), false),
        }
    }

    fn dl_error_text(&self, cx: &Ctx) -> Option<String> {
        Some(match self.upd.dl_error.as_ref()? {
            DlError::NoFile => cx.t("upd-no-file"),
            DlError::BadSignature => cx.t("upd-bad-sig"),
            DlError::Other(e) => cx.ta("upd-dl-failed", &[("reason", Arg::S(e))]),
        })
    }

    fn offer_title(&self, cx: &Ctx, o: &Offer) -> String {
        let v = o.version.to_string();
        let t = cx.ta("upd-available", &[("version", Arg::S(&v))]);
        if o.beta {
            format!("{t} · {}", cx.t("upd-beta"))
        } else {
            t
        }
    }

    /// The title bar's notice, right-aligned; only while there is an offer.
    pub(crate) fn upd_bar(&mut self, ui: &mut egui::Ui, cx: &Ctx, tb: Rect) {
        if !self.upd.shown {
            return;
        }
        let Some(offer) = self.offer().cloned() else {
            return;
        };
        let p = cx.p;
        let ctx = ui.ctx().clone();
        let h = 26.0;
        let y = tb.center().y - h / 2.0;
        let mut x = tb.right() - 16.0;
        let mut put = |ui: &mut egui::Ui, id: &str, label: &str, primary: bool| -> bool {
            let w = key_w(ui, cx, label, 12.0, false);
            x -= w;
            let r = Rect::from_min_size(pos2(x, y), vec2(w, h));
            x -= 8.0;
            let kind = if primary {
                KeyKind::Primary
            } else {
                KeyKind::Plain
            };
            key(
                ui,
                cx,
                r,
                ("upd", id),
                label,
                kind,
                false,
                Lead::None,
                false,
            )
            .clicked()
        };
        let (text, col) = if self.upd.restart {
            if put(ui, "later", &cx.t("upd-later"), false) {
                self.upd.shown = false;
            }
            (cx.t("upd-restart"), p.ink)
        } else if let Some(saved) = self.upd.saved.clone() {
            if put(ui, "later", &cx.t("upd-later"), false) {
                self.upd.shown = false;
            }
            if put(ui, "reveal", &cx.t(reveal_label()), true) {
                reveal(&saved);
            }
            let (t, bad) = self.saved_text(cx, &saved);
            (t, if bad { p.err } else { p.ink })
        } else if self.upd.downloading {
            (self.busy_text(cx), p.muted)
        } else {
            if put(ui, "later", &cx.t("upd-later"), false) {
                self.upd.shown = false;
            }
            if put(ui, "get", &self.get_label(cx), true) {
                self.upd_get(&ctx);
            }
            if put(ui, "notes", &cx.t("upd-notes"), false) {
                self.upd.notes = true;
            }
            match self.dl_error_text(cx) {
                Some(e) => (e, p.err),
                None => (self.offer_title(cx, &offer), p.ink),
            }
        };
        // The text ends at the keys and never runs into the window's title.
        let f = cx.f(12.0, Weight::Regular);
        let left = tb.center().x + 60.0;
        let end = x - 4.0;
        let avail = (end - left - 18.0).max(0.0);
        let w = draw::text_width(ui, &text, f.clone()).min(avail);
        let tx = end - w;
        let painter = ui.painter();
        lamp(painter, pos2(tx - 12.0, tb.center().y), 8.0, c(p.accent));
        draw::text_clip(painter, pos2(tx, tb.center().y), &text, f, c(col), avail);
    }

    /// The release notes over the app, with Download, Skip and Close.
    pub(crate) fn upd_notes(&mut self, ui: &mut egui::Ui, cx: &Ctx, main: Rect) {
        if !self.upd.notes {
            return;
        }
        let Some(offer) = self.offer().cloned() else {
            self.upd.notes = false;
            return;
        };
        let p = cx.p;
        let ctx = ui.ctx().clone();
        let size = vec2(main.width().min(640.0), main.height().min(520.0));
        let rect = Rect::from_center_size(main.center(), size);
        let title = self.offer_title(cx, &offer);
        let get = self.get_label(cx);
        let busy = self.upd.downloading;
        let status = if self.upd.restart {
            Some((cx.t("upd-restart"), p.ink))
        } else if let Some(s) = &self.upd.saved {
            let (t, bad) = self.saved_text(cx, s);
            Some((
                format!("{t}  {}", cx.t("upd-replace")),
                if bad { p.err } else { p.ink },
            ))
        } else if busy {
            Some((self.busy_text(cx), p.muted))
        } else if let Some(e) = self.dl_error_text(cx) {
            Some((e, p.err))
        } else if matches!(self.upd.inst, Some(Err(Why::Translocated))) {
            Some((cx.t("upd-move-app"), p.muted))
        } else {
            None
        };
        let notes = match plain_notes(&offer.notes) {
            n if n.is_empty() => cx.t("upd-no-notes"),
            n => n,
        };
        #[derive(PartialEq)]
        enum Act {
            None,
            Get,
            Reveal,
            Skip,
            Close,
        }
        let mut act = Act::None;
        egui::Area::new(ui.scope_id().with("upd-notes"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(&ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(size, Sense::click());
                let painter = ui.painter().clone();
                painter.add(
                    egui::epaint::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_black_alpha(if p.dark { 160 } else { 60 }),
                    }
                    .as_shape(r, 10),
                );
                // Opaque: nothing of the screen beneath shows through.
                painter.rect_filled(r, 10, c(p.body_bottom).to_opaque());
                draw::gradient_rect(
                    &painter,
                    r,
                    10.0,
                    c(p.body_top).to_opaque(),
                    c(p.body_bottom).to_opaque(),
                );
                painter.rect_stroke(r, 10, Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
                draw::text_clip(
                    &painter,
                    pos2(r.left() + 24.0, r.top() + 30.0),
                    &title,
                    cx.f(15.0, Weight::Semibold),
                    c(p.ink),
                    r.width() - 48.0,
                );
                let body = Rect::from_min_max(
                    pos2(r.left() + 24.0, r.top() + 56.0),
                    pos2(r.right() - 24.0, r.bottom() - 96.0),
                );
                well(&painter, p, body.expand(8.0), 6.0, c(p.field));
                ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&notes)
                                        .font(cx.f(12.0, Weight::Regular))
                                        .color(c(p.ink)),
                                )
                                .wrap(),
                            );
                        });
                });
                if let Some((s, col)) = &status {
                    draw::text_clip(
                        &painter,
                        pos2(r.left() + 24.0, r.bottom() - 70.0),
                        s,
                        cx.f(12.0, Weight::Regular),
                        c(*col),
                        r.width() - 48.0,
                    );
                }
                let ky = r.bottom() - 24.0 - 30.0;
                let mut lx = r.left() + 24.0;
                let mut left = |ui: &mut egui::Ui, id: &str, label: &str, primary: bool| {
                    let w = key_w(ui, cx, label, 14.0, false);
                    let kr = Rect::from_min_size(pos2(lx, ky), vec2(w, 30.0));
                    lx += w + 10.0;
                    let kind = if primary {
                        KeyKind::Primary
                    } else {
                        KeyKind::Plain
                    };
                    key(
                        ui,
                        cx,
                        kr,
                        ("updn", id),
                        label,
                        kind,
                        false,
                        Lead::None,
                        false,
                    )
                    .clicked()
                };
                if self.upd.saved.is_some() {
                    if left(ui, "reveal", &cx.t(reveal_label()), true) {
                        act = Act::Reveal;
                    }
                } else if !busy && left(ui, "get", &get, true) {
                    act = Act::Get;
                }
                if left(ui, "skip", &cx.t("upd-skip"), false) {
                    act = Act::Skip;
                }
                let lc = cx.t("upd-close");
                let w = key_w(ui, cx, &lc, 14.0, false);
                let kr = Rect::from_min_size(pos2(r.right() - 24.0 - w, ky), vec2(w, 30.0));
                if key(
                    ui,
                    cx,
                    kr,
                    ("updn", "close"),
                    &lc,
                    KeyKind::Plain,
                    false,
                    Lead::None,
                    false,
                )
                .clicked()
                {
                    act = Act::Close;
                }
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            act = Act::Close;
        }
        match act {
            Act::None => {}
            Act::Get => self.upd_get(&ctx),
            Act::Reveal => {
                if let Some(s) = &self.upd.saved {
                    reveal(s);
                }
            }
            Act::Skip => {
                self.s.skip = offer.version.to_string();
                self.upd.shown = false;
                self.upd.notes = false;
            }
            Act::Close => self.upd.notes = false,
        }
    }

    /// Settings › Updates: the Check now key and what the last check found,
    /// on one row from `x` (keys) to `max_x` (text).
    pub(crate) fn upd_settings_row(
        &mut self,
        ui: &mut egui::Ui,
        cx: &Ctx,
        x: f32,
        y: f32,
        max_x: f32,
    ) {
        let p = cx.p;
        let ctx = ui.ctx().clone();
        let lk = cx.t("upd-check-now");
        let w = key_w(ui, cx, &lk, 14.0, false);
        let kr = Rect::from_min_size(pos2(x, y), vec2(w, 30.0));
        if key(
            ui,
            cx,
            kr,
            "upd-now",
            &lk,
            KeyKind::Plain,
            false,
            Lead::None,
            false,
        )
        .clicked()
        {
            self.upd_check(&ctx, true);
        }
        let mut tx = kr.right() + 12.0;
        if self.offer().is_some() {
            let ln = cx.t("upd-notes");
            let w = key_w(ui, cx, &ln, 14.0, false);
            let nr = Rect::from_min_size(pos2(tx, y), vec2(w, 30.0));
            if key(
                ui,
                cx,
                nr,
                "upd-show",
                &ln,
                KeyKind::Plain,
                false,
                Lead::None,
                false,
            )
            .clicked()
            {
                self.upd.notes = true;
            }
            tx = nr.right() + 12.0;
        }
        let (text, col) = if self.upd.checking {
            (cx.t("upd-checking"), p.muted)
        } else {
            match &self.upd.result {
                None => return,
                Some(Ok(None)) => {
                    let v = update::current().to_string();
                    (cx.ta("upd-newest", &[("version", Arg::S(&v))]), p.muted)
                }
                Some(Ok(Some(o))) => (self.offer_title(cx, o), p.ink),
                Some(Err(e)) => (cx.ta("upd-failed", &[("reason", Arg::S(e))]), p.err),
            }
        };
        draw::text_clip(
            ui.painter(),
            pos2(tx, kr.center().y),
            &text,
            cx.f(12.0, Weight::Regular),
            c(col),
            (max_x - tx).max(0.0),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::plain_notes;

    #[test]
    fn notes_lose_their_markdown() {
        let md = "### Added (desktop)\r\n- **Updates**: the `beta` channel.\n\nText.";
        assert_eq!(
            plain_notes(&md.replace("\r\n", "\n")),
            "Added (desktop)\n•  Updates: the beta channel.\n\nText."
        );
    }
}
