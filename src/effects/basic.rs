//! Blur, Brightness/Contrast, Crackle, Emboss, Gauze, Grayscale, Mosaic, Oil Painting, Remove
//! Scratches, Sepia, Sharpen, Solarize, Tint and Watercolor.
//!
//! Each effect with settings has a struct named after it. Its fields are the window's settings in
//! the window's units, its `Default` is what the Default button sets, and its `*_RANGE` consts are
//! the limits of the window's fields. A value outside its limits is held to them.

use std::ops::RangeInclusive;

use image::RgbaImage;

use super::{
    Gray, Mix, byte, each_value, gaussian, grey_picture, mix, on_white, per_colour, relief,
    sharpen_plane, window_sums, with_alpha_of,
};

fn held<T: Ord + Copy>(v: T, range: &RangeInclusive<T>) -> T {
    v.clamp(*range.start(), *range.end())
}

fn percent(v: u32, range: &RangeInclusive<u32>) -> f64 {
    f64::from(held(v, range)) / 100.0
}

/// Blur: mixes each pixel with the average of the square round it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blur {
    /// The square's side in pixels. An even size works as the next odd one.
    pub filter_size: u32,
    /// Percent of the average in the mix.
    pub intensity: u32,
}

impl Blur {
    pub const FILTER_SIZE_RANGE: RangeInclusive<u32> = 1..=200;
    pub const INTENSITY_RANGE: RangeInclusive<u32> = 1..=100;

    /// What Effects > Blur uses. It is the one menu item that does not use the window's defaults.
    pub const MENU: Blur = Blur { filter_size: 21, intensity: 75 };
}

impl Default for Blur {
    fn default() -> Self {
        Blur { filter_size: 8, intensity: 57 }
    }
}

pub fn blur(picture: &RgbaImage, set: Blur) -> RgbaImage {
    let size = held(set.filter_size, &Blur::FILTER_SIZE_RANGE);
    let share = percent(set.intensity, &Blur::INTENSITY_RANGE);
    per_colour(picture, |plane| {
        let (sums, n) = window_sums(plane, size);
        let mixed = |(&v, sum): (&u8, i64)| {
            byte((sum / (n * n)) as f64 * share) + byte(f64::from(v) * (1.0 - share))
        };
        Gray { data: plane.data.iter().zip(sums).map(mixed).collect(), ..*plane }
    })
}

/// Brightness/Contrast: two sliders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BrightnessContrast {
    pub brightness: i32,
    pub contrast: i32,
}

impl BrightnessContrast {
    pub const BRIGHTNESS_RANGE: RangeInclusive<i32> = -100..=100;
    pub const CONTRAST_RANGE: RangeInclusive<i32> = -100..=100;
}

pub fn brightness_contrast(picture: &RgbaImage, set: BrightnessContrast) -> RgbaImage {
    let brightness = held(set.brightness, &BrightnessContrast::BRIGHTNESS_RANGE);
    let contrast = held(set.contrast, &BrightnessContrast::CONTRAST_RANGE);
    let shift = f64::from(brightness) / 100.0 * 255.0;
    let curve = contrast_curve(f64::from(contrast) / 100.0);
    each_value(picture, |v| byte(curve[usize::from(v)] + shift))
}

/// The contrast slider's curve: four straight lines through five points, bent about the middle.
fn contrast_curve(contrast: f64) -> [f64; 256] {
    let contrast = contrast.clamp(-0.99, 0.99);
    let bend = 1.0 - contrast.abs();
    let (first, last) = if contrast >= 0.0 {
        ((127.0 * contrast, 0.0), (255.0 - 127.0 * contrast, 255.0))
    } else {
        ((0.0, -127.0 * contrast), (255.0, 255.0 + 127.0 * contrast))
    };
    let middle = (128.0, 128.0);
    let points = [
        first,
        ((first.0 + middle.0) * 0.5, (middle.1 - first.1) * 0.5 * bend + first.1),
        middle,
        ((last.0 + middle.0) * 0.5, last.1 - (last.1 - middle.1) * 0.5 * bend),
        last,
    ];
    let mut curve: [f64; 256] = std::array::from_fn(|i| if i < 129 { 0.0 } else { 255.0 });
    for (i, pair) in points.windows(2).enumerate() {
        let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
        let slope = (y1 - y0) / (x1 - x0);
        let from = x0 as usize;
        let to = if i == 3 { 255 } else { (from + (x1 - x0) as usize).min(255) };
        for (step, v) in curve[from..=to].iter_mut().enumerate() {
            *v = (step as f64 * slope + y0).clamp(0.0, 255.0);
        }
    }
    curve
}

