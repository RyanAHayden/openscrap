//! Edge Detector, Elliptical, Gaussian, Negative and Uniform Noise, Halftone, Lens, Motion Blur,
//! Offset, Perlin, Pinch, Random, Scribble, Spin, Spin Wave, Stipple and Wow.
//!
//! Laid out as [`super::basic`]: a struct per effect with the window's settings in the window's
//! units, its `Default` what the Default button sets, its `*_RANGE` consts the fields' limits. A
//! value outside its limits is held to them.
//!
//! Effects with chance in them take a [`NoiseSource`]. The original has one, which starts the
//! same way each time the program starts, and every effect goes on where the last one stopped.

use std::f64::consts::{FRAC_PI_2, PI};
use std::ops::RangeInclusive;

use image::{Rgba, RgbaImage};

use super::{Gray, byte, each_value, gaussian, grey_picture, on_white, per_colour, with_alpha_of};

fn held<T: Ord + Copy>(v: T, range: &RangeInclusive<T>) -> T {
    v.clamp(*range.start(), *range.end())
}

/// The chance in an effect: a row of numbers that only depends on where it started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoiseSource(u32);

impl NoiseSource {
    pub fn new(seed: u32) -> NoiseSource {
        NoiseSource(seed)
    }

    /// The next number, 0 to 32767, in the row Windows programs of the time had.
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(214_013).wrapping_add(2_531_011);
        (self.0 >> 16) & 0x7fff
    }

    /// The next number as -1 to 1, in steps of 1/256.
    fn part(&mut self) -> f64 {
        (f64::from(self.next() % 512) - 256.0) / 256.0
    }
}

/// As when the original has just started.
impl Default for NoiseSource {
    fn default() -> Self {
        NoiseSource(1)
    }
}

/// Edge Detector: black lines where the brightness jumps, on white.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeDetector {
    /// How much is smoothed away first: a higher value gives fewer lines.
    pub detail: u32,
    /// Percent of the high limit a line's weaker parts must reach.
    pub low: u32,
    /// Percent of the jumps that are too weak to start a line.
    pub high: u32,
}

impl EdgeDetector {
    pub const DETAIL_RANGE: RangeInclusive<u32> = 0..=10;
    pub const LOW_RANGE: RangeInclusive<u32> = 1..=100;
    pub const HIGH_RANGE: RangeInclusive<u32> = 1..=100;
}

impl Default for EdgeDetector {
    fn default() -> Self {
        EdgeDetector { detail: 3, low: 50, high: 80 }
    }
}

pub fn edge_detector(picture: &RgbaImage, set: EdgeDetector) -> RgbaImage {
    const SIGMA: [f32; 11] = [0.001, 0.05, 0.1, 0.6, 1.0, 1.5, 2.0, 2.5, 3.0, 5.0, 7.0];
    let sigma = SIGMA[held(set.detail, &EdgeDetector::DETAIL_RANGE) as usize];
    let low = f64::from(held(set.low, &EdgeDetector::LOW_RANGE)) / 100.0;
    let high = f64::from(held(set.high, &EdgeDetector::HIGH_RANGE)) / 100.0;
    let lines = edges(&Gray::of(picture), sigma, low as f32, high as f32);
    with_alpha_of(grey_picture(&lines), picture)
}

/// Canny's edge detector: 0 on an edge, 255 elsewhere.
fn edges(plane: &Gray, sigma: f32, low: f32, high: f32) -> Gray {
    const MAYBE: u8 = 128;
    let (w, h) = (plane.width, plane.height);
    let soft = smoothed(plane, sigma);
    // How fast the brightness changes across and down. At the sides only one neighbour counts.
    let step = |at: usize, i: usize, len: usize, by: usize| {
        let after = if i + 1 < len { soft[at + by] } else { soft[at] };
        let before = if i > 0 { soft[at - by] } else { soft[at] };
        after - before
    };
    let mut slope = vec![(0i32, 0i32); w * h];
    let mut size = vec![0i32; w * h];
    for y in 0..h {
        for x in 0..w {
            let at = y * w + x;
            let (gx, gy) = (step(at, x, w, 1), step(at, y, h, w));
            slope[at] = (gx, gy);
            size[at] = (f64::from(((gx * gx + gy * gy) as f32).sqrt()) + 0.5) as i32;
        }
    }

    // Only a pixel that changes faster than both sides, along the slope, can be on an edge. The
    // original stops one pixel short on the right and at the bottom.
    let mut data = vec![255u8; w * h];
    for y in 1..h.saturating_sub(2) {
        for x in 1..w.saturating_sub(2) {
            let at = y * w + x;
            let here = size[at];
            if here == 0 {
                continue;
            }
            let (gx, gy) = slope[at];
            let across = if gx >= 0 { 1 } else { -1 };
            let down = if gy >= 0 { w as isize } else { -(w as isize) };
            let share = |g: i32| f64::from(g.abs() as f32 / here as f32);
            let (near, major, minor) = if gx.abs() >= gy.abs() {
                (across, share(gx), share(gy))
            } else {
                (down, share(gy), share(gx))
            };
            let rise = |way: isize| {
                let v = |by: isize| size[at.wrapping_add_signed(by * way)];
                let (near, corner) = (v(near), v(across + down));
                major * f64::from(near - here) + minor * f64::from(corner - near)
            };
            if rise(-1) <= 0.0 && rise(1) < 0.0 {
                data[at] = MAYBE;
            }
        }
    }

    // The limits come from how the sizes are spread, then lines are followed from strong pixels.
    let mut count = vec![0i32; 32768];
    for (_, &size) in data.iter().zip(&size).filter(|(v, _)| **v == MAYBE) {
        count[size as usize] += 1;
    }
    let top = count.iter().skip(1).rposition(|&n| n != 0).map_or(0, |i| i as i32 + 1);
    let all: i32 = count[1..].iter().sum();
    let enough = (f64::from(all) * f64::from(high) + 0.5) as i32;
    let (mut strong, mut seen) = (1i32, count[1]);
    while strong < top - 1 && seen < enough {
        strong += 1;
        seen += count[strong as usize];
    }
    let weak = (f64::from(strong) * f64::from(low) + 0.5) as i32;
    let mut follow = Vec::new();
    for start in 0..data.len() {
        if data[start] != MAYBE || size[start] < strong {
            continue;
        }
        data[start] = 0;
        // A slip of the original: it looks round the pixel to the right of the one it found.
        follow.push(start + 1);
        while let Some(at) = follow.pop() {
            // A pixel that may be on an edge is never at a side, so all eight neighbours exist.
            for row in [at - w, at, at + w] {
                for next in row - 1..=row + 1 {
                    if next != at && data[next] == MAYBE && size[next] > weak {
                        data[next] = 0;
                        follow.push(next);
                    }
                }
            }
        }
    }
    for v in data.iter_mut().filter(|v| **v != 0) {
        *v = 255;
    }
    Gray { data, ..*plane }
}

