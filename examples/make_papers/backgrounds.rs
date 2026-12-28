//! The page backgrounds: one picture fills a 12 inch page at 200 dots an inch.

use std::f32::consts::{PI, TAU};

use crate::canvas::*;
use crate::scraps::Set;
use crate::textures::*;

/// A background's width and height.
pub const SIZE: usize = 2400;
const FULL: f32 = SIZE as f32;

pub fn sets() -> Vec<Set> {
    let wash = |colors: [u32; 3], seed| watercolor(SIZE, colors.map(hex), 3, seed);
    vec![
        (
            "Soft Pastels",
            vec![
                ("Blush Glow", glow()),
                ("Mint Dots", mint_dots()),
                ("Lavender Stripes", lavender_stripes()),
                ("Sky Clouds", clouds()),
                ("Buttercream Lattice", lattice()),
            ],
        ),
        (
            "Linen & Kraft",
            vec![
                ("Natural Linen", linen(0xe3d8c2, 21)),
                ("Dove Linen", linen(0xcdd0d2, 22)),
                ("Brown Kraft", kraft(SIZE, hex(0xc49c70), 23)),
                ("Stitched Kraft", stitched_kraft()),
            ],
        ),
        (
            "Watercolor Washes",
            vec![
                ("Ocean Wash", wash([0x8fd0e0, 0x6f9fd8, 0x6cc4bc], 31)),
                ("Sunset Wash", wash([0xfcc08c, 0xf59aa6, 0xc9a0d4], 32)),
                ("Meadow Wash", wash([0xc6dc9c, 0x8ec8a4, 0xf0e29a], 33)),
                ("Violet Wash", wash([0xc4b0e4, 0x9cb0e4, 0xeab4d4], 34)),
            ],
        ),
        (
            "Botanical & Seasonal",
            vec![
                ("Spring Blossom", spring()),
                ("Summer Wildflowers", summer()),
                ("Autumn Leaves", autumn()),
                ("Winter Snowfall", winter()),
                ("Eucalyptus Garland", eucalyptus()),
                ("Fern Corners", ferns()),
            ],
        ),
    ]
}

/// A plain sheet, lighter in the middle, that shapes do not wrap round.
fn plain(middle: u32, edge: u32, seed: u32) -> Sheet {
    let (middle, edge) = (hex(middle), hex(edge));
    Sheet::new(SIZE, false, |u, v| {
        let out = (u - 0.5).hypot(v - 0.5) * 1.35 + layers(u, v, (2, 2), 4, seed) * 0.16;
        mix(middle, edge, step(0.1, 1.0, out))
    })
}

fn glow() -> Sheet {
    let mut sheet = plain(0xfff5f1, 0xf5c3c8, 11);
    tooth(&mut sheet, 0.012, 12);
    sheet
}

fn mint_dots() -> Sheet {
    let mut sheet = plain(0xdcf2e6, 0xc3e6d6, 13);
    let gap = FULL / 24.0;
    for row in 0..48 {
        for col in 0..24 {
            let x = (col as f32 + if row % 2 == 0 { 0.25 } else { 0.75 }) * gap;
            sheet.dot((x, (row as f32 + 0.5) * gap / 2.0), 13.0, [1.0; 3], 0.6);
        }
    }
    tooth(&mut sheet, 0.012, 14);
    sheet
}

fn lavender_stripes() -> Sheet {
    let (pale, deep) = (hex(0xf0e8f8), hex(0xe0d2ef));
    let mut sheet = Sheet::new(SIZE, false, |u, _| {
        let at = (u * 20.0).fract() * 120.0;
        let edge =
            |from: f32, to: f32| step(from - 0.7, from + 0.7, at) * step(to + 0.7, to - 0.7, at);
        // A wide stripe with a thin one on each side of it.
        mix(pale, deep, edge(30.0, 90.0) + 0.9 * (edge(16.0, 20.0) + edge(100.0, 104.0)))
    });
    tooth(&mut sheet, 0.012, 15);
    sheet
}

fn clouds() -> Sheet {
    let (sky, low, cloud) = (hex(0xb9dcf3), hex(0xe2f0f7), [0.995, 0.995, 0.99]);
    let mut sheet = Sheet::new(SIZE, false, |u, v| {
        let bend = layers(u, v, (4, 4), 3, 17) * 0.05;
        let puff = layers(u + bend, v * 1.0 + bend * 0.5, (3, 5), 6, 16);
        mix(mix(sky, low, v), cloud, step(-0.12, 0.62, puff) * 0.9)
    });
    tooth(&mut sheet, 0.010, 18);
    sheet
}

