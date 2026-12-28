//! Draws the photo shapes openscrap comes with (`assets/Gallery/Images/Shapes`).
//!
//! A shape is a grey PNG that Custom shape stretches over a picture: white keeps the picture,
//! black cuts it away, grey shows it partly. Every shape here is our own drawing, made of curves
//! and lines; nothing is read from a file. The same code always draws the same shapes, so the
//! files can be made again: see `tests/builtin_shapes.rs`.

use std::f64::consts::{PI, TAU};
use std::fs;
use std::path::Path;

use image::{GrayImage, Luma, Rgb, RgbImage, imageops};
use vello::kurbo::{
    Affine, BezPath, Cap, Circle, Ellipse, Join, PathEl, Point, Rect, RoundedRect, Shape as _,
    Stroke, StrokeOpts, Vec2, flatten, stroke,
};

mod faded;

/// The longer side of every shape, in pixels: an 8 inch photo at 200 pixels per inch.
pub const LONG_SIDE: u32 = 1600;
/// The width and height of a set's icon.
pub const ICON_SIDE: u32 = 100;
/// The black border that keeps a shape's edge off the picture's edge, in pixels.
const MARGIN: f64 = 4.0;
/// How far a flattened curve may be from the true one, in pixels.
const TOLERANCE: f64 = 0.05;
/// Lines looked at in each row of pixels.
const SUBROWS: usize = 16;

/// One shape: its file name without `.png`, and its drawing.
pub struct Shape {
    pub name: &'static str,
    art: Art,
}

/// How a shape is made.
enum Art {
    /// Filled paths.
    Paths(fn() -> Drawing),
    /// A grey worked out for each pixel.
    Fade(fn() -> GrayImage),
}

impl Shape {
    /// The mask, [`LONG_SIDE`] pixels on its longer side.
    pub fn render(&self) -> GrayImage {
        match self.art {
            Art::Paths(draw) => draw().render(LONG_SIDE),
            Art::Fade(draw) => draw(),
        }
    }
}

