//! The commands' icons: our own drawings, made of lines and simple shapes on a 16 by 16 grid, so
//! they are sharp at any size. A greyed command's icon is the same drawing in greys.

use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2,
};

use super::colours::{self, bars::Inks};

/// An icon: a function that draws it.
pub type Icon = fn(&Pen);

/// An icon's side in a menu, in points.
pub const SIZE: f32 = 16.0;

/// Draw an icon in this square, in greys when its command is greyed.
pub fn draw(painter: &Painter, at: Rect, icon: Icon, enabled: bool) {
    let inks = &colours::of(painter.ctx()).bars.inks;
    icon(&Pen { painter, at, enabled, inks });
}

/// Picks an ink from the set in use, the light or the dark one.
type Ink = fn(&Inks) -> Color32;
const WHITE: Ink = |inks| inks.white;
const DARK: Ink = |inks| inks.outline;
/// As dark on a white sheet, in both sets.
const WRITING: Ink = |inks| inks.writing;
const GREY: Ink = |inks| inks.grey;
/// A sheet's edge and folded corner.
const FOLD: Ink = |inks| inks.fold;
const PALE: Ink = |inks| inks.pale;
const BLUE: Ink = |inks| inks.blue;
const SKY: Ink = |inks| inks.sky;
const GREEN: Ink = |inks| inks.green;
const RED: Ink = |inks| inks.red;
const ORANGE: Ink = |inks| inks.orange;
const YELLOW: Ink = |inks| inks.yellow;
const BROWN: Ink = |inks| inks.brown;
const SKIN: Ink = |inks| inks.skin;

/// Draws on an icon's 16 by 16 grid.
pub struct Pen<'a> {
    painter: &'a Painter,
    at: Rect,
    enabled: bool,
    inks: &'static Inks,
}