/// A bell-shaped blur of `sigma` pixels that keeps 90 steps per shade. As [`gaussian`], but in
/// the original's own rounding, which the edges depend on.
#[allow(clippy::approx_constant)]
fn smoothed(plane: &Gray, sigma: f32) -> Vec<i32> {
    let half = f64::from(sigma * 2.5).ceil() as isize;
    let wide = f64::from(sigma);
    let mut kernel: Vec<f32> = (-half..=half)
        .map(|i| {
            let fall = 2.71828f64.powf((i * i) as f64 * -0.5 / (wide * wide));
            (f64::from(fall as f32) / (f64::from(6.2831853f64.sqrt() as f32) * wide)) as f32
        })
        .collect();
    let total: f32 = kernel.iter().sum();
    for k in &mut kernel {
        *k /= total;
    }
    let blur = |len: usize, at: usize, get: &dyn Fn(usize) -> f32| -> (f64, f64) {
        let (mut sum, mut weight) = (0f32, 0f32);
        for (i, k) in (at as isize - half..=at as isize + half).zip(&kernel) {
            if (0..len as isize).contains(&i) {
                sum = (f64::from(get(i as usize)) * f64::from(*k) + f64::from(sum)) as f32;
                weight += k;
            }
        }
        (f64::from(sum), f64::from(weight))
    };
    let (w, h) = (plane.width, plane.height);
    let mut across = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (sum, weight) = blur(w, x, &|i| f32::from(plane.at(i, y)));
            across[y * w + x] = (sum / weight) as f32;
        }
    }
    let mut out = vec![0; w * h];
    for x in 0..w {
        for y in 0..h {
            let (sum, weight) = blur(h, y, &|i| across[i * w + x]);
            out[y * w + x] = (sum * 90.0 / weight + 0.5) as i32;
        }
    }
    out
}

/// Makes a picture by asking, for each pixel, which place of `picture` it shows. The colours come
/// from the 4 x 4 pixels round that place. `None`, and all outside the picture, is see-through.
fn moved(picture: &RgbaImage, mut place: impl FnMut(f64, f64) -> Option<(f64, f64)>) -> RgbaImage {
    let (w, h) = picture.dimensions();
    let nothing = Rgba([0; 4]);
    let values = picture.as_raw();
    RgbaImage::from_fn(w, h, |x, y| {
        let Some((x, y)) = place(f64::from(x), f64::from(y)) else { return nothing };
        let (cols, across) = four(x, w as usize);
        let (rows, down) = four(y, h as usize);
        let mut out = nothing;
        for (c, out) in out.0.iter_mut().enumerate() {
            let line = |row: Option<usize>| {
                let v = |i: usize| match (row, cols[i]) {
                    (Some(row), Some(col)) => f64::from(values[(row * w as usize + col) * 4 + c]),
                    _ => 0.0,
                };
                v(1) * across[1] + v(0) * across[0] + v(2) * across[2] + v(3) * across[3]
            };
            let sum = line(rows[1]) * down[1]
                + line(rows[0]) * down[0]
                + line(rows[2]) * down[2]
                + line(rows[3]) * down[3];
            *out = byte(sum + 0.5);
        }
        out
    })
}

/// The four pixels round place `v` of a line of `len`, and how much each counts.
fn four(v: f64, len: usize) -> ([Option<usize>; 4], [f64; 4]) {
    let at = [-1.0, 0.0, 1.0, 2.0].map(|i| {
        let inside = v >= -i && v < len as f64 - f64::max(i, 0.0);
        inside.then(|| ((v + i) as usize).min(len - 1))
    });
    let t = v - v.floor();
    let (s, t2) = (1.0 - t, t * t);
    (at, [-(s * t * s), 1.0 - t2 * 2.0 + t2 * t, (t + 1.0 - t2) * t, (t - 1.0) * t2])
}

/// The middle of a picture, and how far its corners are from it.
struct Middle {
    x: f64,
    y: f64,
    corner: f64,
}

impl Middle {
    fn of(picture: &RgbaImage) -> Middle {
        let x = (f64::from(picture.width()) - 1.0) * 0.5;
        let y = (f64::from(picture.height()) - 1.0) * 0.5;
        Middle { x, y, corner: (y * y + x * x).sqrt() }
    }
}

/// Elliptical: squeezes the picture into an ellipse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Elliptical {
    /// Pixels.
    pub x_radius: u32,
    /// Pixels.
    pub y_radius: u32,
    /// Pixels to the right.
    pub x_offset: i32,
    /// Pixels down.
    pub y_offset: i32,
    pub mode: EllipticalMode,
}

/// Which way Elliptical squeezes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EllipticalMode {
    #[default]
    Horizontal,
    Vertical,
    Both,
}

impl EllipticalMode {
    /// The modes in the window's order.
    pub const ALL: [EllipticalMode; 3] =
        [EllipticalMode::Horizontal, EllipticalMode::Vertical, EllipticalMode::Both];

    /// The window's name for the mode.
    pub fn name(self) -> &'static str {
        match self {
            EllipticalMode::Horizontal => "Horizontal",
            EllipticalMode::Vertical => "Vertical",
            EllipticalMode::Both => "Both",
        }
    }
}

impl Elliptical {
    pub const RADIUS_RANGE: RangeInclusive<u32> = 1..=1000;
    pub const OFFSET_RANGE: RangeInclusive<i32> = -1000..=1000;
}