/// A set: one folder of shapes.
pub struct ShapeSet {
    pub name: &'static str,
    pub shapes: &'static [Shape],
    /// The four shapes on the set's icon, and its background colour.
    icon: ([&'static str; 4], [u8; 3]),
}

impl ShapeSet {
    /// The set's `_sbmax.jpg`: four of its shapes in colour.
    pub fn render_icon(&self) -> RgbImage {
        const INKS: [[u8; 3]; 4] = [[214, 84, 92], [46, 125, 140], [232, 160, 52], [104, 88, 150]];
        let (names, paper) = self.icon;
        let mut icon = RgbImage::from_pixel(ICON_SIDE, ICON_SIDE, Rgb(paper));
        let (cell, inside) = (ICON_SIDE / 2, ICON_SIDE / 2 - 10);
        for (i, name) in (0..).zip(names) {
            let shape = self.shapes.iter().find(|s| s.name == name).expect("an icon's shape");
            let mask = shape.render();
            let scale = f64::from(inside) / f64::from(LONG_SIDE);
            let side = |v: u32| ((f64::from(v) * scale).round() as u32).max(1);
            let (w, h) = (side(mask.width()), side(mask.height()));
            let small = imageops::thumbnail(&mask, w, h);
            // A little closer together than the middles of the quarters.
            let at = |i: u32, size: u32| i * (cell - 4) + 4 + (cell - size) / 2;
            let (left, top) = (at(i % 2, w), at(i / 2, h));
            for (x, y, Luma([keep])) in small.enumerate_pixels() {
                let under = icon.get_pixel_mut(left + x, top + y);
                for (c, ink) in under.0.iter_mut().zip(INKS[i as usize]) {
                    let (k, was) = (u32::from(*keep), u32::from(*c));
                    *c = ((was * (255 - k) + u32::from(ink) * k + 127) / 255) as u8;
                }
            }
        }
        icon
    }
}

/// Writes every set into this folder: `<set>/<shape>.png` and `<set>/_sbmax.jpg`.
pub fn write_all(to: &Path) -> image::ImageResult<()> {
    for set in &SETS {
        let folder = to.join(set.name);
        fs::create_dir_all(&folder)?;
        for shape in set.shapes {
            let file = fs::File::create(folder.join(format!("{}.png", shape.name)))?;
            let png = image::codecs::png::PngEncoder::new_with_quality(
                std::io::BufWriter::new(file),
                image::codecs::png::CompressionType::Best,
                image::codecs::png::FilterType::Adaptive,
            );
            shape.render().write_with_encoder(png)?;
        }
        let file = fs::File::create(folder.join("_sbmax.jpg"))?;
        let jpeg = image::codecs::jpeg::JpegEncoder::new_with_quality(file, 92);
        set.render_icon().write_with_encoder(jpeg)?;
    }
    Ok(())
}

macro_rules! shapes {
    ($($name:literal => $draw:expr),* $(,)?) => { &[$(Shape { name: $name, art: Art::Paths($draw) }),*] };
}

/// Every shape, by set.
pub static SETS: [ShapeSet; 5] = [
    ShapeSet {
        name: "Basic",
        icon: (["Circle", "Rounded Square", "Hexagon", "Diamond"], [250, 243, 230]),
        shapes: shapes! {
            "Circle" => || Drawing::of(circle(50.0, 50.0, 50.0)),
            "Oval" => || Drawing::of(oval(75.0, 50.0, 75.0, 50.0)),
            "Oval Tall" => || Drawing::of(oval(50.0, 75.0, 50.0, 75.0)),
            "Rounded Square" => || Drawing::of(round_rect(0.0, 0.0, 100.0, 100.0, 14.0)),
            "Rounded Rectangle" => || Drawing::of(round_rect(0.0, 0.0, 150.0, 100.0, 14.0)),
            "Rounded Rectangle Tall" => || Drawing::of(round_rect(0.0, 0.0, 100.0, 150.0, 14.0)),
            "Pill" => || Drawing::of(round_rect(0.0, 0.0, 200.0, 100.0, 50.0)),
            "Arch" => || Drawing::of(svg("M0 150 V50 A50 50 0 0 1 100 50 V150 Z")),
            "Half Circle" => || Drawing::of(svg("M0 50 A50 50 0 0 1 100 50 Z")),
            "Quarter Circle" => || Drawing::of(svg("M0 100 V0 A100 100 0 0 1 100 100 Z")),
            "Triangle" => || Drawing::of(rounded(&regular(3, 50.0), 3.0)),
            "Diamond" => || Drawing::of(rounded(&regular(4, 50.0), 2.0)),
            "Pentagon" => || Drawing::of(rounded(&regular(5, 50.0), 2.0)),
            "Hexagon" => || Drawing::of(rounded(&regular(6, 50.0), 2.0)),
            "Octagon" => || {
                Drawing::of(Affine::rotate(PI / 8.0) * rounded(&regular(8, 50.0), 2.0))
            },
            "Parallelogram" => || {
                Drawing::of(rounded(&points(&[(30, 0), (150, 0), (120, 90), (0, 90)]), 2.0))
            },
            "Plus" => plus,
        },
    },
    faded::SET,
    ShapeSet {
        name: "Fancy",
        icon: (["Heart", "Star", "Flower", "Badge"], [240, 246, 238]),
        shapes: shapes! {
            "Heart" => || Drawing::of(heart()),
            "Heart Pair" => heart_pair,
            "Star" => || Drawing::of(rounded(&star(5, 50.0, 20.5), 0.6)),
            "Star Rounded" => || Drawing::of(rounded(&star(5, 50.0, 27.0), 8.0)),
            "Star Six Point" => || Drawing::of(rounded(&star(6, 50.0, 28.9), 0.6)),
            "Sparkle" => || {
                Drawing::of(svg("M50 0 C58 28 72 42 100 50 C72 58 58 72 50 100 \
                                 C42 72 28 58 0 50 C28 42 42 28 50 0 Z"))
            },
            "Burst" => || Drawing::of(polygon(&star(12, 50.0, 36.0))),
            "Burst Fine" => || Drawing::of(polygon(&star(32, 50.0, 43.0))),
            "Badge" => || Drawing::of(petals(16, 45.0, 9.0)),
            "Rosette" => rosette,
            "Flower" => || Drawing::of(petals(5, 28.0, 20.0)),
            "Daisy" => daisy,
            "Quatrefoil" => || Drawing::of(petals(4, 25.0, 25.0)),
            "Lantern" => || {
                Drawing::of(svg("M50 0 C54 14 64 20 78 22 C80 36 86 46 100 50 C86 54 80 64 78 78 \
                                 C64 80 54 86 50 100 C46 86 36 80 22 78 C20 64 14 54 0 50 \
                                 C14 46 20 36 22 22 C36 20 46 14 50 0 Z"))
            },
            "Pebble" => || {
                Drawing::of(svg("M62 3 C88 6 118 20 122 48 C126 76 104 98 72 98 \
                                 C44 98 6 94 1 62 C-4 30 30 -1 62 3 Z"))
            },
            "Shield" => || {
                Drawing::of(svg("M50 0 C62 9 80 13 98 12 C102 58 88 96 50 116 \
                                 C12 96 -2 58 2 12 C20 13 38 9 50 0 Z"))
            },
        },
    },
    ShapeSet {
        name: "Frames",
        icon: (["Postage Stamp", "Polaroid", "Scalloped Oval", "Torn Edges"], [236, 242, 248]),
        shapes: shapes! {
            "Scalloped Rectangle" => || scalloped_rect(150.0, 100.0, 12, 8),
            "Scalloped Square" => || scalloped_rect(100.0, 100.0, 9, 9),
            "Scalloped Oval" => scalloped_oval,
            "Postage Stamp" => postage_stamp,
            "Polaroid" => polaroid,
            "Torn Edges" => || torn(1500.0, 1000.0, [true; 4], 11),
            "Torn Edges Tall" => || torn(1000.0, 1500.0, [true; 4], 23),
            "Torn Strip" => || torn(1600.0, 640.0, [true, false, true, false], 37),
            "Deckled Edge" => deckled,
            "Wavy Edge" => || wavy_rect(150.0, 100.0),
            "Zigzag Edge" => zigzag_rect,
            "Ticket" => ticket,
            "Plaque" => plaque,
            "Film Strip" => film_strip,
            "Inner Line" => inner_line,
            "Window Panes" => window_panes,
            "Brush Strokes" => brush_strokes,
            "Soft Rectangle" => soft_rectangle,
            "Soft Oval" => soft_oval,
        },
    },
    ShapeSet {
        name: "Objects",
        icon: (["Speech Bubble Round", "Leaf", "Gift Tag Tall", "Cloud"], [250, 238, 238]),
        shapes: shapes! {
            "Speech Bubble Round" => || {
                Drawing::of(oval(75.0, 48.0, 75.0, 48.0))
                    .add(svg("M30 78 C32 98 24 112 10 122 C36 122 58 110 68 88 Z"))
            },
            "Speech Bubble Box" => || {
                Drawing::of(round_rect(0.0, 0.0, 150.0, 92.0, 14.0))
                    .add(svg("M32 84 V120 L66 84 Z"))
            },
            "Thought Bubble" => || {
                cloud().add(circle(34.0, 106.0, 9.0)).add(circle(18.0, 122.0, 5.5))
            },
            "Cloud" => cloud,
            "Leaf" => leaf,
            "Leaf Lobed" => lobed_leaf,
            "Gift Tag" => || gift_tag(false),
            "Gift Tag Tall" => || gift_tag(true),
            "Round Tag" => || {
                Drawing::of(circle(50.0, 50.0, 50.0)).cut(circle(50.0, 11.0, 4.5))
            },
            "Ribbon Banner" => ribbon_banner,
            "Swallowtail Banner" => || {
                Drawing::of(polygon(&points(
                    &[(0, 0), (180, 0), (160, 30), (180, 60), (0, 60), (20, 30)],
                )))
            },
            "Pennant" => || {
                Drawing::of(polygon(&points(&[(0, 0), (90, 0), (90, 130), (45, 100), (0, 130)])))
            },
            "Moon" => || {
                Drawing::of(svg("M62 0 A50 50 0 1 0 98 68 A42 42 0 0 1 62 0 Z"))
            },
            "Sun" => sun,
            "Drop" => || {
                Drawing::of(svg("M40 0 C52 26 80 50 80 80 A40 40 0 0 1 0 80 C0 50 28 26 40 0 Z"))
            },
            "Crown" => crown,
            "House" => house,
            "Hot Air Balloon" => hot_air_balloon,
            "Butterfly" => butterfly,
            "Puzzle Piece" => puzzle_piece,
            "Paw Print" => paw_print,
            "Pine Tree" => pine_tree,
        },
    },
];

/// Paths laid over one another, in any unit: each keeps or cuts where it is.
struct Drawing {
    layers: Vec<(BezPath, f32)>,
    /// How far the edges are blurred, in the drawing's unit. The blur stays inside the mask.
    soft: f64,
}

impl Drawing {
    fn of(path: BezPath) -> Drawing {
        Drawing { layers: vec![(path, 1.0)], soft: 0.0 }
    }

    /// Keep the picture here too.
    fn add(self, path: BezPath) -> Drawing {
        self.shade(path, 1.0)
    }

    /// Cut the picture away here.
    fn cut(self, path: BezPath) -> Drawing {
        self.shade(path, 0.0)
    }

    /// Show this share of the picture here.
    fn shade(mut self, path: BezPath, keep: f32) -> Drawing {
        self.layers.push((path, keep));
        self
    }

    fn soft(self, soft: f64) -> Drawing {
        Drawing { soft, ..self }
    }

    /// The mask that just holds the drawing.
    fn render(&self, long_side: u32) -> GrayImage {
        let kept = self.layers.iter().filter(|(_, keep)| *keep > 0.0);
        let bounds = kept.map(|(path, _)| path.bounding_box()).reduce(|a, b| a.union(b));
        let bounds = bounds.expect("a drawing keeps something").inflate(self.soft, self.soft);
        let inside = f64::from(long_side) - 2.0 * MARGIN;
        let scale = inside / bounds.width().max(bounds.height());
        let side = |v: f64| (v * scale + 2.0 * MARGIN).round() as u32;
        let (w, h) = (side(bounds.width()), side(bounds.height()));
        let place = Affine::translate((MARGIN, MARGIN))
            * Affine::scale(scale)
            * Affine::translate(-bounds.origin().to_vec2());
        let mut mask = vec![0.0f32; w as usize * h as usize];
        for (path, keep) in &self.layers {
            paint(&mut mask, w as usize, &(place * path), *keep);
        }
        if self.soft > 0.0 {
            blur(&mut mask, w as usize, self.soft * scale);
        }
        let grey = mask.iter().map(|v| (v * 255.0).round().clamp(0.0, 255.0) as u8).collect();
        GrayImage::from_raw(w, h, grey).expect("a grey for each pixel")
    }
}

/// Lays a filled path over the mask. Each pixel moves toward `keep` by the share of it inside.
fn paint(mask: &mut [f32], width: usize, path: &BezPath, keep: f32) {
    let height = mask.len() / width;
    let mut crossings: Vec<Vec<(f64, i32)>> = vec![Vec::new(); height * SUBROWS];
    let row_of = |y: f64| (y * SUBROWS as f64 - 0.5).ceil().clamp(0.0, (height * SUBROWS) as f64);
    let mut edge = |a: Point, b: Point| {
        let (top, bottom, way) = if a.y < b.y { (a, b, 1) } else { (b, a, -1) };
        let rows = row_of(top.y) as usize..row_of(bottom.y) as usize;
        for (row, line) in rows.clone().zip(&mut crossings[rows]) {
            let y = (row as f64 + 0.5) / SUBROWS as f64;
            let x = top.x + (bottom.x - top.x) * (y - top.y) / (bottom.y - top.y);
            line.push((x, way));
        }
    };
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    flatten(path, TOLERANCE, |part| match part {
        PathEl::MoveTo(p) => {
            edge(last, start);
            (start, last) = (p, p);
        }
        PathEl::LineTo(p) => {
            edge(last, p);
            last = p;
        }
        PathEl::ClosePath => {
            edge(last, start);
            last = start;
        }
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => unreachable!("flattened"),
    });
    edge(last, start);

    let mut inside = vec![0.0f32; width];
    let rows = crossings.as_chunks_mut::<SUBROWS>().0;
    for (row, lines) in mask.chunks_exact_mut(width).zip(rows) {
        inside.fill(0.0);
        for line in lines {
            line.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut winding, mut from) = (0, 0.0);
            for &(x, way) in line.iter() {
                if winding == 0 {
                    from = x;
                }
                winding += way;
                if winding == 0 {
                    cover(&mut inside, from, x);
                }
            }
        }
        for (pixel, share) in row.iter_mut().zip(&inside) {
            *pixel += (keep - *pixel) * (share / SUBROWS as f32).min(1.0);
        }
    }
}

/// Adds to each pixel the share of it between two places on its row.
fn cover(row: &mut [f32], from: f64, to: f64) {
    let (from, to) = (from.max(0.0), to.min(row.len() as f64));
    if to <= from {
        return;
    }
    let (first, last) = (from as usize, (to.ceil() as usize).min(row.len()));
    for (x, pixel) in (first..last).zip(&mut row[first..last]) {
        *pixel += (to.min(x as f64 + 1.0) - from.max(x as f64)) as f32;
    }
}

/// A smooth blur that reaches `reach` pixels: three passes of a plain average each way.
fn blur(mask: &mut [f32], width: usize, reach: f64) {
    let radius = (reach / 3.0).floor() as usize;
    let height = mask.len() / width;
    let mut average = |start: usize, step: usize, count: usize| {
        let line: Vec<f32> = (0..count).map(|i| mask[start + i * step]).collect();
        let at = |i: usize| f64::from(line.get(i).copied().unwrap_or(0.0));
        let mut sum: f64 = (0..radius).map(at).sum();
        for i in 0..count {
            sum += at(i + radius);
            mask[start + i * step] = (sum / (2 * radius + 1) as f64) as f32;
            if i >= radius {
                sum -= at(i - radius);
            }
        }
    };
    for _ in 0..3 {
        (0..height).for_each(|y| average(y * width, 1, width));
        (0..width).for_each(|x| average(x, width, height));
    }
}

// Paths. The unit is up to each drawing; y goes down.

fn svg(path: &str) -> BezPath {
    BezPath::from_svg(path).expect("a path written here")
}

fn circle(x: f64, y: f64, r: f64) -> BezPath {
    Circle::new((x, y), r).to_path(0.001)
}

fn oval(x: f64, y: f64, rx: f64, ry: f64) -> BezPath {
    Ellipse::new((x, y), (rx, ry), 0.0).to_path(0.001)
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    Rect::new(x0, y0, x1, y1).to_path(0.001)
}

fn round_rect(x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> BezPath {
    RoundedRect::new(x0, y0, x1, y1, r).to_path(0.001)
}

/// A line of this width along a path, with round ends.
fn line(along: &BezPath, width: f64) -> BezPath {
    let style = Stroke::new(width).with_caps(Cap::Round).with_join(Join::Round);
    stroke(along, &style, &StrokeOpts::default(), 0.01)
}

fn points(at: &[(i32, i32)]) -> Vec<Point> {
    at.iter().map(|&(x, y)| Point::new(x.into(), y.into())).collect()
}

fn polygon(corners: &[Point]) -> BezPath {
    let mut path = BezPath::new();
    path.move_to(corners[0]);
    corners[1..].iter().for_each(|&p| path.line_to(p));
    path.close_path();
    path
}

/// A polygon whose corners start to turn this far from their points.
fn rounded(corners: &[Point], turn: f64) -> BezPath {
    let mut path = BezPath::new();
    for (i, &corner) in corners.iter().enumerate() {
        let before = corners[(i + corners.len() - 1) % corners.len()];
        let after = corners[(i + 1) % corners.len()];
        let start = corner + (before - corner).normalize() * turn;
        if i == 0 {
            path.move_to(start)
        } else {
            path.line_to(start)
        }
        path.quad_to(corner, corner + (after - corner).normalize() * turn);
    }
    path.close_path();
    path
}

/// The point this far from the middle, `turn` (0 to 1) of the way round from the top.
fn around(turn: f64, far: f64) -> Point {
    (Vec2::from_angle(turn * TAU - PI / 2.0) * far).to_point()
}

/// A polygon with equal sides, a corner at the top.
fn regular(sides: u32, far: f64) -> Vec<Point> {
    (0..sides).map(|i| around(f64::from(i) / f64::from(sides), far)).collect()
}

fn star(tips: u32, far: f64, near: f64) -> Vec<Point> {
    let corner =
        |i| around(f64::from(i) / f64::from(tips * 2), if i % 2 == 0 { far } else { near });
    (0..tips * 2).map(corner).collect()
}

/// Circles in a ring round the middle, which is filled.
fn petals(count: u32, far: f64, r: f64) -> BezPath {
    let mut path = circle(0.0, 0.0, far);
    for i in 0..count {
        let at = around(f64::from(i) / f64::from(count), far);
        path.extend(circle(at.x, at.y, r));
    }
    path
}

/// The other half of a drawing whose middle is at this x.
fn mirrored(path: &BezPath, middle: f64) -> BezPath {
    Affine::new([-1.0, 0.0, 0.0, 1.0, 2.0 * middle, 0.0]) * path
}

// Fancy and Basic.

fn plus() -> Drawing {
    let (a, b, c) = (33, 67, 100);
    let corners = [
        (a, 0),
        (b, 0),
        (b, a),
        (c, a),
        (c, b),
        (b, b),
        (b, c),
        (a, c),
        (a, b),
        (0, b),
        (0, a),
        (a, a),
    ];
    Drawing::of(rounded(&points(&corners), 3.0))
}

fn heart() -> BezPath {
    svg("M50 92 C20 68 0 50 0 27 C0 11 12 0 26 0 C37 0 46 6 50 16 \
         C54 6 63 0 74 0 C88 0 100 11 100 27 C100 50 80 68 50 92 Z")
}

fn heart_pair() -> Drawing {
    let small = Affine::translate((72.0, 44.0)) * Affine::rotate(0.22) * Affine::scale(0.66);
    let small = small * heart();
    Drawing::of(Affine::rotate(-0.16) * heart()).cut(line(&small, 5.0)).add(small)
}

fn rosette() -> Drawing {
    let tail = polygon(&points(&[(-6, 20), (-34, 78), (-20, 76), (-12, 88), (12, 34)]));
    let badge = petals(16, 36.0, 7.2);
    Drawing::of(tail.clone())
        .add(mirrored(&tail, 0.0))
        .cut(circle(0.0, 0.0, 45.5))
        .add(badge)
        .cut(line(&circle(0.0, 0.0, 32.0), 1.2))
}

fn daisy() -> Drawing {
    let mut path = BezPath::new();
    for i in 0..12 {
        let turn = Affine::rotate(f64::from(i) * TAU / 12.0);
        path.extend(turn * svg("M-3 -12 C-14 -34 -10 -50 0 -50 C10 -50 14 -34 3 -12 Z"));
    }
    Drawing::of(path).cut(circle(0.0, 0.0, 15.5)).add(circle(0.0, 0.0, 13.5))
}

// Frames.

/// A rectangle with this many bumps along its width and height.
fn scalloped_rect(w: f64, h: f64, across: u32, down: u32) -> Drawing {
    let mut path = rect(0.0, 0.0, w, h);
    let mut bumps = |count: u32, from: Point, to: Point| {
        let r = (to - from).hypot() / f64::from(count) / 2.0;
        for i in 0..count {
            let at = from.lerp(to, f64::from(i) / f64::from(count));
            path.extend(circle(at.x, at.y, r));
        }
    };
    let corners = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].map(Point::from);
    for (i, count) in [across, down, across, down].into_iter().enumerate() {
        bumps(count, corners[i], corners[(i + 1) % 4]);
    }
    Drawing::of(path)
}

fn scalloped_oval() -> Drawing {
    const BUMPS: usize = 36;
    let at = |i: usize| {
        let (sin, cos) = (i as f64 / 3600.0 * TAU).sin_cos();
        Point::new(75.0 * cos, 50.0 * sin)
    };
    // The way round is measured in small steps, to put the bumps evenly.
    let mut way = vec![0.0];
    for i in 0..3600 {
        way.push(way[i] + at(i).distance(at(i + 1)));
    }
    let gap = way[3600] / BUMPS as f64;
    let mut path = oval(0.0, 0.0, 75.0, 50.0);
    for bump in 0..BUMPS {
        let at = at(way.partition_point(|&far| far < bump as f64 * gap));
        path.extend(circle(at.x, at.y, gap * 0.52));
    }
    Drawing::of(path)
}

fn postage_stamp() -> Drawing {
    let (across, down, gap) = (15, 11, 10.0);
    let mut holes = BezPath::new();
    for (count, other, upright) in [(across, down, false), (down, across, true)] {
        for (i, far) in (0..=count).flat_map(|i| [(i, 0), (i, other)]) {
            let (x, y) = if upright { (far, i) } else { (i, far) };
            holes.extend(circle(f64::from(x) * gap, f64::from(y) * gap, 3.1));
        }
    }
    Drawing::of(rect(0.0, 0.0, f64::from(across) * gap, f64::from(down) * gap)).cut(holes)
}

/// The picture in an instant print's window, inside a thin outline of the print.
fn polaroid() -> Drawing {
    Drawing::of(round_rect(0.0, 0.0, 88.0, 107.0, 2.5))
        .cut(round_rect(1.1, 1.1, 86.9, 105.9, 1.6))
        .add(round_rect(6.0, 7.0, 82.0, 85.0, 0.8))
}

/// Even noise from 0 to 1 that wanders over about this length.
fn wander(seed: u32, length: f64, at: f64) -> f64 {
    let step = |i: i64| {
        // SplitMix64: a number that looks random, the same each time.
        let mut z = (i as u64 ^ (u64::from(seed) << 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let (whole, part) = ((at / length).floor(), (at / length).fract());
    let smooth = part * part * (3.0 - 2.0 * part);
    step(whole as i64) * (1.0 - smooth) + step(whole as i64 + 1) * smooth
}

/// Several wanderings together: each a seed's worth of `(length, height)`.
fn rough(seed: u32, parts: &[(f64, f64)], at: f64) -> f64 {
    (0..).zip(parts).map(|(i, &(length, high))| wander(seed * 16 + i, length, at) * high).sum()
}

/// A rectangle whose sides lie `inward(side, along)` inside it; sides go top, right, bottom, left.
fn uneven_rect(w: f64, h: f64, step: f64, inward: impl Fn(usize, f64) -> f64) -> BezPath {
    let mut corners = Vec::new();
    for (side, long) in [w, h, w, h].into_iter().enumerate() {
        // Start and end where the sides next to this one are.
        let (before, after) = ((side + 3) % 4, (side + 1) % 4);
        let before_long = if side % 2 == 0 { h } else { w };
        let (from, to) = (inward(before, before_long), long - inward(after, 0.0));
        let count = ((to - from) / step).round().max(1.0);
        for i in 0..count as u32 {
            let along = from + (to - from) * f64::from(i) / count;
            let deep = inward(side, along);
            corners.push(match side {
                0 => Point::new(along, deep),
                1 => Point::new(w - deep, along),
                2 => Point::new(w - along, h - deep),
                _ => Point::new(deep, h - along),
            });
        }
    }
    polygon(&corners)
}

/// Torn paper, its thin torn fibres half showing. Only the marked sides are torn.
fn torn(w: f64, h: f64, sides: [bool; 4], seed: u32) -> Drawing {
    let edge = |side: usize, at: f64| {
        let parts = [(280.0, 16.0), (90.0, 10.0), (31.0, 6.0), (11.0, 3.0), (4.0, 1.5)];
        if sides[side] { rough(seed + side as u32, &parts, at) } else { 0.0 }
    };
    let fibres = |side: usize, at: f64| {
        let parts = [(120.0, 10.0), (37.0, 7.0), (9.0, 4.0), (4.0, 2.0)];
        if sides[side] { 2.0 + rough(seed + 4 + side as u32, &parts, at) } else { 0.0 }
    };
    Drawing { layers: vec![(uneven_rect(w, h, 2.0, edge), 0.45)], soft: 0.0 }.add(uneven_rect(
        w,
        h,
        2.0,
        |side, at| edge(side, at) + fibres(side, at),
    ))
}

fn deckled() -> Drawing {
    let parts = [(38.0, 13.0), (17.0, 7.0)];
    Drawing::of(uneven_rect(1500.0, 1000.0, 2.0, |side, at| rough(71 + side as u32, &parts, at)))
}

fn wavy_rect(w: f64, h: f64) -> Drawing {
    let wave = |side: usize, at: f64| {
        let long = if side % 2 == 0 { w } else { h };
        let waves = (long / 12.5).round();
        1.8 - 1.8 * (at / long * waves * TAU).cos()
    };
    Drawing::of(uneven_rect(w, h, 0.25, wave))
}

/// A rectangle cut with pinking shears.
fn zigzag_rect() -> Drawing {
    let (w, h, tooth) = (150.0, 100.0, 5.0);
    let mut corners = Vec::new();
    let sides = [(0.0, 0.0, 1.0, 0.0), (w, 0.0, 0.0, 1.0), (w, h, -1.0, 0.0), (0.0, h, 0.0, -1.0)];
    for (i, (x, y, dx, dy)) in sides.into_iter().enumerate() {
        let teeth = (if i % 2 == 0 { w } else { h } / tooth) as u32;
        for t in 0..teeth {
            let start = Point::new(x, y) + Vec2::new(dx, dy) * (f64::from(t) * tooth);
            corners.push(start);
            corners.push(start + Vec2::new(dx, dy) * (tooth / 2.0) + Vec2::new(-dy, dx) * 2.8);
        }
    }
    Drawing::of(polygon(&corners))
}

fn ticket() -> Drawing {
    let (w, h) = (180.0, 90.0);
    let mut cuts = BezPath::new();
    for (x, y) in [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)] {
        cuts.extend(circle(x, y, 12.0));
    }
    // The line to tear along.
    for i in 0..13 {
        cuts.extend(circle(134.0, 9.0 + 6.0 * f64::from(i), 1.3));
    }
    Drawing::of(rect(0.0, 0.0, w, h)).cut(cuts)
}

fn plaque() -> Drawing {
    Drawing::of(svg("M75 0 C75 6 82 8 90 8 H128 C128 14 134 20 142 20 V36 C142 43 144 50 150 50 \
                     C144 50 142 57 142 64 V80 C134 80 128 86 128 92 H90 C82 92 75 94 75 100 \
                     C75 94 68 92 60 92 H22 C22 86 16 80 8 80 V64 C8 57 6 50 0 50 \
                     C6 50 8 43 8 36 V20 C16 20 22 14 22 8 H60 C68 8 75 6 75 0 Z"))
}

fn film_strip() -> Drawing {
    let mut holes = BezPath::new();
    for i in 0..12 {
        let x = 4.0 + 15.0 * f64::from(i);
        holes.extend(round_rect(x, 4.5, x + 7.0, 12.5, 1.6));
        holes.extend(round_rect(x, 97.5, x + 7.0, 105.5, 1.6));
    }
    Drawing::of(rect(0.0, 0.0, 180.0, 110.0)).cut(holes)
}

fn inner_line() -> Drawing {
    Drawing::of(rect(0.0, 0.0, 150.0, 100.0)).cut(line(&rect(6.0, 6.0, 144.0, 94.0), 1.3))
}

fn window_panes() -> Drawing {
    let mut path = BezPath::new();
    for (x, y) in [(0.0, 0.0), (77.0, 0.0), (0.0, 52.0), (77.0, 52.0)] {
        path.extend(round_rect(x, y, x + 73.0, y + 48.0, 2.0));
    }
    Drawing::of(path)
}

/// A picture painted on in broad strokes with ragged ends.
fn brush_strokes() -> Drawing {
    let mut path = BezPath::new();
    for stroke in 0..8 {
        let seed = 100 + stroke * 8;
        let ends = |side: usize, at: f64| match side {
            0 | 2 => rough(seed + side as u32, &[(400.0, 16.0), (90.0, 6.0)], at),
            _ => {
                let streaks = [(45.0, 70.0), (13.0, 55.0), (5.0, 22.0)];
                100.0 * wander(seed + 5, 1.0, side as f64) + rough(seed + side as u32, &streaks, at)
            }
        };
        let place = Affine::translate((0.0, 124.0 * f64::from(stroke))) * Affine::rotate(-0.03);
        path.extend(place * uneven_rect(1600.0, 150.0, 2.0, ends));
    }
    Drawing::of(path)
}

fn soft_rectangle() -> Drawing {
    Drawing::of(rect(0.0, 0.0, 150.0, 100.0)).soft(14.0)
}

fn soft_oval() -> Drawing {
    Drawing::of(oval(0.0, 0.0, 75.0, 50.0)).soft(16.0)
}

// Objects.

fn cloud() -> Drawing {
    let mut path = round_rect(0.0, 44.0, 150.0, 92.0, 24.0);
    path.extend(circle(42.0, 42.0, 27.0));
    path.extend(circle(84.0, 34.0, 34.0));
    path.extend(circle(120.0, 52.0, 22.0));
    Drawing::of(path)
}

fn leaf() -> Drawing {
    Drawing::of(svg("M14 104 C-8 50 36 2 110 0 C112 72 72 120 14 104 Z"))
        .cut(line(&svg("M14 104 C36 72 58 50 88 24"), 1.4))
        .add(line(&svg("M14 104 C9 111 4 117 0 124"), 4.0))
}

fn lobed_leaf() -> Drawing {
    let mut leaf = Drawing::of(svg("M0 4 C18 24 18 90 0 122 C-18 90 -18 24 0 4 Z"))
        .add(oval(0.0, 16.0, 13.0, 16.0));
    for (y, far, thick) in [(38.0, 30.0, 10.5), (63.0, 38.0, 12.5), (90.0, 28.0, 11.0)] {
        let lobe = oval(far / 2.0, 0.0, far / 2.0 + 4.0, thick);
        let lobe = Affine::translate((0.0, y)) * Affine::rotate(-0.5) * lobe;
        leaf = leaf.add(lobe.clone()).add(mirrored(&lobe, 0.0));
    }
    leaf.cut(line(&svg("M0 24 V112"), 1.4)).add(line(&svg("M0 114 C0 126 3 134 8 142"), 3.6))
}

fn gift_tag(tall: bool) -> Drawing {
    let corners = points(&[(28, 0), (72, 0), (100, 28), (100, 165), (0, 165), (0, 28)]);
    let turn = Affine::rotate(if tall { 0.0 } else { -PI / 2.0 });
    Drawing::of(turn * rounded(&corners, 5.0)).cut(turn * circle(50.0, 19.0, 6.5))
}

fn ribbon_banner() -> Drawing {
    let band = svg("M32 22 Q120 -8 208 22 V80 Q120 50 32 80 Z");
    let tail = polygon(&points(&[(0, 48), (52, 32), (52, 92), (0, 108), (15, 73)]));
    Drawing::of(tail.clone()).add(mirrored(&tail, 120.0)).cut(line(&band, 4.0)).add(band)
}

fn sun() -> Drawing {
    let mut path = circle(0.0, 0.0, 28.0);
    for i in 0..12 {
        let ray = rounded(&points(&[(-7, -32), (0, -52), (7, -32)]), 1.5);
        path.extend(Affine::rotate(f64::from(i) * TAU / 12.0) * ray);
    }
    Drawing::of(path)
}

fn crown() -> Drawing {
    let mut path =
        polygon(&points(&[(4, 24), (33, 50), (60, 10), (87, 50), (116, 24), (106, 92), (14, 92)]));
    for (x, y) in [(4.0, 22.0), (60.0, 7.0), (116.0, 22.0)] {
        path.extend(circle(x, y, 6.5));
    }
    Drawing::of(path).cut(line(&svg("M12 80 H108"), 1.5))
}

fn house() -> Drawing {
    let mut path = rect(12.0, 44.0, 98.0, 104.0);
    path.extend(rounded(&points(&[(55, 0), (112, 52), (-2, 52)]), 2.0));
    path.extend(rect(80.0, 8.0, 92.0, 40.0));
    Drawing::of(path).cut(svg("M47 105 V84 A8 8 0 0 1 63 84 V105 Z"))
}

fn hot_air_balloon() -> Drawing {
    Drawing::of(svg("M50 0 C80 0 100 22 100 48 C100 74 76 92 63 110 H37 C24 92 0 74 0 48 \
                     C0 22 20 0 50 0 Z"))
    .cut(line(&svg("M50 0 C26 24 26 76 44 110 M50 0 C74 24 74 76 56 110"), 1.1))
    .add(line(&svg("M39 110 L43 127 M61 110 L57 127"), 1.5))
    .add(round_rect(39.0, 126.0, 61.0, 143.0, 3.5))
}

fn butterfly() -> Drawing {
    let wings = svg("M54 44 C60 16 88 -2 104 4 C116 12 108 46 92 55 C80 61 62 57 54 51 Z \
                     M54 55 C64 60 84 60 91 70 C97 82 84 102 73 99 C62 95 55 74 54 62 Z");
    Drawing::of(wings.clone())
        .add(mirrored(&wings, 50.0))
        .add(oval(50.0, 56.0, 2.8, 25.0))
        .add(line(&svg("M50 33 C49 22 44 14 36 10 M50 33 C51 22 56 14 64 10"), 1.5))
}

fn puzzle_piece() -> Drawing {
    Drawing::of(round_rect(0.0, 0.0, 100.0, 100.0, 3.0))
        .cut(circle(9.0, 50.0, 13.0))
        .cut(circle(50.0, 91.0, 13.0))
        .add(circle(109.0, 50.0, 13.0))
        .add(circle(50.0, -9.0, 13.0))
}

fn paw_print() -> Drawing {
    let mut path = svg("M50 46 C68 46 88 68 88 86 C88 98 77 103 68 100 C60 97 55 96 50 96 \
                        C45 96 40 97 32 100 C23 103 12 98 12 86 C12 68 32 46 50 46 Z");
    for (x, y, lean) in
        [(8.0, 44.0, -0.4), (33.0, 18.0, -0.12), (67.0, 18.0, 0.12), (92.0, 44.0, 0.4)]
    {
        path.extend(Affine::translate((x, y)) * Affine::rotate(lean) * oval(0.0, 0.0, 11.5, 17.0));
    }
    Drawing::of(path)
}

fn pine_tree() -> Drawing {
    let mut path = rounded(&points(&[(50, 0), (78, 44), (22, 44)]), 3.0);
    path.extend(rounded(&points(&[(50, 18), (90, 84), (10, 84)]), 3.0));
    path.extend(rounded(&points(&[(50, 48), (102, 128), (-2, 128)]), 3.0));
    path.extend(rect(42.0, 120.0, 58.0, 148.0));
    Drawing::of(path)
}
