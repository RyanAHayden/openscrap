//! A bendable caption: its letters stretched between a top and a bottom line, each of which may be
//! bent, and a colour blend that runs from the one line to the other (`research/text-look.md`).

use vello::kurbo::{Affine, BezPath, PathEl, Point, Rect, flatten};
use vello::peniko::{
    Blob, Brush, Extend, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality,
};

use super::PAPER_TILE_DPI;
use super::ribbon::{Track, smooth_ribbon_path, smooth_through};
use crate::model::{Rgba, TextItem};

/// How far the letters' drawn edges may be from their true curves, in letter pixels.
const LETTER_TOLERANCE: f64 = 0.05;
/// The longest straight piece of a line under or through the letters, in letter pixels.
const RULE_PIECE: f64 = 2.0;
/// How far a colour blend's idea of a line may be from the line, in page pixels: the original
/// blends between two very rough copies of the lines.
const BLEND_TOLERANCE: f64 = 50.0;
/// A colour blend is worked out at this many places an inch, and at most so many along a side.
const BLEND_PLACES: f64 = 50.0;
const BLEND_SIDE: f64 = 256.0;

/// The control points of a caption's top and bottom lines, in its box of `w` x `h` inches (the
/// box's own edges where a line has none), and how round each is.
fn lines(text: &TextItem, w: f64, h: f64) -> [(Vec<(f64, f64)>, f64); 2] {
    let line = |points: &[(f64, f64)], y: f64| {
        let edge = [(0.0, y), (1.0, y)];
        let points = if points.len() >= 2 { points } else { &edge };
        points.iter().map(|(x, y)| (x * w, y * h)).collect()
    };
    let round = text.style.smoothness;
    [
        (line(&text.lines.top, 0.0), round),
        (line(&text.lines.bottom, 1.0), text.lines.bottom_smoothness.unwrap_or(round)),
    ]
}

/// Letters and the lines under and through them (`rules`), both laid out over `width` x `height`
/// letter pixels from the top left, stretched between a caption's lines: across, each point keeps
/// its share of both lines' lengths; down, its share of the way between them. The rules bend with
/// the lines; the letters' own straight edges stay straight.
pub(super) fn bend(
    text: &TextItem,
    letters: &BezPath,
    rules: &BezPath,
    (width, height): (f64, f64),
    (w, h): (f64, f64),
) -> Option<BezPath> {
    let [top, bottom] = lines(text, w, h).map(|(points, smoothness)| {
        Track::new(&smooth_ribbon_path(&points, 1.0, 1.0, smoothness, false))
    });
    if top.length() <= 0.0 || bottom.length() <= 0.0 {
        return None;
    }
    let place = |p: Point| {
        let across = p.x / width;
        let from = top.at(across * top.length(), 0.0).0;
        from.lerp(bottom.at(across * bottom.length(), 0.0).0, p.y / height)
    };
    let mut path = BezPath::new();
    let mut last = Point::ORIGIN;
    let mut start = Point::ORIGIN;
    let mut add = |el: PathEl, piece: f64| match el {
        PathEl::MoveTo(p) => {
            path.move_to(place(p));
            (last, start) = (p, p);
        }
        PathEl::LineTo(p) => {
            let pieces = (last.distance(p) / piece).ceil().max(1.0);
            (1..=pieces as usize)
                .for_each(|i| path.line_to(place(last.lerp(p, i as f64 / pieces))));
            last = p;
        }
        PathEl::ClosePath => {
            let pieces = (last.distance(start) / piece).ceil().max(1.0);
            (1..pieces as usize)
                .for_each(|i| path.line_to(place(last.lerp(start, i as f64 / pieces))));
            path.close_path();
            last = start;
        }
        // Flattened away.
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    };
    flatten(letters, LETTER_TOLERANCE, |el| add(el, f64::INFINITY));
    flatten(rules, LETTER_TOLERANCE, |el| add(el, RULE_PIECE));
    Some(path)
}

