//! A page whose own pictures are together too big for vello's atlas is drawn with all of them.

use image::{Rgba as Px, RgbaImage};
use openscrap::model::{
    Crop, ItemKind, Mask, Page, Paper, PictureLook, Placement, Resolution, Rgba, Size, TextFill,
    TextItem,
};
use openscrap::page_render::{Gpu, Images, MAX_SIDE, picture_from_rgba, render_page, scene};
use vello::low_level::vello_encoding::Patch;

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

/// The colour of the page itself, which no picture has.
const BARE: Rgba = Rgba { r: 255, g: 0, b: 255, a: 255 };

/// A picture as big as the page renderer keeps them, its four quarters in four colours, each
/// picture's own.
fn quarters(at: u8) -> RgbaImage {
    let half = MAX_SIDE / 2;
    RgbaImage::from_fn(MAX_SIDE, MAX_SIDE, |x, y| {
        Px([20 + at * 30, if x < half { 60 } else { 200 }, if y < half { 40 } else { 180 }, 255])
    })
}

/// These pictures, by the names `0`, `1` and so on.
fn images(pictures: impl IntoIterator<Item = RgbaImage>) -> Images {
    let mut images = Images::new();
    for (at, picture) in pictures.into_iter().enumerate() {
        images.picture_added(&at.to_string(), None, picture_from_rgba(picture));
    }
    images
}

/// A page of three by two inches with nothing on it.
fn bare_page() -> Page {
    let mut page = Page::new(Size::new(3.0, 2.0));
    page.background = Paper::Solid(BARE);
    page
}

/// The place of the `at`-th of six pictures on that page, each an inch wide and high.
fn place(at: usize) -> Placement {
    Placement::new((at % 3) as f64, (at / 3) as f64, 1.0, 1.0)
}

/// Which pictures the scene of a page has, by their data's id, and their sizes.
fn in_scene(page: &Page, images: &mut Images) -> Vec<(u64, u32)> {
    let scene = scene(page, images, 100.0);
    let picture = |patch: &Patch| match patch {
        Patch::Image { image, .. } => Some((image.data.id(), image.width)),
        _ => None,
    };
    scene.encoding().resources.patches.iter().filter_map(picture).collect()
}

