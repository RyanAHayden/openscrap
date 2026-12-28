//! The paper scraps: small sheets that repeat without a seam, as a paper scrap is tiled.

use std::f32::consts::{PI, TAU};

use crate::canvas::*;
use crate::textures::*;

/// A paper scrap's width and height: 4 inches on a page at 200 dots an inch.
pub const SIZE: usize = 800;

/// A set of pictures: its name, and each picture's name and sheet.
pub type Set = (&'static str, Vec<(&'static str, Sheet)>);

pub fn sets() -> Vec<Set> {
    vec![
        ("Canvas", three(["Natural Canvas", "Denim Canvas", "Olive Canvas"], canvas)),
        ("Linen", three(["Flax Linen", "Rose Linen", "Slate Linen"], linen)),
        (
            "Kraft",
            three(["Classic Kraft", "Dark Kraft", "White Kraft"], |i| {
                kraft(SIZE, hex([0xc49a6c, 0x94683f, 0xefe9de][i]), 300 + i as u32)
            }),
        ),
        ("Construction Paper", three(["Brick Red", "School Yellow", "Teal"], construction)),
        ("Woodgrain", three(["Honey Oak", "Walnut", "Whitewashed Planks"], wood)),
        ("Cork", three(["Natural Cork", "Dark Cork", "Fine Cork"], cork)),
        (
            "Watercolor",
            three(["Blue Lagoon", "Peach Blossom", "Sage Mist"], |i| {
                let colors = [
                    [0x7cc4dc, 0x5a8fd0, 0x58b8b0],
                    [0xf8b59c, 0xf49ab0, 0xf9d08a],
                    [0xb4cda0, 0x8fb8a4, 0xd6d59c],
                ][i];
                watercolor(SIZE, colors.map(hex), 2, 700 + i as u32)
            }),
        ),
        ("Stripes", three(["Candy Stripe", "Nautical Stripe", "Sherbet Stripe"], stripes)),
        ("Gingham", three(["Red Gingham", "Blue Gingham", "Green Gingham"], gingham)),
        ("Polka Dots", three(["Pink Dots", "Navy Dots", "Mixed Dots"], dots)),
        ("Plaid", three(["Lumberjack Plaid", "Highland Plaid", "Autumn Plaid"], plaid)),
        ("Confetti", three(["Party Confetti", "Pastel Confetti", "Midnight Confetti"], confetti)),
    ]
}

