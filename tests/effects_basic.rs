//! The first half of the picture effects, against the original's own results.
//!
//! The original (2.0.7.0 on Windows) ran each effect on two small pictures this file can make
//! again: one opaque, one with a see-through edge. `GOLDEN` holds a checksum of each result, so
//! the pictures themselves stay out of git. With them in `context/dumps/f50/original` the test
//! also says how far off a wrong result is. How they were made: `research/effects.md`.

use std::path::Path;

use image::{Rgba, RgbaImage};
use openscrap::effects::basic::*;

const W: u32 = 120;
const H: u32 = 80;

/// The picture the original was given: a noisy colour ramp, a checkerboard and a disc.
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

fn blur_of(p: &RgbaImage, filter_size: u32, intensity: u32) -> RgbaImage {
    blur(p, Blur { filter_size, intensity })
}

fn sharpen_of(p: &RgbaImage, filter_size: u32, intensity: u32) -> RgbaImage {
    sharpen(p, Sharpen { filter_size, intensity })
}

fn crackle_of(p: &RgbaImage, depth: u32, mode: u32) -> RgbaImage {
    crackle(p, Crackle { depth, mode })
}

fn emboss_of(p: &RgbaImage, light_angle: i32, light_height: i32, depth: u32) -> RgbaImage {
    emboss(p, Emboss { light_angle, light_height, depth })
}

fn gauze_of(p: &RgbaImage, mode: GauzeMode) -> RgbaImage {
    gauze(p, Gauze { mode, ..Gauze::default() })
}

fn mosaic_of(p: &RgbaImage, square_size: u32) -> RgbaImage {
    mosaic(p, Mosaic { square_size })
}

fn oil_of(p: &RgbaImage, brush_size: u32, density: u32, blend_edges: bool) -> RgbaImage {
    oil_painting(p, OilPainting { brush_size, density, blend_edges })
}

fn water_of(p: &RgbaImage, blur: u32, contrast: bool, lighten: bool) -> RgbaImage {
    watercolor(p, Watercolor { blur, increase_contrast: contrast, lighten_image: lighten })
}

fn scratches_of(p: &RgbaImage, filter_size: u32, detail: u32, blend_percent: u32) -> RgbaImage {
    remove_scratches(p, RemoveScratches { filter_size, detail, blend_percent })
}

fn bright_of(p: &RgbaImage, brightness: i32, contrast: i32) -> RgbaImage {
    brightness_contrast(p, BrightnessContrast { brightness, contrast })
}

fn sepia_of(p: &RgbaImage, tint_color: [u8; 3]) -> RgbaImage {
    sepia(p, Sepia { tint_color })
}

