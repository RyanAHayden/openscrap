//! The second half of the picture effects, against the original's own results.
//!
//! As `effects_basic.rs`: the original (2.0.7.0 on Windows) ran each effect on two small pictures
//! this file can make again, and `GOLDEN` holds a checksum of each result. With the results in
//! `context/dumps/f51/original` the test also says how far off a wrong one is. How they were
//! made: `research/effects.md`.

use std::path::Path;

use image::{Rgba, RgbaImage};
use openscrap::effects::more::*;

const W: u32 = 120;
const H: u32 = 80;

/// The picture the original was given: a noisy colour ramp, a checkerboard and a disc. The same
/// as in `effects_basic.rs`.
fn picture(see_through: bool) -> RgbaImage {
    RgbaImage::from_fn(W, H, |x, y| {
        let (w, h) = (W as i64, H as i64);
        let (x, y) = (i64::from(x), i64::from(y));
        let noise = (((x * 73856093) ^ (y * 19349663)) >> 8) & 31;
        let (dx, dy, r) = (x - w * 3 / 4, y - h / 2, h / 3);
        let d = dx * dx + dy * dy;
        let rgb = if x < w / 2 {
            [x * 400 / w + noise, y * 220 / h + noise, 200 - (x + y) * 180 / (w + h) + noise]
        } else if d < r * r {
            [230 - noise, 60 + d * 100 / (r * r), 40 + noise]
        } else if (x / 6 + y / 6) % 2 == 0 {
            [245, 240, 235]
        } else {
            [20 + noise, 90, 150]
        };
        let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
        let alpha = if see_through { ((edge - 4) * 24).clamp(0, 255) } else { 255 };
        let [r, g, b] = rgb.map(|v| v.clamp(0, 255) as u8);
        Rgba([r, g, b, alpha as u8])
    })
}

/// When the original ran Random, in seconds since 1970: it starts its chance from the clock.
const RANDOM_AT: [(&str, u32); 4] =
    [("d", 1798275168), ("1", 1798275172), ("50", 1798275175), ("a", 1798275384)];

fn random_at(name: &str) -> NoiseSource {
    NoiseSource::new(RANDOM_AT.iter().find(|(n, _)| *n == name).unwrap().1)
}