fn lattice() -> Sheet {
    let mut sheet = plain(0xfff8e2, 0xfbe9bd, 19);
    let line = hex(0xf0d48e);
    sheet.each(|u, v, c| {
        let near = |at: f32| ((at * 12.0).rem_euclid(1.0) - 0.5).abs() * FULL / 12.0 / 2f32.sqrt();
        let away = near(u + v).min(near(u - v));
        mix(c, line, 0.55 * step(2.6, 1.2, away))
    });
    // A small four-petal flower where the lines cross.
    let gap = FULL / 24.0;
    for row in 0..=24 {
        for col in 0..=24 {
            if (row + col) % 2 == 0 {
                continue;
            }
            let at = (col as f32 * gap, row as f32 * gap);
            for (dx, dy) in [(8.0, 0.0), (-8.0, 0.0), (0.0, 8.0), (0.0, -8.0)] {
                sheet.dot((at.0 + dx, at.1 + dy), 7.0, hex(0xf3cf7c), 0.9);
            }
            sheet.dot(at, 4.5, hex(0xfffaf0), 1.0);
        }
    }
    tooth(&mut sheet, 0.012, 20);
    sheet
}

fn linen(color: u32, seed: u32) -> Sheet {
    weave(SIZE, &Weave { color: hex(color), threads: 400, slub: 0.12, depth: 0.10, seed })
}

fn stitched_kraft() -> Sheet {
    let mut sheet = kraft(SIZE, hex(0xb98f63), 24);
    sheet.wraps = false;
    let (inset, dash, gap) = (110.0, 34.0, 20.0);
    let run = FULL - 2.0 * inset;
    let count = ((run + gap) / (dash + gap)).round();
    let pitch = (run + gap) / count;
    for side in 0..4 {
        for i in 0..count as usize {
            let from = inset + i as f32 * pitch;
            let ends = [from, from + pitch - gap];
            let place = |along: f32, off: f32| match side {
                0 => (along, inset + off),
                1 => (along, FULL - inset + off),
                2 => (inset + off, along),
                _ => (FULL - inset + off, along),
            };
            let shade = ends.map(|e| place(e + 2.0, 4.0));
            sheet.line(&shade, (8.0, 8.0), hex(0x6b4a2c), 0.45);
            sheet.line(&ends.map(|e| place(e, 0.0)), (7.0, 7.0), hex(0xfaf3e6), 1.0);
            for end in ends {
                sheet.dot(place(end, 0.0), 3.4, hex(0x6b4a2c), 0.8);
            }
        }
    }
    sheet
}

/// A stem with leaves down both sides, the last at its tip.
struct Sprig<'a> {
    stem: Vec<(f32, f32)>,
    /// How wide the stem is at its start.
    width: f32,
    kind: LeafKind,
    /// The longest leaf.
    length: f32,
    pairs: usize,
    /// How far a leaf stands off the stem (radians).
    spread: f32,
    colors: &'a [u32],
}

fn sprig(sheet: &mut Sheet, plant: &Sprig, stem_color: u32, rng: &mut Rng) {
    let points = &plant.stem;
    sheet.line(points, (plant.width, plant.width * 0.35), hex(stem_color), 1.0);
    let last = points.len() - 1;
    let heading = |i: usize| {
        let (a, b) = (points[i.max(1) - 1], points[i.max(1)]);
        (b.1 - a.1).atan2(b.0 - a.0)
    };
    for pair in 0..plant.pairs {
        let along = 0.10 + 0.88 * pair as f32 / plant.pairs as f32;
        let at = along * last as f32;
        let i = (at as usize).min(last - 1);
        let part = at - i as f32;
        let (a, b) = (points[i], points[i + 1]);
        let at = (a.0 + (b.0 - a.0) * part, a.1 + (b.1 - a.1) * part);
        // Small leaves at both ends of the stem, the longest a third of the way up.
        let size = plant.length * (0.45 + 0.55 * (PI * along.powf(0.65)).sin());
        for side in [-1.0, 1.0] {
            sheet.leaf(Leaf {
                kind: plant.kind,
                at,
                length: size * rng.range(0.88, 1.08),
                turn: heading(i + 1) + side * plant.spread * rng.range(0.88, 1.12),
                color: light(hex(rng.pick(plant.colors)), rng.range(0.94, 1.05)),
                alpha: 0.93,
            });
        }
    }
    sheet.leaf(Leaf {
        kind: plant.kind,
        at: points[last],
        length: plant.length * 0.55,
        turn: heading(last),
        color: hex(rng.pick(plant.colors)),
        alpha: 0.93,
    });
}

