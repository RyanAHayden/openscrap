//! The papers' surfaces, shared by the backgrounds and the paper scraps.

use std::f32::consts::TAU;

use crate::canvas::*;

/// The faint tooth of plain paper, `strength` strong.
pub fn tooth(sheet: &mut Sheet, strength: f32, seed: u32) {
    let fine = sheet.size as i32 / 5;
    sheet.each(|u, v, c| {
        let n = noise(u, v, (fine, fine), seed) * 0.7 + layers(u, v, (9, 9), 3, seed + 7) * 0.5;
        light(c, 1.0 + n * strength)
    });
}

/// Short bent fibres scattered over the sheet, `count` of them.
pub fn fibres(sheet: &mut Sheet, count: usize, colors: &[Rgb], alpha: f32, seed: u32) {
    let mut rng = Rng::new(seed);
    let size = sheet.size as f32;
    for _ in 0..count {
        let at = (rng.unit() * size, rng.unit() * size);
        let (length, turn) = (rng.range(8.0, 34.0), rng.unit() * TAU);
        let points = bent(at, length, turn, rng.range(-1.6, 1.6));
        let points: Vec<_> = points.into_iter().step_by(6).collect();
        let color = rng.pick(colors);
        let alpha = alpha * rng.range(0.3, 1.0);
        sheet.line(&points, (rng.range(0.8, 1.6), 0.8), color, alpha);
    }
}

/// Woven cloth. `threads` run each way (an even number, so it repeats); `slub` is how uneven the
/// threads are, `depth` how deep the weave looks.
pub struct Weave {
    pub color: Rgb,
    pub threads: i32,
    pub slub: f32,
    pub depth: f32,
    pub seed: u32,
}

pub fn weave(size: usize, cloth: &Weave) -> Sheet {
    let &Weave { color, threads, slub, depth, seed } = cloth;
    Sheet::new(size, true, |u, v| {
        let (x, y) = (u * threads as f32, v * threads as f32);
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        // Each thread is round, and goes under every other one it crosses.
        let across = (x.fract() - 0.5) * 2.0;
        let down = (y.fract() - 0.5) * 2.0;
        let upright = (i + j) % 2 == 0;
        let (over, along) = if upright { (across, down) } else { (down, across) };
        let round = 1.0 - over * over * 0.9 - along * along * 0.35;
        // Long streaks: a thread thick here and thin there.
        let warp = noise(u, v, (threads, 5), seed) + hash(i, 0, seed + 3) - 0.5;
        let weft = noise(u, v, (5, threads), seed + 1) + hash(0, j, seed + 4) - 0.5;
        let own = if upright { warp } else { weft };
        let streaks = own * 0.65 + (warp + weft) * 0.35;
        let cloudy = layers(u, v, (4, 4), 3, seed + 9) * 0.02;
        light(color, 1.0 + (round - 0.55) * depth + streaks * slub + cloudy)
    })
}

/// Brown wrapping paper: faint lines from the rollers, soft clouds, and fibres.
pub fn kraft(size: usize, color: Rgb, seed: u32) -> Sheet {
    let lines = size as i32 / 7;
    let mut sheet = Sheet::new(size, true, |u, v| {
        let clouds = layers(u, v, (6, 6), 4, seed) * 0.035;
        let rollers = noise(u, v, (3, lines), seed + 5) * 0.03;
        light(color, 1.0 + clouds + rollers)
    });
    let count = size * size / 420;
    fibres(
        &mut sheet,
        count,
        &[light(color, 0.72), light(color, 0.8), light(color, 1.2)],
        0.4,
        seed,
    );
    tooth(&mut sheet, 0.03, seed + 20);
    sheet
}

/// Watercolour paint on white paper: a wash that shifts between `colors`, with pools that dry
/// darker at their edges. `cells` is how many pools there are across.
pub fn watercolor(size: usize, colors: [Rgb; 3], cells: i32, seed: u32) -> Sheet {
    let grain = size as i32 / 6;
    Sheet::new(size, true, |u, v| {
        // Bending the plane makes the edges run as wet paint does.
        let bend = 0.22 / cells as f32;
        let pu = u + layers(u, v, (cells * 2, cells * 2), 4, seed + 40) * bend;
        let pv = v + layers(u, v, (cells * 2, cells * 2), 4, seed + 50) * bend;
        let wash = layers(pu, pv, (cells, cells), 3, seed);
        let shift = layers(pu, pv, (cells, cells), 2, seed + 10);
        let mut c = mix(colors[0], colors[1], step(-0.45, 0.45, shift));
        let paper = [0.995, 0.99, 0.98];
        let tooth = noise(u, v, (grain, grain), seed + 30);
        c = ink(paper, c, 0.62 + wash * 0.42 + tooth * 0.05);
        for (i, over) in [colors[2], colors[0], colors[1]].into_iter().enumerate() {
            let pool = layers(pu, pv, (cells, cells), 5, seed + 200 + i as u32 * 31);
            let inside = step(0.10, 0.14, pool);
            let edge = inside * step(0.24, 0.12, pool);
            c = ink(c, over, inside * 0.20 + edge * 0.24);
        }
        light(c, 1.0 + tooth * 0.018)
    })
}

/// A sawn board: `rings` grain lines across, and knots the grain flows round.
pub struct Wood {
    pub pale: Rgb,
    pub dark: Rgb,
    pub rings: i32,
    pub knots: &'static [(f32, f32)],
    pub seed: u32,
}

impl Wood {
    pub fn at(&self, u: f32, v: f32) -> Rgb {
        let seed = self.seed;
        let mut phase = u * self.rings as f32 + layers(u, v, (3, 1), 3, seed) * 2.6;
        let mut knot = 0.0f32;
        for &(ku, kv) in self.knots {
            let off = |a: f32, b: f32| (a - b + 0.5).rem_euclid(1.0) - 0.5;
            let (dx, dy) = (off(u, ku), off(v, kv) * 0.42);
            let near = (-(dx * dx + dy * dy) / 0.0035).exp();
            phase += near * 4.5;
            knot = knot.max(step(0.90, 0.985, near));
        }
        // A ring darkens slowly and ends sharply.
        let ring = phase.rem_euclid(1.0);
        let ring = ring.powi(2) * step(1.0, 0.86, ring);
        let strong = 0.55 + 0.45 * noise(u, v, (self.rings, 2), seed + 4);
        let streak = noise(u, v, (190, 5), seed + 6) * 0.13 + noise(u, v, (90, 3), seed + 8) * 0.10;
        let pore = step(0.45, 0.8, noise(u, v, (260, 14), seed + 9)) * 0.22;
        mix(self.pale, self.dark, 0.16 + ring * strong * 0.75 + streak + pore + knot * 0.6)
    }
}