/// Every run of the original on the opaque picture, in its order: the effects with chance in
/// them go on where the last one stopped.
fn opaque_runs() -> Vec<(String, RgbaImage)> {
    let p = &picture(false);
    let mut all = Vec::new();
    let mut run = |name: &str, out: RgbaImage| all.push((format!("o-{name}"), out));
    let noise = &mut NoiseSource::default();

    let edge = |detail, low, high| edge_detector(p, EdgeDetector { detail, low, high });
    run("EdgeDetector-0-50-80", edge(0, 50, 80));
    run("EdgeDetector-1-50-80", edge(1, 50, 80));
    run("EdgeDetector-5-20-60", edge(5, 20, 60));
    run("EdgeDetector-10-1-1", edge(10, 1, 1));
    run("EdgeDetector-4-90-30", edge(4, 90, 30));
    run("EdgeDetector-7-100-100", edge(7, 100, 100));

    let ellipse = |x_radius, y_radius, x_offset, y_offset, mode| {
        elliptical(p, Elliptical { x_radius, y_radius, x_offset, y_offset, mode })
    };
    use EllipticalMode::{Both, Horizontal, Vertical};
    run("Elliptical-d", elliptical(p, Elliptical::default()));
    run("Elliptical-v", ellipse(100, 100, 0, 0, Vertical));
    run("Elliptical-b", ellipse(100, 100, 0, 0, Both));
    run("Elliptical-h30", ellipse(70, 30, 10, -7, Horizontal));
    run("Elliptical-v40", ellipse(40, 60, -10, 7, Vertical));
    run("Elliptical-b50", ellipse(62, 45, 3, 2, Both));
    run("Elliptical-1000", ellipse(1000, 1, 0, 0, Both));

    let mut gauss = |intensity, monochromatic| {
        gaussian_noise(p, GaussianNoise { intensity, monochromatic }, noise)
    };
    run("GaussianNoise-c500", gauss(500, false));
    run("GaussianNoise-max", gauss(32767, true));
    run("GaussianNoise-1", gauss(1, true));
    run("NegativeNoise-d", negative_noise(p, NegativeNoise::default(), noise));
    let set = NegativeNoise { intensity: 9000, monochromatic: false };
    run("NegativeNoise-c", negative_noise(p, set, noise));
    let set = UniformNoise { intensity: 20000, monochromatic: false };
    run("UniformNoise-c", uniform_noise(p, set, noise));
    let set = UniformNoise { intensity: 1, monochromatic: true };
    run("UniformNoise-1", uniform_noise(p, set, noise));

    let half = |dot_size, smooth_dots| halftone(p, Halftone { dot_size, smooth_dots });
    run("Halftone-d", halftone(p, Halftone::default()));
    run("Halftone-r", half(3, false));
    run("Halftone-1", half(1, true));
    run("Halftone-2r", half(2, false));
    run("Halftone-5", half(5, true));
    run("Halftone-7", half(7, true));
    run("Halftone-10r", half(10, false));

    let glass = |radius, x_offset, y_offset| lens(p, Lens { radius, x_offset, y_offset });
    run("Lens-d", lens(p, Lens::default()));
    run("Lens-30", glass(30, 25, -5));
    run("Lens-1000", glass(1000, 0, 0));
    run("Lens-20", glass(20, -50, 30));

    let smear = |style, angle, distance, steps| {
        motion_blur(p, MotionBlur { style, angle, distance, steps })
    };
    use MotionBlurStyle::{Linear, Radial, Zoom};
    run("MotionBlur-d", motion_blur(p, MotionBlur::default()));
    run("MotionBlur-l", smear(Linear, 200, 30, 9));
    run("MotionBlur-l0", smear(Linear, 45, 0, 5));
    run("MotionBlur-s0", smear(Linear, 45, 5, 0));
    run("MotionBlur-s1", smear(Linear, 45, 5, 1));
    run("MotionBlur-r", smear(Radial, 45, 5, 5));
    run("MotionBlur-r2", smear(Radial, 45, 60, 12));
    run("MotionBlur-z", smear(Zoom, 45, 5, 5));
    run("MotionBlur-z2", smear(Zoom, 0, 90, 20));
    run("MotionBlur-r3", smear(Radial, 45, 1000, 40));
    run("MotionBlur-360", smear(Linear, 360, 7, 4));

    let slide = |x, y, mode| offset(p, Offset { x, y, mode });
    use OffsetMode::{NoWrap, WrapBoth, WrapX, WrapY};
    run("Offset-d", offset(p, Offset::default()));
    run("Offset-n", slide(50, 50, NoWrap));
    run("Offset-x", slide(50, 50, WrapX));
    run("Offset-y", slide(50, 50, WrapY));
    run("Offset-neg", slide(-37, -1000, WrapBoth));
    run("Offset-big", slide(500, -13, WrapBoth));
    run("Offset-negx", slide(-37, 20, WrapX));

    let mut ripple =
        |amount, x_scale, y_scale| perlin(p, Perlin { amount, x_scale, y_scale }, noise);
    run("Perlin-d", ripple(10, 15, 15));
    run("Perlin-50", ripple(50, 3, 40));
    run("Perlin-100", ripple(100, 100, 1));

    let set = Pinch { radius: 30, intensity: 100, x_offset: 20, y_offset: 8 };
    run("Pinch-d", pinch(p, Pinch::default()));
    run("Pinch-100", pinch(p, set));
    run("Pinch-1000", pinch(p, Pinch { radius: 1000, intensity: 60, ..Pinch::default() }));

    run("Random-d", random(p, Random::default(), &mut random_at("d")));
    run("Random-1", random(p, Random { amount: 1 }, &mut random_at("1")));
    *noise = random_at("50");
    run("Random-50", random(p, Random { amount: 50 }, noise));

    let draw = |mode, line_darkness, filter_first| {
        scribble(p, Scribble { mode, line_darkness, filter_first })
    };
    for mode in 0..4 {
        run(&format!("Scribble-{mode}0"), draw(mode, 90, false));
        run(&format!("Scribble-{mode}1"), draw(mode, 90, true));
    }
    run("Scribble-0-0", draw(0, 0, false));
    run("Scribble-3-50", draw(3, 50, false));
    run("Scribble-1-100", draw(1, 100, false));

    // Asked for an X offset of -20 here, the original used 0: it forgets that setting of Spin.
    let set = Spin { radius: 40, angle: -180, x_offset: 0, y_offset: 10 };
    run("Spin-d", spin(p, Spin::default()));
    run("Spin-40", spin(p, set));
    run("Spin-1000", spin(p, Spin { radius: 1000, angle: 90, ..Spin::default() }));
    run("Spin-0", spin(p, Spin { angle: 0, ..Spin::default() }));
    run("Spin-x", spin(p, Spin { x_offset: -20, ..set }));
    run("Spin-x2", spin(p, Spin { radius: 55, angle: 70, x_offset: 23, y_offset: -9 }));

    let set = SpinWave { radius: 50, angle: 60, waves: 10, x_offset: 11, y_offset: -9 };
    run("SpinWave-d", spin_wave(p, SpinWave::default()));
    run("SpinWave-50", spin_wave(p, set));
    let set = SpinWave { radius: 70, angle: -180, waves: 1000, ..SpinWave::default() };
    run("SpinWave-1000", spin_wave(p, set));

    let mut dab = |spot_size, filter, noise_first| {
        stipple(p, Stipple { spot_size, filter, noise_first }, noise)
    };
    for filter in 0..5 {
        run(&format!("Stipple-{filter}1"), dab(50, filter, true));
        run(&format!("Stipple-{filter}0"), dab(50, filter, false));
    }
    run("Stipple-0", dab(0, 0, true));
    run("Stipple-60", dab(60, 3, true));
    run("Stipple-100", dab(100, 4, false));
    run("Stipple-100b", dab(100, 1, true));
    run("Stipple-81", dab(81, 2, true));

    run("Wow-d", wow(p, Wow::default()));
    run("Wow-s", wow(p, Wow { style: WowStyle::Stretch, radius: 500 }));
    run("Wow-40", wow(p, Wow { style: WowStyle::Wow, radius: 40 }));
    run("Wow-s55", wow(p, Wow { style: WowStyle::Stretch, radius: 55 }));
    all
}