/// A flower seen from above. `notch` is how deep the gaps between its petals are.
struct Flower {
    at: (f32, f32),
    radius: f32,
    petals: f32,
    notch: f32,
    color: Rgb,
    heart: Rgb,
    turn: f32,
}

fn flower(sheet: &mut Sheet, bloom: &Flower) {
    let &Flower { at, radius, petals, notch, color, heart, turn } = bloom;
    sheet.stamp(at, radius + 1.0, |dx, dy| {
        let (away, angle) = (dx.hypot(dy), dy.atan2(dx) + turn);
        let petal = (angle * petals / 2.0).cos().abs();
        let rim = radius * (1.0 - notch + notch * petal.powf(0.55));
        if away > rim + 0.7 {
            return None;
        }
        let out = away / rim;
        // Deeper at the heart and where two petals meet; paler toward the rim.
        let mut c = mix(mix(color, heart, 0.45), color, step(0.1, 0.6, out));
        c = mix(c, [1.0; 3], 0.35 * step(0.45, 1.0, out));
        c = light(c, 0.88 + 0.12 * step(0.0, 0.35, petal));
        Some((c, 0.95 * step(rim + 0.7, rim - 0.7, away)))
    });
    let seeds = 9;
    for i in 0..seeds {
        let angle = turn + i as f32 * TAU / seeds as f32;
        let tip = (at.0 + angle.cos() * radius * 0.30, at.1 + angle.sin() * radius * 0.30);
        sheet.line(&[at, tip], (1.6, 1.2), heart, 0.7);
        sheet.dot(tip, radius * 0.035 + 1.0, light(heart, 0.8), 1.0);
    }
    sheet.dot(at, radius * 0.12, heart, 1.0);
}

fn spring() -> Sheet {
    let mut sheet = plain(0xfffbf8, 0xfbe6ea, 41);
    let mut rng = Rng::new(42);
    let bark = 0x8a6a5a;
    // A bough from two corners, each with twigs that carry the blossoms.
    for (at, turn, bend) in
        [((-40.0, 330.0), -0.10, 0.45), ((FULL + 40.0, FULL - 330.0), PI - 0.10, 0.45)]
    {
        let bough = bent(at, 1500.0, turn, bend);
        sheet.line(&bough, (30.0, 7.0), hex(bark), 1.0);
        let mut blooms = Vec::new();
        for i in 2..bough.len() {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let away = turn + bend * i as f32 / bough.len() as f32 + side * rng.range(0.6, 1.1);
            let twig = bent(bough[i], rng.range(110.0, 290.0), away, -side * 0.5);
            sheet.line(&twig, (9.0, 3.5), hex(bark), 1.0);
            for at in [twig[11], twig[24]] {
                sheet.leaf(Leaf {
                    kind: LeafKind::Pointed,
                    at,
                    length: rng.range(50.0, 86.0),
                    turn: away + rng.range(-1.2, 1.2),
                    color: hex(rng.pick(&[0xa9c48a, 0x93b57c, 0xbdd29a])),
                    alpha: 0.95,
                });
            }
            blooms.push(twig[24]);
            blooms.push((bough[i].0 + rng.range(-34.0, 34.0), bough[i].1 + rng.range(-34.0, 34.0)));
        }
        for at in blooms {
            flower(
                &mut sheet,
                &Flower {
                    at,
                    radius: rng.range(38.0, 74.0),
                    petals: 5.0,
                    notch: 0.42,
                    color: hex(rng.pick(&[0xf7bccb, 0xf9cdd6, 0xf3a9bd, 0xfde1e6])),
                    heart: hex(0xd0607c),
                    turn: rng.unit() * TAU,
                },
            );
        }
    }
    // Petals adrift.
    for _ in 0..46 {
        sheet.leaf(Leaf {
            kind: LeafKind::Round,
            at: (rng.unit() * FULL, rng.unit() * FULL),
            length: rng.range(18.0, 34.0),
            turn: rng.unit() * TAU,
            color: hex(0xf8c9d4),
            alpha: 0.55,
        });
    }
    tooth(&mut sheet, 0.012, 43);
    sheet
}