/// The rough copy of a smooth line that the colour blend measures from, as the original's curves
/// are drawn at a hundredth of their size: a curve within [`BLEND_TOLERANCE`] of straight is its
/// ends and one point between them, any other is halved first. In inches.
fn rough_line(points: &[(f64, f64)], smoothness: f64) -> Vec<Point> {
    let mut points: Vec<Point> = points.iter().map(|&p| p.into()).collect();
    points.dedup();
    let mut out = Vec::new();
    let mut last = Point::ORIGIN;
    for el in smooth_through(&points, smoothness, false).elements() {
        match *el {
            PathEl::MoveTo(p) => last = p,
            PathEl::QuadTo(c, p) => {
                out.push(last);
                halve(&[last, c, p], &mut out, 0);
                last = p;
            }
            PathEl::CurveTo(a, b, p) => {
                out.push(last);
                halve(&[last, a, b, p], &mut out, 0);
                last = p;
            }
            PathEl::LineTo(p) => {
                out.push(last);
                last = p;
            }
            PathEl::ClosePath => {}
        }
    }
    out.push(last);
    out
}

/// Add the points between a curve's ends to its rough copy.
fn halve(curve: &[Point], out: &mut Vec<Point>, depth: usize) {
    let (first, last) = (curve[0], curve[curve.len() - 1]);
    let inner = &curve[1..curve.len() - 1];
    let chord = last - first;
    let away: f64 = inner.iter().map(|p| (*p - first).cross(chord).abs()).sum();
    if away * PAPER_TILE_DPI <= BLEND_TOLERANCE * chord.hypot() || depth >= 8 {
        out.push(match inner {
            [a, b] => a.midpoint(*b),
            _ => first.midpoint(last).midpoint(inner[0]),
        });
        return;
    }
    let (mut left, mut right) = (vec![first], vec![last]);
    let mut points = curve.to_vec();
    while points.len() > 1 {
        points = points.windows(2).map(|p| p[0].midpoint(p[1])).collect();
        left.push(points[0]);
        right.push(points[points.len() - 1]);
    }
    right.reverse();
    halve(&left, out, depth + 1);
    halve(&right, out, depth + 1);
}

/// The square of the distance from a point to a line of straight pieces.
fn distance_squared(p: Point, line: &[Point]) -> f64 {
    let piece = |ends: &[Point]| {
        let (way, to) = (ends[1] - ends[0], p - ends[0]);
        let length = way.hypot2();
        let along = if length > 0.0 { (to.dot(way) / length).clamp(0.0, 1.0) } else { 0.0 };
        (to - way * along).hypot2()
    };
    line.windows(2).map(piece).fold(f64::INFINITY, f64::min)
}

/// A bendable caption's colour blend over `room` (inches in its box), and where it goes: at each
/// place the second colour's part is the squared distance to the top line, out of the squared
/// distances to both.
pub(super) fn blend(text: &TextItem, room: Rect, (w, h): (f64, f64)) -> (Brush, Affine) {
    let [top, bottom] = lines(text, w, h).map(|(p, round)| rough_line(&p, round));
    let side = |inches: f64| (inches * BLEND_PLACES).ceil().clamp(1.0, BLEND_SIDE);
    let (across, down) = (side(room.width()), side(room.height()));
    let place = Affine::translate((room.x0, room.y0))
        * Affine::scale_non_uniform(room.width() / across, room.height() / down);
    let (one, two) = (text.colour, text.style.colour_two);
    let mut pixels = Vec::with_capacity((across * down) as usize * 4);
    for y in 0..down as usize {
        for x in 0..across as usize {
            let at = place * Point::new(x as f64 + 0.5, y as f64 + 0.5);
            let (a, b) = (distance_squared(at, &top), distance_squared(at, &bottom));
            let part = if a + b > 0.0 { a / (a + b) } else { 0.0 };
            pixels.extend(mix(one, two, part));
        }
    }
    let image = ImageData {
        data: Blob::from(pixels),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width: across as u32,
        height: down as u32,
    };
    let brush = ImageBrush::new(image).with_quality(ImageQuality::Medium).with_extend(Extend::Pad);
    (brush.into(), place)
}

fn mix(one: Rgba, two: Rgba, part: f64) -> [u8; 4] {
    let channel =
        |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * part).round() as u8;
    [channel(one.r, two.r), channel(one.g, two.g), channel(one.b, two.b), channel(one.a, two.a)]
}
