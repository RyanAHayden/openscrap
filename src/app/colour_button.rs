//! A button that shows a colour and opens a small box to pick another: a table of ready colours,
//! and red, green and blue to set one exactly.

use egui::ecolor::Hsva;
use egui::{
    Color32, CornerRadius, Popup, PopupCloseBehavior, Rect, Response, Role, Sense, Slider, Stroke,
    StrokeKind, Ui, WidgetInfo, vec2,
};

use super::colours::{parts, windows};

/// The table's columns: twelve hues and the greys.
const HUES: usize = 12;
/// Each row's saturation and brightness.
const ROWS: [(f32, f32); 6] =
    [(0.2, 1.0), (0.45, 1.0), (0.75, 0.95), (1.0, 0.8), (1.0, 0.55), (1.0, 0.3)];
const SWATCH: f32 = 18.0;

/// The table's colour in this row and column.
fn ready(row: usize, column: usize) -> [u8; 3] {
    if column == HUES {
        // White at the top to black at the bottom.
        return [255 - (row * 255 / (ROWS.len() - 1)) as u8; 3];
    }
    let (saturation, value) = ROWS[row];
    let colour = Color32::from(Hsva::new(column as f32 / HUES as f32, saturation, value, 1.0));
    [colour.r(), colour.g(), colour.b()]
}

/// Show the button. `name` says what the colour is of.
pub(super) fn show(ui: &mut Ui, name: &str, rgb: &mut [u8; 3]) -> Response {
    let (at, response) = ui.allocate_exact_size(vec2(44.0, 20.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::ColorWell, ui.is_enabled(), name));
    swatch(ui, at, *rgb, response.hovered() || response.has_focus());
    Popup::menu(&response).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
        for row in 0..ROWS.len() {
            ui.horizontal(|ui| {
                for column in 0..=HUES {
                    let colour = ready(row, column);
                    let (at, one) = ui.allocate_exact_size(vec2(SWATCH, SWATCH), Sense::click());
                    let [r, g, b] = colour;
                    let name = format!("{r}, {g}, {b}");
                    one.widget_info(|| {
                        WidgetInfo::selected(Role::Button, true, *rgb == colour, &name)
                    });
                    let marked = one.hovered() || one.has_focus() || *rgb == colour;
                    swatch(ui, at, colour, marked);
                    if one.clicked() {
                        *rgb = colour;
                    }
                }
            });
        }
        ui.add_space(4.0);
        ui.spacing_mut().slider_width = 160.0;
        for (part, name) in rgb.iter_mut().zip(["Red", "Green", "Blue"]) {
            ui.add(Slider::new(part, 0..=255).text(name));
        }
    });
    response
}

fn swatch(ui: &Ui, at: Rect, [r, g, b]: [u8; 3], marked: bool) {
    let parts = parts::of(ui.ctx());
    let thin = windows::of(ui.ctx()).preview_edge;
    let edge = if marked { Stroke::new(2.0, parts.ring) } else { Stroke::new(1.0, thin) };
    let fill = Color32::from_rgb(r, g, b);
    ui.painter().rect(at, CornerRadius::ZERO, fill, edge, StrokeKind::Inside);
    if marked {
        let inside = Stroke::new(1.0, parts.ring_inside);
        ui.painter().rect_stroke(at.shrink(2.0), CornerRadius::ZERO, inside, StrokeKind::Inside);
    }
}