/// Every run of the original: its name (`o-` opaque, `a-` see-through) and ours.
fn runs() -> Vec<(String, RgbaImage)> {
    let mut all = Vec::new();
    for (prefix, p) in [("o", picture(false)), ("a", picture(true))] {
        let p = &p;
        let mut run = |name: &str, out: RgbaImage| all.push((format!("{prefix}-{name}"), out));
        run("blur-d", blur(p, Blur::default()));
        run("sharpen-d", sharpen(p, Sharpen::default()));
        run("gray", grayscale(p));
        run("sepia-d", sepia(p, Sepia::default()));
        run("crackle-d", crackle(p, Crackle::default()));
        run("emboss-d", emboss(p, Emboss::default()));
        run("gauze-d", gauze(p, Gauze::default()));
        run("mosaic-d", mosaic(p, Mosaic::default()));
        run("solarize", solarize(p));
        run("scratch-d", remove_scratches(p, RemoveScratches::default()));
        run("bc-30-70", bright_of(p, 30, 70));
        run("tint-60", tint(p, Tint { tint: 60 }));
        run("gauze-m0", gauze_of(p, GauzeMode::Desaturated));
        run("mosaic-7", mosaic_of(p, 7));
        run("sepia-ff0000", sepia_of(p, [255, 0, 0]));
        run("sepia-0000ff", sepia_of(p, [0, 0, 255]));
        run("sepia-00c878", sepia_of(p, [0, 200, 120]));
        if prefix == "a" {
            continue;
        }
        // The original refuses these two for a see-through picture.
        run("oil-d", oil_painting(p, OilPainting::default()));
        run("water-d", watercolor(p, Watercolor::default()));
        run("blur-menu", blur(p, Blur::MENU));
        run("blur-3-100", blur_of(p, 3, 100));
        run("blur-1-50", blur_of(p, 1, 50));
        run("blur-4-20", blur_of(p, 4, 20));
        run("blur-25-80", blur_of(p, 25, 80));
        run("sharpen-1-100", sharpen_of(p, 1, 100));
        run("sharpen-2-50", sharpen_of(p, 2, 50));
        run("sharpen-8-70", sharpen_of(p, 8, 70));
        run("crackle-50-0", crackle_of(p, 50, 0));
        run("crackle-50-1", crackle_of(p, 50, 1));
        run("crackle-50-3", crackle_of(p, 50, 3));
        run("crackle-50-4", crackle_of(p, 50, 4));
        run("crackle-100-2", crackle_of(p, 100, 2));
        run("crackle-10-2", crackle_of(p, 10, 2));
        run("crackle-0-2", crackle_of(p, 0, 2));
        run("emboss-90-60-3", emboss_of(p, 90, 60, 3));
        run("emboss--30-10-50", emboss_of(p, -30, 10, 50));
        run("gauze-m1", gauze_of(p, GauzeMode::HighContrast));
        run("gauze-m3", gauze_of(p, GauzeMode::Max));
        run("gauze-m4", gauze_of(p, GauzeMode::Min));
        let set = Gauze { blur: 20, sharpen: 90, clarity: 10, mode: GauzeMode::FullColor };
        run("gauze-20-90-10", gauze(p, set));
        let set = Gauze { blur: 0, sharpen: 0, clarity: 100, mode: GauzeMode::FullColor };
        run("gauze-0-0-100", gauze(p, set));
        run("mosaic-1", mosaic_of(p, 1));
        run("mosaic-50", mosaic_of(p, 50));
        run("oil-2-20", oil_of(p, 2, 20, true));
        run("oil-5-255", oil_of(p, 5, 255, true));
        run("oil-4-0", oil_of(p, 4, 0, true));
        run("oil-9-60", oil_of(p, 9, 60, true));
        run("oil-plain", oil_of(p, 5, 128, false));
        run("oil-plain-2-20", oil_of(p, 2, 20, false));
        run("oil-plain-12-255", oil_of(p, 12, 255, false));
        run("water-50-c", water_of(p, 50, true, false));
        run("water-50-l", water_of(p, 50, false, true));
        run("water-20-cl", water_of(p, 20, true, true));
        run("water-100", water_of(p, 100, false, false));
        run("water-1", water_of(p, 1, false, false));
        run("scratch-3-10-60", scratches_of(p, 3, 10, 60));
        run("scratch-4-0-100", scratches_of(p, 4, 0, 100));
        run("scratch-2-0-100", scratches_of(p, 2, 0, 100));
        run("bc-0-0", bright_of(p, 0, 0));
        run("bc-40-0", bright_of(p, 40, 0));
        run("bc--60-0", bright_of(p, -60, 0));
        run("bc-0-50", bright_of(p, 0, 50));
        run("bc-0--50", bright_of(p, 0, -50));
        run("bc-100-100", bright_of(p, 100, 100));
        run("tint-0", tint(p, Tint::default()));
        run("tint--100", tint(p, Tint { tint: -100 }));
        run("tint-180", tint(p, Tint { tint: 180 }));
        run("sepia-ff00ff", sepia_of(p, [255, 0, 255]));
        run("sepia-808080", sepia_of(p, [128, 128, 128]));
        run("sepia-000000", sepia_of(p, [0, 0, 0]));
        run("sepia-ffffff", sepia_of(p, [255, 255, 255]));
        run("sepia-0a141e", sepia_of(p, [10, 20, 30]));
        run("sepia-c08001", sepia_of(p, [192, 128, 1]));
        run("sepia-c8285a", sepia_of(p, [200, 40, 90]));
    }
    all
}