impl Default for Elliptical {
    fn default() -> Self {
        let mode = EllipticalMode::Horizontal;
        Elliptical { x_radius: 100, y_radius: 100, x_offset: 0, y_offset: 0, mode }
    }
}

pub fn elliptical(picture: &RgbaImage, set: Elliptical) -> RgbaImage {
    let square = |r: u32| f64::from(held(r, &Elliptical::RADIUS_RANGE)).powi(2);
    let (wide, high) = (square(set.x_radius), square(set.y_radius));
    let x_offset = f64::from(held(set.x_offset, &Elliptical::OFFSET_RANGE));
    let y_offset = f64::from(held(set.y_offset, &Elliptical::OFFSET_RANGE));
    let (w, h) = (f64::from(picture.width()), f64::from(picture.height()));
    let middle = Middle::of(picture);
    // Stretches the part of a line that is inside the ellipse to the whole line.
    let stretch = |v: f64, middle: f64, len: f64, other: f64, along: f64, beside: f64| {
        let inside = (1.0 - other * other / beside) * along;
        (inside > 0.0).then(|| {
            let half = inside.sqrt();
            let from = middle - half;
            (v - from) / (middle + half - from) * len
        })
    };
    moved(picture, |x, y| {
        let (x, y) = (x - x_offset, y - y_offset);
        if x < 0.0 || y < 0.0 || x > w || y > h {
            return None;
        }
        let (dx, dy) = (x - middle.x, y - middle.y);
        let across = || stretch(x, middle.x, w, dy, wide, high);
        let down = || stretch(y, middle.y, h, dx, high, wide);
        Some(match set.mode {
            EllipticalMode::Horizontal => (across()?, y),
            EllipticalMode::Vertical => (x, down()?),
            EllipticalMode::Both => (across()?, down()?),
        })
    })
}

/// Lens: swells the middle, as seen through a magnifying glass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lens {
    /// Pixels.
    pub radius: u32,
    /// Pixels to the right of the picture's middle.
    pub x_offset: i32,
    /// Pixels down from the picture's middle.
    pub y_offset: i32,
}

impl Lens {
    pub const RADIUS_RANGE: RangeInclusive<u32> = 1..=1000;
    pub const OFFSET_RANGE: RangeInclusive<i32> = -1000..=1000;
}

impl Default for Lens {
    fn default() -> Self {
        Lens { radius: 100, x_offset: 0, y_offset: 0 }
    }
}

pub fn lens(picture: &RgbaImage, set: Lens) -> RgbaImage {
    let radius = f64::from(held(set.radius, &Lens::RADIUS_RANGE));
    let offset = [set.x_offset, set.y_offset].map(|v| held(v, &Lens::OFFSET_RANGE));
    let corner = Middle::of(picture).corner;
    in_and_out(picture, radius, offset, |r| (r / corner * PI * 0.5).sin() * r)
}

/// Pinch: pulls the picture to its middle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pinch {
    /// Pixels.
    pub radius: u32,
    /// Pixels the middle moves.
    pub intensity: u32,
    /// Pixels to the right of the picture's middle.
    pub x_offset: i32,
    /// Pixels down from the picture's middle.
    pub y_offset: i32,
}

impl Pinch {
    pub const RADIUS_RANGE: RangeInclusive<u32> = 1..=1000;
    pub const INTENSITY_RANGE: RangeInclusive<u32> = 1..=100;
    pub const OFFSET_RANGE: RangeInclusive<i32> = -1000..=1000;
}

impl Default for Pinch {
    fn default() -> Self {
        Pinch { radius: 100, intensity: 10, x_offset: 0, y_offset: 0 }
    }
}

pub fn pinch(picture: &RgbaImage, set: Pinch) -> RgbaImage {
    let radius = f64::from(held(set.radius, &Pinch::RADIUS_RANGE));
    let intensity = f64::from(held(set.intensity, &Pinch::INTENSITY_RANGE));
    let offset = [set.x_offset, set.y_offset].map(|v| held(v, &Pinch::OFFSET_RANGE));
    let corner = Middle::of(picture).corner;
    in_and_out(picture, radius, offset, |r| f64::max((1.0 - r / corner) * intensity + r, 0.0))
}

/// Wow: throws the middle outwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wow {
    pub style: WowStyle,
    /// Pixels.
    pub radius: u32,
}

/// How Wow throws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WowStyle {
    #[default]
    Wow,
    Stretch,
}

impl WowStyle {
    /// The styles in the window's order.
    pub const ALL: [WowStyle; 2] = [WowStyle::Wow, WowStyle::Stretch];

    /// The window's name for the style.
    pub fn name(self) -> &'static str {
        match self {
            WowStyle::Wow => "Wow",
            WowStyle::Stretch => "Stretch",
        }
    }
}

impl Wow {
    pub const RADIUS_RANGE: RangeInclusive<u32> = 1..=1000;
}

impl Default for Wow {
    fn default() -> Self {
        Wow { style: WowStyle::Wow, radius: 500 }
    }
}

pub fn wow(picture: &RgbaImage, set: Wow) -> RgbaImage {
    let radius = f64::from(held(set.radius, &Wow::RADIUS_RANGE));
    let corner = Middle::of(picture).corner;
    in_and_out(picture, radius, [0, 0], |r| {
        let part = r / corner;
        let part = match set.style {
            WowStyle::Wow => part,
            WowStyle::Stretch => (part * PI * 0.125).sin(),
        };
        (1.0 - part) * r
    })
}

/// Moves each pixel straight to or from the middle: one at distance `r`, up to `radius`, shows
/// what is at distance `to(r)`.
fn in_and_out(
    picture: &RgbaImage,
    radius: f64,
    offset: [i32; 2],
    to: impl Fn(f64) -> f64,
) -> RgbaImage {
    let middle = Middle::of(picture);
    let [x_offset, y_offset] = offset.map(f64::from);
    moved(picture, |x, y| {
        let (dx, dy) = (x - (x_offset + middle.x), y - (y_offset + middle.y));
        let r = (dx * dx + dy * dy).sqrt();
        if r <= 0.0 || r > radius {
            return Some((x, y));
        }
        let (across, down) = turned(dx, dy, 0.0, to(r));
        Some((middle.x + across + x_offset, middle.y + down + y_offset))
    })
}