impl Pen<'_> {
    fn spot(&self, x: f32, y: f32) -> Pos2 {
        self.at.min + vec2(x, y) * self.at.width() / 16.0
    }

    fn ink(&self, ink: Ink) -> Color32 {
        let ink = ink(self.inks);
        if self.enabled {
            return ink;
        }
        let [r, g, b, _] = ink.to_array();
        let light = 0.3 * f32::from(r) + 0.59 * f32::from(g) + 0.11 * f32::from(b);
        let share = f32::from(self.inks.greyed_percent) / 100.0;
        Color32::from_gray((f32::from(self.inks.greyed_black) + light * share) as u8)
    }

    fn stroke(&self, width: f32, ink: Ink) -> Stroke {
        Stroke::new(width * self.at.width() / 16.0, self.ink(ink))
    }

    fn line(&self, points: &[(f32, f32)], width: f32, ink: Ink) {
        let points = points.iter().map(|p| self.spot(p.0, p.1)).collect();
        self.painter.add(Shape::line(points, self.stroke(width, ink)));
    }

    /// A filled shape with no dents.
    fn fill(&self, points: &[(f32, f32)], ink: Ink) {
        let points = points.iter().map(|p| self.spot(p.0, p.1)).collect();
        self.painter.add(Shape::convex_polygon(points, self.ink(ink), Stroke::NONE));
    }

    /// A box from its top-left corner, with an edge.
    fn boxed(&self, x: f32, y: f32, w: f32, h: f32, ink: Ink, edge: Ink) {
        let rect = Rect::from_min_max(self.spot(x, y), self.spot(x + w, y + h));
        let edge = self.stroke(1.0, edge);
        self.painter.rect(rect, CornerRadius::ZERO, self.ink(ink), edge, StrokeKind::Inside);
    }

    fn disc(&self, x: f32, y: f32, radius: f32, ink: Ink) {
        let radius = radius * self.at.width() / 16.0;
        self.painter.circle_filled(self.spot(x, y), radius, self.ink(ink));
    }

    /// Part of a circle, between two angles in degrees (0 right, 90 down).
    fn arc(&self, x: f32, y: f32, radius: f32, (from, to): (f32, f32), width: f32, ink: Ink) {
        let points: Vec<(f32, f32)> = (0..=12)
            .map(|k| {
                let angle = (from + (to - from) * k as f32 / 12.0).to_radians();
                (x + radius * angle.cos(), y + radius * angle.sin())
            })
            .collect();
        self.line(&points, width, ink);
    }

    fn words(&self, x: f32, y: f32, size: f32, text: &str, ink: Ink) {
        let font = FontId::proportional(size * self.at.width() / 16.0);
        self.painter.text(self.spot(x, y), Align2::CENTER_CENTER, text, font, self.ink(ink));
    }

    /// A sheet of paper with a folded corner.
    fn sheet(&self, x: f32, y: f32, w: f32, h: f32) {
        self.boxed(x, y, w, h, WHITE, FOLD);
        self.fill(&[(x + w - 3.0, y), (x + w, y + 3.0), (x + w - 3.0, y + 3.0)], FOLD);
    }

    /// A block arrow pointing up (`up`) or down, `(x, y)` its tip.
    fn block_arrow(&self, x: f32, y: f32, up: bool, ink: Ink) {
        let d = if up { 1.0 } else { -1.0 };
        self.fill(&[(x, y), (x + 4.0, y + 4.0 * d), (x - 4.0, y + 4.0 * d)], ink);
        self.fill(
            &[
                (x - 1.5, y + 3.5 * d),
                (x + 1.5, y + 3.5 * d),
                (x + 1.5, y + 7.0 * d),
                (x - 1.5, y + 7.0 * d),
            ],
            ink,
        );
    }

    /// A picture: sky, sun and a hill.
    fn picture(&self, x: f32, y: f32, w: f32, h: f32) {
        self.boxed(x, y, w, h, SKY, BLUE);
        self.disc(x + w * 0.7, y + h * 0.32, h * 0.14, YELLOW);
        let low = y + h - 1.0;
        self.fill(&[(x + 1.0, low), (x + w * 0.4, y + h * 0.45), (x + w - 1.0, low)], GREEN);
    }

    /// A screen on its foot.
    fn screen(&self, face: Ink) {
        self.boxed(1.0, 2.0, 14.0, 10.0, face, DARK);
        self.fill(&[(6.0, 12.0), (10.0, 12.0), (12.0, 14.5), (4.0, 14.5)], GREY);
    }

    fn globe(&self) {
        self.disc(8.0, 8.0, 6.5, BLUE);
        self.fill(&[(4.0, 4.0), (8.0, 3.0), (8.5, 7.0), (5.0, 9.0)], GREEN);
        self.fill(&[(9.0, 9.0), (13.0, 8.0), (11.0, 13.0)], GREEN);
    }

    /// A page the Align icons show their boxes on.
    fn frame(&self) {
        self.boxed(1.0, 1.0, 14.0, 14.0, PALE, DARK);
    }

    fn part(&self, x: f32, y: f32, w: f32, h: f32) {
        self.boxed(x, y, w, h, SKY, BLUE);
    }

    /// Two overlapping boxes: which is in front, and an arrow.
    fn layers(&self, first_on_top: bool, up: bool) {
        let boxes = [(1.0, 1.0), (6.0, 5.0)];
        let order = if first_on_top { [1, 0] } else { [0, 1] };
        for i in order {
            let ink = if i == 0 { ORANGE } else { SKY };
            self.boxed(boxes[i].0, boxes[i].1, 8.0, 6.0, ink, DARK);
        }
        self.block_arrow(12.0, if up { 8.0 } else { 15.5 }, up, GREEN);
    }

    fn dotted_box(&self) {
        for k in 0..5 {
            let k = 1.5 + 3.0 * k as f32;
            for side in [1.5, 14.5] {
                self.line(&[(k - 0.5, side), (k + 1.5, side)], 1.0, BLUE);
                self.line(&[(side, k - 0.5), (side, k + 1.5)], 1.0, BLUE);
            }
        }
    }
}

// The File menu.

pub fn new(p: &Pen) {
    p.sheet(2.0, 2.0, 10.0, 13.0);
    for (x, y) in [(12.0, 1.0), (8.5, 4.5), (15.0, 5.0)] {
        p.line(&[(x, y - 1.0), (x, y + 2.0)], 1.0, ORANGE);
        p.line(&[(x - 1.5, y + 0.5), (x + 1.0, y + 0.5)], 1.0, ORANGE);
    }
}

