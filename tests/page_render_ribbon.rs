//! Ribbon Text drawn along its curve: the smooth curve through its control points, an arch by
//! default, not one straight line.

use std::path::Path;

use image::RgbaImage;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use openscrap::page_render::{Gpu, Images, render_page, ribbon_path};

const PPI: f64 = 60.0;

fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(g) => Some(g),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

fn save(img: &RgbaImage, name: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    std::fs::create_dir_all(&dir).unwrap();
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

/// The mean height (row) of the dark pixels in the columns from `x0` to `x1`.
fn ink_row(img: &RgbaImage, x0: u32, x1: u32) -> f64 {
    let (mut sum, mut n) = (0.0, 0.0);
    for x in x0..x1 {
        for y in 0..img.height() {
            let p = img.get_pixel(x, y).0;
            if p[0] < 100 && p[1] < 100 && p[2] < 100 {
                sum += f64::from(y);
                n += 1.0;
            }
        }
    }
    assert!(n > 0.0, "no ink between columns {x0} and {x1}");
    sum / n
}

/// The left, middle and right fifths of the ink's columns: their mean rows.
fn ends_and_middle(img: &RgbaImage) -> (f64, f64, f64) {
    let inked: Vec<u32> = (0..img.width())
        .filter(|&x| (0..img.height()).any(|y| img.get_pixel(x, y).0[..3].iter().all(|&c| c < 100)))
        .collect();
    let (first, last) = (inked[0], *inked.last().unwrap());
    let fifth = (last - first) / 5;
    let mid = (first + last) / 2;
    (
        ink_row(img, first, first + fifth),
        ink_row(img, mid - fifth / 2, mid + fifth / 2),
        ink_row(img, last - fifth, last + 1),
    )
}

fn ribbon_page(mut text: TextItem) -> Page {
    // The words start at the curve's start: big enough to run about its whole length.
    text.point_size = 30.0;
    let mut page = Page::new(Size::new(6.0, 3.0));
    page.background = Paper::Solid(Rgba { r: 255, g: 255, b: 255, a: 255 });
    page.add(ItemKind::Text(text), Placement::new(0.75, 1.25, 4.5, 1.0));
    page
}

#[test]
fn the_default_curve_is_an_arch_through_the_boxs_bottom_corners_and_top_middle() {
    let path = ribbon_path(&[], 4.0, 1.0);
    let first = path[0];
    let last = *path.last().unwrap();
    let top = path.iter().map(|p| p.1).fold(f64::MAX, f64::min);
    assert!((first.0 - 0.0).abs() < 1e-9 && (first.1 - 1.0).abs() < 1e-9, "{first:?}");
    assert!((last.0 - 4.0).abs() < 1e-9 && (last.1 - 1.0).abs() < 1e-9, "{last:?}");
    assert!(top.abs() < 1e-9, "the arch reaches the box's top: {top}");
    assert!(path.contains(&(2.0, 0.0)), "it passes through the top middle");
}

#[test]
fn ribbon_text_on_an_arch_has_the_ends_of_its_words_lower_than_its_middle() {
    let Some(mut gpu) = gpu() else { return };
    let page = ribbon_page(TextItem::ribbon("Ribbon text along an arch"));
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    save(&out, "ribbon-arch");
    let (left, middle, right) = ends_and_middle(&out);
    eprintln!("ink rows: left {left:.1}, middle {middle:.1}, right {right:.1}");
    // The box is 60 pixels tall: the arch lifts the middle well above the ends.
    assert!(left > middle + 15.0, "left end {left:.1} not lower than middle {middle:.1}");
    assert!(right > middle + 15.0, "right end {right:.1} not lower than middle {middle:.1}");
}

#[test]
fn ribbon_text_follows_its_own_control_points() {
    let Some(mut gpu) = gpu() else { return };
    // A smile, as the crafty template's ribbon: the middle point at the box's bottom.
    let mut text = TextItem::ribbon("Ribbon text along a smile");
    text.curve = vec![(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)];
    let page = ribbon_page(text);
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    save(&out, "ribbon-smile");
    let (left, middle, right) = ends_and_middle(&out);
    eprintln!("ink rows: left {left:.1}, middle {middle:.1}, right {right:.1}");
    assert!(middle > left + 15.0, "middle {middle:.1} not lower than left end {left:.1}");
    assert!(middle > right + 15.0, "middle {middle:.1} not lower than right end {right:.1}");
}

/// The crafty template from the original (in the git-ignored `context/`, skipped where it is
/// missing): its ribbon text's curve is read with the page, a smile whose middle is lowest.
#[test]
fn the_crafty_templates_ribbon_keeps_its_curve() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let ribbon = pages.pages[0]
        .page
        .items()
        .iter()
        .find_map(|it| match &it.kind {
            ItemKind::Text(t) if t.kind == openscrap::model::TextKind::Ribbon => Some(t.clone()),
            _ => None,
        })
        .expect("crafty page 1 has ribbon text");
    assert_eq!(ribbon.curve.len(), 3);
    let [(_, l), (_, m), (_, r)] = [ribbon.curve[0], ribbon.curve[1], ribbon.curve[2]];
    assert!(m > l && m > r, "the middle point is lowest: {:?}", ribbon.curve);
}