/// Crackle: the picture pressed into a cracked surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crackle {
    pub depth: u32,
    /// Which cracks: 0 to 4.
    pub mode: u32,
}

impl Crackle {
    pub const DEPTH_RANGE: RangeInclusive<u32> = 0..=100;
    pub const MODE_RANGE: RangeInclusive<u32> = 0..=4;
}

impl Default for Crackle {
    fn default() -> Self {
        Crackle { depth: 50, mode: 2 }
    }
}

pub fn crackle(picture: &RgbaImage, set: Crackle) -> RgbaImage {
    let base = on_white(picture);
    let gray = Gray::of(&base);
    let blocks = match held(set.mode, &Crackle::MODE_RANGE) {
        0 => spread(&spread(&gray, false), true),
        1 => {
            let opened = spread(&spread(&gray, false), true);
            let data = gray.data.iter().zip(&opened.data).map(|(a, b)| a.saturating_sub(*b));
            Gray { data: data.collect(), ..gray }
        }
        2 => spread(&spread(&gray, true), false),
        3 => spread(&gray, true),
        _ => spread(&gray, false),
    };
    let height = sharpen_plane(&blocks, 5, percent(set.depth, &Crackle::DEPTH_RANGE));
    let mut out = base;
    for (p, light) in out.pixels_mut().zip(relief(&height, 0.5, 0.5, 5)) {
        if let Some(light) = light {
            for c in &mut p.0[..3] {
                *c = ((u32::from(*c) * u32::from(light)) >> 8) as u8;
            }
        }
    }
    even_brightness(&mut out, 20..=230);
    with_alpha_of(out, picture)
}

/// The lightest (or darkest) value of the 7 x 7 square round each pixel, one step further.
fn spread(plane: &Gray, lighter: bool) -> Gray {
    let (w, h) = (plane.width, plane.height);
    let pick = |a: u8, b: u8| if lighter { a.max(b) } else { a.min(b) };
    let round = |at: usize, len: usize| at.saturating_sub(3)..=(at + 3).min(len - 1);
    let mut across = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            across.push(round(x, w).map(|i| plane.at(i, y)).reduce(pick).unwrap());
        }
    }
    let mut data = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let v = round(y, h).map(|i| across[i * w + x]).reduce(pick).unwrap();
            data.push(if lighter { v.saturating_add(1) } else { v.saturating_sub(1) });
        }
    }
    Gray { data, ..*plane }
}

/// Spreads the picture's brightness evenly over 0 to 255, counting only pixels within `counted`.
fn even_brightness(picture: &mut RgbaImage, counted: RangeInclusive<u32>) {
    let bright = |p: &image::Rgba<u8>| (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3;
    let mut counts = [0u64; 256];
    for p in picture.pixels() {
        let b = bright(p);
        if counted.contains(&b) {
            counts[b as usize] += 1;
        }
    }
    let total: u64 = counts.iter().sum();
    let mut below = 0;
    let target = counts.map(|n| {
        below += n;
        (below * 255).checked_div(total).unwrap_or(0) as i32
    });
    for p in picture.pixels_mut() {
        let b = bright(p) as i32;
        let down = b - target[b as usize];
        for c in &mut p.0[..3] {
            *c = (i32::from(*c) - down).clamp(0, 255) as u8;
        }
    }
}

/// Emboss: a grey relief lit from one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Emboss {
    /// Degrees.
    pub light_angle: i32,
    /// Degrees.
    pub light_height: i32,
    pub depth: u32,
}

