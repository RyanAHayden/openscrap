//! The frame of the original's artwork windows (Open, New, Add Page...), drawn our own way: lilac,
//! with a tab-shaped caption over a white panel, and slanted buttons under it.

use egui::epaint::{Mesh, PathShape};
use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Id, Label, Modal, Rect, RichText, Role, Sense,
    Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

/// The lilac at the top and bottom, and in the middle.
const LIGHT: Color32 = Color32::from_rgb(235, 215, 247);
const DARK: Color32 = Color32::from_rgb(186, 157, 214);
/// The caption's and the buttons' words.
const WORDS: Color32 = Color32::from_rgb(134, 66, 184);
/// The buttons' edge.
const EDGE: Color32 = Color32::from_rgb(158, 96, 206);
/// A button's face, and under the pointer.
const FACE: Color32 = Color32::from_rgb(248, 243, 252);
const LIT: Color32 = Color32::from_rgb(230, 212, 244);

/// The window's size when the app has the room for it.
const SIZE: egui::Vec2 = vec2(752.0, 508.0);
/// The title bar, the lilac over the caption, the caption, and the lilac under the panel.
const BAR: f32 = 26.0;
const OVER: f32 = 18.0;
const CAPTION: f32 = 26.0;
const UNDER: f32 = 84.0;
/// The lilac left and right of the panel.
const ASIDE: f32 = 25.0;
/// How far a button's side leans.
const LEAN: f32 = 8.0;

/// Show a window with this title and caption over the app: `panel` fills the white panel,
/// `buttons` the strip under it.
pub(super) fn window<P, B>(
    ctx: &egui::Context,
    title: &str,
    caption: &str,
    panel: impl FnOnce(&mut Ui) -> P,
    buttons: impl FnOnce(&mut Ui) -> B,
) -> (P, B) {
    keep_centred(ctx);
    let size = SIZE.min(ctx.content_rect().size() - vec2(16.0, 16.0)).max(vec2(320.0, 300.0));
    let shown = Modal::new(Id::unique(title)).frame(Frame::NONE).show(ctx, |ui| {
        let (all, _) = ui.allocate_exact_size(size, Sense::hover());
        let (bar, lilac) = all.split_top_bottom_at_y(all.top() + BAR);
        ui.painter().rect_filled(bar, CornerRadius::ZERO, Color32::from_gray(225));
        let at = bar.left_center() + vec2(8.0, 0.0);
        let font = FontId::proportional(13.0);
        ui.painter().text(at, Align2::LEFT_CENTER, title, font, Color32::BLACK);
        shade(ui, lilac);
        let edge = Stroke::new(1.0, Color32::from_gray(120));
        ui.painter().rect_stroke(all, CornerRadius::ZERO, edge, StrokeKind::Inside);

        let white = Rect::from_min_max(
            lilac.min + vec2(ASIDE, OVER + CAPTION),
            lilac.max - vec2(ASIDE, UNDER),
        );
        let line = Stroke::new(1.5, Color32::BLACK);
        ui.painter().rect(white, CornerRadius::ZERO, Color32::WHITE, line, StrokeKind::Inside);
        let font = FontId::proportional(16.0);
        let words = ui.painter().layout_no_wrap(caption.to_string(), font, WORDS);
        let (left, top) = (white.left() + 0.75, white.top() - CAPTION);
        let end = left + words.size().x + 22.0;
        let foot = white.top() + 1.5;
        let tab = vec![pos2(left, foot), pos2(left, top), pos2(end, top), pos2(end + 12.0, foot)];
        ui.painter().add(PathShape::convex_polygon(tab.clone(), Color32::WHITE, Stroke::NONE));
        ui.painter().add(PathShape::line(tab, line));
        let at = pos2(left + 10.0, top + (CAPTION - words.size().y) / 2.0);
        ui.painter().galley(at, words, WORDS);

        let inside = egui::UiBuilder::new().max_rect(white.shrink(2.0));
        let panel = ui.scope_builder(inside, |ui| {
            ui.set_clip_rect(white.shrink(2.0).intersect(ui.clip_rect()));
            panel(ui)
        });
        let strip = Rect::from_min_max(
            pos2(white.left(), white.bottom() + 9.0),
            pos2(white.right() - 34.0, white.bottom() + 43.0),
        );
        let buttons = ui.scope_builder(egui::UiBuilder::new().max_rect(strip), buttons);
        (panel.inner, buttons.inner)
    });
    shown.inner
}