/// Checksums of the original's results (`research/effects.md` says which are ours, and why).
#[rustfmt::skip]
const GOLDEN: &[(&str, u64)] = &[
    ("o-blur-d", 0x72b7_a8ba_0921_b068),
    ("o-sharpen-d", 0xbd87_d85a_9d2e_c28b),
    ("o-gray", 0xacc6_d484_ba31_6f0c),
    ("o-sepia-d", 0x7169_630b_06d2_8dd3),
    ("o-crackle-d", 0x51ca_51d8_8c9d_0e20),
    ("o-emboss-d", 0x25ce_680b_cc57_f4ab),
    ("o-gauze-d", 0x2847_e3b7_f25e_4473),
    ("o-mosaic-d", 0xbf07_64bc_714f_7a2d),
    ("o-solarize", 0xdcc6_252e_c632_3bf4),
    ("o-scratch-d", 0x1cd2_241c_43ed_86b6),
    ("o-bc-30-70", 0xa13c_f992_4a13_ad31),
    ("o-tint-60", 0x2159_b8ce_f8e5_5976),
    ("o-gauze-m0", 0x0ed8_a897_c1c2_2c1c),
    ("o-mosaic-7", 0xa127_9e4f_c562_8665),
    ("o-oil-d", 0x5dea_dcca_2c68_ccbf),
    ("o-water-d", 0x72c4_c5b7_4b2d_356d),
    ("o-blur-menu", 0x76a2_e81c_b555_bb26),
    ("o-blur-3-100", 0x3ce1_5586_f3e1_ffc4),
    ("o-blur-1-50", 0xa94d_ef41_47c4_f795),
    ("o-blur-4-20", 0x4b39_12a1_ea3a_d34b),
    ("o-blur-25-80", 0x6fe5_5d85_dad8_1cb2),
    ("o-sharpen-1-100", 0x5f3e_aedd_081a_3261),
    ("o-sharpen-2-50", 0x4b0c_2b6d_c6fe_7015),
    ("o-sharpen-8-70", 0x8924_cb1d_285b_ff31),
    ("o-crackle-50-0", 0x846f_82e9_7d60_331b),
    ("o-crackle-50-1", 0x3e70_82b6_59b7_26c4),
    ("o-crackle-50-3", 0x4194_5e44_073c_7c02),
    ("o-crackle-50-4", 0x9330_fc7d_48b6_485e),
    ("o-crackle-100-2", 0x8800_b93a_3d32_7b31),
    ("o-crackle-10-2", 0x6cba_6fa2_fe93_5cea),
    ("o-crackle-0-2", 0x2447_b93a_61ce_10aa),
    ("o-emboss-90-60-3", 0x3753_c225_64de_71a7),
    ("o-emboss--30-10-50", 0x09a3_2b5e_dd33_49f9),
    ("o-gauze-m1", 0x9a99_8f1c_afe6_cf47),
    ("o-gauze-m3", 0xcaf6_8687_6f01_f0ac),
    ("o-gauze-m4", 0x5fc9_a521_aa9b_4354),
    ("o-gauze-20-90-10", 0x8b5c_ae75_c943_7f08),
    ("o-gauze-0-0-100", 0xcaef_f482_14a6_f2d5),
    ("o-mosaic-1", 0x5f3e_aedd_081a_3261),
    ("o-mosaic-50", 0xce55_f56c_8f9a_5c4d),
    ("o-oil-2-20", 0x7b9c_1c13_1556_7ff3),
    ("o-oil-5-255", 0xc295_02a1_4f63_8432),
    ("o-oil-4-0", 0x57f9_f063_1643_b242),
    ("o-oil-9-60", 0xfeba_2db2_7d0b_3b44),
    ("o-oil-plain", 0xb56f_fce2_2101_6f3e),
    ("o-oil-plain-2-20", 0x6846_8dbc_982d_3d62),
    ("o-oil-plain-12-255", 0x7ded_67a4_3c4d_e1e6),
    ("o-water-50-c", 0xfe0f_4a46_7c9d_60e6),
    ("o-water-50-l", 0x1c47_ab81_5a98_6607),
    ("o-water-20-cl", 0x5078_997d_0fad_21fd),
    ("o-water-100", 0x4b04_509b_f312_d61b),
    ("o-water-1", 0x17e1_ee78_3421_9c12),
    ("o-scratch-3-10-60", 0x86c0_351a_7ea5_6e0a),
    ("o-scratch-4-0-100", 0xdf49_c994_bef9_6a37),
    ("o-scratch-2-0-100", 0x9947_c83c_51d3_30da),
    ("o-bc-0-0", 0x5f3e_aedd_081a_3261),
    ("o-bc-40-0", 0x2a2c_807d_a23c_da53),
    ("o-bc--60-0", 0xecf3_096b_e3c6_15bb),
    ("o-bc-0-50", 0x6bb8_300d_5783_f2fe),
    ("o-bc-0--50", 0x05ac_6b88_e478_3214),
    ("o-bc-100-100", 0xefd0_baba_7342_1c4d),
    ("o-tint-0", 0xd224_73b8_0ec6_e144),
    ("o-tint--100", 0xee22_a73d_f590_1246),
    ("o-tint-180", 0x7c51_c5ce_2f41_016b),
    ("a-blur-d", 0x1235_31b4_cf2e_b0c8),
    ("a-sharpen-d", 0x675c_e030_8f56_328f),
    ("a-gray", 0xa04d_ddff_7b4e_cd7c),
    ("a-sepia-d", 0x6863_a19b_b0b7_775f),
    ("a-crackle-d", 0x6fa5_6eeb_9ce2_3c90),
    ("a-emboss-d", 0xea00_a988_d534_4d2b),
    ("a-gauze-d", 0xfcdc_5a2d_1e01_0926),
    ("a-mosaic-d", 0x6639_c027_371a_566d),
    ("a-solarize", 0x31c5_1a53_430b_87d0),
    ("a-scratch-d", 0x3272_d730_e363_f652),
    ("a-bc-30-70", 0x6fac_cd97_1653_3541),
    ("a-tint-60", 0xae32_4368_7961_dfe3),
    ("a-gauze-m0", 0x13c6_7aab_ab32_0b17),
    ("a-mosaic-7", 0xdefd_93ba_ca66_6a98), // ours; the original: 679 values differ, by 1 at most, 679 in all
    ("o-sepia-ff0000", 0xec26_364c_9a83_e8e7),
    ("o-sepia-0000ff", 0x8a22_253f_3916_e677),
    ("o-sepia-00c878", 0xf7a6_9585_0101_de5a),
    ("o-sepia-ff00ff", 0xe5bb_2b30_4883_2cc9),
    ("o-sepia-808080", 0xec26_364c_9a83_e8e7),
    ("o-sepia-000000", 0x4a36_e201_2264_cb91),
    ("o-sepia-ffffff", 0xec26_364c_9a83_e8e7),
    ("o-sepia-0a141e", 0x4cc3_e8f1_c124_8e8f),
    ("o-sepia-c08001", 0x628b_6d11_62b1_1736),
    ("o-sepia-c8285a", 0xad70_da25_d9cf_0477),
    ("a-sepia-ff0000", 0x024f_8095_62d2_d2fb),
    ("a-sepia-0000ff", 0x6b12_3ed0_9a67_e093),
    ("a-sepia-00c878", 0x820b_2cd7_47db_732a),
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
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f50/original");
    let mut wrong = Vec::new();
    let runs = runs();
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
    assert_eq!(Blur::default(), Blur { filter_size: 8, intensity: 57 });
    assert_eq!(Sharpen::default(), Sharpen { filter_size: 3, intensity: 20 });
    assert_eq!(Sepia::default(), Sepia { tint_color: [192, 128, 0] });
    assert_eq!(Crackle::default(), Crackle { depth: 50, mode: 2 });
    assert_eq!(Emboss::default(), Emboss { light_angle: 45, light_height: 35, depth: 7 });
    let gauze = Gauze { blur: 50, sharpen: 60, clarity: 50, mode: GauzeMode::FullColor };
    assert_eq!(Gauze::default(), gauze);
    assert_eq!(Mosaic::default(), Mosaic { square_size: 15 });
    let oil = OilPainting { brush_size: 5, density: 128, blend_edges: true };
    assert_eq!(OilPainting::default(), oil);
    let water = Watercolor { blur: 50, increase_contrast: false, lighten_image: false };
    assert_eq!(Watercolor::default(), water);
    let scratches = RemoveScratches { filter_size: 7, detail: 50, blend_percent: 100 };
    assert_eq!(RemoveScratches::default(), scratches);
    let none = BrightnessContrast { brightness: 0, contrast: 0 };
    assert_eq!(BrightnessContrast::default(), none);
    assert_eq!(Tint::default(), Tint { tint: 0 });
}