/// Every run on the see-through picture. The original was started again before these.
fn see_through_runs() -> Vec<(String, RgbaImage)> {
    let p = &picture(true);
    let mut all = Vec::new();
    let mut run = |name: &str, out: RgbaImage| all.push((format!("a-{name}"), out));
    let noise = &mut NoiseSource::default();
    run("EdgeDetector-d", edge_detector(p, EdgeDetector::default()));
    run("Elliptical-d", elliptical(p, Elliptical::default()));
    run("GaussianNoise-d", gaussian_noise(p, GaussianNoise::default(), noise));
    run("NegativeNoise-d", negative_noise(p, NegativeNoise::default(), noise));
    run("UniformNoise-d", uniform_noise(p, UniformNoise::default(), noise));
    run("Halftone-d", halftone(p, Halftone::default()));
    run("Lens-d", lens(p, Lens::default()));
    run("MotionBlur-d", motion_blur(p, MotionBlur::default()));
    run("Offset-d", offset(p, Offset::default()));
    run("Perlin-d", perlin(p, Perlin::default(), noise));
    run("Pinch-d", pinch(p, Pinch::default()));
    *noise = random_at("a");
    run("Random-d", random(p, Random::default(), noise));
    run("Scribble-d", scribble(p, Scribble::default()));
    run("Spin-d", spin(p, Spin::default()));
    run("SpinWave-d", spin_wave(p, SpinWave::default()));
    run("Stipple-d", stipple(p, Stipple::default(), noise));
    run("Wow-d", wow(p, Wow::default()));
    run("Offset-n", offset(p, Offset { mode: OffsetMode::NoWrap, ..Offset::default() }));
    let style = MotionBlurStyle::Radial;
    run("MotionBlur-r2", motion_blur(p, MotionBlur { style, angle: 45, distance: 60, steps: 12 }));
    let set = GaussianNoise { monochromatic: false, ..GaussianNoise::default() };
    run("GaussianNoise-c", gaussian_noise(p, set, noise));
    let set = Scribble { mode: 1, filter_first: true, ..Scribble::default() };
    run("Scribble-11", scribble(p, set));
    run("Halftone-5r", halftone(p, Halftone { dot_size: 5, smooth_dots: false }));
    run("Lens-30", lens(p, Lens { radius: 30, x_offset: 25, y_offset: 0 }));
    all
}