/// The app's window has another size than in the last frame: a window over it is in the middle again
/// only in the next one, so ask for that.
pub(super) fn keep_centred(ctx: &egui::Context) {
    let (id, size) = (Id::unique("size under a window"), ctx.content_rect().size());
    if ctx.data(|data| data.get_temp(id)) != Some(size) {
        ctx.data_mut(|data| data.insert_temp(id, size));
        ctx.request_repaint();
    }
}

/// A white tab that hangs under the panel at the left of the buttons, this wide, with a caption.
/// Returns the place for the field in it, and the caption's id. Call it from [`window`]'s `buttons`.
pub(super) fn name_tab(ui: &mut Ui, width: f32, caption: &str) -> (Rect, Id) {
    let strip = ui.max_rect();
    let (left, right) = (strip.left() + 0.75, strip.left() + width);
    // The panel's lower edge is 9 above the strip.
    let (top, foot) = (strip.top() - 10.5, strip.top() + 51.0);
    let line = Stroke::new(1.5, Color32::BLACK);
    let tab = vec![pos2(left, top), pos2(right, top), pos2(right - 16.0, foot), pos2(left, foot)];
    ui.painter().add(PathShape::convex_polygon(tab, Color32::WHITE, line));
    let words = Rect::from_min_max(pos2(left + 10.0, top + 5.0), pos2(right - 20.0, top + 27.0));
    let label = ui.scope_builder(egui::UiBuilder::new().max_rect(words), |ui| {
        ui.add(Label::new(RichText::new(caption).size(15.0).color(WORDS)).truncate()).id
    });
    let field = pos2(left + 9.0, strip.top() + 18.0);
    (Rect::from_min_max(field, pos2(right - 24.0, foot - 6.0)), label.inner)
}

/// Lilac, darkest in the middle.
pub(super) fn shade(ui: &Ui, rect: Rect) {
    let mut mesh = Mesh::default();
    for (row, (y, colour)) in [(rect.top(), LIGHT), (rect.center().y, DARK), (rect.bottom(), LIGHT)]
        .into_iter()
        .enumerate()
    {
        mesh.colored_vertex(pos2(rect.left(), y), colour);
        mesh.colored_vertex(pos2(rect.right(), y), colour);
        if row > 0 {
            let at = 2 * row as u32;
            mesh.add_triangle(at - 2, at - 1, at);
            mesh.add_triangle(at - 1, at, at + 1);
        }
    }
    ui.painter().add(mesh);
}

/// How a button leans: its left side, its right side or neither.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Lean {
    Left,
    Right,
    None,
}

/// A button with slanted sides. Returns whether it was clicked.
pub(super) fn button(ui: &mut Ui, name: &str, width: f32, lean: Lean) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    let left = if lean == Lean::Left { LEAN } else { 0.0 };
    let right = if lean == Lean::Right { LEAN } else { 0.0 };
    let shape = vec![
        rect.left_top() + vec2(left, 0.0),
        rect.right_top(),
        rect.right_bottom() - vec2(right, 0.0),
        rect.left_bottom(),
    ];
    let face = if response.hovered() { LIT } else { FACE };
    let edge = if response.has_focus() { 3.0 } else { 1.5 };
    ui.painter().add(PathShape::convex_polygon(shape, face, Stroke::new(edge, EDGE)));
    let font = FontId::proportional(15.0);
    let words = name.to_uppercase();
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, words, font, WORDS);
    response.clicked()
}