/// The point at distance `r` from the middle, the way of (`dx`, `dy`) turned by `turn`.
fn turned(dx: f64, dy: f64, turn: f64, r: f64) -> (f64, f64) {
    let angle = if dx == 0.0 { PI * if dy > 0.0 { -0.5 } else { 0.5 } } else { (dy / dx).atan() };
    let (sin, cos) = sin_cos(angle + turn);
    let (across, down) = (cos * r, sin * r);
    if dx > 0.0 { (across, down) } else { (-across, -down) }
}

/// Spin: twists the picture round its middle. The original forgets the X offset between uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spin {
    /// Pixels.
    pub radius: u32,
    /// Degrees at the middle. It gets less towards the radius.
    pub angle: i32,
    /// Pixels to the right of the picture's middle.
    pub x_offset: i32,
    /// Pixels down from the picture's middle.
    pub y_offset: i32,
}

impl Spin {
    pub const RADIUS_RANGE: RangeInclusive<u32> = 1..=1000;
    pub const ANGLE_RANGE: RangeInclusive<i32> = -180..=180;
    pub const OFFSET_RANGE: RangeInclusive<i32> = -1000..=1000;
}

impl Default for Spin {
    fn default() -> Self {
        Spin { radius: 150, angle: 45, x_offset: 0, y_offset: 0 }
    }
}

pub fn spin(picture: &RgbaImage, set: Spin) -> RgbaImage {
    let radius = held(set.radius, &Spin::RADIUS_RANGE);
    let angle = held(set.angle, &Spin::ANGLE_RANGE);
    let offset = [set.x_offset, set.y_offset].map(|v| held(v, &Spin::OFFSET_RANGE));
    twisted(picture, radius, angle, offset, |part| 1.0 - part)
}

/// Spin Wave: twists the picture to and fro in rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpinWave {
    /// Pixels.
    pub radius: u32,
    /// Degrees.
    pub angle: i32,
    pub waves: u32,
    /// Pixels to the right of the picture's middle.
    pub x_offset: i32,
    /// Pixels down from the picture's middle.
    pub y_offset: i32,
}

impl SpinWave {
    pub const RADIUS_RANGE: RangeInclusive<u32> = 1..=1000;
    pub const ANGLE_RANGE: RangeInclusive<i32> = -180..=180;
    pub const WAVES_RANGE: RangeInclusive<u32> = 1..=1000;
    pub const OFFSET_RANGE: RangeInclusive<i32> = -1000..=1000;
}

impl Default for SpinWave {
    fn default() -> Self {
        SpinWave { radius: 350, angle: 45, waves: 3, x_offset: 0, y_offset: 0 }
    }
}

pub fn spin_wave(picture: &RgbaImage, set: SpinWave) -> RgbaImage {
    let radius = held(set.radius, &SpinWave::RADIUS_RANGE);
    let angle = held(set.angle, &SpinWave::ANGLE_RANGE);
    let waves = f64::from(held(set.waves, &SpinWave::WAVES_RANGE));
    let offset = [set.x_offset, set.y_offset].map(|v| held(v, &SpinWave::OFFSET_RANGE));
    twisted(picture, radius, angle, offset, |part| 1.0 - (waves * part).cos() * part)
}

/// Turns each pixel up to `radius` round the middle: by `share` of the angle, from how far out it
/// is (0 to 1).
fn twisted(
    picture: &RgbaImage,
    radius: u32,
    angle: i32,
    offset: [i32; 2],
    share: impl Fn(f64) -> f64,
) -> RgbaImage {
    let middle = Middle::of(picture);
    let radius = f64::from(radius);
    let angle = PI * f64::from(angle) / 180.0;
    let [x_offset, y_offset] = offset.map(f64::from);
    moved(picture, |x, y| {
        let (dx, dy) = (x - (x_offset + middle.x), y - (y_offset + middle.y));
        let r = (dy * dy + dx * dx).sqrt();
        if r <= 0.0 || r > radius {
            return Some((x, y));
        }
        let (across, down) = turned(dx, dy, share(r / radius) * angle, r);
        Some((x_offset + (middle.x + across), y_offset + (middle.y + down)))
    })
}

/// Offset: slides the picture, and what falls off one side can come back at the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offset {
    /// Pixels to the right.
    pub x: i32,
    /// Pixels down.
    pub y: i32,
    pub mode: OffsetMode,
}

/// Which sides Offset joins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OffsetMode {
    NoWrap,
    #[default]
    WrapBoth,
    WrapX,
    WrapY,
}

impl OffsetMode {
    /// The modes in the window's order.
    pub const ALL: [OffsetMode; 4] =
        [OffsetMode::NoWrap, OffsetMode::WrapBoth, OffsetMode::WrapX, OffsetMode::WrapY];

    /// The window's name for the mode.
    pub fn name(self) -> &'static str {
        match self {
            OffsetMode::NoWrap => "No Wrap",
            OffsetMode::WrapBoth => "Wrap Both",
            OffsetMode::WrapX => "Wrap X",
            OffsetMode::WrapY => "Wrap Y",
        }
    }
}

impl Offset {
    pub const RANGE: RangeInclusive<i32> = -1000..=1000;
}

impl Default for Offset {
    fn default() -> Self {
        Offset { x: 50, y: 50, mode: OffsetMode::WrapBoth }
    }
}

/// The picture comes back once: slid further than its own size, the rest stays empty.
pub fn offset(picture: &RgbaImage, set: Offset) -> RgbaImage {
    let by = [set.x, set.y].map(|v| f64::from(held(v, &Offset::RANGE)));
    let (w, h) = (f64::from(picture.width()), f64::from(picture.height()));
    let wrap = |v: f64, len: f64| {
        let v = if v < 0.0 { v + len } else { v };
        if v > len - 1.0 { v - len } else { v }
    };
    moved(picture, |x, y| {
        let (x, y) = (x - by[0], y - by[1]);
        Some(match set.mode {
            OffsetMode::NoWrap => (x, y),
            OffsetMode::WrapBoth => (wrap(x, w), wrap(y, h)),
            OffsetMode::WrapX => (wrap(x, w), y),
            OffsetMode::WrapY => (x, wrap(y, h)),
        })
    })
}