impl Emboss {
    pub const LIGHT_ANGLE_RANGE: RangeInclusive<i32> = -180..=180;
    pub const LIGHT_HEIGHT_RANGE: RangeInclusive<i32> = 0..=180;
    pub const DEPTH_RANGE: RangeInclusive<u32> = 1..=500;
}

impl Default for Emboss {
    fn default() -> Self {
        Emboss { light_angle: 45, light_height: 35, depth: 7 }
    }
}

pub fn emboss(picture: &RgbaImage, set: Emboss) -> RgbaImage {
    let mut out = on_white(picture);
    let angle = f64::from(held(set.light_angle, &Emboss::LIGHT_ANGLE_RANGE)).to_radians();
    let height = f64::from(held(set.light_height, &Emboss::LIGHT_HEIGHT_RANGE)).to_radians();
    let lit = relief(&Gray::of(&out), angle, height, held(set.depth, &Emboss::DEPTH_RANGE));
    for (p, light) in out.pixels_mut().zip(lit) {
        if let Some(v) = light {
            p.0 = [v, v, v, 255];
        }
    }
    with_alpha_of(out, picture)
}

/// Which picture Gauze lays on the blurred one, and how.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GauzeMode {
    Desaturated,
    HighContrast,
    #[default]
    FullColor,
    Max,
    Min,
}

impl GauzeMode {
    /// The modes in the window's order.
    pub const ALL: [GauzeMode; 5] = [
        GauzeMode::Desaturated,
        GauzeMode::HighContrast,
        GauzeMode::FullColor,
        GauzeMode::Max,
        GauzeMode::Min,
    ];

    /// The window's name for the mode.
    pub fn name(self) -> &'static str {
        match self {
            GauzeMode::Desaturated => "Desaturated",
            GauzeMode::HighContrast => "High Contrast",
            GauzeMode::FullColor => "Full Color",
            GauzeMode::Max => "Max",
            GauzeMode::Min => "Min",
        }
    }
}

/// Gauze: a soft copy of the picture with a clear one laid over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gauze {
    /// Percent. At 0 the soft copy is black, as in the original, so the result is dark.
    pub blur: u32,
    /// Percent. Only the modes Desaturated and High Contrast use it.
    pub sharpen: u32,
    /// Percent.
    pub clarity: u32,
    pub mode: GauzeMode,
}

impl Gauze {
    pub const BLUR_RANGE: RangeInclusive<u32> = 0..=100;
    pub const SHARPEN_RANGE: RangeInclusive<u32> = 0..=100;
    pub const CLARITY_RANGE: RangeInclusive<u32> = 0..=100;
}

impl Default for Gauze {
    fn default() -> Self {
        Gauze { blur: 50, sharpen: 60, clarity: 50, mode: GauzeMode::FullColor }
    }
}

pub fn gauze(picture: &RgbaImage, set: Gauze) -> RgbaImage {
    let base = on_white(picture);
    let sigma = percent(set.blur, &Gauze::BLUR_RANGE) * 30.0;
    let level = percent(set.sharpen, &Gauze::SHARPEN_RANGE) * 0.2;
    let clarity = percent(set.clarity, &Gauze::CLARITY_RANGE) * 0.5;
    let soft = per_colour(&base, |plane| gaussian(plane, sigma));
    let out = match set.mode {
        GauzeMode::FullColor => mix(&soft, &base, clarity, Mix::Top),
        GauzeMode::Max => mix(&soft, &base, clarity, Mix::Lighter),
        GauzeMode::Min => mix(&soft, &base, clarity, Mix::Darker),
        GauzeMode::Desaturated | GauzeMode::HighContrast => {
            let mut gray = Gray::of(&base);
            if set.mode == GauzeMode::HighContrast {
                let step = level * 0.03 + 0.97;
                gray =
                    gray.map(|v| byte(255.0 - 255.0 * step.powf(f64::from(v.saturating_sub(128)))));
            }
            let mut out = soft;
            for (p, v) in out.pixels_mut().zip(sharpen_plane(&gray, 3, level).data) {
                for c in &mut p.0[..3] {
                    *c = byte(f64::from(v) * clarity + f64::from(*c) * (1.0 - clarity));
                }
            }
            out
        }
    };
    with_alpha_of(out, picture)
}

