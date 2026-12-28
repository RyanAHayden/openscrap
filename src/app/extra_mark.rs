//! Which commands an extra adds, and how what an extra adds is marked: the accent outline and badge
//! of its [`Highlight`], drawn the same everywhere. While the extra is off nothing of it is shown.

use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Margin, Painter, Pos2, Rect, Stroke, StrokeKind,
    Ui, pos2, vec2,
};

use super::App;
use super::commands::Command;
use crate::features::{Extras, Highlight};

/// The room a badge takes in a row, with the space before it.
pub(super) const BADGE_ROOM: f32 = 42.0;
/// The space before it.
const GAP: f32 = 6.0;

/// Whether this command is to be seen: one that an extra adds only while that extra is on.
pub(super) fn is_shown(command: &Command, extras: &Extras) -> bool {
    command.extra.is_none_or(|extra| extras.is_on(extra))
}

impl App {
    /// The same, for the extras that are on in this app.
    pub(super) fn shows(&self, command: &Command) -> bool {
        is_shown(command, &self.editor.extras)
    }

    /// How to mark this command, when an extra that is on adds it.
    pub(super) fn highlight_of(&self, command: &Command) -> Option<Highlight> {
        self.editor.extras.highlight(command.extra?)
    }
}

fn colour([r, g, b, a]: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Draw the outline just inside this place, and the badge in it from `left` on.
pub(super) fn mark(painter: &Painter, place: Rect, left: f32, highlight: Highlight) {
    let edge = Stroke::new(f32::from(highlight.outline_width), colour(highlight.outline));
    painter.rect_stroke(place, CornerRadius::ZERO, edge, StrokeKind::Inside);
    badge(painter, pos2(left + GAP, place.center().y), highlight);
}

/// Draw the badge, the middle of its left side here.
fn badge(painter: &Painter, at: Pos2, highlight: Highlight) {
    let size = vec2(BADGE_ROOM - 2.0 * GAP, 13.0);
    let place = Rect::from_min_size(at - vec2(0.0, size.y / 2.0), size);
    painter.rect_filled(place, CornerRadius::same(3), colour(highlight.badge_fill));
    let font = FontId::proportional(10.0);
    painter.text(place.center(), Align2::CENTER_CENTER, highlight.badge, font, Color32::WHITE);
}

/// These contents in the outline, with the badge and this title above them.
pub(super) fn framed<T>(
    ui: &mut Ui,
    title: &str,
    highlight: Highlight,
    contents: impl FnOnce(&mut Ui) -> T,
) -> T {
    let edge = Stroke::new(f32::from(highlight.outline_width), colour(highlight.outline));
    let frame = Frame::new().stroke(edge).inner_margin(Margin::same(10));
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(super::page_settings::words(title));
            let (place, _) = ui.allocate_exact_size(vec2(BADGE_ROOM, 14.0), egui::Sense::hover());
            badge(ui.painter(), place.left_center() + vec2(GAP, 0.0), highlight);
        });
        ui.add_space(8.0);
        contents(ui)
    });
    shown.inner
}