#[test]
fn six_of_the_biggest_photos_on_one_page_are_all_drawn() {
    let Some(mut gpu) = gpu() else { return };
    let mut images = images((0..6).map(quarters));
    let mut page = bare_page();
    for at in 0..6 {
        page.add(ItemKind::Photo { source: at.to_string() }, place(at));
    }
    for turn in 0..2 {
        let drawn = render_page(&mut gpu, &page, &mut images, 100.0).unwrap();
        let mut wrong = Vec::new();
        for at in 0..6 {
            let (left, top) = (at % 3 * 100, at / 3 * 100);
            for (x, y) in [(25, 25), (75, 25), (25, 75), (75, 75)] {
                let is = drawn.get_pixel(left + x, top + y).0;
                let g = if x < 50 { 60 } else { 200 };
                let b = if y < 50 { 40 } else { 180 };
                let wanted = [20 + at as u8 * 30, g, b, 255];
                if is.iter().zip(wanted).any(|(is, wanted)| is.abs_diff(wanted) > 1) {
                    wrong.push(format!("photo {at} at {x},{y}: {is:?}, not {wanted:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "turn {turn}: {wrong:#?}");
    }
}

/// Copies are made once, not for each drawing; a page whose pictures fit keeps them as they are.
#[test]
fn scaled_down_copies_are_kept_and_made_only_when_needed() {
    let mut images = images((0..6).map(quarters));
    let mut page = bare_page();
    for at in 0..4 {
        page.add(ItemKind::Photo { source: at.to_string() }, place(at));
    }
    assert!(in_scene(&page, &mut images).iter().all(|(_, width)| *width == MAX_SIDE));
    for at in 4..6 {
        page.add(ItemKind::Photo { source: at.to_string() }, place(at));
    }
    let first = in_scene(&page, &mut images);
    assert_eq!(first.len(), 6);
    assert!(first.iter().all(|(_, width)| (2500..MAX_SIDE).contains(width)), "{first:?}");
    assert_eq!(in_scene(&page, &mut images), first);
}

/// Every way a page uses a picture lands in the same place from a scaled-down copy: each item on
/// the full page looks as it does alone on a page.
#[test]
fn a_scaled_down_picture_is_placed_as_the_whole_one() {
    let Some(mut gpu) = gpu() else { return };
    // A mask: a white disc on black. A paper with see-through quarters.
    let middle = f64::from(MAX_SIDE) / 2.0;
    let disc = RgbaImage::from_fn(MAX_SIDE, MAX_SIDE, |x, y| {
        let far = (f64::from(x) - middle).hypot(f64::from(y) - middle);
        if far < middle * 0.8 { Px([255; 4]) } else { Px([0, 0, 0, 255]) }
    });
    let mut paper = quarters(4);
    for (x, y, pixel) in paper.enumerate_pixels_mut() {
        if (x < MAX_SIDE / 2) == (y < MAX_SIDE / 2) {
            *pixel = Px([0; 4]);
        }
    }
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("page-render-gpu-full-page-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    disc.save(folder.join("disc.png")).unwrap();
    let mut images = images([quarters(0), quarters(1), quarters(2), quarters(3), paper]);
    images.add_root(folder);

    let mask = || Some(Mask { source: "disc.png".into(), invert: false });
    let photo = |at: usize| ItemKind::Photo { source: at.to_string() };
    let plain = PictureLook::default();
    let crop = Crop { x: 0.3, y: 0.1, width: 0.6, height: 0.7 };
    let mut shadowed = PictureLook { crop, ..plain.clone() };
    shadowed.shadow.enabled = true;
    // Letters filled with a picture, small enough to see its quarters in them.
    let mut text = TextItem::new("M", "", 44.0);
    text.style.bold = true;
    text.style.fill = TextFill::Image;
    text.style.fill_image = "3".into();
    text.style.fill_place = [0.02, 0.0, 0.0, 0.02, 0.0, 0.0];
    let items = [
        (photo(0), PictureLook { crop, flip_x: true, ..plain.clone() }),
        (photo(1), PictureLook { shape: mask(), ..plain.clone() }),
        (photo(2), PictureLook { eraser: mask(), crop, flip_y: true, ..plain.clone() }),
        (photo(3), shadowed),
        (ItemKind::Embellishment { source: "4".into() }, plain.clone()),
        (ItemKind::Paper { paper: Paper::Image("4".into()) }, plain.clone()),
        (ItemKind::Text(text), plain),
    ];
    let page_of = |which: std::ops::Range<usize>| {
        let mut page = bare_page();
        page.size = Size::new(3.0, 3.0);
        // A paper is repeated at its own size: small enough to see it repeat.
        page.resolution = Resolution::per_inch(f64::from(MAX_SIDE) / 0.4);
        for at in which {
            let (kind, look) = items[at].clone();
            let mut place = place(at);
            // Turned, and with its shadow, it stays in its own square inch.
            place = Placement::new(place.x + 0.2, place.y + 0.2, 0.6, 0.6);
            place.rotation = at as f64 * 5.0;
            let id = page.add(kind, place);
            page.set_look(id, look).unwrap();
        }
        page
    };
    let full = render_page(&mut gpu, &page_of(0..7), &mut images, 100.0).unwrap();
    for at in 0..7 {
        let alone = render_page(&mut gpu, &page_of(at..at + 1), &mut images, 100.0).unwrap();
        let (left, top) = (at as u32 % 3 * 100, at as u32 / 3 * 100);
        let (mut off, mut shown) = (0, 0);
        for (x, y) in (0..100).flat_map(|y| (0..100).map(move |x| (left + x, top + y))) {
            let (a, b) = (full.get_pixel(x, y).0, alone.get_pixel(x, y).0);
            shown += u32::from(b != [BARE.r, BARE.g, BARE.b, 255]);
            off += u32::from(a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > 3));
        }
        assert!(shown > 400, "item {at} is hardly there alone: {shown} pixels");
        // Where two colours meet, a few pixels may take the other one.
        assert!(off <= 60, "item {at}: {off} of 10000 pixels differ");
    }
}
