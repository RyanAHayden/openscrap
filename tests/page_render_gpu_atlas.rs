//! Pages drawn in a row by one page renderer keep all their pictures: each looks as it does from a
//! renderer that drew nothing before.

use std::path::Path;
use std::sync::Arc;

use openscrap::app::new_scrapbook;
use openscrap::app::preferences::BlankPage;
use openscrap::page_render::{Gpu, Images, render_page};
use openscrap::project::Document;
use openscrap::project_model::ProjectPages;
use openscrap::template;
use vello::Scene;
use vello::kurbo::Affine;
use vello::peniko::{Blob, ImageAlphaType, ImageData, ImageFormat};

/// A GPU for vello, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make
/// that a failure instead of a skip.
fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(gpu) => Some(gpu),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

/// How far apart two drawings are: the largest difference of a colour channel, 0 to 255.
fn apart(a: &image::RgbaImage, b: &image::RgbaImage) -> u8 {
    assert_eq!(a.dimensions(), b.dimensions());
    a.as_raw().iter().zip(b.as_raw()).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0)
}

#[test]
fn the_built_in_themes_pages_keep_their_pictures_when_drawn_in_a_row() {
    let Some(mut one) = gpu() else { return };
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("page-render-gpu-atlas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).unwrap();
    let mut drawn = 0;
    let mut wrong = Vec::new();
    for theme in template::themes(&assets.join("Templates")) {
        // Each scrapbook that is opened reads its pictures anew.
        let mut images = Images::new();
        images.add_root(assets.clone());
        let blank = BlankPage::default();
        let folder = scratch.join(&theme.name);
        let project = new_scrapbook::make(Some(&theme.file), &folder, &blank, |_| Ok(())).unwrap();
        images.add_project(project.parent().unwrap());
        let document = Document::read(&project).unwrap();
        for (at, page) in ProjectPages::load(&document).pages.iter().enumerate() {
            assert_eq!(images.missing(&page.page), [""; 0], "{} page {}", theme.name, at + 1);
            let in_a_row = render_page(&mut one, &page.page, &mut images, 40.0).unwrap();
            let mut fresh = gpu().unwrap();
            let alone = render_page(&mut fresh, &page.page, &mut images, 40.0).unwrap();
            drawn += 1;
            let apart = apart(&in_a_row, &alone);
            // A picture elsewhere in the atlas is rounded differently here and there.
            if apart > 1 {
                wrong.push(format!("{} page {}: {apart} apart", theme.name, at + 1));
            }
        }
    }
    assert!(drawn >= 9, "only {drawn} pages drawn");
    assert!(wrong.is_empty(), "{} of {drawn} pages lost pictures: {wrong:#?}", wrong.len());
}

/// A picture of one colour, `side` pixels wide and high.
fn picture(side: u32, colour: [u8; 4]) -> ImageData {
    let pixels = colour.repeat((side * side) as usize);
    ImageData {
        data: Blob::new(Arc::new(pixels)),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width: side,
        height: side,
    }
}

/// Draw these pictures side by side, each 20 pixels wide, and say which of them are there.
fn shown(gpu: &mut Gpu, pictures: &[&ImageData]) -> Vec<bool> {
    let mut scene = Scene::new();
    for (at, picture) in pictures.iter().enumerate() {
        let place = Affine::translate((at as f64 * 20.0, 0.0))
            * Affine::scale(20.0 / f64::from(picture.width));
        scene.draw_image(*picture, place);
    }
    let texture = gpu.texture(pictures.len() as u32 * 20, 20);
    gpu.render(&scene, &texture).unwrap();
    let drawn = gpu.read_back(&texture).unwrap();
    (0..pictures.len() as u32).map(|at| drawn.get_pixel(at * 20 + 10, 10).0[0] < 128).collect()
}

/// Only one picture of 5000 x 5000 fits in vello's atlas at a time.
#[test]
fn a_big_picture_takes_the_place_of_the_one_drawn_before() {
    let Some(mut gpu) = gpu() else { return };
    let (a, b) = (picture(5000, [0, 0, 0, 255]), picture(5000, [0, 80, 0, 255]));
    let small = picture(64, [0, 0, 80, 255]);
    for turn in 0..3 {
        assert_eq!(shown(&mut gpu, &[&small, &a]), [true, true], "first, turn {turn}");
        assert_eq!(shown(&mut gpu, &[&small, &b]), [true, true], "second, turn {turn}");
        assert_eq!(shown(&mut gpu, &[&small]), [true], "small one alone, turn {turn}");
    }
}

/// Pictures too big for one drawing together: the ones that fit are drawn, and the next drawing is
/// whole again.
#[test]
fn a_drawing_too_big_for_the_atlas_does_not_spoil_the_next() {
    let Some(mut gpu) = gpu() else { return };
    let (a, b) = (picture(5000, [0, 0, 0, 255]), picture(5000, [0, 80, 0, 255]));
    assert_eq!(shown(&mut gpu, &[&a, &b]), [true, false]);
    assert_eq!(shown(&mut gpu, &[&a, &b]), [true, false]);
    assert_eq!(shown(&mut gpu, &[&b]), [true]);
}

/// Pictures of all sizes come and go, some of them again: none is ever left out, as each drawing
/// alone fits.
#[test]
fn drawings_of_many_sizes_in_a_row_are_whole() {
    let Some(mut gpu) = gpu() else { return };
    let mut seed = 7u32;
    let mut random = |below: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) % below
    };
    let pictures: Vec<_> = (0..14).map(|_| picture(500 + random(3500), [0, 0, 0, 255])).collect();
    for turn in 0..40 {
        let drawn: Vec<_> = (0..1 + random(3)).map(|_| &pictures[random(14) as usize]).collect();
        let whole = vec![true; drawn.len()];
        assert_eq!(shown(&mut gpu, &drawn), whole, "turn {turn}");
    }
}