/// The purple ribbon ink of the crafty template's page 1 (on its wooden tag), in the box around
/// it at the page image's 136 pixels: each pixel's column and row.
fn purple_ink(img: &image::RgbImage) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for x in 76..132 {
        for y in 100..125 {
            let [r, g, b] = img.get_pixel(x, y).0;
            if g < 50 && r > g + 40 && b >= g {
                out.push((x, y));
            }
        }
    }
    out
}

/// The crafty template drawn by us next to the original's page image (`_pgImage_0.jpg`): the
/// ribbon's words start where the original's do, at the same height, and dip in the middle as
/// the original's do. (The original draws them in kawoszeh, so their right end is not compared.)
#[test]
fn the_crafty_templates_ribbon_matches_the_originals_page_image() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    let page = &pages.pages[0].page;
    let original = image::open(base.join("_pgImage_0.jpg")).unwrap().to_rgb8();
    assert_eq!(original.width(), 136, "the page image this test's box is measured on");
    let ppi = f64::from(original.width()) / page.size.width;
    let out = render_page(&mut gpu, page, &mut images, ppi).unwrap();
    save(&out, "crafty-ribbon");
    let ours = image::DynamicImage::ImageRgba8(out).to_rgb8();
    let (theirs, ours) = (purple_ink(&original), purple_ink(&ours));
    assert!(
        theirs.len() > 10 && ours.len() > 10,
        "ink: theirs {}, ours {}",
        theirs.len(),
        ours.len()
    );
    let start = |ink: &[(u32, u32)]| ink.iter().map(|p| p.0).min().unwrap();
    let mean_row = |ink: &[(u32, u32)], x0: u32, x1: u32| {
        let rows: Vec<f64> =
            ink.iter().filter(|p| p.0 >= x0 && p.0 < x1).map(|p| f64::from(p.1)).collect();
        rows.iter().sum::<f64>() / rows.len().max(1) as f64
    };
    let all = |ink: &[(u32, u32)]| mean_row(ink, 0, 200);
    eprintln!(
        "theirs: start {}, row {:.1}; ours: start {}, row {:.1}",
        start(&theirs),
        all(&theirs),
        start(&ours),
        all(&ours)
    );
    assert!(start(&theirs).abs_diff(start(&ours)) <= 3, "the words start at another column");
    assert!((all(&theirs) - all(&ours)).abs() <= 3.0, "the words sit at another height");
    for ink in [&theirs, &ours] {
        let s = start(ink);
        let (end, middle) = (mean_row(ink, s, s + 6), mean_row(ink, s + 15, s + 24));
        assert!(
            middle > end + 2.0,
            "the words dip in the middle: start {end:.1}, middle {middle:.1}"
        );
    }
}

