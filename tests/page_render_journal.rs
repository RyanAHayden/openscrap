//! Journal text placed down its box as the running original places it: the crafty template's
//! page 1 at full size against a screenshot of the original at 100% zoom (B5).

use std::path::Path;

use image::RgbImage;
use openscrap::page_render::{Gpu, Images, render_page};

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

/// A screenshot of the running original's window showing the crafty template's page 1 at 100%
/// zoom (in the git-ignored `context/screenshots/t26/`, T26). Its pixel (x, y) is page pixel
/// (x + 823, y + 1061).
const SCREENSHOT: &str = "context/screenshots/t26/ribbon-100.png";
const SCREEN_TO_PAGE: (i64, i64) = (823, 1061);

/// The part of the screenshot the journal text's three lines lie in: right of the safety pin
/// that crosses their start, above the ribbon text. Left, top, right, bottom.
const BAND: (u32, u32, u32, u32) = (720, 560, 1400, 812);

/// The journal text's black (the tag's darkest brown is lighter).
fn black(p: [u8; 3]) -> bool {
    p.iter().all(|&c| c < 50)
}

/// Whether `img`'s pixel at (x, y) is black; a pixel off the image is not.
fn black_at(img: &RgbImage, x: i64, y: i64) -> bool {
    x >= 0
        && y >= 0
        && x < img.width() as i64
        && y < img.height() as i64
        && black(img.get_pixel(x as u32, y as u32).0)
}

/// The black ink in the band, in screenshot pixels, read from `img` with its pixel (x, y) at
/// screenshot pixel (x - dx, y - dy).
fn ink(img: &RgbImage, dx: i64, dy: i64) -> Vec<(u32, u32)> {
    let (x0, y0, x1, y1) = BAND;
    let mut out = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let (px, py) = (x as i64 + dx, y as i64 + dy);
            if px < 0 || py < 0 || px >= img.width() as i64 || py >= img.height() as i64 {
                continue;
            }
            if black(img.get_pixel(px as u32, py as u32).0) {
                out.push((x, y));
            }
        }
    }
    out
}

/// The ink's lines: the first and last row of each run of rows that hold at least a tenth of
/// the busiest row's ink.
fn lines(ink: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let (_, y0, _, y1) = BAND;
    let mut rows = vec![0usize; (y1 - y0) as usize];
    for &(_, y) in ink {
        rows[(y - y0) as usize] += 1;
    }
    let most = rows.iter().copied().max().unwrap_or(0);
    let mut out = Vec::new();
    let mut start = None;
    for (i, &n) in rows.iter().enumerate() {
        let y = y0 + i as u32;
        match (n * 10 >= most && most > 0, start) {
            (true, None) => start = Some(y),
            (false, Some(s)) => {
                out.push((s, y - 1));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, y1 - 1));
    }
    out
}

/// The crafty template's page 1 at full size (200 pixels per inch) beside the running original
/// at 100% zoom: the journal text's black ink lies within 3 pixels of the original's, down and
/// across, and its lines start and end on the same rows.
#[test]
fn the_crafty_templates_journal_text_matches_the_original_at_full_size() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = root.join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    let shot = root.join(SCREENSHOT);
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
    let (ox, oy) = SCREEN_TO_PAGE;

    let their_ink = ink(&theirs, 0, 0);
    assert!(their_ink.len() > 5000, "the original's journal ink: {} pixels", their_ink.len());
    let (their_lines, our_lines) = (lines(&their_ink), lines(&ink(&ours, ox, oy)));
    eprintln!("lines: theirs {their_lines:?}, ours {our_lines:?}");

    // How much of the original's ink ours covers with our page moved by (dx, dy) pixels.
    let overlap = |dx: i64, dy: i64| {
        let hit = their_ink
            .iter()
            .filter(|&&(x, y)| {
                let (px, py) = (x as i64 + ox + dx, y as i64 + oy + dy);
                black_at(&ours, px, py)
            })
            .count();
        hit as f64 / their_ink.len() as f64
    };
    let mut best = (0, 0, 0.0);
    for dy in -40..=40 {
        for dx in -10..=10 {
            let o = overlap(dx, dy);
            if o > best.2 {
                best = (dx, dy, o);
            }
        }
    }
    // Each of the original's three lines on its own (the rows around it): how far ours lies
    // below it. Parley's own line pitch (1.2 em) put the third line 8 pixels further down than the
    // first.
    let mut line_shifts = Vec::new();
    for (r0, r1) in [(580u32, 645u32), (660, 725), (738, 805)] {
        let sub: Vec<_> = their_ink.iter().filter(|p| p.1 >= r0 && p.1 < r1).copied().collect();
        let mut b = (0i64, 0.0f64);
        for dy in -40i64..=40 {
            let hit = sub
                .iter()
                .filter(|&&(x, y)| {
                    let (px, py) = (x as i64 + ox + best.0, y as i64 + oy + dy);
                    black_at(&ours, px, py)
                })
                .count() as f64
                / sub.len() as f64;
            if hit > b.1 {
                b = (dy, hit);
            }
        }
        eprintln!("the original's line on rows {r0} to {r1}: ours {} pixels lower", b.0);
        line_shifts.push(b.0);
    }
    // Black in the rows a fourth line would take, below the third (the original shows none
    // there: its fourth line would end below the box).
    let below = |img: &RgbImage, dx: i64, dy: i64| {
        let mut n = 0;
        for y in 815u32..880 {
            for x in BAND.0..BAND.2 {
                if black_at(img, x as i64 + dx, y as i64 + dy) {
                    n += 1;
                }
            }
        }
        n
    };
    let (their_below, our_below) = (below(&theirs, 0, 0), below(&ours, ox, oy));
    eprintln!("black below the third line: theirs {their_below}, ours {our_below}");
    let here = overlap(0, 0);
    eprintln!(
        "journal ink overlap: {here:.2} in place; best {:.2} with ours moved by ({}, {})",
        best.2, best.0, best.1
    );
    assert!(
        best.0.abs() <= 3 && best.1.abs() <= 3,
        "our journal text lies ({}, {}) pixels from the original's",
        -best.0,
        -best.1
    );
    for (n, dy) in line_shifts.iter().enumerate() {
        assert!(dy.abs() <= 3, "line {}: ours lies {dy} pixels below the original's", n + 1);
    }
    assert!(our_below <= their_below + 50, "a fourth line drawn: {our_below} black pixels");
    assert_eq!(their_lines.len(), our_lines.len(), "the number of lines drawn in the band");
    for (t, o) in their_lines.iter().zip(&our_lines) {
        assert!(
            t.0.abs_diff(o.0) <= 3 && t.1.abs_diff(o.1) <= 3,
            "a line on rows {o:?}, the original's on {t:?}"
        );
    }
}