/// Random: each pixel shows one from somewhere near it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Random {
    /// Pixels, from one side to the other.
    pub amount: u32,
}

impl Random {
    pub const AMOUNT_RANGE: RangeInclusive<u32> = 1..=50;
}

impl Default for Random {
    fn default() -> Self {
        Random { amount: 5 }
    }
}

/// The original starts this one from the clock, so it never gives the same picture twice. Use
/// [`NoiseSource::new`] with the seconds since 1970 to do the same.
pub fn random(picture: &RgbaImage, set: Random, noise: &mut NoiseSource) -> RgbaImage {
    let amount = f64::from(held(set.amount, &Random::AMOUNT_RANGE));
    let mut near = || (1.0 - f64::from(noise.next() % 1000) / 1000.0) * amount - amount * 0.5;
    moved(picture, |x, y| {
        let x = near() + x;
        Some((x, near() + y))
    })
}

/// Perlin: ripples the picture, as seen through uneven glass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Perlin {
    pub amount: u32,
    /// Size of the ripples in pixels.
    pub x_scale: u32,
    /// Size of the ripples in pixels.
    pub y_scale: u32,
}

impl Perlin {
    pub const AMOUNT_RANGE: RangeInclusive<u32> = 1..=100;
    pub const SCALE_RANGE: RangeInclusive<u32> = 1..=100;
}

impl Default for Perlin {
    fn default() -> Self {
        Perlin { amount: 10, x_scale: 15, y_scale: 15 }
    }
}

pub fn perlin(picture: &RgbaImage, set: Perlin, noise: &mut NoiseSource) -> RgbaImage {
    let hills = Hills::new(noise);
    let amount = f64::from(held(set.amount, &Perlin::AMOUNT_RANGE));
    let wide = f64::from(held(set.x_scale, &Perlin::SCALE_RANGE));
    let high = f64::from(held(set.y_scale, &Perlin::SCALE_RANGE));
    moved(picture, |x, y| {
        let at = |dx: f64, dy: f64| hills.flat((x + dx) / wide, (y + dy) / high);
        let (above, below) =
            ([-1.0, 0.0, 1.0].map(|d| at(d, -1.0)), [-1.0, 0.0, 1.0].map(|d| at(d, 1.0)));
        let (left, right) = (at(-1.0, 0.0), at(1.0, 0.0));
        // The slope down moves the pixel across, and the slope across moves it down.
        let across = above[1] + above[0] + above[2] - below[0] - below[1] - below[2];
        let down = right + above[2] + below[2] - above[0] - left - below[0];
        Some((across * amount + x, down * amount + y))
    })
}

/// Ken Perlin's noise: smooth hills and valleys from -1 to 1, about one per whole number.
struct Hills {
    order: Vec<usize>,
    flat: Vec<[f64; 2]>,
    solid: Vec<[f64; 3]>,
}

impl Hills {
    fn new(noise: &mut NoiseSource) -> Hills {
        fn unit<const N: usize>(noise: &mut NoiseSource) -> [f64; N] {
            let way = [(); N].map(|()| noise.part());
            let length = way.iter().map(|v| v * v).sum::<f64>().sqrt();
            way.map(|v| v / length)
        }
        let (mut flat, mut solid) = (Vec::new(), Vec::new());
        for _ in 0..256 {
            noise.next(); // for noise along a line, which no effect uses
            flat.push(unit(noise));
            solid.push(unit(noise));
        }
        let mut order: Vec<usize> = (0..256).collect();
        for i in (1..256).rev() {
            order.swap(i, noise.next() as usize % 256);
        }
        Hills { order, flat, solid }
    }

    fn at(&self, i: usize) -> usize {
        self.order[i % 256]
    }

    /// The whole numbers round `v`, how far it is from each, and how far along with soft ends.
    fn between(v: f64) -> ([usize; 2], [f64; 2], f64) {
        let v = v + 4096.0;
        let whole = v as i32;
        let part = v - f64::from(whole);
        let from = (whole & 255) as usize;
        ([from, (from + 1) % 256], [part, part - 1.0], part * part * (3.0 - part * 2.0))
    }

    fn flat(&self, x: f64, y: f64) -> f64 {
        let (cols, dx, along) = Self::between(x);
        let (rows, dy, down) = Self::between(y);
        let v = |i: usize, j: usize| {
            let way = self.flat[self.at(self.at(cols[i]) + rows[j])];
            way[1] * dy[j] + way[0] * dx[i]
        };
        let line = |j: usize| (v(1, j) - v(0, j)) * along + v(0, j);
        (line(1) - line(0)) * down + line(0)
    }

    fn solid(&self, x: f64, y: f64, z: f64) -> f64 {
        let (cols, dx, along) = Self::between(x);
        let (rows, dy, down) = Self::between(y);
        let (layers, dz, up) = Self::between(z);
        let v = |i: usize, j: usize, k: usize| {
            let way = self.solid[(self.at(self.at(cols[i]) + rows[j]) + layers[k]) % 256];
            dx[i] * way[0] + way[1] * dy[j] + way[2] * dz[k]
        };
        let line = |j: usize, k: usize| (v(1, j, k) - v(0, j, k)) * along + v(0, j, k);
        let layer = |k: usize| (line(1, k) - line(0, k)) * down + line(0, k);
        (layer(1) - layer(0)) * up + layer(0)
    }
}

/// Gaussian Noise: grain, mostly weak and now and then strong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GaussianNoise {
    pub intensity: u32,
    /// The same grain on all three colours.
    pub monochromatic: bool,
}

impl GaussianNoise {
    pub const INTENSITY_RANGE: RangeInclusive<u32> = 1..=32767;
}

impl Default for GaussianNoise {
    fn default() -> Self {
        GaussianNoise { intensity: 2000, monochromatic: true }
    }
}

/// The original's rounded numbers for the largest number of a [`NoiseSource`] and for a full turn.
const MOST: f64 = 32767.1;
const TURN: f64 = 0.000_191_753_45;