pub fn open(p: &Pen) {
    p.boxed(1.0, 3.0, 6.0, 4.0, YELLOW, BROWN);
    p.boxed(1.0, 5.0, 12.0, 9.0, YELLOW, BROWN);
    p.fill(&[(4.0, 8.0), (15.5, 8.0), (13.0, 14.0), (1.5, 14.0)], ORANGE);
}

pub fn save(p: &Pen) {
    p.boxed(1.5, 1.5, 13.0, 13.0, BLUE, DARK);
    p.boxed(4.0, 2.0, 8.0, 5.0, WHITE, GREY);
    p.boxed(5.0, 10.0, 6.0, 4.5, PALE, DARK);
}

pub fn email(p: &Pen) {
    p.boxed(1.0, 3.5, 14.0, 9.5, WHITE, BLUE);
    p.line(&[(1.5, 4.0), (8.0, 9.5), (14.5, 4.0)], 1.0, BLUE);
}

pub fn print(p: &Pen) {
    p.boxed(4.0, 1.0, 8.0, 6.0, WHITE, GREY);
    p.boxed(1.0, 6.0, 14.0, 6.0, PALE, DARK);
    p.boxed(4.0, 10.0, 8.0, 5.0, WHITE, GREY);
    p.disc(12.8, 8.0, 0.8, GREEN);
}

pub fn print_preview(p: &Pen) {
    p.sheet(1.0, 1.0, 10.0, 13.0);
    p.line(&[(11.5, 11.5), (15.0, 15.0)], 2.0, BROWN);
    p.disc(9.0, 9.0, 4.0, BLUE);
    p.disc(9.0, 9.0, 3.0, SKY);
}

pub fn images(p: &Pen) {
    p.picture(1.0, 3.0, 14.0, 10.0);
}

pub fn pdf(p: &Pen) {
    p.sheet(2.0, 1.0, 11.0, 14.0);
    p.boxed(1.0, 7.0, 14.0, 6.0, RED, RED);
    p.words(8.0, 10.0, 6.0, "PDF", WHITE);
}

pub fn html(p: &Pen) {
    p.sheet(2.0, 1.0, 12.0, 14.0);
    p.line(&[(6.5, 5.5), (4.0, 8.5), (6.5, 11.5)], 1.4, BLUE);
    p.line(&[(9.5, 5.5), (12.0, 8.5), (9.5, 11.5)], 1.4, BLUE);
}

// The Edit menu.

pub fn undo(p: &Pen) {
    p.arc(8.5, 9.0, 4.8, (200.0, 420.0), 2.2, BLUE);
    p.fill(&[(0.8, 6.5), (7.5, 5.5), (3.5, 11.0)], BLUE);
}

pub fn redo(p: &Pen) {
    p.arc(7.5, 9.0, 4.8, (340.0, 120.0), 2.2, BLUE);
    p.fill(&[(15.2, 6.5), (8.5, 5.5), (12.5, 11.0)], BLUE);
}

pub fn cut(p: &Pen) {
    p.line(&[(4.0, 1.5), (10.5, 11.5)], 1.6, GREY);
    p.line(&[(12.0, 1.5), (5.5, 11.5)], 1.6, GREY);
    p.arc(4.0, 12.5, 2.0, (0.0, 360.0), 1.4, BLUE);
    p.arc(12.0, 12.5, 2.0, (0.0, 360.0), 1.4, BLUE);
}

pub fn copy(p: &Pen) {
    p.sheet(1.0, 1.0, 9.0, 11.0);
    p.sheet(6.0, 4.0, 9.0, 11.0);
}

pub fn paste(p: &Pen) {
    p.boxed(2.0, 2.0, 11.0, 13.0, BROWN, DARK);
    p.boxed(5.0, 1.0, 5.0, 3.0, PALE, DARK);
    p.sheet(5.0, 5.0, 9.0, 10.0);
}

pub fn delete(p: &Pen) {
    p.line(&[(3.0, 3.0), (13.0, 13.0)], 3.0, RED);
    p.line(&[(13.0, 3.0), (3.0, 13.0)], 3.0, RED);
}

pub fn select_all(p: &Pen) {
    p.dotted_box();
}

pub fn next_below(p: &Pen) {
    p.dotted_box();
    p.block_arrow(8.0, 12.0, false, GREEN);
}

