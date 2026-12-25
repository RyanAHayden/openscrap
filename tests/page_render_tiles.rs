//! A paper scrap's picture is tiled at its own pixel size across the scrap, as the original
//! draws it (T18: a 100x100 brick picture on an about 800x800 scrap shows about 16 rows of
//! bricks), not stretched once over the whole scrap. Photos and embellishments still stretch.

use std::path::Path;

use image::{Rgba as Px, RgbaImage};
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size};
use openscrap::page_render::{Gpu, Images, PAPER_TILE_DPI, render_page};

/// A GPU for vello, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make
/// that a failure instead of a skip.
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

const RED: [u8; 3] = [220, 30, 30];
const BLUE: [u8; 3] = [30, 30, 220];

/// A 20 x 20 picture: left half red, right half blue, written to a folder of its own.
fn half_and_half(name: &str) -> std::path::PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-tiles");
    std::fs::create_dir_all(&dir).unwrap();
    let img = RgbaImage::from_fn(20, 20, |x, _| {
        let [r, g, b] = if x < 10 { RED } else { BLUE };
        Px([r, g, b, 255])
    });
    let path = dir.join(name);
    img.save(&path).unwrap();
    path
}

fn is(p: [u8; 4], c: [u8; 3]) -> bool {
    (0..3).all(|i| p[i].abs_diff(c[i]) <= 12)
}

/// How many times a row of the image changes from red to blue between x0 and x1.
fn red_to_blue(out: &RgbaImage, y: u32, x0: u32, x1: u32) -> usize {
    steps(out, (x0..x1).map(|x| (x, y)))
}

/// How many times a column of the image changes from red to blue between y0 and y1.
fn red_to_blue_down(out: &RgbaImage, x: u32, y0: u32, y1: u32) -> usize {
    steps(out, (y0..y1).map(|y| (x, y)))
}

/// How many times the colour changes from red to blue along these pixels.
fn steps(out: &RgbaImage, along: impl Iterator<Item = (u32, u32)>) -> usize {
    let mut last = None;
    let mut n = 0;
    for (x, y) in along {
        let p = out.get_pixel(x, y).0;
        let now = if is(p, RED) {
            Some(true)
        } else if is(p, BLUE) {
            Some(false)
        } else {
            None
        };
        if let Some(red) = now {
            if last == Some(true) && !red {
                n += 1;
            }
            last = Some(red);
        }
    }
    n
}

#[test]
fn a_paper_scrap_repeats_its_picture_at_its_own_pixel_size() {
    let Some(mut gpu) = gpu() else { return };
    let source = half_and_half("half.png").to_string_lossy().into_owned();
    let mut page = Page::new(Size::new(3.0, 1.5));
    page.background = Paper::Solid(Rgba::WHITE);
    // A 1 x 1 inch scrap: at 200 pixels per inch the 20 pixel picture fits 10 times across.
    let scrap = Placement::new(0.25, 0.25, 1.0, 1.0);
    page.add(ItemKind::Paper { paper: Paper::Image(source.clone()) }, scrap);
    // The same picture as an embellishment is stretched once over its box.
    let emb = Placement::new(1.75, 0.25, 1.0, 1.0);
    page.add(ItemKind::Embellishment { source }, emb);
    let ppi = PAPER_TILE_DPI;
    let out = render_page(&mut gpu, &page, &mut Images::new(), ppi).unwrap();
    let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    std::fs::create_dir_all(&shots).unwrap();
    out.save(shots.join("paper-tiles.png")).unwrap();

    let px = |x: f64| (x * ppi) as u32;
    let y = px(0.75);
    let tiles = red_to_blue(&out, y, px(0.25) + 2, px(1.25) - 2);
    assert!((9..=10).contains(&tiles), "paper scrap: {tiles} red-to-blue steps, want about 10");
    // One tile is 20 pixels: a pixel and the one 20 to its right match, rows apart too.
    for x in (px(0.25) + 3..px(1.25) - 23).step_by(7) {
        let a = out.get_pixel(x, y).0;
        let b = out.get_pixel(x + 20, px(0.4)).0;
        assert!((0..3).all(|i| a[i].abs_diff(b[i]) <= 12), "at x {x}: {a:?} vs {b:?}");
    }
    let once = red_to_blue(&out, y, px(1.75) + 2, px(2.75) - 2);
    assert_eq!(once, 1, "embellishment: stretched once");
}