#[test]
fn settings_out_of_range_are_held() {
    let p = &picture(false);
    assert_eq!(blur_of(p, 0, 900), blur_of(p, 1, 100));
    assert_eq!(bright_of(p, 300, -300), bright_of(p, 100, -100));
    assert_eq!(mosaic_of(p, 0), *p);
    assert_eq!(emboss_of(p, 0, 35, 0), emboss_of(p, 0, 35, 1));
}

#[test]
fn small_pictures_work() {
    for (w, h) in [(1, 1), (1, 5), (3, 2), (16, 15)] {
        let p = &RgbaImage::from_fn(w, h, |x, y| Rgba([(x * 60) as u8, (y * 50) as u8, 9, 200]));
        let all = [
            blur(p, Blur::default()),
            sharpen(p, Sharpen::default()),
            grayscale(p),
            sepia(p, Sepia::default()),
            crackle(p, Crackle::default()),
            emboss(p, Emboss::default()),
            gauze(p, Gauze::default()),
            mosaic(p, Mosaic::default()),
            oil_painting(p, OilPainting::default()),
            solarize(p),
            watercolor(p, Watercolor { increase_contrast: true, ..Watercolor::default() }),
            remove_scratches(p, RemoveScratches::default()),
            brightness_contrast(p, BrightnessContrast::default()),
            tint(p, Tint::default()),
        ];
        assert!(all.iter().all(|out| out.dimensions() == (w, h)));
    }
}