pub fn next_above(p: &Pen) {
    p.dotted_box();
    p.block_arrow(8.0, 4.0, true, GREEN);
}

pub fn bring_to_front(p: &Pen) {
    p.boxed(1.0, 9.0, 10.0, 5.0, ORANGE, DARK);
    p.block_arrow(10.0, 1.5, true, GREEN);
}

pub fn bring_forward(p: &Pen) {
    p.layers(true, true);
}

pub fn send_backward(p: &Pen) {
    p.layers(false, false);
}

pub fn send_to_back(p: &Pen) {
    p.boxed(1.0, 2.0, 10.0, 5.0, ORANGE, DARK);
    p.block_arrow(10.0, 14.5, false, GREEN);
}

pub fn group(p: &Pen) {
    p.boxed(5.0, 1.5, 6.0, 6.0, YELLOW, BROWN);
    p.boxed(1.5, 8.0, 6.0, 6.0, SKY, BLUE);
    p.boxed(8.5, 8.0, 6.0, 6.0, ORANGE, BROWN);
}

pub fn lock(p: &Pen) {
    p.arc(8.0, 6.0, 3.3, (180.0, 360.0), 1.8, GREY);
    p.line(&[(4.7, 6.0), (4.7, 8.0)], 1.8, GREY);
    p.line(&[(11.3, 6.0), (11.3, 8.0)], 1.8, GREY);
    p.boxed(3.0, 7.5, 10.0, 7.0, YELLOW, BROWN);
    p.disc(8.0, 11.0, 1.2, BROWN);
}

pub fn pin(p: &Pen) {
    p.line(&[(8.0, 8.0), (4.0, 14.5)], 1.4, GREY);
    p.disc(9.5, 5.5, 4.0, RED);
    p.disc(8.3, 4.3, 1.2, WHITE);
}

// The Align menu.

/// Lines of text, each from one place across to another.
fn text_lines(p: &Pen, lines: [(f32, f32); 4]) {
    for ((from, to), y) in lines.into_iter().zip([3.5, 6.5, 9.5, 12.5]) {
        p.line(&[(from, y), (to, y)], 1.4, DARK);
    }
}

pub fn text_left(p: &Pen) {
    text_lines(p, [(2.5, 13.5), (2.5, 9.0), (2.5, 12.0), (2.5, 7.5)]);
}

pub fn text_center(p: &Pen) {
    text_lines(p, [(2.5, 13.5), (4.75, 11.25), (3.25, 12.75), (5.5, 10.5)]);
}

pub fn text_right(p: &Pen) {
    text_lines(p, [(2.5, 13.5), (7.0, 13.5), (4.0, 13.5), (8.5, 13.5)]);
}

pub fn align_left(p: &Pen) {
    p.frame();
    p.line(&[(3.5, 2.0), (3.5, 14.0)], 1.0, RED);
    p.part(4.0, 3.5, 8.0, 4.0);
    p.part(4.0, 9.0, 5.0, 4.0);
}

pub fn align_center_horizontal(p: &Pen) {
    p.frame();
    p.part(3.5, 3.5, 9.0, 4.0);
    p.part(5.5, 9.0, 5.0, 4.0);
    p.line(&[(8.0, 2.0), (8.0, 14.0)], 1.0, RED);
}

pub fn align_right(p: &Pen) {
    p.frame();
    p.line(&[(12.5, 2.0), (12.5, 14.0)], 1.0, RED);
    p.part(4.0, 3.5, 8.0, 4.0);
    p.part(7.0, 9.0, 5.0, 4.0);
}

pub fn align_top(p: &Pen) {
    p.frame();
    p.line(&[(2.0, 3.5), (14.0, 3.5)], 1.0, RED);
    p.part(3.5, 4.0, 4.0, 8.0);
    p.part(9.0, 4.0, 4.0, 5.0);
}

pub fn align_center_vertical(p: &Pen) {
    p.frame();
    p.part(3.5, 3.5, 4.0, 9.0);
    p.part(9.0, 5.5, 4.0, 5.0);
    p.line(&[(2.0, 8.0), (14.0, 8.0)], 1.0, RED);
}

pub fn align_bottom(p: &Pen) {
    p.frame();
    p.line(&[(2.0, 12.5), (14.0, 12.5)], 1.0, RED);
    p.part(3.5, 4.0, 4.0, 8.0);
    p.part(9.0, 7.0, 4.0, 5.0);
}