fn three(names: [&'static str; 3], make: impl Fn(usize) -> Sheet) -> Vec<(&'static str, Sheet)> {
    names.into_iter().enumerate().map(|(i, name)| (name, make(i))).collect()
}

fn canvas(i: usize) -> Sheet {
    let color = hex([0xe6dcc4, 0x5b7a9d, 0x8b8f62][i]);
    weave(SIZE, &Weave { color, threads: 80, slub: 0.09, depth: 0.30, seed: 100 + i as u32 })
}

fn linen(i: usize) -> Sheet {
    let color = hex([0xd8c9ab, 0xe2b4b0, 0x7d8b97][i]);
    weave(SIZE, &Weave { color, threads: 160, slub: 0.20, depth: 0.16, seed: 200 + i as u32 })
}

fn construction(i: usize) -> Sheet {
    let color = hex([0xb8493f, 0xf0bf3c, 0x2f8f90][i]);
    let seed = 400 + i as u32;
    let mut sheet =
        Sheet::new(SIZE, true, |u, v| light(color, 1.0 + layers(u, v, (40, 40), 3, seed) * 0.05));
    let shades = [light(color, 0.72), light(color, 0.85), mix(color, [1.0; 3], 0.4)];
    fibres(&mut sheet, 5200, &shades, 0.42, seed);
    tooth(&mut sheet, 0.07, seed + 9);
    sheet
}

fn wood(i: usize) -> Sheet {
    let board = |pale, dark, rings, knots, seed| Wood {
        pale: hex(pale),
        dark: hex(dark),
        rings,
        knots,
        seed,
    };
    match i {
        0 => {
            let oak = board(0xdcb27a, 0x9a6634, 14, &[], 500);
            Sheet::new(SIZE, true, |u, v| oak.at(u, v))
        }
        1 => {
            let walnut = board(0x8a5d3e, 0x3d2415, 11, &[(0.32, 0.4)], 510);
            Sheet::new(SIZE, true, |u, v| walnut.at(u, v))
        }
        _ => {
            let planks: [Wood; 4] = [
                board(0xeeeae1, 0xa39a8b, 16, &[], 520),
                board(0xe6e2d8, 0x9c9384, 13, &[(0.12, 0.7)], 540),
                board(0xf1eee6, 0xaaa294, 18, &[], 560),
                board(0xe9e4da, 0x9f9687, 15, &[(0.85, 0.25)], 580),
            ];
            Sheet::new(SIZE, true, |u, v| {
                let at = u * 4.0;
                let c = planks[(at as usize).min(3)].at(u, v);
                // The dark gap between two planks, and the worn edge beside it.
                let edge = at.fract().min(1.0 - at.fract()) * SIZE as f32 / 4.0;
                light(c, 0.42 + 0.46 * step(0.8, 2.6, edge) + 0.12 * step(2.0, 9.0, edge))
            })
        }
    }
}

fn cork(i: usize) -> Sheet {
    let (base, dark) = [(0xd0a06a, 0x7c4f2a), (0xa06e42, 0x4b2c17), (0xdcb585, 0x94683e)][i];
    let cells = [46, 46, 84][i];
    let seed = 600 + i as u32 * 20;
    let (base, dark) = (hex(base), hex(dark));
    let mut sheet = Sheet::new(SIZE, true, |u, v| {
        let (pu, pv) =
            (u + noise(u, v, (60, 60), seed) * 0.006, v + noise(u, v, (60, 60), seed + 1) * 0.006);
        let (edge, id) = grains(pu, pv, cells, seed + 2);
        let (small_edge, small) = grains(pu, pv, cells * 3, seed + 5);
        let mut c = light(base, 0.86 + id * 0.24 + small * 0.10);
        c = mix(c, dark, step(0.10, 0.0, edge) * 0.32 + step(0.14, 0.0, small_edge) * 0.12);
        // A few granules are bark: nearly black-brown.
        mix(c, dark, step(0.90, 0.93, id) * 0.65 + step(0.93, 0.96, small) * 0.5)
    });
    tooth(&mut sheet, 0.06, seed + 9);
    sheet
}

fn stripes(i: usize) -> Sheet {
    // Each stripe: its colour and its width in pixels. One round of them divides the sheet.
    let round: &[(u32, f32)] = [
        &[(0xffffff, 40.0), (0xe8506a, 40.0)][..],
        &[(0xf7f4ea, 60.0), (0x27426b, 60.0), (0xf7f4ea, 16.0), (0xc8453f, 8.0), (0xf7f4ea, 16.0)],
        &[(0xfbd3c0, 40.0), (0xfdf0c4, 40.0), (0xcfe8cf, 40.0), (0xc4e0ee, 40.0), (0xdccdea, 40.0)],
    ][i];
    let total: f32 = round.iter().map(|s| s.1).sum();
    let mut sheet = Sheet::new(SIZE, true, |u, _| {
        let x = (u * SIZE as f32).rem_euclid(total);
        let mut start = 0.0;
        for &(color, width) in round {
            if x < start + width {
                return hex(color);
            }
            start += width;
        }
        hex(round[0].0)
    });
    tooth(&mut sheet, 0.035, 800 + i as u32);
    sheet
}

/// The slanted ridges of twill cloth, from 0 to 1.
fn twill(u: f32, v: f32) -> f32 {
    ((u + v) * SIZE as f32 / 8.0 * TAU).sin() * 0.5 + 0.5
}

fn gingham(i: usize) -> Sheet {
    let color = hex([0xcc2f37, 0x3a6fb5, 0x4b8f5a][i]);
    let checks = [8.0, 10.0, 8.0][i];
    let seed = 900 + i as u32;
    let mut sheet = Sheet::new(SIZE, true, |u, v| {
        let dyed = |at: f32| (at * checks).rem_euclid(1.0) < 0.5;
        let share = match (dyed(u), dyed(v)) {
            (true, true) => 1.0,
            (false, false) => 0.0,
            // One thread white, one dyed: the ridges show both.
            _ => 0.40 + 0.20 * twill(u, v),
        };
        mix([0.985, 0.98, 0.965], color, share)
    });
    tooth(&mut sheet, 0.04, seed);
    sheet
}

fn dots(i: usize) -> Sheet {
    let ground = hex([0xf6b8c6, 0x22365c, 0xfaf5e8][i]);
    let mut sheet = Sheet::new(SIZE, true, |_, _| ground);
    let colors: &[u32] =
        [&[0xffffff][..], &[0xf6f1e3], &[0xe4695e, 0xf2b441, 0x4aa79c, 0x5b86c4, 0xb483bd]][i];
    let (across, radius) = [(8, 19.0), (10, 11.0), (8, 22.0)][i];
    let gap = SIZE as f32 / across as f32;
    for row in 0..across * 2 {
        for col in 0..across {
            // Every other row sits between the dots of the one above.
            let x = (col as f32 + if row % 2 == 0 { 0.25 } else { 0.75 }) * gap;
            let y = (row as f32 + 0.5) * gap / 2.0;
            let color = colors[(col * 2 + row * 3 + row / 2) % colors.len()];
            sheet.dot((x, y), radius, hex(color), 1.0);
        }
    }
    tooth(&mut sheet, 0.035, 1000 + i as u32);
    sheet
}

fn plaid(i: usize) -> Sheet {
    // The threads of one round, both ways: from, to (parts of the round) and colour.
    type Bands = &'static [(f32, f32, u32)];
    let (ground, bands, rounds): (u32, Bands, f32) = [
        (0xb32b2b, &[(0.0, 0.5, 0x1d1a1b)][..], 5.0),
        (
            0x1f4a3d,
            &[
                (0.0, 0.26, 0x1c2c50),
                (0.12, 0.14, 0xe8d9a0),
                (0.46, 0.50, 0xb5363a),
                (0.60, 0.64, 0xb5363a),
                (0.54, 0.56, 0xf0eadb),
            ],
            4.0,
        ),
        (
            0xe0b265,
            &[
                (0.0, 0.30, 0x9c4a2b),
                (0.05, 0.08, 0xf5e6c2),
                (0.22, 0.25, 0xf5e6c2),
                (0.55, 0.72, 0x6a6b3a),
                (0.62, 0.65, 0xf5e6c2),
            ],
            4.0,
        ),
    ][i];
    let mut sheet = Sheet::new(SIZE, true, |u, v| {
        let thread = |at: f32| {
            let at = (at * rounds).rem_euclid(1.0);
            let band = bands.iter().rev().find(|(from, to, _)| (*from..*to).contains(&at));
            hex(band.map_or(ground, |b| b.2))
        };
        let ridge = twill(u, v);
        light(mix(thread(u), thread(v), 0.28 + 0.44 * ridge), 0.96 + 0.07 * ridge)
    });
    tooth(&mut sheet, 0.045, 1100 + i as u32);
    sheet
}

fn confetti(i: usize) -> Sheet {
    let ground = hex([0xffffff, 0xfdf7ef, 0x1f2440][i]);
    let colors: &[u32] = [
        &[0xe8434f, 0xf7b731, 0x2fb380, 0x3b8fe0, 0x9b59d0, 0xf5792a][..],
        &[0xf7b7c5, 0xfadf9f, 0xb5e0c3, 0xb0d4f1, 0xd3c0ec],
        &[0xe9c46a, 0xf4e3b2, 0xd9dbe6, 0xc98a5b],
    ][i];
    let mut sheet = Sheet::new(SIZE, true, |_, _| ground);
    let mut rng = Rng::new(1200 + i as u32);
    let mut placed: Vec<(f32, f32)> = Vec::new();
    let size = SIZE as f32;
    for _ in 0..6000 {
        let at = (rng.unit() * size, rng.unit() * size);
        // Keep the pieces apart, over the sheet's edge too.
        let off = |a: f32, b: f32| (a - b + size / 2.0).rem_euclid(size) - size / 2.0;
        if placed.iter().any(|p| off(p.0, at.0).hypot(off(p.1, at.1)) < 34.0) {
            continue;
        }
        placed.push(at);
        piece(&mut sheet, at, hex(rng.pick(colors)), &mut rng);
    }
    tooth(&mut sheet, 0.03, 1210 + i as u32);
    sheet
}

/// One piece of confetti: a dot, a strip, a triangle or a curl.
fn piece(sheet: &mut Sheet, at: (f32, f32), color: Rgb, rng: &mut Rng) {
    let turn = rng.unit() * TAU;
    let (sin, cos) = turn.sin_cos();
    match (rng.unit() * 4.0) as u32 {
        0 => sheet.dot(at, rng.range(5.0, 9.0), color, 1.0),
        1 => {
            let (dx, dy) = (cos * 9.0, sin * 9.0);
            let ends = [(at.0 - dx, at.1 - dy), (at.0 + dx, at.1 + dy)];
            sheet.line(&ends, (6.0, 6.0), color, 1.0);
        }
        2 => sheet.stamp(at, 14.0, |dx, dy| {
            let out = (0..3)
                .map(|k| {
                    let side = turn + k as f32 * TAU / 3.0;
                    dx * side.cos() + dy * side.sin() - 5.5
                })
                .fold(f32::MIN, f32::max);
            Some((color, step(0.7, -0.7, out)))
        }),
        _ => {
            let points: Vec<_> = (0..=14)
                .map(|k| {
                    let along = (k as f32 / 14.0 - 0.5) * 26.0;
                    let wave = (k as f32 / 14.0 * 3.0 * PI).sin() * 4.0;
                    (at.0 + along * cos - wave * sin, at.1 + along * sin + wave * cos)
                })
                .collect();
            sheet.line(&points, (3.4, 3.4), color, 1.0);
        }
    }
}
