//! The reference design's parts, painted with egui's primitives: physical keys,
//! wells, panels, LCDs, lamps, labels.

use crate::engine::{Palette, Rgba};
use egui::epaint::{Mesh, RectShape, Shadow, Tessellator};
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind,
    Ui, Vec2, pos2, vec2,
};

pub fn c(x: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(x.0, x.1, x.2, x.3)
}

#[derive(Clone, Copy)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
}

pub fn font(size: f32, w: Weight) -> FontId {
    let fam = match w {
        Weight::Regular => FontFamily::Proportional,
        Weight::Medium => FontFamily::Name("medium".into()),
        Weight::Semibold => FontFamily::Name("semibold".into()),
    };
    FontId::new(size, fam)
}

/// Text scale from Settings › Text size.
pub struct Ctx<'a> {
    pub p: &'a Palette,
    pub scale: f32,
    pub i: &'a crate::i18n::I18n,
}

impl Ctx<'_> {
    pub fn f(&self, size: f32, w: Weight) -> FontId {
        font(size * self.scale, w)
    }

    pub fn t(&self, id: &str) -> String {
        self.i.t(id)
    }

    pub fn ta(&self, id: &str, args: &[(&str, crate::i18n::Arg)]) -> String {
        self.i.ta(id, args)
    }
}

/// A rounded rect with a vertical gradient (egui has no gradient fill: we
/// tessellate the shape and recolour its vertices by height).
pub fn gradient_rect(painter: &Painter, rect: Rect, r: f32, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    let mut t = Tessellator::new(
        painter.ctx().pixels_per_point(),
        Default::default(),
        [1, 1],
        vec![],
    );
    t.tessellate_rect(&RectShape::filled(rect, r, Color32::WHITE), &mut mesh);
    let h = rect.height().max(1.0);
    for v in &mut mesh.vertices {
        let k = ((v.pos.y - rect.top()) / h).clamp(0.0, 1.0);
        let col = lerp(top, bottom, k);
        let a = v.color.a() as f32 / 255.0;
        v.color = col.gamma_multiply(a);
    }
    painter.add(mesh);
}

fn lerp(a: Color32, b: Color32, k: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    let (a, b) = (a.to_srgba_unmultiplied(), b.to_srgba_unmultiplied());
    Color32::from_rgba_unmultiplied(l(a[0], b[0]), l(a[1], b[1]), l(a[2], b[2]), l(a[3], b[3]))
}

/// Inner shadow at the top edge of a sunken shape.
fn inset_shadow(painter: &Painter, rect: Rect, r: f32, strength: u8) {
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), 5.0f32.min(rect.height())));
    let clip = painter.with_clip_rect(top.intersect(painter.clip_rect()));
    gradient_rect(
        &clip,
        Rect::from_min_size(rect.min, vec2(rect.width(), 10.0f32.min(rect.height()))),
        r,
        Color32::from_black_alpha(strength),
        Color32::TRANSPARENT,
    );
}

pub fn well(painter: &Painter, p: &Palette, rect: Rect, r: f32, fill: Color32) {
    painter.rect_filled(rect, r, fill);
    inset_shadow(painter, rect, r, if p.dark { 110 } else { 34 });
}