/// Checksums of the original's results (`research/effects.md` says which are ours, and why).
#[rustfmt::skip]
const GOLDEN: &[(&str, u64)] = &[
    ("o-EdgeDetector-0-50-80", 0x35a8_b9c0_4d23_6f4c),
    ("o-EdgeDetector-1-50-80", 0x35a8_b9c0_4d23_6f4c),
    ("o-EdgeDetector-5-20-60", 0xfa30_7df8_264d_882d),
    ("o-EdgeDetector-10-1-1", 0x3022_7113_1428_71cc),
    ("o-EdgeDetector-4-90-30", 0x99f3_77d8_e92b_a975),
    ("o-EdgeDetector-7-100-100", 0xdf24_d9e2_c955_fec4),
    ("o-Elliptical-d", 0xa065_797a_07ae_2f96),
    ("o-Elliptical-v", 0x3db0_c276_db15_59ce),
    ("o-Elliptical-b", 0x1890_50ab_f4ab_2899),
    ("o-Elliptical-h30", 0xc2f5_ea58_b943_f984),
    ("o-Elliptical-v40", 0x956c_15bd_634c_8a76),
    ("o-Elliptical-b50", 0x35d7_e00b_ecd3_0c0c),
    ("o-Elliptical-1000", 0x0db9_f530_1a71_c0dd),
    ("o-GaussianNoise-c500", 0x609c_5e15_3f61_92cf),
    ("o-GaussianNoise-max", 0xc9b7_1670_3417_c01b),
    ("o-GaussianNoise-1", 0x93cc_8235_71bd_9a30),
    ("o-NegativeNoise-d", 0xb506_1f65_ee20_aead),
    ("o-NegativeNoise-c", 0xd8f2_bc06_d684_c79f),
    ("o-UniformNoise-c", 0x5333_7626_507e_59ea),
    ("o-UniformNoise-1", 0x71bd_3e53_bc64_c0cd),
    ("o-Halftone-d", 0x814d_9b22_7d4d_3e79),
    ("o-Halftone-r", 0x4a75_2d1b_7470_ce5c),
    ("o-Halftone-1", 0x3a27_28c3_4e9f_7065),
    ("o-Halftone-2r", 0x1be1_9c9e_c7e6_686d),
    ("o-Halftone-5", 0xf2dd_d3cf_b211_13bb),
    ("o-Halftone-7", 0x97df_d773_09df_5832),
    ("o-Halftone-10r", 0xa93a_002d_3458_105d),
    ("o-Lens-d", 0x8b0d_07a4_02f1_0808),
    ("o-Lens-30", 0xeb97_3737_feb7_0f39),
    ("o-Lens-1000", 0x8b0d_07a4_02f1_0808),
    ("o-Lens-20", 0xc025_0b5d_01f6_06ad),
    ("o-MotionBlur-d", 0x2eee_6d2e_3c37_8a24),
    ("o-MotionBlur-l", 0xface_7122_3ad6_211c),
    ("o-MotionBlur-l0", 0x5f3e_aedd_081a_3261),
    ("o-MotionBlur-s0", 0xf0df_c208_46a4_afcd),
    ("o-MotionBlur-s1", 0x5f3e_aedd_081a_3261),
    ("o-MotionBlur-r", 0xfd76_c435_ba1f_f7f6),
    ("o-MotionBlur-r2", 0x7e4c_973c_14f6_5fd5),
    ("o-MotionBlur-z", 0x6ab3_e504_f041_e076),
    ("o-MotionBlur-z2", 0x3221_84a7_9b84_b440),
    ("o-MotionBlur-r3", 0x9644_0a45_0847_d76e),
    ("o-MotionBlur-360", 0x592f_68c9_b477_18cd),
    ("o-Offset-d", 0x6d63_c7a9_be44_1c01),
    ("o-Offset-n", 0x90e4_9f13_6ef1_a259),
    ("o-Offset-x", 0xf9bf_815b_070e_cbed),
    ("o-Offset-y", 0x67c3_960e_187c_b74f),
    ("o-Offset-neg", 0xe518_4530_f29f_d64d),
    ("o-Offset-big", 0xe518_4530_f29f_d64d),
    ("o-Offset-negx", 0x560e_728e_950e_4e91),
    ("o-Perlin-d", 0x3419_1d96_a449_053e),
    ("o-Perlin-50", 0x36a8_4300_88da_ed72),
    ("o-Perlin-100", 0x4585_3ef6_8afb_2beb),
    ("o-Pinch-d", 0xcb74_1d36_e0cf_fd71),
    ("o-Pinch-100", 0x9d7f_2996_f8fb_63c0),
    ("o-Pinch-1000", 0x85d5_e789_20c0_d0fc),
    ("o-Random-d", 0x8fdb_c9fc_58b6_1f9a),
    ("o-Random-1", 0x36ec_6987_1cdc_f349),
    ("o-Random-50", 0xe758_3294_03f5_5060),
    ("o-Scribble-00", 0x474e_fd64_9ab2_dd45),
    ("o-Scribble-01", 0xfe43_06a6_4852_3c12),
    ("o-Scribble-10", 0x5f3e_126f_1c86_8fc3),
    ("o-Scribble-11", 0xd674_3b31_73c8_a06e),
    ("o-Scribble-20", 0x5e99_ec5d_b87d_19a5),
    ("o-Scribble-21", 0xc293_cc6f_dfe6_a34d),
    ("o-Scribble-30", 0xdaf1_5324_a45a_2cb1),
    ("o-Scribble-31", 0xdaf1_5324_a45a_2cb1),
    ("o-Scribble-0-0", 0x0dfc_2b8a_d95e_0890),
    ("o-Scribble-3-50", 0xcc5f_382b_d560_bb1e),
    ("o-Scribble-1-100", 0x3542_c347_2a46_6a6b),
    ("o-Spin-d", 0x7630_4e1c_1438_e8b3),
    ("o-Spin-40", 0x71c5_144d_e699_d201),
    ("o-Spin-1000", 0xa8bf_113b_f63f_6825),
    ("o-Spin-0", 0x8b8a_f888_ea6d_8f12), // ours; the original: 6 values differ, by 24 at most, 102 in all
    ("o-Spin-x", 0xa92a_ea43_0ea1_886d),
    ("o-Spin-x2", 0xafdb_02b2_0695_d600),
    ("o-SpinWave-d", 0x0f1a_93eb_9fc9_00d2),
    ("o-SpinWave-50", 0xf9c4_6937_fe0b_96d4),
    ("o-SpinWave-1000", 0xace4_5765_3587_a7d8),
    ("o-Stipple-01", 0x6416_8d0d_c991_0038),
    ("o-Stipple-00", 0xa155_90bd_8313_a53e),
    ("o-Stipple-11", 0xb705_a17e_d03b_43b7),
    ("o-Stipple-10", 0x998a_8207_16f5_a702),
    ("o-Stipple-21", 0x7282_6c48_e58a_1962),
    ("o-Stipple-20", 0x5a6b_8c9f_b571_62c4),
    ("o-Stipple-31", 0xd5d5_8904_55bc_db68),
    ("o-Stipple-30", 0xe8e8_efb5_0561_18a9),
    ("o-Stipple-41", 0xded8_84ae_01f4_c601),
    ("o-Stipple-40", 0x77f7_026e_30cf_fc21),
    ("o-Stipple-0", 0x54c0_c78c_09dc_9c72),
    ("o-Stipple-60", 0xce9b_d4e5_7df9_d9b2),
    ("o-Stipple-100", 0x505a_a1f1_be37_290b),
    ("o-Stipple-100b", 0x5b11_43c6_a1d6_ad65),
    ("o-Stipple-81", 0x1471_3cf2_f1fc_ec0f),
    ("o-Wow-d", 0x9df9_9ff9_1b48_8b01),
    ("o-Wow-s", 0x9be1_4199_d3a7_7f13),
    ("o-Wow-40", 0x351d_95b0_2399_3fc4),
    ("o-Wow-s55", 0x9f9d_cdff_e4e6_072d),
    ("a-EdgeDetector-d", 0x6942_c176_2aae_613d),
    ("a-Elliptical-d", 0x8148_389c_9606_951e),
    ("a-GaussianNoise-d", 0x9310_64df_65f0_d0d0),
    ("a-NegativeNoise-d", 0x74af_af6c_fae2_19d0),
    ("a-UniformNoise-d", 0xafac_58e3_83fd_b8a4),
    ("a-Halftone-d", 0x8dce_3520_951b_41b4),
    ("a-Lens-d", 0x23bc_5dbb_0b7d_10b0),
    ("a-MotionBlur-d", 0x394f_40d8_61c1_884b),
    ("a-Offset-d", 0x471c_ca00_21ca_b8e9),
    ("a-Perlin-d", 0x071e_8fc9_e2ec_fbbe),
    ("a-Pinch-d", 0x55f1_ab8b_7721_5935),
    ("a-Random-d", 0x2fd0_1b7c_9481_c7dd),
    ("a-Scribble-d", 0x7d9e_4245_8dbd_5e11),
    ("a-Spin-d", 0xfa6e_ef64_be67_af73),
    ("a-SpinWave-d", 0xae78_0648_843b_340a),
    ("a-Stipple-d", 0x571a_dceb_2014_923e),
    ("a-Wow-d", 0x9df9_9ff9_1b48_8b01),
    ("a-Offset-n", 0xa187_b2d7_5fe1_bf40),
    ("a-MotionBlur-r2", 0xce6a_0845_5139_dde2),
    ("a-GaussianNoise-c", 0x01c4_0e8a_d497_7004),
    ("a-Scribble-11", 0x6a5f_e16c_b40d_05ce),
    ("a-Halftone-5r", 0x8cdd_c055_7e1d_2d5c),
    ("a-Lens-30", 0x4acd_1535_cf46_ef85),
];