pub fn distribute_vertical(p: &Pen) {
    p.frame();
    for y in [2.5, 6.5, 10.5] {
        p.part(4.0, y, 8.0, 3.0);
    }
}

pub fn distribute_horizontal(p: &Pen) {
    p.frame();
    for x in [2.5, 6.5, 10.5] {
        p.part(x, 4.0, 3.0, 8.0);
    }
}

pub fn same_width(p: &Pen) {
    p.frame();
    p.part(3.0, 3.0, 10.0, 4.0);
    p.line(&[(3.0, 10.5), (13.0, 10.5)], 1.0, RED);
    p.fill(&[(2.5, 10.5), (5.5, 8.5), (5.5, 12.5)], RED);
    p.fill(&[(13.5, 10.5), (10.5, 8.5), (10.5, 12.5)], RED);
}

pub fn same_height(p: &Pen) {
    p.frame();
    p.part(3.0, 3.0, 4.0, 10.0);
    p.line(&[(10.5, 3.0), (10.5, 13.0)], 1.0, RED);
    p.fill(&[(10.5, 2.5), (8.5, 5.5), (12.5, 5.5)], RED);
    p.fill(&[(10.5, 13.5), (8.5, 10.5), (12.5, 10.5)], RED);
}

pub fn same_size(p: &Pen) {
    p.frame();
    p.part(3.0, 3.0, 6.0, 6.0);
    p.part(7.0, 7.0, 6.0, 6.0);
}

pub fn to_page(p: &Pen) {
    p.sheet(2.0, 1.0, 12.0, 14.0);
    p.block_arrow(8.0, 5.0, true, GREEN);
}

// The Page menu.

pub fn page_add(p: &Pen) {
    p.sheet(2.0, 1.0, 10.0, 13.0);
    p.line(&[(11.0, 7.5), (11.0, 15.5)], 2.4, GREEN);
    p.line(&[(7.0, 11.5), (15.0, 11.5)], 2.4, GREEN);
}

pub fn page_remove(p: &Pen) {
    p.sheet(4.0, 1.0, 10.0, 13.0);
    p.line(&[(1.5, 8.5), (7.5, 14.5)], 2.2, RED);
    p.line(&[(7.5, 8.5), (1.5, 14.5)], 2.2, RED);
}

pub fn page_organize(p: &Pen) {
    p.sheet(1.0, 1.0, 8.0, 10.0);
    p.sheet(7.0, 5.0, 8.0, 10.0);
    p.block_arrow(11.0, 7.0, true, GREEN);
}

pub fn page_settings(p: &Pen) {
    p.sheet(2.0, 1.0, 11.0, 14.0);
    p.line(&[(14.5, 5.5), (8.0, 12.0)], 2.2, BLUE);
    p.fill(&[(8.6, 13.0), (7.0, 11.4), (6.2, 13.8)], WRITING);
}

// The Object menu.

pub fn photo(p: &Pen) {
    p.boxed(2.0, 1.0, 12.0, 14.0, WHITE, BLUE);
    p.boxed(3.5, 2.5, 9.0, 11.0, SKY, SKY);
    p.fill(&[(4.0, 13.5), (5.5, 10.5), (10.5, 10.5), (12.0, 13.5)], BLUE);
    p.disc(8.0, 6.8, 3.2, BROWN);
    p.disc(8.0, 7.8, 2.4, SKIN);
}

pub fn embellishment(p: &Pen) {
    for k in 0..8 {
        let angle = (45.0 * k as f32).to_radians();
        p.disc(8.0 + 4.6 * angle.cos(), 8.0 + 4.6 * angle.sin(), 2.4, RED);
    }
    p.disc(8.0, 8.0, 2.6, YELLOW);
}

pub fn paper_scrap(p: &Pen) {
    p.fill(&[(1.0, 4.0), (12.5, 1.0), (15.0, 12.0), (4.0, 15.0)], SKIN);
    for k in 1..4 {
        let t = k as f32 / 4.0;
        let (top, bottom) = ((1.0 + 11.5 * t, 4.0 - 3.0 * t), (4.0 + 11.0 * t, 15.0 - 3.0 * t));
        p.line(&[top, bottom], 1.1, BROWN);
    }
}