fn summer() -> Sheet {
    let mut sheet = plain(0xfffdf2, 0xf6efcf, 44);
    let mut rng = Rng::new(45);
    // Grass and stems from the foot of the page, the far ones paler.
    for depth in 0..3 {
        let near = depth as f32 / 2.0;
        let fade = |c: u32| mix(hex(0xf8f2d8), hex(c), 0.35 + 0.65 * near);
        for _ in 0..80 {
            let at = (rng.range(-40.0, FULL + 40.0), FULL + 30.0);
            let blade = bent(
                at,
                rng.range(190.0, 520.0),
                -PI / 2.0 + rng.range(-0.2, 0.2),
                rng.range(-0.7, 0.7),
            );
            let color = fade(rng.pick(&[0x7fa35c, 0x95b56c, 0x6a9156]));
            sheet.line(&blade, (13.0, 1.5), color, 0.95);
        }
        for i in 0..13 {
            let x = (i as f32 + rng.range(0.1, 0.9)) * FULL / 13.0;
            // Taller toward the sides, so the middle of the page stays free.
            let side = ((x / FULL - 0.5).abs() * 2.0).powi(2);
            let tall = rng.range(330.0, 560.0) + side * 620.0 - near * 120.0;
            let stem = bent(
                (x, FULL + 20.0),
                tall,
                -PI / 2.0 + rng.range(-0.12, 0.12),
                rng.range(-0.3, 0.3),
            );
            sheet.line(&stem, (8.0, 5.0), fade(0x6d9150), 1.0);
            for k in [7, 10, 13] {
                sheet.leaf(Leaf {
                    kind: LeafKind::Blade,
                    at: stem[k],
                    length: rng.range(90.0, 150.0),
                    turn: -PI / 2.0 + rng.pick(&[-1.0, 1.0]) * rng.range(0.5, 0.9),
                    color: fade(0x7fa35c),
                    alpha: 1.0,
                });
            }
            let (color, heart, petals, notch) = rng.pick(&[
                (0xffffff, 0xf0b429, 14.0, 0.30),
                (0xf26b5b, 0x4a2c33, 5.0, 0.16),
                (0x6d8fdc, 0xf4e3a0, 10.0, 0.40),
                (0xf7c948, 0xa8642a, 12.0, 0.34),
                (0xb58ad6, 0xf6d776, 6.0, 0.36),
            ]);
            flower(
                &mut sheet,
                &Flower {
                    at: stem[24],
                    radius: rng.range(46.0, 78.0),
                    petals,
                    notch,
                    color: if color == 0xffffff { hex(0xf4f1ea) } else { fade(color) },
                    heart: fade(heart),
                    turn: rng.unit() * TAU,
                },
            );
        }
    }
    tooth(&mut sheet, 0.012, 46);
    sheet
}

fn autumn() -> Sheet {
    let mut sheet = plain(0xfdf5e4, 0xf3deb8, 47);
    let mut rng = Rng::new(48);
    let colors = [0xc8552b, 0xdd8a2e, 0xa63d2a, 0xe3b04a, 0x8a5a34, 0x9a8a3c];
    for i in 0..620 {
        let at = (rng.range(-60.0, FULL + 60.0), rng.range(-60.0, FULL + 60.0));
        // Thick at the edges of the page, none in the middle.
        let edge = at.0.min(at.1).min(FULL - at.0).min(FULL - at.1) / FULL;
        if rng.unit() > step(0.19, 0.02, edge) {
            continue;
        }
        let kind =
            rng.pick(&[LeafKind::Lobed, LeafKind::Pointed, LeafKind::Lobed, LeafKind::Round]);
        let length =
            rng.range(120.0, 235.0) * if matches!(kind, LeafKind::Round) { 0.6 } else { 1.0 };
        let turn = rng.unit() * TAU;
        let color = hex(colors[i % colors.len()]);
        let shadow = Leaf {
            kind,
            at: (at.0 + 7.0, at.1 + 9.0),
            length,
            turn,
            color: hex(0x5a3a20),
            alpha: 0.22,
        };
        sheet.leaf(shadow);
        let stalk = bent(at, length * 0.28, turn + PI, 0.5);
        sheet.line(&stalk, (6.0, 4.0), light(color, 0.7), 1.0);
        sheet.leaf(Leaf { at, color: light(color, rng.range(0.94, 1.08)), alpha: 1.0, ..shadow });
    }
    tooth(&mut sheet, 0.014, 49);
    sheet
}

