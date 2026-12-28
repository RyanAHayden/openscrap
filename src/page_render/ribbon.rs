//! Ribbon text: a curve through control points, and letters standing along it.

use vello::kurbo::{
    Affine, BezPath, Cap, Join, ParamCurve, ParamCurveNearest, PathEl, Point, Shape, Stroke,
    StrokeOpts, Vec2, flatten, stroke,
};

use super::PAPER_TILE_DPI;
use super::glyphs::{Letter, Letters, Rule, piece_points};
use super::text::Unit;
use crate::model::{OverlapMode, TextItem};

/// How far a ribbon's drawn line may be from its true curve, in inches.
const CURVE_TOLERANCE: f64 = 0.0005;

/// A ribbon's curve in its item's frame (inches, 0..w and 0..h), as a line of many short
/// straight pieces: the smooth curve through its control points (`curve`, fractions of the box;
/// empty: the default arch from the bottom-left corner over the top middle to the bottom-right
/// corner, as the original gives new ribbon text), at the original's default smoothness.
pub fn ribbon_path(curve: &[(f64, f64)], w: f64, h: f64) -> Vec<(f64, f64)> {
    smooth_ribbon_path(curve, w, h, 1.0, false)
}

/// [`ribbon_path`] with this smoothness (0: straight from point to point), and with its ends
/// connected when `closed`: the line then comes back to its start.
pub fn smooth_ribbon_path(
    curve: &[(f64, f64)],
    w: f64,
    h: f64,
    smoothness: f64,
    closed: bool,
) -> Vec<(f64, f64)> {
    let arch = [(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)];
    let mut points: Vec<Point> = if curve.len() >= 2 { curve } else { &arch }
        .iter()
        .map(|(fx, fy)| Point::new(fx * w, fy * h))
        .collect();
    points.dedup();
    let closed = closed && points.len() > 2;
    if closed && points.first() == points.last() {
        points.pop();
    }
    let mut out = Vec::new();
    let smooth = smooth_through(&points, smoothness, closed);
    flatten(&smooth, CURVE_TOLERANCE, |el| match el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => out.push((p.x, p.y)),
        _ => {}
    });
    out.dedup();
    out
}

/// The place on the smooth curve through these control points ([`smooth_ribbon_path`]) nearest to
/// `to`: where a control point put there goes among the others, the place, and how far it is.
pub fn nearest_on_ribbon(
    points: &[(f64, f64)],
    smoothness: f64,
    closed: bool,
    to: (f64, f64),
) -> Option<(usize, (f64, f64), f64)> {
    // Each point that is not on the one before it, and its index.
    let mut kept: Vec<(usize, Point)> = Vec::new();
    for (index, point) in points.iter().enumerate() {
        let point = Point::from(*point);
        if kept.last().is_none_or(|(_, last)| *last != point) {
            kept.push((index, point));
        }
    }
    let closed = closed && kept.len() > 2;
    let mut end = points.len();
    if closed && kept.first().map(|p| p.1) == kept.last().map(|p| p.1) {
        end = kept.pop()?.0;
    }
    let through: Vec<Point> = kept.iter().map(|(_, point)| *point).collect();
    let to = Point::from(to);
    // One piece of the curve goes from each point to the next.
    let pieces = smooth_through(&through, smoothness, closed);
    let near = pieces.segments().enumerate().map(|(at, piece)| {
        let near = piece.nearest(to, CURVE_TOLERANCE);
        let index = kept.get(at + 1).map_or(end, |(index, _)| *index);
        (index, piece.eval(near.t), near.distance_sq.sqrt())
    });
    near.min_by(|a, b| a.2.total_cmp(&b.2)).map(|(index, at, far)| (index, (at.x, at.y), far))
}

/// The curve through these points the original draws: each piece leaves and enters its points
/// along the line between the middles of the pieces around them, by `k` times that line's part on
/// its side. The first and last pieces of an open curve bend at one end only.
pub(super) fn smooth_through(p: &[Point], k: f64, closed: bool) -> BezPath {
    let mut path = BezPath::new();
    let n = p.len();
    let Some(first) = p.first() else { return path };
    path.move_to(*first);
    if n < 3 {
        p[1..].iter().for_each(|p| path.line_to(*p));
        return path;
    }
    // The two control points round `p[i]`: before it and after it.
    let controls = |i: usize| {
        let (before, at, after) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let (enter, leave) = (before.midpoint(at), at.midpoint(after));
        let (a, b) = (before.distance(at), at.distance(after));
        let on = enter.lerp(leave, a / (a + b));
        (at + (enter - on) * k, at + (leave - on) * k)
    };
    for i in 0..if closed { n } else { n - 1 } {
        let to = (i + 1) % n;
        let (leave, enter) = (controls(i).1, controls(to).0);
        if !closed && i == 0 {
            path.quad_to(enter, p[to]);
        } else if !closed && to == n - 1 {
            path.quad_to(leave, p[to]);
        } else {
            path.curve_to(leave, enter, p[to]);
        }
    }
    path
}