pub fn caption(p: &Pen) {
    p.line(&[(2.5, 3.5), (13.5, 3.5)], 2.6, BLUE);
    p.line(&[(8.0, 3.0), (8.0, 14.5)], 2.8, BLUE);
}

pub fn ribbon_text(p: &Pen) {
    p.words(3.2, 7.5, 7.5, "A", BLUE);
    p.words(8.0, 5.5, 7.5, "B", BLUE);
    p.words(12.8, 7.5, 7.5, "C", BLUE);
    p.arc(8.0, 19.0, 9.0, (230.0, 310.0), 1.4, ORANGE);
}

pub fn journal_text(p: &Pen) {
    p.boxed(2.0, 1.5, 12.0, 13.5, WHITE, BLUE);
    p.fill(&[(2.0, 1.5), (14.0, 1.5), (14.0, 4.0), (2.0, 4.0)], BLUE);
    for y in [6.5, 9.0, 11.5] {
        p.line(&[(4.0, y), (12.0, y)], 1.0, WRITING);
    }
}

pub fn properties(p: &Pen) {
    // A magnifier.
    p.line(&[(9.5, 9.5), (14.0, 14.0)], 2.6, BROWN);
    p.disc(6.5, 6.5, 5.2, BLUE);
    p.disc(6.5, 6.5, 3.8, SKY);
    p.arc(6.5, 6.5, 2.4, (180.0, 270.0), 1.0, WHITE);
}

pub fn spelling(p: &Pen) {
    // A tick.
    p.line(&[(2.5, 8.5), (6.5, 12.5), (13.5, 3.5)], 2.8, GREEN);
}

pub fn crop(p: &Pen) {
    // Two corner pieces that cross.
    p.line(&[(4.5, 1.0), (4.5, 11.5), (15.0, 11.5)], 2.0, DARK);
    p.line(&[(1.0, 4.5), (11.5, 4.5), (11.5, 15.0)], 2.0, BLUE);
}

// The Effects menu.

pub fn eraser(p: &Pen) {
    p.fill(&[(6.0, 3.0), (14.5, 3.0), (10.0, 10.0), (1.5, 10.0)], SKIN);
    p.fill(&[(1.5, 10.0), (10.0, 10.0), (10.0, 13.5), (1.5, 13.5)], RED);
    p.fill(&[(10.0, 10.0), (14.5, 3.0), (14.5, 6.5), (10.0, 13.5)], ORANGE);
}

pub fn un_erase(p: &Pen) {
    eraser(p);
    // What was erased comes back.
    p.line(&[(12.0, 9.5), (12.0, 15.5)], 2.2, GREEN);
    p.line(&[(9.0, 12.5), (15.0, 12.5)], 2.2, GREEN);
}

pub fn round_brush(p: &Pen) {
    p.disc(8.0, 8.0, 5.5, DARK);
}

pub fn square_brush(p: &Pen) {
    p.boxed(3.0, 3.0, 10.0, 10.0, DARK, DARK);
}

// The View menu.

pub fn previous_page(p: &Pen) {
    p.disc(8.0, 8.0, 6.5, GREEN);
    p.fill(&[(3.5, 8.0), (8.0, 4.0), (8.0, 12.0)], WHITE);
    p.line(&[(7.5, 8.0), (12.5, 8.0)], 2.6, WHITE);
}

pub fn next_page(p: &Pen) {
    p.disc(8.0, 8.0, 6.5, GREEN);
    p.fill(&[(12.5, 8.0), (8.0, 4.0), (8.0, 12.0)], WHITE);
    p.line(&[(3.5, 8.0), (8.5, 8.0)], 2.6, WHITE);
}

// The Help menu.

pub fn help(p: &Pen) {
    p.disc(8.0, 8.0, 7.0, BLUE);
    p.words(8.0, 8.0, 12.0, "?", WHITE);
}

pub fn home_page(p: &Pen) {
    p.globe();
}

pub fn community(p: &Pen) {
    for (x, ink) in [(4.8, ORANGE), (11.2, BLUE)] {
        p.disc(x, 5.0, 2.7, SKIN);
        p.fill(&[(x - 1.8, 8.5), (x + 1.8, 8.5), (x + 3.4, 14.0), (x - 3.4, 14.0)], ink);
    }
}