/// Grayscale, as the Image Effects window does it (no settings).
pub fn grayscale(picture: &RgbaImage) -> RgbaImage {
    with_alpha_of(grey_picture(&Gray::of(picture)), picture)
}

/// Mosaic: big square tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mosaic {
    /// Pixels.
    pub square_size: u32,
}

impl Mosaic {
    pub const SQUARE_SIZE_RANGE: RangeInclusive<u32> = 1..=50;
}

impl Default for Mosaic {
    fn default() -> Self {
        Mosaic { square_size: 15 }
    }
}

/// A picture smaller than one square comes back unchanged.
pub fn mosaic(picture: &RgbaImage, set: Mosaic) -> RgbaImage {
    let size = held(set.square_size, &Mosaic::SQUARE_SIZE_RANGE);
    let (w, h) = picture.dimensions();
    let (cols, rows) = (w / size, h / size);
    if cols == 0 || rows == 0 {
        return picture.clone();
    }
    let small = shrink(picture, cols, rows);
    RgbaImage::from_fn(w, h, |x, y| *small.get_pixel(x * cols / w, y * rows / h))
}

/// Added before dropping a fraction, this rounds up.
const ALMOST_ONE: f64 = 0.99999999999;

/// Shrinks a picture to `cols` x `rows`, each pixel the average of the area it covers. When the
/// areas are whole pixels, only a square of the area's shorter side counts, as in the original.
fn shrink(picture: &RgbaImage, cols: u32, rows: u32) -> RgbaImage {
    let (w, h) = picture.dimensions();
    if w % cols == 0 && h % rows == 0 {
        let (wide, high) = (w / cols, h / rows);
        let side = wide.min(high);
        return RgbaImage::from_fn(cols, rows, |x, y| {
            let mut sum = [0u32; 4];
            for (py, px) in (0..side).flat_map(|j| (0..side).map(move |i| (j, i))) {
                let p = picture.get_pixel(x * wide + px, y * high + py);
                for c in 0..4 {
                    sum[c] += u32::from(p[c]);
                }
            }
            image::Rgba(sum.map(|s| (s / (side * side)) as u8))
        });
    }
    // The source pixels that cell `i` covers, and how much of each, with the original's rounding:
    // an end a hair past a whole pixel gives the last pixel almost no share.
    let cover = |i: u32, len: u32, n: u32| -> Vec<(u32, f64)> {
        let step = f64::from(len) / f64::from(n);
        let start = step * f64::from(i);
        let end = start + step;
        let past = end.fract();
        let mut cells: Vec<_> =
            (start as u32..((end + ALMOST_ONE) as u32).min(len)).map(|p| (p, 1.0)).collect();
        if past > 0.0
            && let Some(last) = cells.last_mut()
        {
            last.1 = past;
        }
        if let Some(first) = cells.first_mut() {
            first.1 = 1.0 - start.fract();
        }
        cells
    };
    // In the original's order: the last share, the whole pixels, the first share.
    let total = |cells: &[(u32, f64)]| match cells {
        [first, .., last] => last.1 + (cells.len() - 2) as f64 + first.1,
        _ => 1.0,
    };
    let across: Vec<_> = (0..cols).map(|i| cover(i, picture.width(), cols)).collect();
    let down: Vec<_> = (0..rows).map(|i| cover(i, picture.height(), rows)).collect();
    RgbaImage::from_fn(cols, rows, |x, y| {
        let (cells, lines) = (&across[x as usize], &down[y as usize]);
        let mut sum = [0f64; 4];
        for &(py, high) in lines {
            for &(px, wide) in cells {
                let p = picture.get_pixel(px, py);
                for c in 0..4 {
                    sum[c] += f64::from(p[c]) * (wide * high);
                }
            }
        }
        let area = total(cells) * lines.iter().map(|l| l.1).sum::<f64>();
        // The original drops the fraction, which can turn an opaque tile's 255 into 254. Ours keeps
        // it opaque.
        let mut mean = sum.map(|s| s / area);
        mean[3] += 1e-9;
        image::Rgba(mean.map(byte))
    })
}

