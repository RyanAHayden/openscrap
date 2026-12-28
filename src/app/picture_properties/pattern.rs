//! The mouse over the preview of Paper Scrap Properties: Ctrl and a drag moves the pattern, Alt and
//! a drag turns it, Ctrl and the wheel makes it larger or smaller.

use egui::{Rect, Sense, Ui};

use crate::app::fill_picker;
use crate::model::PictureLook;

/// The least and the most a pattern can be zoomed to, as times its own size.
const LEAST: f64 = 0.02;
const MOST: f64 = 50.0;

/// How many times its own size a pattern is.
fn zoom(pattern: &[f64; 6]) -> f64 {
    let [a, b, c, d, ..] = pattern;
    (a * d - b * c).abs().sqrt()
}

/// Change the pattern of the paper scrap shown at `frame` in the preview `at`, which is `wide` page
/// pixels across. It is turned and zoomed about the scrap's middle.
pub(super) fn place(ui: &mut Ui, at: Rect, frame: Rect, wide: f64, look: &mut PictureLook) {
    let response = ui.interact(at, ui.scope_id().with("pattern"), Sense::drag());
    let pixels = wide / f64::from(frame.width().max(1.0));
    // The crop moves where the pattern starts.
    let middle = |side: f32, moved: f64| f64::from(side) * pixels * (0.5 - moved);
    let middle = (middle(frame.width(), look.crop.x), middle(frame.height(), look.crop.y));
    let was = look.pattern;
    fill_picker::with_mouse(ui, &response, frame, pixels, middle, &mut look.pattern);
    let (from, to) = (zoom(&was), zoom(&look.pattern));
    if (to < LEAST && to < from) || (to > MOST && to > from) {
        look.pattern = was;
    }
}