fn winter() -> Sheet {
    let (top, foot) = (hex(0xa9c9e2), hex(0xeaf3f9));
    let mut sheet =
        Sheet::new(SIZE, false, |u, v| mix(top, foot, v + layers(u, v, (3, 3), 4, 50) * 0.18));
    let mut rng = Rng::new(51);
    for _ in 0..900 {
        let at = (rng.unit() * FULL, rng.unit() * FULL);
        let radius = rng.range(2.0, 9.0);
        sheet.stamp(at, radius * 1.6, |dx, dy| {
            Some(([1.0; 3], 0.75 * step(radius * 1.6, radius * 0.4, dx.hypot(dy))))
        });
    }
    let mut placed: Vec<(f32, f32, f32)> = Vec::new();
    for _ in 0..700 {
        let at = (rng.unit() * FULL, rng.unit() * FULL);
        let radius = rng.range(42.0, 135.0);
        if placed.iter().any(|p| (p.0 - at.0).hypot(p.1 - at.1) < (p.2 + radius) * 1.2) {
            continue;
        }
        placed.push((at.0, at.1, radius));
        snowflake(&mut sheet, at, radius, &mut rng);
    }
    tooth(&mut sheet, 0.010, 52);
    sheet
}

/// Six arms, each with pairs of short branches.
fn snowflake(sheet: &mut Sheet, at: (f32, f32), radius: f32, rng: &mut Rng) {
    let turn = rng.unit() * TAU;
    let width = (radius * 0.055).max(3.0);
    let branches: Vec<(f32, f32)> =
        [0.30, 0.52, 0.74].iter().map(|&a| (a, rng.range(0.14, 0.32) * (1.25 - a))).collect();
    let alpha = rng.range(0.7, 0.95);
    for arm in 0..6 {
        let angle = turn + arm as f32 * TAU / 6.0;
        let go = |from: (f32, f32), angle: f32, far: f32| {
            (from.0 + angle.cos() * far * radius, from.1 + angle.sin() * far * radius)
        };
        sheet.line(&[at, go(at, angle, 1.0)], (width, width * 0.7), [1.0; 3], alpha);
        for &(along, length) in &branches {
            let from = go(at, angle, along);
            for side in [-1.0, 1.0] {
                let tip = go(from, angle + side * TAU / 6.0, length);
                sheet.line(&[from, tip], (width * 0.8, width * 0.6), [1.0; 3], alpha);
            }
        }
    }
}

fn eucalyptus() -> Sheet {
    let mut sheet = plain(0xfdfdf9, 0xe9efe6, 53);
    let mut rng = Rng::new(54);
    let greens = [0x9dbba6, 0x86a893, 0xb4cbb6, 0x7a9d92, 0xa9c0a0];
    // Sprigs hang from the top of the page, longer toward its sides.
    for i in 0..15 {
        let x = (i as f32 + 0.5) / 15.0;
        let side = ((x - 0.5).abs() * 2.0).powf(1.6);
        let length = 260.0 + side * 820.0 + rng.range(-50.0, 70.0);
        let round = i % 3 != 1;
        let plant = Sprig {
            stem: bent(
                (x * FULL, -60.0),
                length,
                PI / 2.0 + rng.range(-0.18, 0.18),
                rng.range(-0.35, 0.35),
            ),
            width: 9.0,
            kind: if round { LeafKind::Round } else { LeafKind::Pointed },
            length: if round { 105.0 } else { 135.0 },
            pairs: (length / 78.0) as usize,
            spread: if round { 1.0 } else { 0.75 },
            colors: &greens,
        };
        sprig(&mut sheet, &plant, 0x9a8f78, &mut rng);
    }
    tooth(&mut sheet, 0.012, 55);
    sheet
}

fn ferns() -> Sheet {
    let mut sheet = plain(0xfbfbf0, 0xe6ecd2, 56);
    let mut rng = Rng::new(57);
    let near = [0x5f8a4e, 0x6f9a58, 0x4f7a48];
    let far = [0xb9cf9f, 0xc6d8ae, 0xaec896];
    for (corner, inward) in [((-30.0, FULL + 30.0), -PI / 4.0), ((FULL + 30.0, -30.0), PI * 0.75)] {
        for (colors, stem_color, count, long) in
            [(&far, 0xa8bf8c, 6, 1300.0), (&near, 0x54743f, 5, 1020.0)]
        {
            for i in 0..count {
                let fan = (i as f32 / (count - 1) as f32 - 0.5) * 1.5;
                let length = long * (1.0 - fan.abs() * 0.12) * rng.range(0.86, 1.0);
                let plant = Sprig {
                    stem: bent(corner, length, inward + fan, fan * 0.55),
                    width: 9.0,
                    kind: LeafKind::Blade,
                    length: 230.0,
                    pairs: 34,
                    spread: 1.05,
                    colors,
                };
                sprig(&mut sheet, &plant, stem_color, &mut rng);
            }
        }
    }
    tooth(&mut sheet, 0.012, 58);
    sheet
}
