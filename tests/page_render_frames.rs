//! Empty photo frames (a template's photo slot with no file chosen, `File=""`) are drawn as the
//! original draws them: light grey, not the warm placeholder of a picture that is not found.

use std::path::Path;

use image::RgbaImage;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size};
use openscrap::page_render::{EMPTY_FRAME, Gpu, Images, PLACEHOLDER, render_page};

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

fn save(img: &RgbaImage, name: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    std::fs::create_dir_all(&dir).unwrap();
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

/// A point given in an item's own frame (fractions of its width and height, unturned) on the
/// page, in pixels at `ppi`.
fn on_page(p: &Placement, fx: f64, fy: f64, ppi: f64) -> (u32, u32) {
    let (w, h) = (p.size.width, p.size.height);
    let (dx, dy) = ((fx - 0.5) * w, (fy - 0.5) * h);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let x = p.x + w / 2.0 + dx * cos - dy * sin;
    let y = p.y + h / 2.0 + dx * sin + dy * cos;
    ((x * ppi) as u32, (y * ppi) as u32)
}

fn max_diff(a: [u8; 3], b: [u8; 3]) -> u8 {
    (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap()
}

#[test]
fn an_empty_frame_is_grey_and_a_missing_photo_keeps_the_placeholder() {
    let Some(mut gpu) = gpu() else { return };
    let mut page = Page::new(Size::new(4.0, 2.0));
    page.background = Paper::Solid(Rgba { r: 30, g: 60, b: 90, a: 255 });
    let empty = Placement::new(0.25, 0.25, 1.5, 1.5).rotated(45.0);
    page.add(ItemKind::Photo { source: String::new() }, empty);
    let missing = Placement::new(2.25, 0.25, 1.5, 1.5);
    page.add(ItemKind::Photo { source: r"AutoPlay\Images\gone.jpg".into() }, missing);
    let ppi = 50.0;
    let out = render_page(&mut gpu, &page, &mut Images::new(), ppi).unwrap();
    save(&out, "empty-frame");
    let px = |(x, y): (u32, u32)| {
        let p = out.get_pixel(x, y).0;
        [p[0], p[1], p[2]]
    };
    let grey = [EMPTY_FRAME[0], EMPTY_FRAME[1], EMPTY_FRAME[2]];
    let warm = [PLACEHOLDER[0], PLACEHOLDER[1], PLACEHOLDER[2]];
    // Near a turned corner of the empty frame, and in its middle.
    for (fx, fy) in [(0.1, 0.1), (0.9, 0.85), (0.5, 0.3)] {
        let at = on_page(&empty, fx, fy, ppi);
        assert!(max_diff(px(at), grey) <= 2, "empty frame at {at:?}: {:?}", px(at));
    }
    let at = on_page(&missing, 0.5, 0.2, ppi);
    assert!(max_diff(px(at), warm) <= 2, "missing photo at {at:?}: {:?}", px(at));
}

/// The crafty template from the original (in the git-ignored `context/`, skipped where it is
/// missing): inside each empty frame, our page has the colour of the original's page image.
#[test]
fn the_crafty_templates_empty_frames_match_the_originals_page_image() {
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
    let ppi = f64::from(original.width()) / page.size.width;
    let out = render_page(&mut gpu, page, &mut images, ppi).unwrap();
    save(&out, "crafty-frames");
    let frames: Vec<&Placement> = page
        .items()
        .iter()
        .filter(|it| matches!(&it.kind, ItemKind::Photo { source } if source.is_empty()))
        .map(|it| &it.placement)
        .collect();
    assert_eq!(frames.len(), 2, "crafty page 1 has two empty photo frames");
    for p in frames {
        // Above the prompt, well inside the frame's edges (the page image is a small JPEG).
        for (fx, fy) in [(0.5, 0.25), (0.3, 0.5), (0.5, 0.75)] {
            let (x, y) = on_page(p, fx, fy, ppi);
            let theirs = original.get_pixel(x, y).0;
            let o = out.get_pixel(x, y).0;
            let ours = [o[0], o[1], o[2]];
            eprintln!("frame at ({x}, {y}): ours {ours:?}, original {theirs:?}");
            assert!(max_diff(ours, theirs) <= 6, "({x}, {y}): ours {ours:?}, original {theirs:?}");
        }
    }
}
