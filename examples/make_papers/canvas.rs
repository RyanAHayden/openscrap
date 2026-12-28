//! The drawing tools the papers are made with: colours, repeatable noise and shapes drawn on a square sheet.

use std::f32::consts::{PI, TAU};

/// A colour, each part from 0 to 1.
pub type Rgb = [f32; 3];

/// A colour from its `0xRRGGBB` number.
pub fn hex(rgb: u32) -> Rgb {
    [16, 8, 0].map(|shift| ((rgb >> shift) & 0xff) as f32 / 255.0)
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Makes a colour lighter (above 1) or darker (below 1).
pub fn light(c: Rgb, by: f32) -> Rgb {
    c.map(|v| v * by)
}

/// Lays a see-through colour over another as ink does: white leaves it as it is.
pub fn ink(under: Rgb, over: Rgb, amount: f32) -> Rgb {
    let over = mix([1.0; 3], over, amount);
    [0, 1, 2].map(|i| under[i] * over[i])
}

/// 0 below `from`, 1 above `to`, and a smooth step between.
pub fn step(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Random numbers that are the same on every run.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(u64::from(seed) ^ 0x5eed_0f0b)
    }

    /// A number from 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.unit()
    }

    pub fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[((self.unit() * from.len() as f32) as usize).min(from.len() - 1)]
    }
}

/// A number from 0 to 1 for a grid cell.
pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9e37_79b1);
    for v in [x as u32, y as u32] {
        h = (h ^ v).wrapping_mul(0x85eb_ca77);
        h = (h ^ (h >> 15)).wrapping_mul(0xc2b2_ae3d);
        h ^= h >> 13;
    }
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Smooth noise from about -1 to 1. `u` and `v` run from 0 to 1 over the sheet, which holds `cells`
/// bumps each way and repeats without a seam.
pub fn noise(u: f32, v: f32, cells: (i32, i32), seed: u32) -> f32 {
    let (x, y) = (u * cells.0 as f32, v * cells.1 as f32);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let corner = |dx: i32, dy: i32| {
        let (cx, cy) = (x0 as i32 + dx, y0 as i32 + dy);
        let turn = hash(cx.rem_euclid(cells.0), cy.rem_euclid(cells.1), seed) * TAU;
        turn.cos() * (fx - dx as f32) + turn.sin() * (fy - dy as f32)
    };
    let ease = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (sx, sy) = (ease(fx), ease(fy));
    let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * sx;
    let bottom = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * sx;
    (top + (bottom - top) * sy) * 1.5
}

/// Noise in layers, each twice as fine and half as strong as the one before.
pub fn layers(u: f32, v: f32, cells: (i32, i32), count: u32, seed: u32) -> f32 {
    (0..count)
        .map(|i| noise(u, v, (cells.0 << i, cells.1 << i), seed + i * 101) / (1 << i) as f32)
        .sum()
}

/// Irregular cells: how far the nearest cell's edge is (0 on it), and that cell's own number.
pub fn grains(u: f32, v: f32, cells: i32, seed: u32) -> (f32, f32) {
    let (x, y) = (u * cells as f32, v * cells as f32);
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (mut near, mut next, mut id) = (f32::MAX, f32::MAX, 0.0);
    for cy in y0 - 1..=y0 + 1 {
        for cx in x0 - 1..=x0 + 1 {
            let (wx, wy) = (cx.rem_euclid(cells), cy.rem_euclid(cells));
            let px = cx as f32 + hash(wx, wy, seed);
            let py = cy as f32 + hash(wx, wy, seed + 1);
            let away = (px - x).hypot(py - y);
            if away < near {
                (next, near, id) = (near, away, hash(wx, wy, seed + 2));
            } else if away < next {
                next = away;
            }
        }
    }
    (next - near, id)
}

/// A leaf's outline.
#[derive(Clone, Copy)]
pub enum LeafKind {
    /// Widest near the stem, with a sharp tip.
    Pointed,
    /// Nearly a circle.
    Round,
    /// Wavy lobes down both sides.
    Lobed,
    /// Long and narrow.
    Blade,
}

/// A leaf to draw: where its stem meets it, its length, the way it points and its colour.
#[derive(Clone, Copy)]
pub struct Leaf {
    pub kind: LeafKind,
    pub at: (f32, f32),
    pub length: f32,
    pub turn: f32,
    pub color: Rgb,
    pub alpha: f32,
}

/// A square sheet of paper.
pub struct Sheet {
    pub size: usize,
    /// Shapes that run off one side come back in at the other, so the sheet repeats without a seam.
    pub wraps: bool,
    pub px: Vec<Rgb>,
}

impl Sheet {
    pub fn new(size: usize, wraps: bool, color: impl Fn(f32, f32) -> Rgb + Sync) -> Sheet {
        let mut sheet = Sheet { size, wraps, px: vec![[0.0; 3]; size * size] };
        sheet.each(|u, v, _| color(u, v));
        sheet
    }

    /// Changes every pixel: `change` gets its place (0 to 1 each way) and its colour.
    pub fn each(&mut self, change: impl Fn(f32, f32, Rgb) -> Rgb + Sync) {
        let size = self.size;
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let rows = size.div_ceil(threads);
        std::thread::scope(|scope| {
            for (part, px) in self.px.chunks_mut(rows * size).enumerate() {
                let change = &change;
                scope.spawn(move || {
                    for (i, p) in px.iter_mut().enumerate() {
                        let (x, y) = (i % size, part * rows + i / size);
                        let at = |v: usize| (v as f32 + 0.5) / size as f32;
                        *p = change(at(x), at(y), *p);
                    }
                });
            }
        });
    }