pub fn about(p: &Pen) {
    p.disc(8.0, 8.0, 7.0, GREY);
    p.disc(8.0, 8.0, 6.0, WHITE);
    p.disc(8.0, 4.6, 1.2, BLUE);
    p.line(&[(8.0, 6.8), (8.0, 12.2)], 2.2, BLUE);
}

// The status bar.

pub fn magnifier(p: &Pen) {
    p.line(&[(9.0, 9.0), (14.0, 14.0)], 2.6, ORANGE);
    p.disc(6.0, 6.0, 5.0, BLUE);
    p.disc(6.0, 6.0, 3.8, SKY);
    p.disc(4.8, 4.6, 1.3, WHITE);
}

pub fn mouse(p: &Pen) {
    // An egg lying on its side, tail end up on the right.
    let egg = |long: f32, wide: f32| -> Vec<(f32, f32)> {
        (0..24)
            .map(|k| {
                let (sin, cos) = (k as f32 * 15.0).to_radians().sin_cos();
                let (along, aside) = (cos * long, sin * wide);
                (8.0 + along * 0.87 + aside * 0.5, 8.5 - along * 0.5 + aside * 0.87)
            })
            .collect()
    };
    p.fill(&egg(7.5, 4.8), GREY);
    p.fill(&egg(6.5, 3.8), WHITE);
    p.disc(5.0, 9.5, 1.5, BLUE);
}

pub fn position(p: &Pen) {
    p.line(&[(0.5, 4.0), (15.0, 4.0)], 1.2, BLUE);
    p.line(&[(4.0, 0.5), (4.0, 15.0)], 1.2, BLUE);
    p.boxed(6.0, 6.0, 7.0, 7.0, YELLOW, BROWN);
}

pub fn size(p: &Pen) {
    p.boxed(1.5, 1.5, 13.0, 13.0, WHITE, BLUE);
    p.boxed(5.5, 5.5, 5.0, 5.0, YELLOW, BROWN);
    for (x, y) in [(8.0, 3.8), (12.2, 8.0), (8.0, 12.2), (3.8, 8.0)] {
        p.disc(x, y, 1.2, ORANGE);
    }
}

// The places in Select Photo.

pub fn back(p: &Pen) {
    p.fill(&[(2.0, 8.0), (8.0, 2.5), (8.0, 13.5)], BLUE);
    p.fill(&[(7.5, 6.0), (14.0, 6.0), (14.0, 10.0), (7.5, 10.0)], BLUE);
}

pub fn folder_up(p: &Pen) {
    folder(p);
    p.block_arrow(8.0, 5.0, true, GREEN);
}

pub fn folder(p: &Pen) {
    p.boxed(1.5, 3.0, 6.0, 4.0, SKY, FOLD);
    p.boxed(1.5, 5.0, 13.0, 8.5, SKY, FOLD);
}

pub fn drive(p: &Pen) {
    p.boxed(1.5, 6.0, 13.0, 6.0, PALE, DARK);
    p.disc(12.0, 9.0, 1.0, GREEN);
}

pub fn pictures_folder(p: &Pen) {
    p.boxed(1.0, 2.0, 6.0, 4.0, YELLOW, BROWN);
    p.boxed(1.0, 4.0, 14.0, 10.5, YELLOW, BROWN);
    p.picture(4.0, 6.0, 8.5, 6.5);
}

pub fn gallery(p: &Pen) {
    p.boxed(1.0, 1.0, 9.0, 9.0, WHITE, FOLD);
    p.disc(5.5, 4.5, 2.0, SKIN);
    p.fill(&[(2.5, 9.0), (4.0, 7.0), (7.0, 7.0), (8.5, 9.0)], RED);
    p.picture(6.0, 7.0, 9.0, 8.0);
}

pub fn documents_folder(p: &Pen) {
    p.boxed(1.0, 2.0, 6.0, 4.0, YELLOW, BROWN);
    p.boxed(1.0, 4.0, 14.0, 10.5, YELLOW, BROWN);
    p.sheet(4.5, 5.5, 7.0, 8.0);
}

pub fn computer(p: &Pen) {
    p.screen(SKY);
}