/// A line of straight pieces, and how far along it each of its points is.
pub(super) struct Track {
    points: Vec<Point>,
    along: Vec<f64>,
}

impl Track {
    pub(super) fn new(points: &[(f64, f64)]) -> Track {
        let points: Vec<Point> = points.iter().map(|&p| p.into()).collect();
        let mut length = 0.0;
        let along = std::iter::once(0.0)
            .chain(points.windows(2).map(|p| {
                length += p[0].distance(p[1]);
                length
            }))
            .collect();
        Track { points, along }
    }

    pub(super) fn length(&self) -> f64 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// The point `d` along the line and `below` to its right hand, and the way the line runs there.
    /// Before its start and past its end the line goes on straight.
    pub(super) fn at(&self, d: f64, below: f64) -> (Point, Vec2) {
        let last = self.points.len().saturating_sub(2);
        let i = self.along.partition_point(|a| *a <= d).saturating_sub(1).min(last);
        let (Some(a), Some(b)) = (self.points.get(i), self.points.get(i + 1)) else {
            return (self.points.first().copied().unwrap_or_default(), Vec2::new(1.0, 0.0));
        };
        let way = (*b - *a) / (self.along[i + 1] - self.along[i]);
        (*a + way * (d - self.along[i]) + Vec2::new(-way.y, way.x) * below, way)
    }
}

/// The space a letter takes on the page, to see whether it overlaps another.
struct Place {
    middle: Point,
    /// Half its box's width and height.
    half: (f64, f64),
    /// The smallest polygon with no dents round it.
    hull: Vec<Point>,
}

impl Place {
    /// A letter's place, moved there by `place` (from letter pixels). A space takes a square.
    fn new(letter: &Letter, place: Affine, scale: f64) -> Place {
        let [left, top, right, bottom] = match letter.character {
            ' ' => [0.0, -letter.advance, letter.advance, 0.0],
            _ => letter.bounds,
        };
        let half = ((right - left) / 2.0, (bottom - top) / 2.0);
        let points = if letter.character == ' ' {
            [(left, top), (right, top), (right, bottom), (left, bottom)].map(Point::from).to_vec()
        } else {
            // The original counts a curve's control points too, not only the ink.
            letter.path.iter().flat_map(piece_points).collect()
        };
        Place {
            middle: place * Point::new(left + half.0, top + half.1),
            half: (half.0 * scale, half.1 * scale),
            hull: hull(points.into_iter().map(|p| place * p).collect()),
        }
    }

    fn overlaps(&self, other: &Place) -> bool {
        let apart = self.middle.distance_squared(other.middle);
        let inner = |p: &Place| p.half.0.min(p.half.1);
        if apart < (inner(self) + inner(other)).powi(2) {
            return true;
        }
        let outer = (self.half.0 + other.half.0).hypot(self.half.1 + other.half.1);
        apart < outer * outer && hulls_meet(&self.hull, &other.hull)
    }
}

/// The smallest polygon with no dents round some points.
fn hull(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let half = |points: &mut dyn Iterator<Item = &Point>| {
        let mut side: Vec<Point> = Vec::new();
        for p in points {
            while let [.., a, b] = side[..]
                && (b - a).cross(*p - b) <= 0.0
            {
                side.pop();
            }
            side.push(*p);
        }
        side.pop();
        side
    };
    let mut out = half(&mut points.iter());
    out.extend(half(&mut points.iter().rev()));
    out
}

/// Whether two polygons with no dents touch: no side of either has them apart.
fn hulls_meet(a: &[Point], b: &[Point]) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let span = |points: &[Point], way: Vec2| {
        points
            .iter()
            .map(|p| p.to_vec2().dot(way))
            .fold((f64::MAX, f64::MIN), |(low, high), v| (low.min(v), high.max(v)))
    };
    let parts = |polygon: &[Point]| {
        let next = polygon.iter().cycle().skip(1);
        polygon.iter().zip(next).any(|(p, q)| {
            let way = (*q - *p).turn_90();
            let ((a0, a1), (b0, b1)) = (span(a, way), span(b, way));
            a1 < b0 || b1 < a0
        })
    };
    !parts(a) && !parts(b)
}

/// Which letters before one at `at` it must not overlap, as the first of them.
fn first_kept_apart(letters: &[std::rc::Rc<Letter>], at: usize, mode: OverlapMode) -> usize {
    let is_space = |i: usize| letters[i].character == ' ';
    let word_start = |mut i: usize| {
        while i > 0 && !is_space(i - 1) {
            i -= 1;
        }
        i
    };
    let first = match mode {
        OverlapMode::AdjacentCharacters => at,
        OverlapMode::WithinWords if is_space(at) => at,
        OverlapMode::WithinWords => word_start(at),
        OverlapMode::AdjacentWords => {
            let mut i = if is_space(at) { at } else { word_start(at) };
            while i > 0 && is_space(i - 1) {
                i -= 1;
            }
            word_start(i)
        }
        OverlapMode::WholeText => 0,
    };
    first.min(at.saturating_sub(1))
}