pub fn panel(painter: &Painter, p: &Palette, rect: Rect) {
    let s = Shadow {
        offset: [0, 1],
        blur: 2,
        spread: 0,
        color: Color32::from_black_alpha(if p.dark { 90 } else { 20 }),
    };
    painter.add(s.as_shape(rect, 8));
    painter.rect_filled(rect, 8, c(p.panel));
    painter.rect_stroke(rect, 8, Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
    painter.hline(
        rect.left() + 8.0..=rect.right() - 8.0,
        rect.top() + 1.5,
        Stroke::new(1.0, c(p.panel_edge_light)),
    );
}

pub fn lamp(painter: &Painter, center: Pos2, d: f32, fill: Color32) {
    painter.circle_filled(center, d / 2.0, fill);
}

pub fn ring(painter: &Painter, center: Pos2, d: f32, col: Color32, w: f32) {
    painter.circle_stroke(center, d / 2.0 - w / 2.0, Stroke::new(w, col));
}

/// Width of a [`caps`] label.
pub fn caps_w(ui: &Ui, cx: &Ctx, text: &str) -> f32 {
    let size = 10.0 * cx.scale;
    let mut job = LayoutJob::default();
    job.append(
        &cx.i.upper(text),
        0.0,
        TextFormat {
            font_id: font(size, Weight::Medium),
            extra_letter_spacing: size * 0.08,
            ..Default::default()
        },
    );
    ui.painter().layout_job(job).size().x
}

/// Uppercase small label with tracking (0.08 em), like the canvas.
pub fn caps(ui: &Ui, cx: &Ctx, pos: Pos2, text: &str, align: Align2) -> Rect {
    let size = 10.0 * cx.scale;
    let mut job = LayoutJob::default();
    job.append(
        &cx.i.upper(text),
        0.0,
        TextFormat {
            font_id: font(size, Weight::Medium),
            color: c(cx.p.muted),
            extra_letter_spacing: size * 0.08,
            ..Default::default()
        },
    );
    let g = ui.painter().layout_job(job);
    let r = align.anchor_size(pos, g.size());
    ui.painter().galley(r.min, g, c(cx.p.muted));
    r
}

/// Text cut to `max_w` with an ellipsis.
pub fn text_clip(painter: &Painter, pos: Pos2, s: &str, f: FontId, col: Color32, max_w: f32) {
    let mut job = LayoutJob::simple_singleline(s.to_owned(), f, col);
    job.wrap.max_width = max_w;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g = painter.layout_job(job);
    let y = pos.y - g.size().y / 2.0;
    painter.galley(pos2(pos.x, y), g, col);
}

#[derive(Clone, Copy, PartialEq)]
pub enum KeyKind {
    Plain,
    Primary,
}

pub enum Lead<'a> {
    None,
    /// A small lamp before the label: lit colour, or None for an unlit ring.
    Lamp(Option<Color32>),
    Icon(&'a dyn Fn(&Painter, Rect, Color32)),
}

pub fn text_width(ui: &Ui, s: &str, f: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(s.to_owned(), f, Color32::WHITE)
        .size()
        .x
}

/// A physical key. `latched` keeps it pressed (mode keys, segment keys).
#[allow(clippy::too_many_arguments)]
pub fn key(
    ui: &mut Ui,
    cx: &Ctx,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    kind: KeyKind,
    latched: bool,
    lead: Lead,
    align_left: bool,
) -> Response {
    let name = format!("{id:?}");
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let p = cx.p;
    let down = latched || resp.is_pointer_button_down_on();
    let painter = ui.painter();
    let r = 6.0;
    let (top, bottom, edge, s1, s2) = match kind {
        KeyKind::Plain => (p.key_top, p.key_bottom, p.key_edge, p.skirt1, p.skirt2),
        KeyKind::Primary => (
            p.accent_top,
            p.accent_bottom,
            p.accent_edge,
            p.accent_skirt1,
            p.accent_skirt2,
        ),
    };
    let face = if down {
        rect.translate(vec2(0.0, 2.0))
    } else {
        rect
    };
    if !down {
        let sh = Shadow {
            offset: [0, 3],
            blur: 6,
            spread: 0,
            color: Color32::from_black_alpha(p.shadow_alpha),
        };
        painter.add(sh.as_shape(rect, r));
        painter.rect_filled(rect.translate(vec2(0.0, 2.0)), r, c(s2));
        painter.rect_filled(rect.translate(vec2(0.0, 1.0)), r, c(s1));
    }
    let (ft, fb) = if down && kind == KeyKind::Plain {
        (c(p.keydown_top), c(p.keydown_bottom))
    } else {
        (c(top), c(bottom))
    };
    gradient_rect(painter, face, r, ft, fb);
    painter.rect_stroke(face, r, Stroke::new(1.0, c(edge)), StrokeKind::Inside);
    if down {
        inset_shadow(painter, face, r, if p.dark { 150 } else { 56 });
    } else {
        let hl = if kind == KeyKind::Primary {
            Color32::from_white_alpha(100)
        } else {
            c(p.key_highlight)
        };
        painter.hline(
            face.left() + r..=face.right() - r,
            face.top() + 1.5,
            Stroke::new(1.0, hl),
        );
    }
    let ink = if kind == KeyKind::Primary {
        c(p.on_accent)
    } else {
        c(p.ink)
    };
    let weight = if latched || kind == KeyKind::Primary {
        Weight::Semibold
    } else {
        Weight::Medium
    };
    let f = cx.f(12.0, weight);
    let lead_w = match lead {
        Lead::None => 0.0,
        Lead::Lamp(_) => 16.0,
        Lead::Icon(_) => 20.0,
    };
    let tw = text_width(ui, label, f.clone());
    // SPIKE_FIT=1: name a key whose label does not fit inside it (measurement).
    if std::env::var_os("SPIKE_FIT").is_some() && tw + lead_w + 12.0 > face.width() {
        eprintln!(
            "fit: key {name} overflows by {:.0} ({}): {label}",
            tw + lead_w + 12.0 - face.width(),
            cx.i.code
        );
    }
    let x0 = if align_left {
        face.left() + 12.0
    } else {
        face.center().x - (tw + lead_w) / 2.0
    };
    let cy = face.center().y;
    match lead {
        Lead::None => {}
        Lead::Lamp(Some(col)) => lamp(painter, pos2(x0 + 4.0, cy), 8.0, col),
        Lead::Lamp(None) => ring(painter, pos2(x0 + 4.0, cy), 8.0, c(p.muted), 1.0),
        Lead::Icon(f) => f(
            painter,
            Rect::from_center_size(pos2(x0 + 7.0, cy), Vec2::splat(14.0)),
            ink,
        ),
    }
    painter.text(pos2(x0 + lead_w, cy), Align2::LEFT_CENTER, label, f, ink);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Width a key needs for `label` with 14 px side padding.
pub fn key_w(ui: &Ui, cx: &Ctx, label: &str, pad: f32, bold: bool) -> f32 {
    let w = if bold {
        Weight::Semibold
    } else {
        Weight::Medium
    };
    text_width(ui, label, cx.f(12.0, w)) + pad * 2.0
}

/// A LCD window with right-aligned digits.
pub fn lcd(painter: &Painter, cx: &Ctx, rect: Rect, value: &str, size: f32) {
    well(painter, cx.p, rect, 4.0, c(cx.p.lcd));
    painter.text(
        pos2(rect.right() - 10.0, rect.center().y),
        Align2::RIGHT_CENTER,
        value,
        cx.f(size, Weight::Medium),
        c(cx.p.lcd_ink),
    );
}

/// The gear icon of the Settings key.
pub fn gear(painter: &Painter, r: Rect, col: Color32) {
    let ctr = r.center();
    let st = Stroke::new(1.3, col);
    painter.circle_stroke(ctr, 2.0, st);
    painter.circle_stroke(ctr, 4.2, st);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let d = vec2(a.cos(), a.sin());
        painter.line_segment([ctr + d * 4.8, ctr + d * 6.6], st);
    }
}

pub fn folder_icon(painter: &Painter, r: Rect, col: Color32) {
    let st = Stroke::new(1.2, col);
    let (x, y, w, h) = (r.left(), r.top() + 2.0, r.width(), r.height() - 4.0);
    let pts = vec![
        pos2(x, y + 2.0),
        pos2(x + w * 0.38, y + 2.0),
        pos2(x + w * 0.48, y + 4.0),
        pos2(x + w, y + 4.0),
        pos2(x + w, y + h),
        pos2(x, y + h),
        pos2(x, y + 2.0),
    ];
    painter.add(egui::Shape::line(pts, st));
}

pub fn file_icon(painter: &Painter, r: Rect, col: Color32) {
    let st = Stroke::new(1.2, col);
    let (x, y) = (r.left() + 2.0, r.top());
    let pts = vec![
        pos2(x, y),
        pos2(x + 6.5, y),
        pos2(x + 10.0, y + 3.5),
        pos2(x + 10.0, y + 14.0),
        pos2(x, y + 14.0),
        pos2(x, y),
    ];
    painter.add(egui::Shape::line(pts, st));
}

/// A small calendar: a frame with two rings on top and a header bar.
pub fn calendar_glyph(painter: &Painter, center: egui::Pos2, col: Color32) {
    let r = Rect::from_center_size(center + egui::vec2(0.0, 1.0), egui::vec2(12.0, 11.0));
    painter.rect_stroke(r, 2, Stroke::new(1.2, col), egui::StrokeKind::Inside);
    painter.line_segment(
        [
            egui::pos2(r.left(), r.top() + 3.5),
            egui::pos2(r.right(), r.top() + 3.5),
        ],
        Stroke::new(1.2, col),
    );
    for x in [r.left() + 3.5, r.right() - 3.5] {
        painter.line_segment(
            [egui::pos2(x, r.top() - 2.0), egui::pos2(x, r.top() + 1.5)],
            Stroke::new(1.2, col),
        );
    }
}
