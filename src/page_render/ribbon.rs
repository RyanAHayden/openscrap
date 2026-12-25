//! Ribbon text: a curve through control points, and letters standing along it.

use parley::{Layout, PositionedLayoutItem};
use vello::kurbo::Affine;
use vello::peniko::{Color, Fill};
use vello::{Glyph, Scene};

use super::POINTS_PER_INCH;

/// How many straight pieces each piece of a ribbon curve between two control points is drawn
/// with.
const RIBBON_STEPS: usize = 32;

/// A ribbon's curve in its item's frame (inches, 0..w and 0..h), as a line of many short
/// straight pieces: the smooth curve through its control points (`curve`, fractions of the box;
/// empty: the default arch from the bottom-left corner over the top middle to the bottom-right
/// corner, as the original gives new ribbon text).
pub fn ribbon_path(curve: &[(f64, f64)], w: f64, h: f64) -> Vec<(f64, f64)> {
    let arch = [(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)];
    let control: Vec<(f64, f64)> = if curve.len() >= 2 { curve.to_vec() } else { arch.to_vec() }
        .into_iter()
        .map(|(fx, fy)| (fx * w, fy * h))
        .collect();
    smooth_through(&control)
}

/// The smooth curve through these points (a Catmull-Rom spline, the original's smoothness 1),
/// as a line of short straight pieces.
fn smooth_through(p: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let n = p.len();
    if n < 3 {
        return p.to_vec();
    }
    // The direction the curve leaves each point in: along the line from the point before it to
    // the point after it (at the ends, towards the next or from the last).
    let tangent = |i: usize| {
        let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
        let k = if i == 0 || i == n - 1 { 1.0 } else { 0.5 };
        ((b.0 - a.0) * k, (b.1 - a.1) * k)
    };
    let mut out = vec![p[0]];
    for i in 0..n - 1 {
        let (p0, p1, m0, m1) = (p[i], p[i + 1], tangent(i), tangent(i + 1));
        for step in 1..=RIBBON_STEPS {
            let u = step as f64 / RIBBON_STEPS as f64;
            let (u2, u3) = (u * u, u * u * u);
            let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
            let h10 = u3 - 2.0 * u2 + u;
            let h01 = -2.0 * u3 + 3.0 * u2;
            let h11 = u3 - u2;
            out.push((
                h00 * p0.0 + h10 * m0.0 + h01 * p1.0 + h11 * m1.0,
                h00 * p0.1 + h10 * m0.1 + h01 * p1.1 + h11 * m1.1,
            ));
        }
    }
    out
}

/// The point at distance `d` along a line of straight pieces, and the angle of the piece it is on
/// (radians). Before the start or past the end, the line goes on straight.
fn point_along(path: &[(f64, f64)], d: f64) -> ((f64, f64), f64) {
    let mut left = d;
    // Only pieces with a length: a zero-length one has no direction.
    let pieces: Vec<usize> = (0..path.len().saturating_sub(1))
        .filter(|&i| (path[i + 1].0 - path[i].0).hypot(path[i + 1].1 - path[i].1) > 0.0)
        .collect();
    for (n, &i) in pieces.iter().enumerate() {
        let (a, b) = (path[i], path[i + 1]);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        if left <= len || n + 1 == pieces.len() {
            let f = left / len;
            let at = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            return (at, (b.1 - a.1).atan2(b.0 - a.0));
        }
        left -= len;
    }
    (path.first().copied().unwrap_or((0.0, 0.0)), 0.0)
}

/// How far below a ribbon's curve its letters' baseline sits, in ems of its font: 15 page pixels
/// for the crafty template's 166.7-pixel kawoszeh, measured in the running original at 100% zoom
/// (T26, `research/ribbon-text.md`).
pub const RIBBON_BASELINE_BELOW: f32 = 0.09;

/// Draw a one-line layout along a path in an item's frame (inches), placed on the page by `t`:
/// each glyph stands just below the path ([`RIBBON_BASELINE_BELOW`]), turned with it where its
/// middle is, and the words start at the path's start, as the original draws them.
pub(super) fn draw_on_path(
    s: &mut Scene,
    t: Affine,
    layout: &Layout<()>,
    colour: Color,
    path: &[(f64, f64)],
) {
    let start = 0.0;
    let Some(line) = layout.lines().next() else { return };
    let baseline = line.metrics().baseline;
    for item in line.items() {
        let PositionedLayoutItem::GlyphRun(run) = item else { continue };
        let font_run = run.run();
        let coords: Vec<i16> = font_run.normalized_coords().iter().map(|c| c.to_bits()).collect();
        for g in run.positioned_glyphs() {
            let half = f64::from(g.advance) / 2.0;
            let middle = start + (f64::from(g.x) + half) / POINTS_PER_INCH;
            let (at, angle) = point_along(path, middle);
            let below = RIBBON_BASELINE_BELOW * font_run.font_size();
            let place = t
                * Affine::translate(at)
                * Affine::rotate(angle)
                * Affine::scale(1.0 / POINTS_PER_INCH);
            s.draw_glyphs(font_run.font())
                .font_size(font_run.font_size())
                .transform(place)
                .normalized_coords(&coords)
                .brush(colour)
                .draw(
                    Fill::NonZero,
                    std::iter::once(Glyph { id: g.id, x: -half as f32, y: g.y - baseline + below }),
                );
        }
    }
}