pub fn gaussian_noise(
    picture: &RgbaImage,
    set: GaussianNoise,
    noise: &mut NoiseSource,
) -> RgbaImage {
    let spread = f64::from(held(set.intensity, &GaussianNoise::INTENSITY_RANGE)) * -2.0;
    grain(picture, set.monochromatic, || {
        let far = ((1.0 - f64::from(noise.next()) / MOST).ln() * spread).sqrt();
        (f64::from(noise.next()) * TURN - PI).cos() * far
    })
}

/// Negative Noise: grain that only makes lighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegativeNoise {
    pub intensity: u32,
    /// The same grain on all three colours.
    pub monochromatic: bool,
}

impl NegativeNoise {
    pub const INTENSITY_RANGE: RangeInclusive<u32> = 1..=32767;
}

impl Default for NegativeNoise {
    fn default() -> Self {
        NegativeNoise { intensity: 1000, monochromatic: true }
    }
}

pub fn negative_noise(
    picture: &RgbaImage,
    set: NegativeNoise,
    noise: &mut NoiseSource,
) -> RgbaImage {
    let intensity = f64::from(held(set.intensity, &NegativeNoise::INTENSITY_RANGE));
    let spread = (intensity * 0.5).sqrt() * -2.0;
    grain(picture, set.monochromatic, || {
        let far = ((1.0 - f64::from(noise.next()) / MOST).ln() * spread).sqrt();
        let angle = f64::from(noise.next()) * TURN - PI;
        let (across, down) = (angle.cos() * far, angle.sin() * far);
        down * down + across * across
    })
}

/// Uniform Noise: grain of all strengths alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UniformNoise {
    pub intensity: u32,
    /// The same grain on all three colours.
    pub monochromatic: bool,
}

impl UniformNoise {
    pub const INTENSITY_RANGE: RangeInclusive<u32> = 1..=32767;
}

impl Default for UniformNoise {
    fn default() -> Self {
        UniformNoise { intensity: 500, monochromatic: true }
    }
}

/// The two rounded numbers are the original's: the square root of 3, and twice that over 32767.
pub fn uniform_noise(picture: &RgbaImage, set: UniformNoise, noise: &mut NoiseSource) -> RgbaImage {
    let wide = f64::from(held(set.intensity, &UniformNoise::INTENSITY_RANGE)).sqrt();
    grain(picture, set.monochromatic, || {
        f64::from(noise.next()) * (0.000_105_719_2 * wide) - wide * 1.732_050_8
    })
}

/// Adds `next()` to each pixel, or to each colour of each pixel. The see-through part stays.
fn grain(picture: &RgbaImage, one: bool, mut next: impl FnMut() -> f64) -> RgbaImage {
    let mut out = picture.clone();
    for p in out.pixels_mut() {
        let mut by = 0.0;
        for (i, c) in p.0[..3].iter_mut().enumerate() {
            if i == 0 || !one {
                by = next();
            }
            *c = byte(f64::from(*c) + by);
        }
    }
    out
}

/// Halftone: black dots on white, as in a newspaper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Halftone {
    /// Pixels.
    pub dot_size: u32,
    /// Soft dots instead of squares.
    pub smooth_dots: bool,
}

impl Halftone {
    pub const DOT_SIZE_RANGE: RangeInclusive<u32> = 1..=10;
}

impl Default for Halftone {
    fn default() -> Self {
        Halftone { dot_size: 3, smooth_dots: true }
    }
}

/// A picture smaller than one dot comes back unchanged.
pub fn halftone(picture: &RgbaImage, set: Halftone) -> RgbaImage {
    let dot = held(set.dot_size, &Halftone::DOT_SIZE_RANGE);
    let (w, h) = picture.dimensions();
    if w < dot || h < dot {
        return picture.clone();
    }
    let dots = black_and_white(&resized(&on_white(picture), w / dot, h / dot));
    let out = if set.smooth_dots {
        resized(&dots, w, h)
    } else {
        let at = |v: u32, small: u32, len: u32| v * small / len;
        RgbaImage::from_fn(w, h, |x, y| {
            *dots.get_pixel(at(x, dots.width(), w), at(y, dots.height(), h))
        })
    };
    with_alpha_of(out, picture)
}

/// A picture of another size, each pixel mixed from the four nearest its place.
fn resized(picture: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let (from_w, from_h) = picture.dimensions();
    if (from_w, from_h) == (w, h) {
        return picture.clone();
    }
    let places = |from: u32, to: u32| -> Vec<(u32, u32, f64)> {
        let mut step = f64::from(from) / f64::from(to);
        if from < to {
            step = (f64::from(from) - step) / f64::from(to);
        }
        let place = |i: u32| {
            let v = f64::from(i) * step;
            let whole = v as u32;
            (whole.min(from - 1), (whole + 1).min(from - 1), v - f64::from(whole))
        };
        (0..to).map(place).collect()
    };
    let (cols, rows) = (places(from_w, w), places(from_h, h));
    RgbaImage::from_fn(w, h, |x, y| {
        let (left, right, fx) = cols[x as usize];
        let (top, bottom, fy) = rows[y as usize];
        let at = |x: u32, y: u32| picture.get_pixel(x, y).0.map(f64::from);
        let (a, b, c, d) = (at(left, top), at(right, top), at(left, bottom), at(right, bottom));
        Rgba(std::array::from_fn(|i| {
            let v = b[i] * (fx * (1.0 - fy))
                + a[i] * ((1.0 - fx) * (1.0 - fy))
                + d[i] * (fx * fy)
                + c[i] * ((1.0 - fx) * fy);
            v.round_ties_even() as u8
        }))
    })
}