/// One of T28's hand-made projects as the original showed it (in the git-ignored `context/`):
/// the page rendered by openscrap at the original's 64% zoom, and the original's window cropped to
/// the page. `None` (skipped) where the files or a GPU are missing.
fn t28_page(name: &str, shot: &str) -> Option<(RgbaImage, image::RgbImage)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let project = root.join("context/dumps/t28").join(name);
    let file = project.join(format!("{name}.sbm"));
    let shot = root.join("context/screenshots/t28").join(shot);
    if !file.exists() || !shot.exists() {
        eprintln!("skipped: T28's project or screenshot is not on this machine");
        return None;
    }
    let mut gpu = gpu()?;
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let loaded = &pages.pages[0];
    let mut images = Images::new();
    images.add_project(&project);
    let out = render_page(&mut gpu, &loaded.page, &mut images, loaded.dpi() * 0.64).unwrap();
    let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    std::fs::create_dir_all(&shots).unwrap();
    out.save(shots.join(format!("tiles-{name}.png"))).unwrap();
    Some((out, image::open(&shot).unwrap().to_rgb8()))
}

/// The mean colour difference (0 to 255) between ours, moved `shift` pixels right, and the
/// original's, over the pixels of `region` (screen pixels at 64%) that `inside` keeps.
fn mean_difference(
    ours: &RgbaImage,
    theirs: &image::RgbImage,
    region: (u32, u32, u32, u32),
    shift: u32,
    inside: impl Fn(u32, u32) -> bool,
) -> f64 {
    let (x0, y0, x1, y1) = region;
    let (mut sum, mut n) = (0u64, 0u64);
    for y in y0..y1 {
        for x in x0..x1 {
            if !inside(x, y) {
                continue;
            }
            let o = ours.get_pixel(x + shift, y).0;
            let t = theirs.get_pixel(x, y).0;
            sum += (0..3).map(|i| u64::from(o[i].abs_diff(t[i]))).sum::<u64>();
            n += 3;
        }
    }
    sum as f64 / n as f64
}

/// T28: a brick paper scrap turned 30 degrees clockwise (`t28-check`), and the same brick under
/// a flipped arrow shape (`t28-extra`), in the running original at 64% zoom. Ours tiles both
/// as the original does: the tiles turn with the scrap and start at its corner, and a flipped
/// scrap's tiles are mirrored in its frame. Moving ours by half a brick (32 screen pixels at
/// 64%) makes it differ far more, so the match is not luck.
#[test]
fn turned_and_flipped_paper_scraps_tile_as_in_the_original() {
    // The turned scrap's centre at 64%, and a circle well inside it.
    let Some((ours, theirs)) = t28_page("t28-check", "01-page.png") else { return };
    let (cx, cy) = (450.0 * 0.64, 450.0 * 0.64);
    let in_turned = |x: u32, y: u32| (f64::from(x) - cx).hypot(f64::from(y) - cy) < 140.0;
    let region = (100, 100, 480, 480);
    let same = mean_difference(&ours, &theirs, region, 0, in_turned);
    let moved = mean_difference(&ours, &theirs, region, 32, in_turned);
    eprintln!("turned scrap: {same:.1} as drawn, {moved:.1} moved half a brick");
    assert!(same < 20.0, "turned scrap differs from the original by {same:.1}");
    assert!(moved > same * 2.0, "half a brick off ({moved:.1}) should differ more than {same:.1}");

    // The flipped scrap: 150..750 x 150..600 page pixels; its arrow's shaft, kept by the shape.
    let Some((ours, theirs)) = t28_page("t28-extra", "02-page.png") else { return };
    let region = (300, 205, 470, 250);
    let same = mean_difference(&ours, &theirs, region, 0, |_, _| true);
    let moved = mean_difference(&ours, &theirs, region, 32, |_, _| true);
    eprintln!("flipped scrap: {same:.1} as drawn, {moved:.1} moved half a brick");
    assert!(same < 20.0, "flipped scrap differs from the original by {same:.1}");
    assert!(moved > same * 2.0, "half a brick off ({moved:.1}) should differ more than {same:.1}");
}

#[test]
fn a_turned_paper_scrap_tiles_from_its_own_corner() {
    let Some(mut gpu) = gpu() else { return };
    let source = half_and_half("half-turned.png").to_string_lossy().into_owned();
    let mut page = Page::new(Size::new(2.0, 2.0));
    // Turned a quarter: the red and blue stripes run across instead of down.
    let scrap = Placement::new(0.5, 0.5, 1.0, 1.0).rotated(90.0);
    page.add(ItemKind::Paper { paper: Paper::Image(source) }, scrap);
    let ppi = PAPER_TILE_DPI;
    let out = render_page(&mut gpu, &page, &mut Images::new(), ppi).unwrap();
    let px = |x: f64| (x * ppi) as u32;
    let row = red_to_blue(&out, px(1.0), px(0.5) + 2, px(1.5) - 2);
    assert_eq!(row, 0, "a row of a turned scrap is one colour");
    // Turned clockwise, the picture's left (red) half lies at the bottom of each tile, so going
    // down the column a step from blue to red starts each tile: count red-to-blue all the same,
    // one fewer or the same.
    let down = red_to_blue_down(&out, px(1.0), px(0.5) + 2, px(1.5) - 2);
    assert!((9..=10).contains(&down), "turned scrap: {down} steps down its column, want about 10");
}
