//! The rulers along the top and left of the page, in inches from the page's top-left corner. They
//! show where the pointer is and how far each selected object reaches
//! (`research/ui-inventory.md`, section 5).

use egui::epaint::TextShape;
use egui::{Color32, CornerRadius, FontId, Rangef, Rect, Stroke, Ui, pos2, vec2};

use crate::editor::{Editor, bounds};

/// How wide the rulers are.
pub const WIDTH: f32 = 17.0;
/// Numbers stand at least this many points apart.
const APART: f64 = 45.0;
/// How long a mark without a number is.
const SHORT: f32 = 3.0;
/// How deep the selected object's band is, and its colour.
const BAND: f32 = 6.0;
const SELECTED: Color32 = Color32::from_rgb(239, 213, 226);
const INK: Color32 = Color32::BLACK;
const FACE: Color32 = Color32::WHITE;
const FONT: FontId = FontId::proportional(8.5);

/// One mark on a ruler.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// How many inches from the page's corner it stands.
    pub inches: f64,
    /// Its number, on a long mark.
    pub number: Option<i64>,
}

/// The marks between two places (inches) at this many points per inch: a number every 1, 2, 4, 8...
/// inches, as close as they stay readable, and eight steps from one to the next.
pub fn marks(from: f64, to: f64, points_per_inch: f64) -> Vec<Mark> {
    let mut every = 1_i64;
    while every as f64 * points_per_inch < APART && every < 1 << 20 {
        every *= 2;
    }
    let step = every as f64 / 8.0;
    ((from / step).ceil() as i64..=(to / step).floor() as i64)
        .map(|k| Mark {
            inches: k as f64 * step,
            number: (k.rem_euclid(8) == 0).then(|| k / 8 * every),
        })
        .collect()
}

/// Draw both rulers in the room the page editor left above and left of its stage.
pub(super) fn draw(editor: &Editor, ui: &Ui) {
    let stage = editor.stage();
    let corner = stage.min - vec2(WIDTH, WIDTH);
    let pointer = ui.ctx().pointer_latest_pos().filter(|at| stage.contains(*at));
    let items = editor.selection().into_iter().filter_map(|id| editor.page.get(id));
    let selected: Vec<Rect> = items
        .map(|item| {
            let [from, to] = bounds(&item.placement);
            Rect::from_min_max(editor.to_screen(from), editor.to_screen(to))
        })
        .collect();
    for down in [false, true] {
        let strip = if down {
            Rect::from_min_max(pos2(corner.x, stage.top()), stage.left_bottom())
        } else {
            Rect::from_min_max(pos2(stage.left(), corner.y), stage.right_top())
        };
        let ruler = Ruler { ui, strip, down };
        ruler.face();
        for object in &selected {
            ruler.band(if down { object.y_range() } else { object.x_range() });
        }
        let (from, to) = (editor.to_page(strip.min), editor.to_page(strip.max));
        let (from, to) = if down { (from.1, to.1) } else { (from.0, to.0) };
        for mark in marks(from - 1.0, to + 1.0, f64::from(editor.points_per_inch)) {
            let at = editor.to_screen((mark.inches, mark.inches));
            ruler.mark(if down { at.y } else { at.x }, mark.number);
        }
        if let Some(at) = pointer {
            ruler.line(if down { at.y } else { at.x }, WIDTH);
        }
    }
    let box_ = Rect::from_min_size(corner, vec2(WIDTH, WIDTH));
    ui.painter().rect_filled(box_, CornerRadius::ZERO, FACE);
    let ink = Stroke::new(1.0, INK);
    let all = Rect::from_min_max(corner, stage.max);
    ui.painter().hline(all.x_range(), corner.y + 0.5, ink);
    ui.painter().vline(corner.x + 0.5, all.y_range(), ink);
    ui.painter().hline(all.x_range(), stage.top() - 0.5, ink);
    ui.painter().vline(stage.left() - 0.5, all.y_range(), ink);
}

/// One of the two rulers.
struct Ruler<'a> {
    ui: &'a Ui,
    strip: Rect,
    /// Down the left side, or along the top.
    down: bool,
}

impl Ruler<'_> {
    fn face(&self) {
        self.ui.painter().rect_filled(self.strip, CornerRadius::ZERO, FACE);
    }

    /// The selected object's reach, along the page's side of the ruler.
    fn band(&self, along: Rangef) {
        let strip = self.strip;
        let rect = if self.down {
            Rect::from_x_y_ranges((strip.right() - 1.0 - BAND)..=strip.right(), along)
        } else {
            Rect::from_x_y_ranges(along, (strip.bottom() - 1.0 - BAND)..=strip.bottom())
        };
        self.ui.painter_at(strip).rect_filled(rect, CornerRadius::ZERO, SELECTED);
    }

    /// A line across the ruler from the page's side, this long.
    fn line(&self, at: f32, long: f32) {
        let painter = self.ui.painter_at(self.strip);
        let at = painter.round_to_pixel_center(at);
        let ink = Stroke::new(1.0, INK);
        if self.down {
            painter.hline((self.strip.right() - long)..=self.strip.right(), at, ink);
        } else {
            painter.vline(at, (self.strip.bottom() - long)..=self.strip.bottom(), ink);
        }
    }

    /// A mark, its number just past it: right of it along the top, above it and turned to read
    /// upwards down the side.
    fn mark(&self, at: f32, number: Option<i64>) {
        let Some(number) = number else { return self.line(at, SHORT + 1.0) };
        self.line(at, WIDTH);
        let painter = self.ui.painter_at(self.strip);
        let galley = painter.layout_no_wrap(number.to_string(), FONT, INK);
        let (long, high) = (galley.size().x, galley.size().y);
        let (corner, size, angle) = if self.down {
            let corner = pos2(self.strip.left() + 2.0, at - 2.0);
            (corner, vec2(high, -long), -std::f32::consts::FRAC_PI_2)
        } else {
            (pos2(at + 2.0, self.strip.top() + 2.0), vec2(long, high), 0.0)
        };
        // Over the band, so the number stays readable.
        let behind = Rect::from_two_pos(corner, corner + size).shrink(1.0);
        painter.rect_filled(behind, CornerRadius::ZERO, FACE);
        painter.add(TextShape::new(corner, galley, INK).with_angle(angle));
    }
}