/// Turns each pixel black or white. What it was off by, at most 20, is shared out over the next
/// pixel and the three below (Floyd and Steinberg's way). Rows go to and fro.
fn black_and_white(picture: &RgbaImage) -> RgbaImage {
    let (w, h) = (picture.width() as usize, picture.height());
    let mut out = picture.clone();
    // The first colour seen of a group of alike colours decides for all of them.
    let mut known: Vec<Option<bool>> = vec![None; 1 << 15];
    // One place more at each side, for what falls off.
    let mut owed = vec![[0i32; 3]; w + 2];
    for y in 0..h {
        let mut below = vec![[0i32; 3]; w + 2];
        for i in 0..w {
            let (at, next, last) =
                if y % 2 == 0 { (i + 1, i + 2, i) } else { (w - i, w - i - 1, w - i + 1) };
            let p = out.get_pixel_mut(at as u32 - 1, y);
            let v: [i32; 3] =
                std::array::from_fn(|c| (i32::from(p[c]) + ((owed[at][c] + 8) >> 4)).clamp(0, 255));
            let group = v.iter().fold(0, |all, v| all << 5 | (v >> 3) as usize);
            let far = |to: i32| v.iter().map(|v| (v - to) * (v - to)).sum::<i32>();
            let white = *known[group].get_or_insert_with(|| far(255) < far(0));
            let to = if white { 255 } else { 0 };
            for (c, v) in v.iter().enumerate() {
                let off = (v - to).clamp(-20, 20);
                owed[next][c] += off * 7;
                below[last][c] += off * 3;
                below[at][c] += off * 5;
                below[next][c] += off;
            }
            *p = Rgba([to as u8, to as u8, to as u8, 255]);
        }
        owed = below;
    }
    out
}

/// Motion Blur: smears the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionBlur {
    pub style: MotionBlurStyle,
    /// Degrees. 0 smears down, 90 to the right. Only Linear uses it.
    pub angle: u32,
    /// How far one step goes: pixels for Linear, percent of the way to the middle for Zoom, and
    /// about 1.8 degrees each for Radial.
    pub distance: u32,
    pub steps: u32,
}

/// How Motion Blur smears.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MotionBlurStyle {
    /// Along a line.
    #[default]
    Linear,
    /// Round the middle.
    Radial,
    /// To the middle.
    Zoom,
}

impl MotionBlurStyle {
    /// The styles in the window's order.
    pub const ALL: [MotionBlurStyle; 3] =
        [MotionBlurStyle::Linear, MotionBlurStyle::Radial, MotionBlurStyle::Zoom];

    /// The window's name for the style.
    pub fn name(self) -> &'static str {
        match self {
            MotionBlurStyle::Linear => "Linear",
            MotionBlurStyle::Radial => "Radial",
            MotionBlurStyle::Zoom => "Zoom",
        }
    }
}

impl MotionBlur {
    pub const ANGLE_RANGE: RangeInclusive<u32> = 0..=360;
    pub const DISTANCE_RANGE: RangeInclusive<u32> = 0..=1000;
    pub const STEPS_RANGE: RangeInclusive<u32> = 0..=1000;
}

impl Default for MotionBlur {
    fn default() -> Self {
        MotionBlur { style: MotionBlurStyle::Linear, angle: 45, distance: 5, steps: 5 }
    }
}

/// Each pixel becomes the average of itself and the steps from it, up to the first outside. With
/// no steps the original repeats the top row all the way down, and so does this.
pub fn motion_blur(picture: &RgbaImage, set: MotionBlur) -> RgbaImage {
    let steps = held(set.steps, &MotionBlur::STEPS_RANGE) as i32;
    let distance = f64::from(held(set.distance, &MotionBlur::DISTANCE_RANGE));
    let angle = f64::from(held(set.angle, &MotionBlur::ANGLE_RANGE)) / 180.0 * PI;
    let (sin, cos) = (angle.sin(), angle.cos());
    let (w, h) = (picture.width() as i32, picture.height() as i32);
    let (middle_x, middle_y) = (f64::from(w / 2), f64::from(h / 2));
    RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        if steps == 0 {
            return *picture.get_pixel(x, 0);
        }
        let (px, py) = (f64::from(x), f64::from(y));
        let (dx, dy) = (px - middle_x, py - middle_y);
        let (r, way) = ((dy * dy + dx * dx).sqrt(), dy.atan2(dx));
        let mut total = picture.get_pixel(x, y).0.map(u32::from);
        let mut count = 1;
        for i in 1..steps {
            let far = f64::from(i) * distance;
            let (x, y) = match set.style {
                MotionBlurStyle::Linear => (sin * far + px, cos * far + py),
                MotionBlurStyle::Radial => {
                    let way = f64::from(i - steps / 2) * distance / PI / 10.0 + way;
                    let (sin, cos) = sin_cos(way);
                    (cos * r + middle_x, sin * r + middle_y)
                }
                MotionBlurStyle::Zoom => {
                    let part = 1.0 - far / 100.0;
                    (dx * part + middle_x, dy * part + middle_y)
                }
            };
            let (x, y) = (x as i32, y as i32);
            if !(0..w).contains(&x) || !(0..h).contains(&y) {
                break;
            }
            for (total, v) in total.iter_mut().zip(picture.get_pixel(x as u32, y as u32).0) {
                *total += u32::from(v);
            }
            count += 1;
        }
        Rgba(total.map(|v| (v / count) as u8))
    })
}

/// The sine and cosine, right to the last digit. The system's can be one digit off, and in Radial
/// Motion Blur many places are a whole number in the original, where one digit less shows the
/// pixel before. In a photo about one value in 10,000 still differs from the original's. Each value
/// is kept in two parts, the second what the first is off by.
fn sin_cos(v: f64) -> (f64, f64) {
    let sum = |a: (f64, f64), b: (f64, f64)| {
        let v = a.0 + b.0;
        let part = v - a.0;
        let off = (a.0 - (v - part)) + (b.0 - part) + a.1 + b.1;
        (v + off, off - ((v + off) - v))
    };
    let times = |a: (f64, f64), b: (f64, f64)| {
        let v = a.0 * b.0;
        (v, a.0.mul_add(b.0, -v) + a.0 * b.1 + a.1 * b.0)
    };
    let over = |a: (f64, f64), n: f64| {
        let v = a.0 / n;
        (v, ((-v).mul_add(n, a.0) + a.1) / n)
    };
    // The rest of a series: 1 / from!, then each next term over the two next numbers.
    let tail = |square: f64, from: u32| {
        let (mut term, mut all) = (1.0 / (1..=from).map(f64::from).product::<f64>(), 0.0);
        for i in 0..8 {
            all += term;
            let next = f64::from(from + 2 * i);
            term *= -square / ((next + 1.0) * (next + 2.0));
        }
        all
    };

    // First to within an eighth of a turn of the nearest quarter.
    let quarters = (v / FRAC_PI_2).round();
    let (near, off) = times((quarters, 0.0), (FRAC_PI_2, 6.123_233_995_736_766e-17));
    let a = sum((v - near, 0.0), (-off, 0.0));
    let square = times(a, a);
    let third = over(times(square, a), 6.0);
    let fifth = square.0 * square.0 * a.0 * tail(square.0, 5);
    let sin = sum(a, (-third.0, fifth - third.1)).0;
    let fourth = over(times(square, square), 24.0);
    let sixth = square.0 * square.0 * square.0 * tail(square.0, 6);
    let half = sum((1.0, 0.0), (-square.0 / 2.0, -square.1 / 2.0));
    let cos = sum(half, (fourth.0, fourth.1 - sixth)).0;
    match quarters.rem_euclid(4.0) as u32 {
        0 => (sin, cos),
        1 => (cos, -sin),
        2 => (-sin, -cos),
        _ => (-cos, sin),
    }
}