/// How a result differs from the original's: values that differ, the largest and the total.
fn difference(ours: &RgbaImage, theirs: &RgbaImage) -> (usize, u8, u64) {
    assert_eq!(ours.dimensions(), theirs.dimensions());
    let off = ours.iter().zip(theirs.iter()).map(|(a, b)| a.abs_diff(*b));
    let (mut count, mut most, mut total) = (0, 0, 0);
    for d in off.filter(|&d| d > 0) {
        count += 1;
        most = most.max(d);
        total += u64::from(d);
    }
    (count, most, total)
}

/// FNV-1a over the size and the RGBA bytes.
fn checksum(p: &RgbaImage) -> u64 {
    let size = p.width().to_le_bytes().into_iter().chain(p.height().to_le_bytes());
    size.chain(p.iter().copied())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

#[test]
fn effects_give_the_originals_pictures() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f51/original");
    let mut wrong = Vec::new();
    let mut runs = opaque_runs();
    runs.extend(see_through_runs());
    for (name, ours) in &runs {
        let golden = GOLDEN.iter().find(|(n, _)| n == name).map(|g| g.1);
        if golden == Some(checksum(ours)) {
            continue;
        }
        let how = match image::open(dir.join(format!("{name}.png"))) {
            Ok(theirs) => {
                let theirs = theirs.to_rgba8();
                let (count, most, total) = difference(ours, &theirs);
                let sum = checksum(&theirs);
                format!("{count} values differ, by {most} at most, {total} in all; {sum:#018x}")
            }
            Err(_) => "the original's picture is not here to compare".into(),
        };
        wrong.push(format!("(\"{name}\", {:#018x}), // {how}", checksum(ours)));
    }
    assert!(wrong.is_empty(), "not the original's result:\n{}", wrong.join("\n"));
    assert_eq!(runs.len(), GOLDEN.len());
}