/// Oil Painting: each pixel takes the colour most seen near it. Not for see-through pictures
/// (see the [module](super)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OilPainting {
    /// How far to look, in pixels. The window goes to 500; above 10 works as 10.
    pub brush_size: u32,
    /// How many shades to tell apart.
    pub density: u32,
    pub blend_edges: bool,
}

impl OilPainting {
    pub const BRUSH_SIZE_RANGE: RangeInclusive<u32> = 1..=500;
    pub const DENSITY_RANGE: RangeInclusive<u32> = 0..=255;
}

impl Default for OilPainting {
    fn default() -> Self {
        OilPainting { brush_size: 5, density: 128, blend_edges: true }
    }
}

pub fn oil_painting(picture: &RgbaImage, set: OilPainting) -> RgbaImage {
    let base = on_white(picture);
    let brush = held(set.brush_size, &OilPainting::BRUSH_SIZE_RANGE).min(10) as usize;
    let density = held(set.density, &OilPainting::DENSITY_RANGE);
    let shades = Gray::of(&base).map(|v| byte(f64::from(v) * (f64::from(density) / 255.0)));
    let (w, h) = (shades.width, shades.height);
    let mut out = base.clone();
    for (x, y, p) in out.enumerate_pixels_mut() {
        let (x, y) = (x as usize, y as usize);
        let mut seen = [(0u32, [0u32; 3]); 256];
        for ny in y.saturating_sub(brush)..=(y + brush).min(h - 1) {
            for nx in x.saturating_sub(brush)..=(x + brush).min(w - 1) {
                let near = base.get_pixel(nx as u32, ny as u32);
                let (count, sum) = &mut seen[usize::from(shades.at(nx, ny))];
                *count += 1;
                for c in 0..3 {
                    sum[c] += u32::from(near[c]);
                }
            }
        }
        // The shade seen most, and the one that led before it.
        let (mut most, mut before) = ((0, [0; 3]), (0, [0; 3]));
        for shade in &seen[..=density as usize] {
            if shade.0 > most.0 {
                before = most;
                most = *shade;
            }
        }
        for c in 0..3 {
            let main = most.1[c] / most.0;
            p[c] = if set.blend_edges && before.0 > 0 {
                let share = f64::from(before.0) / f64::from(most.0);
                let other = before.1[c] / before.0;
                byte(f64::from(main) * (1.0 - share) + f64::from(other) * share)
            } else {
                main as u8
            };
        }
    }
    out
}

/// Remove Scratches: replaces a pixel that stands out by the middle value of the square round it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveScratches {
    /// The square's side in pixels. An even size works as the next odd one.
    pub filter_size: u32,
    /// How far a value must stand out to be replaced. At 0 all are, and the blend is not used.
    pub detail: u32,
    pub blend_percent: u32,
}

impl RemoveScratches {
    pub const FILTER_SIZE_RANGE: RangeInclusive<u32> = 2..=100;
    pub const DETAIL_RANGE: RangeInclusive<u32> = 0..=255;
    pub const BLEND_PERCENT_RANGE: RangeInclusive<u32> = 0..=100;
}

impl Default for RemoveScratches {
    fn default() -> Self {
        RemoveScratches { filter_size: 7, detail: 50, blend_percent: 100 }
    }
}

pub fn remove_scratches(picture: &RgbaImage, set: RemoveScratches) -> RgbaImage {
    let size = held(set.filter_size, &RemoveScratches::FILTER_SIZE_RANGE);
    let detail = held(set.detail, &RemoveScratches::DETAIL_RANGE) as i32;
    let blend = percent(set.blend_percent, &RemoveScratches::BLEND_PERCENT_RANGE);
    let blend = (blend * 255.0) as i32;
    per_colour(picture, |plane| {
        let mut out = medians(plane, size);
        if detail > 0 {
            for (m, &v) in out.data.iter_mut().zip(&plane.data) {
                let off = i32::from(*m) - i32::from(v);
                *m = if off.abs() > detail {
                    ((off * blend + 128) / 255 + i32::from(v)) as u8
                } else {
                    v
                };
            }
        }
        out
    })
}