/// Scribble: a softened picture with its edges drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scribble {
    /// 0 to 3: how the picture is softened. 0 blurs it, 1 takes the value halfway between the
    /// lightest and the darkest round each pixel, 2 leaves only eight clear colours, and 3 does
    /// nothing.
    pub mode: u32,
    /// Percent.
    pub line_darkness: u32,
    /// Look for edges in the softened picture instead of the picture itself.
    pub filter_first: bool,
}

impl Scribble {
    pub const MODE_RANGE: RangeInclusive<u32> = 0..=3;
    pub const LINE_DARKNESS_RANGE: RangeInclusive<u32> = 0..=100;
}

impl Default for Scribble {
    fn default() -> Self {
        Scribble { mode: 0, line_darkness: 90, filter_first: false }
    }
}

pub fn scribble(picture: &RgbaImage, set: Scribble) -> RgbaImage {
    let base = on_white(picture);
    let mut out = match held(set.mode, &Scribble::MODE_RANGE) {
        0 => per_colour(&base, |plane| gaussian(plane, 2.5)),
        1 => per_colour(&base, |plane| {
            windows(plane, 5, |near| {
                let (least, most) = near.fold((255, 0), |(a, b), v| (v.min(a), v.max(b)));
                ((u32::from(least) + u32::from(most)) / 2) as u8
            })
        }),
        2 => each_value(&base, |v| if v < 128 { 0 } else { 255 }),
        // The original means to take out specks here, but does not say in which colours.
        _ => base.clone(),
    };
    let from = Gray::of(if set.filter_first { &out } else { &base });
    let light = 1.0 - f64::from(held(set.line_darkness, &Scribble::LINE_DARKNESS_RANGE)) / 100.0;
    for (p, line) in out.pixels_mut().zip(edges(&from, 0.1, 0.5, 0.9).data) {
        if line == 0 {
            for c in &mut p.0[..3] {
                *c = byte(f64::from(*c) * light);
            }
        }
    }
    with_alpha_of(out, picture)
}

/// Runs `f` on the `size` x `size` pixels round each pixel. Past an edge, the edge pixel counts
/// again.
fn windows(plane: &Gray, size: usize, f: impl Fn(&mut dyn Iterator<Item = u8>) -> u8) -> Gray {
    let half = size / 2;
    let (w, h) = (plane.width, plane.height);
    let near =
        move |v: usize, len: usize| (v..v + size).map(move |v| v.saturating_sub(half).min(len - 1));
    let mut data = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            data.push(f(&mut near(y, h).flat_map(|y| near(x, w).map(move |x| plane.at(x, y)))));
        }
    }
    Gray { data, ..*plane }
}

/// Stipple: soft spots of light and dark, as if dabbed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stipple {
    pub spot_size: u32,
    /// 0 to 4: what each pixel takes from the square round it. 0 and 4 the average, 1 the darkest,
    /// 2 the lightest and 3 the geometric mean.
    pub filter: u32,
    /// Ticked, the spots come after the filter, unticked before it: the original has its box the
    /// wrong way round.
    pub noise_first: bool,
}

impl Stipple {
    pub const SPOT_SIZE_RANGE: RangeInclusive<u32> = 0..=100;
    pub const FILTER_RANGE: RangeInclusive<u32> = 0..=4;
}

impl Default for Stipple {
    fn default() -> Self {
        Stipple { spot_size: 50, filter: 0, noise_first: true }
    }
}

pub fn stipple(picture: &RgbaImage, set: Stipple, noise: &mut NoiseSource) -> RgbaImage {
    let hills = Hills::new(noise);
    let spot = held(set.spot_size, &Stipple::SPOT_SIZE_RANGE);
    let step = 1.0 - f64::from(spot) / 100.0 * 0.9;
    let w = picture.width() as usize;
    let spots: Vec<i32> = (0..w * picture.height() as usize)
        .map(|i| hills.solid((i % w) as f64 * step, (i / w) as f64 * step, 0.0))
        .map(|v| i32::from(byte(v * 128.0 + 127.0)) - 128)
        .collect();
    let size = if spot > 80 {
        7
    } else if spot > 50 {
        5
    } else {
        3
    };
    let with_spots = |plane: &Gray, least: i32| Gray {
        data: plane
            .data
            .iter()
            .zip(&spots)
            .map(|(&v, spot)| (i32::from(v) + spot).clamp(least, 255) as u8)
            .collect(),
        ..*plane
    };
    let area = (size * size) as u32;
    let root: Vec<f64> = (0..256).map(|v| f64::from(v).powf(1.0 / f64::from(area))).collect();
    let filter = |plane: &Gray| match held(set.filter, &Stipple::FILTER_RANGE) {
        1 => windows(plane, size, |near| near.min().unwrap_or(0)),
        2 => windows(plane, size, |near| near.max().unwrap_or(0)),
        3 => windows(plane, size, |near| {
            let product: f64 = near.map(|v| root[usize::from(v)]).product();
            byte(product)
        }),
        _ => windows(plane, size, |near| (near.map(u32::from).sum::<u32>() / area) as u8),
    };
    let out = per_colour(&on_white(picture), |plane| {
        if set.noise_first {
            with_spots(&filter(&plane.map(|v| v.max(1))), 0)
        } else {
            filter(&with_spots(plane, 1))
        }
    });
    with_alpha_of(out, picture)
}