/// A screenshot of the running original's window showing the crafty template's page 1 at 100%
/// zoom (in the git-ignored `context/screenshots/t26/`, T26). Its pixel (x, y) is page pixel
/// (x + 823, y + 1061), read from the status bar's cursor cell at two points.
const RIBBON_SCREENSHOT: &str = "context/screenshots/t26/ribbon-100.png";
const SCREEN_TO_PAGE: (i64, i64) = (823, 1061);

/// The ribbon's purple (800080), not its drop shadow or the tag's brown.
fn purple(p: [u8; 3]) -> bool {
    let [r, g, b] = p;
    g < 60 && r > g + 50 && b > g + 30
}

/// The original's ribbon ink in the screenshot: its pixels (every second one each way), inside
/// the tag and clear of the purple threads of the plaid paper at its lower right.
fn original_ribbon_ink(shot: &image::RgbImage) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for y in (780u32..1080).step_by(2) {
        for x in (580u32..1420).step_by(2) {
            if !(x > 1230 && y > 1000) && purple(shot.get_pixel(x, y).0) {
                out.push((x, y));
            }
        }
    }
    out
}

/// The crafty template's page 1 at full size (200 pixels per inch), in the install's kawoszeh,
/// against the running original at 100% zoom: the ribbon's letters lie where the original's lie.
/// They start at the curve's start, not centred along it, and stand a little below it. (The
/// original's strokes are a little heavier and it draws a shadow, so not all ink can overlap.)
#[test]
fn the_crafty_templates_ribbon_matches_the_original_at_full_size() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = root.join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    let shot = root.join(RIBBON_SCREENSHOT);
    let install = root.join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    if !file.exists() || !shot.exists() || !install.exists() {
        eprintln!(
            "skipped: the crafty template, the screenshot or the install is not on this machine"
        );
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    images.add_root(install);
    let page = &pages.pages[0].page;
    let out = render_page(&mut gpu, page, &mut images, 200.0).unwrap();
    let ours = image::DynamicImage::ImageRgba8(out).to_rgb8();
    let theirs = image::open(&shot).unwrap().to_rgb8();
    // Our page cut to the screenshot's place, to look at beside it.
    let (ox, oy) = SCREEN_TO_PAGE;
    let mut crop = image::RgbImage::new(theirs.width(), theirs.height());
    for (x, y, p) in crop.enumerate_pixels_mut() {
        let (px, py) = (x as i64 + ox, y as i64 + oy);
        if px < 2400 && py < 2400 {
            *p = *ours.get_pixel(px as u32, py as u32);
        }
    }
    save(&image::DynamicImage::ImageRgb8(crop).to_rgba8(), "crafty-ribbon-full-size");
    let ink = original_ribbon_ink(&theirs);
    assert!(ink.len() > 3000, "the original's ribbon ink: {} pixels", ink.len());
    // How much of the original's ink ours covers with our page moved by (dx, dy) pixels.
    let overlap = |dx: i64, dy: i64| {
        let hit = ink
            .iter()
            .filter(|&&(x, y)| {
                let (px, py) = (x as i64 + ox + dx, y as i64 + oy + dy);
                purple(ours.get_pixel(px as u32, py as u32).0)
            })
            .count();
        hit as f64 / ink.len() as f64
    };
    let mut best = (0, 0, 0.0);
    for dy in -30..=30 {
        for dx in -30..=30 {
            let o = overlap(dx, dy);
            if o > best.2 {
                best = (dx, dy, o);
            }
        }
    }
    let here = overlap(0, 0);
    eprintln!(
        "ribbon ink overlap: {here:.2} in place; best {:.2} moved by ({}, {})",
        best.2, best.0, best.1
    );
    // Centred along the curve with the baseline on it (F22), ours lay 24 pixels right of and 9
    // above the original's, and covered 0.47 of it at best.
    assert!(
        best.0.abs() <= 5 && best.1.abs() <= 5,
        "our ribbon lies ({}, {}) pixels from the original's",
        best.0,
        best.1
    );
    assert!(here > 0.5, "ours covers {here:.2} of the original's ribbon ink");
}