    /// Draws in the box `reach` pixels round a point: `color` gets how far a pixel is from the
    /// point, and gives its colour and how solid it is.
    pub fn stamp(
        &mut self,
        at: (f32, f32),
        reach: f32,
        color: impl Fn(f32, f32) -> Option<(Rgb, f32)>,
    ) {
        let size = self.size as i32;
        for y in (at.1 - reach).floor() as i32..=(at.1 + reach).ceil() as i32 {
            for x in (at.0 - reach).floor() as i32..=(at.0 + reach).ceil() as i32 {
                let inside = (0..size).contains(&x) && (0..size).contains(&y);
                if !inside && !self.wraps {
                    continue;
                }
                let Some((c, alpha)) = color(x as f32 + 0.5 - at.0, y as f32 + 0.5 - at.1) else {
                    continue;
                };
                let i = y.rem_euclid(size) as usize * self.size + x.rem_euclid(size) as usize;
                self.px[i] = mix(self.px[i], c, alpha);
            }
        }
    }

    pub fn dot(&mut self, at: (f32, f32), radius: f32, color: Rgb, alpha: f32) {
        self.stamp(at, radius + 1.0, |dx, dy| {
            Some((color, alpha * step(radius + 0.7, radius - 0.7, dx.hypot(dy))))
        });
    }

    /// A line through these points, `from` pixels wide at its start and `to` at its end.
    pub fn line(&mut self, points: &[(f32, f32)], (from, to): (f32, f32), color: Rgb, alpha: f32) {
        let (mut low, mut high) = (points[0], points[0]);
        for p in points {
            low = (low.0.min(p.0), low.1.min(p.1));
            high = (high.0.max(p.0), high.1.max(p.1));
        }
        let mid = ((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0);
        let reach = (high.0 - low.0).max(high.1 - low.1) / 2.0 + from.max(to) + 1.0;
        let parts = (points.len() - 1) as f32;
        self.stamp(mid, reach, |dx, dy| {
            let (x, y) = (mid.0 + dx, mid.1 + dy);
            // How far outside the line's edge the pixel is, at its nearest.
            let mut out = f32::MAX;
            for (i, pair) in points.windows(2).enumerate() {
                let (a, b) = (pair[0], pair[1]);
                let (lx, ly) = (b.0 - a.0, b.1 - a.1);
                let along = ((x - a.0) * lx + (y - a.1) * ly) / (lx * lx + ly * ly).max(1e-6);
                let along = along.clamp(0.0, 1.0);
                let width = from + (to - from) * (i as f32 + along) / parts;
                let away = (x - a.0 - lx * along).hypot(y - a.1 - ly * along);
                out = out.min(away - width / 2.0);
            }
            (out < 0.7).then(|| (color, alpha * step(0.7, -0.7, out)))
        });
    }

    pub fn leaf(&mut self, leaf: Leaf) {
        let Leaf { kind, at, length, turn, color, alpha } = leaf;
        let (sin, cos) = turn.sin_cos();
        self.stamp(at, length * 1.05, |dx, dy| {
            let along = (dx * cos + dy * sin) / length;
            let across = (dy * cos - dx * sin) / length;
            if !(0.0..=1.0).contains(&along) {
                return None;
            }
            let half = match kind {
                LeafKind::Pointed => {
                    0.36 * (PI * along.powf(0.75)).sin().max(0.0) * (1.0 - along * 0.35)
                }
                LeafKind::Round => 0.46 * (4.0 * along * (1.0 - along)).sqrt(),
                LeafKind::Lobed => {
                    let lobes = 0.72 + 0.28 * (along * TAU * 3.5 - 1.2).sin();
                    0.36 * (PI * along.powf(1.15)).sin().max(0.0).powf(0.6) * lobes
                }
                LeafKind::Blade => 0.13 * (PI * along.powf(0.7)).sin().max(0.0),
            };
            let inside = (half - across.abs()) * length;
            if inside < -0.7 {
                return None;
            }
            // One half catches the light; the middle rib and the side veins are paler.
            let side = if across > 0.0 { 1.05 } else { 0.94 };
            let mut c = light(color, side * (0.93 + 0.14 * along));
            let rib = step(2.2, 0.6, across.abs() * length / (length / 150.0).max(0.8));
            let veins = ((along - across.abs() * 0.8) * 9.0).rem_euclid(1.0);
            let vein = step(0.12, 0.0, (veins - 0.5).abs()) * 0.35;
            c = mix(c, [1.0, 1.0, 0.94], (rib * 0.45).max(vein * 0.5));
            c = light(c, 0.86 + 0.14 * step(0.0, length * 0.03, inside));
            Some((c, alpha * step(-0.7, 0.7, inside)))
        });
    }

    /// The sheet as 8-bit pixels.
    pub fn picture(&self) -> image::RgbImage {
        let size = self.size as u32;
        image::RgbImage::from_fn(size, size, |x, y| {
            let c = self.px[y as usize * self.size + x as usize];
            image::Rgb(c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8))
        })
    }
}

/// Points along a bent line: from `at`, `length` long, starting at angle `turn` and bending by
/// `bend` in all.
pub fn bent(at: (f32, f32), length: f32, turn: f32, bend: f32) -> Vec<(f32, f32)> {
    const PARTS: usize = 24;
    let mut points = vec![at];
    let (mut x, mut y) = at;
    for i in 0..PARTS {
        let angle = turn + bend * (i as f32 + 0.5) / PARTS as f32;
        x += angle.cos() * length / PARTS as f32;
        y += angle.sin() * length / PARTS as f32;
        points.push((x, y));
    }
    points
}