/// Ribbon text's letters, then its lines, in its item's frame (inches), as the original sets them:
/// each letter stands on the curve, turned with it where its middle is, from the curve's start; the
/// first that does not fit ends the text. `scale` is inches per letter pixel.
pub(super) fn ribbon_units(
    text: &TextItem,
    letters: &Letters,
    scale: f64,
    path: &[(f64, f64)],
) -> Vec<Unit> {
    let mut units = Vec::new();
    let style = &text.style;
    let track = Track::new(path);
    if track.length() <= 0.0 || letters.letters.is_empty() {
        return units;
    }
    let below = style.below_curve;
    let rise = letters.cap_height.max(letters.ascent);
    let gap = if style.prevent_overlapping { letters.gap.max(0.0) } else { letters.gap };
    let letters = Letters { gap, ..letters.clone() };
    let first_step = super::glyphs::EM * scale / 8.0;
    let last_step = first_step.min(0.5 / PAPER_TILE_DPI);
    let count = letters.letters.len();
    let mut places: Vec<Place> = Vec::new();
    let mut x = letters.indent(0) * scale;
    let mut cut = false;
    for (i, letter) in letters.letters.iter().enumerate() {
        x += letters.kerning[i] * scale;
        let half = letter.advance * scale / 2.0;
        let place_at = |x: f64| {
            // It leans as the line between where its two ends would be.
            let ends = track.at(x + 2.0 * half, below).0 - track.at(x, below).0;
            let (at, along) = track.at(x + half, below);
            let way = if ends.hypot() > 0.0 { ends.normalize() } else { along };
            Affine::new([way.x, way.y, -way.y, way.x, at.x, at.y])
                * Affine::translate((-half, 0.0))
                * Affine::scale(scale)
        };
        if style.prevent_overlapping && !places.is_empty() {
            let near = &places[first_kept_apart(&letters.letters, i, style.overlap_mode)..];
            let overlaps = |x: f64| {
                let here = Place::new(letter, place_at(x), scale);
                near.iter().any(|p| here.overlaps(p))
            };
            // On in steps until it is clear, then back by half steps to where it just is.
            let (mut step, mut moved) = (first_step, false);
            while x <= track.length() {
                if overlaps(x) {
                    moved = true;
                    x += step;
                } else if !moved || step == last_step {
                    break;
                } else {
                    x -= step;
                    step = (step / 2.0).max(last_step);
                    x += step;
                }
            }
        }
        let next = x + letters.step(i, i + 1 == count) * scale;
        if next > track.length() + 1e-9 {
            cut = true;
            break;
        }
        let place = place_at(x);
        places.push(Place::new(letter, place, scale));
        if !letter.path.is_empty() {
            units.push(Unit {
                path: place * &letter.path,
                // The blend runs down the letter, whichever way it is turned.
                top: place * Point::new(0.0, -rise),
                bottom: place * Point::ORIGIN,
                height: letters.height * scale,
            });
        }
        x = next;
    }
    let end = if cut { x - letters.gap * scale } else { x };
    let rules =
        [(style.underline, letters.underline), (style.strikethrough, letters.strikethrough)];
    for (_, rule) in rules.into_iter().filter(|(on, _)| *on) {
        units.extend(ribbon_rule(
            &track,
            rule,
            scale,
            below,
            end,
            (rise * scale, letters.height * scale),
        ));
    }
    units
}

/// A line under or through ribbon text's letters: it follows the curve from its start to `end`.
fn ribbon_rule(
    track: &Track,
    rule: Rule,
    scale: f64,
    below: f64,
    end: f64,
    (rise, height): (f64, f64),
) -> Option<Unit> {
    let thickness = rule.thickness * scale;
    if end <= 0.0 || thickness <= 0.0 {
        return None;
    }
    let y = below - rule.above * scale + thickness / 2.0;
    let mut line = BezPath::new();
    line.move_to(track.at(0.0, y).0);
    for d in track.along.iter().copied().filter(|d| *d > 0.0 && *d < end) {
        line.line_to(track.at(d, y).0);
    }
    line.line_to(track.at(end, y).0);
    let style = Stroke::new(thickness).with_join(Join::Round).with_caps(Cap::Butt);
    let path = stroke(line.path_elements(0.001), &style, &StrokeOpts::default(), 0.0005);
    let (at, way) = track.at(0.0, 0.0);
    let up = Vec2::new(-way.y, way.x);
    Some(Unit { path, top: at - up * rise, bottom: at, height })
}
