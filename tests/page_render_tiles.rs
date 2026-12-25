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