#[test]
fn defaults_are_the_windows() {
    let edge = EdgeDetector { detail: 3, low: 50, high: 80 };
    assert_eq!(EdgeDetector::default(), edge);
    let mode = EllipticalMode::Horizontal;
    let ellipse = Elliptical { x_radius: 100, y_radius: 100, x_offset: 0, y_offset: 0, mode };
    assert_eq!(Elliptical::default(), ellipse);
    let gauss = GaussianNoise { intensity: 2000, monochromatic: true };
    assert_eq!(GaussianNoise::default(), gauss);
    assert_eq!(Halftone::default(), Halftone { dot_size: 3, smooth_dots: true });
    assert_eq!(Lens::default(), Lens { radius: 100, x_offset: 0, y_offset: 0 });
    let style = MotionBlurStyle::Linear;
    let smear = MotionBlur { style, angle: 45, distance: 5, steps: 5 };
    assert_eq!(MotionBlur::default(), smear);
    let negative = NegativeNoise { intensity: 1000, monochromatic: true };
    assert_eq!(NegativeNoise::default(), negative);
    assert_eq!(Offset::default(), Offset { x: 50, y: 50, mode: OffsetMode::WrapBoth });
    assert_eq!(Perlin::default(), Perlin { amount: 10, x_scale: 15, y_scale: 15 });
    let pull = Pinch { radius: 100, intensity: 10, x_offset: 0, y_offset: 0 };
    assert_eq!(Pinch::default(), pull);
    assert_eq!(Random::default(), Random { amount: 5 });
    let draw = Scribble { mode: 0, line_darkness: 90, filter_first: false };
    assert_eq!(Scribble::default(), draw);
    let twist = Spin { radius: 150, angle: 45, x_offset: 0, y_offset: 0 };
    assert_eq!(Spin::default(), twist);
    let waves = SpinWave { radius: 350, angle: 45, waves: 3, x_offset: 0, y_offset: 0 };
    assert_eq!(SpinWave::default(), waves);
    assert_eq!(Stipple::default(), Stipple { spot_size: 50, filter: 0, noise_first: true });
    let uniform = UniformNoise { intensity: 500, monochromatic: true };
    assert_eq!(UniformNoise::default(), uniform);
    assert_eq!(Wow::default(), Wow { style: WowStyle::Wow, radius: 500 });
}