/// The middle value of the square of `size` x `size` pixels round each pixel. Past an edge, the
/// edge pixel counts again.
fn medians(plane: &Gray, size: u32) -> Gray {
    let half = (size | 1) as isize / 2;
    let middle = ((size | 1) * (size | 1) / 2) as i32;
    let (w, h) = (plane.width, plane.height);
    let mut data = Vec::with_capacity(w * h);
    for y in 0..h as isize {
        let mut counts = [0i32; 256];
        let count_column = |counts: &mut [i32; 256], x: isize, by: i32| {
            let x = x.clamp(0, w as isize - 1) as usize;
            for ny in y - half..=y + half {
                let ny = ny.clamp(0, h as isize - 1) as usize;
                counts[usize::from(plane.at(x, ny))] += by;
            }
        };
        for x in -half..=half {
            count_column(&mut counts, x, 1);
        }
        for x in 0..w as isize {
            let mut below = 0;
            let median = counts.iter().position(|n| {
                below += n;
                below > middle
            });
            data.push(median.unwrap_or(255) as u8);
            count_column(&mut counts, x - half, -1);
            count_column(&mut counts, x + half + 1, 1);
        }
    }
    Gray { data, ..*plane }
}

/// Sepia: the picture in shades of one colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sepia {
    /// Red, green, blue. Only its hue counts.
    pub tint_color: [u8; 3],
}

impl Default for Sepia {
    fn default() -> Self {
        Sepia { tint_color: [0xc0, 0x80, 0x00] }
    }
}

pub fn sepia(picture: &RgbaImage, set: Sepia) -> RgbaImage {
    let hue = hue(set.tint_color);
    let mut out = picture.clone();
    for p in out.pixels_mut() {
        let [r, g, b] = [p[0], p[1], p[2]].map(f64::from);
        let light = (r * 0.299 + g * 0.587 + b * 0.114) / 256.0;
        let rgb = from_hsv(hue, 1.0 - light, light);
        for c in 0..3 {
            p[c] = byte(rgb[c] * 256.0);
        }
    }
    out
}

/// A colour's hue in sixths of a turn. Grey has 0. Black has the original's mark for "no hue", one
/// degree below 0, which then counts as a hue and takes a little green out.
fn hue(rgb: [u8; 3]) -> f64 {
    let [r, g, b] = rgb.map(f64::from);
    let most = r.max(g).max(b);
    let spread = most - r.min(g).min(b);
    if most == 0.0 {
        -1.0 / 60.0
    } else if spread == 0.0 {
        0.0
    } else if most == r {
        ((g - b) / spread).rem_euclid(6.0)
    } else if most == g {
        (b - r) / spread + 2.0
    } else {
        (r - g) / spread + 4.0
    }
}

fn from_hsv(hue: f64, saturation: f64, value: f64) -> [f64; 3] {
    let part = hue.fract();
    let low = (1.0 - saturation) * value;
    let falling = (1.0 - part * saturation) * value;
    let rising = (1.0 - (1.0 - part) * saturation) * value;
    match hue as u32 {
        0 => [value, rising, low],
        1 => [falling, value, low],
        2 => [low, value, rising],
        3 => [low, falling, value],
        4 => [rising, low, value],
        _ => [value, low, falling],
    }
}

/// Sharpen: pushes each pixel away from its neighbours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sharpen {
    /// The side of the square of neighbours, in pixels. An even size works as the next odd one.
    pub filter_size: u32,
    /// Percent.
    pub intensity: u32,
}

impl Sharpen {
    pub const FILTER_SIZE_RANGE: RangeInclusive<u32> = 1..=10;
    pub const INTENSITY_RANGE: RangeInclusive<u32> = 1..=100;
}

