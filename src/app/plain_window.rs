//! The frame of the original's plain windows (Select Photo, Drag and Drop Assistant...): a grey
//! box with a title bar, over the app.

use egui::{
    Align2, Button, Color32, CornerRadius, FontId, Frame, Id, Modal, Rect, Sense, Stroke, Ui,
    UiBuilder, Vec2, vec2,
};

use super::artwork::keep_centred;
use super::colours::{self, bars};

/// The edge of fields, lists and buttons in the windows whose contents have only the light look.
pub(super) const EDGE: Color32 = bars::LIGHT.field_edge;
const BAR: f32 = 26.0;

/// Show a window with this title over the app, this big when there is room. `contents` fills it
/// under the title bar, a little in from the edge.
pub(super) fn window<T>(
    ctx: &egui::Context,
    title: &str,
    size: Vec2,
    contents: impl FnOnce(&mut Ui) -> T,
) -> T {
    keep_centred(ctx);
    let size = size.min(ctx.content_rect().size() - vec2(16.0, 16.0)).max(vec2(280.0, 240.0));
    let colours = colours::of(ctx);
    let edge = Stroke::new(1.0, colours.bars.window_edge);
    let frame = Frame::new().fill(colours.bars.face).stroke(edge).corner_radius(CornerRadius::ZERO);
    let shown = Modal::new(Id::unique(title)).frame(frame).show(ctx, |ui| {
        let (all, _) = ui.allocate_exact_size(size, Sense::hover());
        let (bar, inside) = all.split_top_bottom_at_y(all.top() + BAR);
        ui.painter().rect_filled(bar, CornerRadius::ZERO, colours.bars.title_bar);
        let at = bar.left_center() + vec2(8.0, 0.0);
        let font = FontId::proportional(13.0);
        ui.painter().text(at, Align2::LEFT_CENTER, title, font, colours.words);
        ui.scope_builder(UiBuilder::new().max_rect(inside.shrink(11.0)), |ui| {
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, colours.bars.field_edge);
            contents(ui)
        })
        .inner
    });
    shown.inner
}

/// The buttons at the right end of the strip `at`, the first at the left. Returns the one clicked.
pub(super) fn buttons(ui: &mut Ui, at: Rect, names: &[&str]) -> Option<usize> {
    let (width, gap) = (76.0, 8.0);
    let mut clicked = None;
    for (from_right, (index, name)) in names.iter().enumerate().rev().enumerate() {
        let right = at.right() - (width + gap) * from_right as f32;
        let place = Rect::from_min_max(
            egui::pos2(right - width, at.top()),
            egui::pos2(right, at.top() + 26.0),
        );
        // Put, not laid out: the keyboard goes through them as they are drawn, so OK is asked last.
        if ui.put(place, Button::new(*name)).clicked() {
            clicked = Some(index);
        }
    }
    clicked
}