#[test]
fn settings_out_of_range_are_held() {
    let p = &picture(false);
    let edge = |detail, low, high| edge_detector(p, EdgeDetector { detail, low, high });
    assert_eq!(edge(99, 0, 900), edge(10, 1, 100));
    let glass = |radius| lens(p, Lens { radius, ..Lens::default() });
    assert_eq!(glass(0), glass(1));
    let half = |dot_size| halftone(p, Halftone { dot_size, smooth_dots: false });
    assert_eq!(half(0), half(1));
    assert_eq!(half(99), half(10));
    let ripple =
        |x_scale| perlin(p, Perlin { x_scale, ..Perlin::default() }, &mut NoiseSource::default());
    assert_eq!(ripple(0), ripple(1));
}

#[test]
fn the_same_start_gives_the_same_noise() {
    let p = &picture(false);
    let noise = &mut NoiseSource::new(7);
    let first = gaussian_noise(p, GaussianNoise::default(), noise);
    let second = gaussian_noise(p, GaussianNoise::default(), noise);
    assert_ne!(first, second);
    assert_eq!(first, gaussian_noise(p, GaussianNoise::default(), &mut NoiseSource::new(7)));
}

#[test]
fn small_pictures_work() {
    let noise = &mut NoiseSource::default();
    for (w, h) in [(1, 1), (1, 5), (3, 2), (16, 15)] {
        let p = &RgbaImage::from_fn(w, h, |x, y| Rgba([(x * 60) as u8, (y * 50) as u8, 9, 200]));
        let radial = MotionBlur { style: MotionBlurStyle::Radial, ..MotionBlur::default() };
        let mut all = vec![
            edge_detector(p, EdgeDetector::default()),
            gaussian_noise(p, GaussianNoise::default(), noise),
            negative_noise(p, NegativeNoise::default(), noise),
            uniform_noise(p, UniformNoise::default(), noise),
            halftone(p, Halftone::default()),
            lens(p, Lens::default()),
            motion_blur(p, MotionBlur::default()),
            motion_blur(p, radial),
            offset(p, Offset::default()),
            perlin(p, Perlin::default(), noise),
            pinch(p, Pinch::default()),
            random(p, Random::default(), noise),
            spin(p, Spin::default()),
            spin_wave(p, SpinWave::default()),
            stipple(p, Stipple::default(), noise),
            wow(p, Wow::default()),
        ];
        for mode in EllipticalMode::ALL {
            all.push(elliptical(p, Elliptical { mode, ..Elliptical::default() }));
        }
        for mode in 0..4 {
            all.push(scribble(p, Scribble { mode, ..Scribble::default() }));
        }
        assert!(all.iter().all(|out| out.dimensions() == (w, h)));
    }
}