impl Default for Sharpen {
    fn default() -> Self {
        Sharpen { filter_size: 3, intensity: 20 }
    }
}

pub fn sharpen(picture: &RgbaImage, set: Sharpen) -> RgbaImage {
    let size = held(set.filter_size, &Sharpen::FILTER_SIZE_RANGE);
    let level = percent(set.intensity, &Sharpen::INTENSITY_RANGE);
    per_colour(picture, |plane| sharpen_plane(plane, size, level))
}

/// Solarize: turns the light half of each colour over (no settings).
pub fn solarize(picture: &RgbaImage) -> RgbaImage {
    each_value(picture, |v| if v < 127 { v } else { 255 - v })
}

/// Tint: turns all colours by an angle, as a television's Red to Green slider does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tint {
    /// Degrees. The slider's left end (Red) is -180, its right end (Green) 180.
    pub tint: i32,
}

impl Tint {
    pub const TINT_RANGE: RangeInclusive<i32> = -180..=180;
}

pub fn tint(picture: &RgbaImage, set: Tint) -> RgbaImage {
    let angle = f64::from(held(set.tint, &Tint::TINT_RANGE)).to_radians();
    let (sin, cos) = (angle.sin() * 256.0, angle.cos() * 256.0);
    let mut out = on_white(picture);
    for p in out.pixels_mut() {
        let [r, g, b] = [p[0], p[1], p[2]].map(i32::from);
        let red = f64::from((r * 70 - b * 11 - g * 59) / 100);
        let blue = f64::from((b * 89 - r * 30 - g * 59) / 100);
        let light = (r * 30 + b * 11 + g * 59) / 100;
        let new_blue = ((blue * cos - red * sin) / 256.0) as i32;
        let new_red = ((red * cos + blue * sin) / 256.0) as i32;
        let new_green = (new_red * 51 + new_blue * 19) / 100;
        for (c, v) in [new_red + light, light - new_green, new_blue + light].iter().enumerate() {
            p[c] = (*v).clamp(0, 255) as u8;
        }
    }
    with_alpha_of(out, picture)
}

/// Watercolor: washed-out patches of soft shade. Not for see-through pictures (see the
/// [module](super)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Watercolor {
    /// Percent.
    pub blur: u32,
    pub increase_contrast: bool,
    pub lighten_image: bool,
}

impl Watercolor {
    pub const BLUR_RANGE: RangeInclusive<u32> = 1..=100;
}

impl Default for Watercolor {
    fn default() -> Self {
        Watercolor { blur: 50, increase_contrast: false, lighten_image: false }
    }
}

pub fn watercolor(picture: &RgbaImage, set: Watercolor) -> RgbaImage {
    let base = on_white(picture);
    let mut soft = gaussian(&Gray::of(&base), percent(set.blur, &Watercolor::BLUR_RANGE) * 30.0);
    if set.increase_contrast {
        soft = stretched(&soft);
    }
    let how = if set.lighten_image { Mix::Lighter } else { Mix::Darker };
    mix(&base, &grey_picture(&soft), 1.0, how)
}

/// Stretches the shades to fill 0 to 255, letting the darkest and lightest 5% run out.
fn stretched(plane: &Gray) -> Gray {
    let mut counts = [0usize; 256];
    for &v in &plane.data {
        counts[usize::from(v)] += 1;
    }
    let all = plane.data.len() as f64;
    let (dark, light) = ((all * 0.05) as usize, (all * (1.0 - 0.05)) as usize);
    let (mut low, mut high, mut below) = (None, 255, 0);
    for (v, n) in counts.iter().enumerate() {
        below += n;
        if below >= dark && low.is_none() {
            low = Some(v);
        } else if below >= light {
            high = v;
            break;
        }
    }
    let low = low.unwrap_or(255).min(high);
    let span = high - low;
    let scale = if span == 0 { 0.0 } else { (255.0f64).trunc() / span as f64 };
    plane.map(|v| byte((f64::from(v) - low as f64) * scale))
}
