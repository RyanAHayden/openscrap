//! The photo shapes openscrap comes with (`assets/Gallery/Images/Shapes`): each loads as the
//! gallery reads it, keeps part of a picture and cuts part away, cuts a picture on a page, and is
//! what `src/builtin_content/shapes.rs` draws.
//!
//! To draw the files again after a change there:
//! `cargo test --test builtin_shapes -- --ignored write_the_shapes`

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use image::{ColorType, GrayImage, Rgba as Px, RgbaImage};
use openscrap::gallery::ContentKind;
use openscrap::gallery::{GalleryCategory, PictureFormat, open_picture, scan_gallery};
use openscrap::model::{ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, Size};
use openscrap::page_render::{Gpu, Images, render_page};

/// The generator is a tool for this repo, so it is built here and not into the app.
#[path = "../src/builtin_content/shapes.rs"]
mod shapes;

use shapes::{ICON_SIDE, LONG_SIDE, SETS};

fn images() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Gallery/Images")
}

fn category() -> GalleryCategory {
    let gallery = scan_gallery(&images()).unwrap();
    gallery.category(ContentKind::Shapes).expect("a Shapes category").clone()
}

/// The share of a picture that a mask keeps.
fn kept(mask: &GrayImage) -> f64 {
    let sum: u64 = mask.pixels().map(|p| u64::from(p[0])).sum();
    sum as f64 / 255.0 / f64::from(mask.width() * mask.height())
}

#[test]
fn the_gallery_lists_every_shape_in_its_set() {
    let category = category();
    assert!(category.picture_count() >= 40, "only {}", category.picture_count());
    assert!(category.pictures.is_empty(), "every shape is in a set");
    let names: Vec<_> = category.sets.iter().map(|set| set.name.as_str()).collect();
    assert_eq!(names, ["Basic", "Faded", "Fancy", "Frames", "Objects"]);
    let mut seen = BTreeSet::new();
    for set in &category.sets {
        let drawn = SETS.iter().find(|one| one.name == set.name).unwrap();
        let drawn: BTreeSet<_> = drawn.shapes.iter().map(|shape| shape.name).collect();
        let files: BTreeSet<_> = set.pictures.iter().map(|picture| picture.name.as_str()).collect();
        assert_eq!(files, drawn, "{}", set.name);
        // A scrapbook keeps the shapes it uses in one folder.
        for name in files {
            assert!(seen.insert(name.to_lowercase()), "two shapes are named {name}");
        }
    }
}

#[test]
fn every_set_has_an_icon() {
    for set in category().sets {
        let icon = set.icon.unwrap_or_else(|| panic!("{} has no icon", set.name));
        let icon = open_picture(&icon).unwrap().to_rgb8();
        assert_eq!(icon.dimensions(), (ICON_SIDE, ICON_SIDE), "{}", set.name);
        let colours: BTreeSet<_> = icon.pixels().map(|p| p.0).collect();
        assert!(colours.len() > 50, "the icon of {} is empty", set.name);
    }
}

#[test]
fn every_shape_is_a_crisp_mask() {
    let sets = category().sets;
    for (set, picture) in sets.iter().flat_map(|set| set.pictures.iter().map(move |p| (set, p))) {
        let name = &picture.name;
        assert_eq!(picture.format, PictureFormat::Png, "{name}");
        let mask = picture.load().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(mask.color(), ColorType::L8, "{name} is not a plain grey picture");
        let mask = mask.to_luma8();
        let (w, h) = mask.dimensions();
        assert_eq!(w.max(h), LONG_SIDE, "{name} is {w} x {h}");
        assert!(w.min(h) >= LONG_SIDE / 4, "{name} is {w} x {h}");

        let share = kept(&mask);
        assert!((0.3..0.99).contains(&share), "{name} keeps {share:.2} of the picture");
        assert!(mask.pixels().any(|p| p[0] == 255), "{name} shows nothing in full");
        let edge = mask
            .enumerate_pixels()
            .filter(|(x, y, _)| *x == 0 || *y == 0 || *x == w - 1 || *y == h - 1);
        for (x, y, pixel) in edge {
            assert_eq!(pixel[0], 0, "{name} runs off its edge at ({x}, {y})");
        }
        // Only an outline is grey, but for the soft shapes and the fibres of torn paper.
        if set.name != "Faded" && !name.starts_with("Soft ") && !name.starts_with("Torn ") {
            let grey = mask.pixels().filter(|p| !matches!(p[0], 0 | 255)).count();
            let grey = grey as f64 / f64::from(w * h);
            assert!(grey < 0.03, "{name} is blurred: {grey:.3} of it is grey");
        }
    }
}

/// The sides where a smooth fade of the Faded set reaches black, as `[left, right, top, bottom]`
/// looked at from the middle. `None` for the rough ones. The corners are looked at aslant.
fn fading_sides(name: &str) -> Option<[bool; 4]> {
    Some(match name {
        "Fade Misty" | "Fade Brushed" | "Fade Speckled" => return None,
        "Fade Left" => [true, false, false, false],
        "Fade Right" => [false, true, false, false],
        "Fade Top" => [false, false, true, false],
        "Fade Bottom" => [false, false, false, true],
        "Fade Sides" => [true, true, false, false],
        "Fade Top And Bottom" => [false, false, true, true],
        _ if name.starts_with("Fade Corner ") => [false; 4],
        _ => [true; 4],
    })
}

/// A smooth fade shows no bands: from white to black it takes many steps, and each is small.
#[test]
fn every_smooth_fade_goes_from_white_to_black_in_many_small_steps() {
    const BORDER: u32 = 4;
    let category = category();
    let set = category.sets.iter().find(|set| set.name == "Faded").expect("the Faded set");
    assert!(set.pictures.len() >= 16, "only {}", set.pictures.len());
    let mut smooth = 0;
    for picture in &set.pictures {
        let name = picture.name.as_str();
        let Some(sides) = fading_sides(name) else { continue };
        smooth += 1;
        let mask = picture.load().unwrap().to_luma8();
        let (w, h) = mask.dimensions();
        let (right, bottom) = (w - 1 - BORDER, h - 1 - BORDER);

        // No two pixels side by side differ much, anywhere inside the black border.
        for (x, y, here) in mask.enumerate_pixels() {
            if x < BORDER || y < BORDER || x > right || y > bottom {
                continue;
            }
            for (x2, y2) in [(x + 1, y), (x, y + 1)] {
                if x2 <= right && y2 <= bottom {
                    let step = here[0].abs_diff(mask.get_pixel(x2, y2)[0]);
                    assert!(step <= 5, "{name} jumps by {step} at ({x}, {y})");
                }
            }
        }

        // From the whitest place out to each side: down to black, or white all the way.
        let middle = (w / 2, h / 2);
        let ends = [(BORDER, h / 2), (right, h / 2), (w / 2, BORDER), (w / 2, bottom)];
        let mut lines: Vec<_> = ends.into_iter().zip(sides).map(|(e, f)| (middle, e, f)).collect();
        if let Some(corner) = name.strip_prefix("Fade Corner ") {
            let corners = [(BORDER, BORDER), (right, BORDER), (BORDER, bottom), (right, bottom)];
            let names = ["Top Left", "Top Right", "Bottom Left", "Bottom Right"];
            assert!(names.contains(&corner), "{name}");
            lines.clear();
            for (i, (at, one)) in corners.into_iter().zip(names).enumerate() {
                // Each corner is looked at from the one across from it.
                let from = corners[3 - i];
                if one == corner {
                    lines.push((from, at, true));
                }
                assert_eq!(mask.get_pixel(at.0, at.1)[0] < 5, one == corner, "{name}: {one}");
            }
        }
        for (from, to, fades) in lines {
            let count = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1));
            let along = |a: u32, b: u32, i: u32| {
                let (a, b) = (f64::from(a), f64::from(b));
                (a + (b - a) * f64::from(i) / f64::from(count)).round() as u32
            };
            let greys: Vec<u8> = (0..=count)
                .map(|i| mask.get_pixel(along(from.0, to.0, i), along(from.1, to.1, i))[0])
                .collect();
            let (first, last) = (greys[0], greys[greys.len() - 1]);
            if !fades {
                assert!(greys.iter().all(|&g| g == 255), "{name} fades toward {to:?}");
                continue;
            }
            assert!(first >= 254 && last <= 2, "{name}: {first} to {last} toward {to:?}");
            assert!(greys.is_sorted_by(|a, b| a >= b), "{name} gets lighter toward {to:?}");
            let steps = greys.iter().collect::<BTreeSet<_>>().len();
            assert!(steps >= 90, "{name} has only {steps} greys toward {to:?}");
        }
    }
    assert!(smooth >= 16, "only {smooth} smooth fades");
}

#[test]
fn the_files_are_what_the_generator_draws() {
    for set in &SETS {
        let folder = images().join("Shapes").join(set.name);
        std::thread::scope(|scope| {
            for shape in set.shapes {
                let file = folder.join(format!("{}.png", shape.name));
                scope.spawn(move || {
                    let there = open_picture(&file).unwrap().to_luma8();
                    let drawn = shape.render();
                    assert_eq!(there.dimensions(), drawn.dimensions(), "{}", shape.name);
                    // Sines and cosines may end differently on another system.
                    let far = there.pixels().zip(drawn.pixels()).map(|(a, b)| a[0].abs_diff(b[0]));
                    assert!(far.max() <= Some(2), "{} is out of date", shape.name);
                });
            }
        });
        let there = open_picture(&folder.join("_sbmax.jpg")).unwrap().to_rgb8();
        // JPEG changes the colours a little.
        let far: u64 = there
            .as_raw()
            .iter()
            .zip(set.render_icon().as_raw())
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum();
        let far = far as f64 / there.as_raw().len() as f64;
        assert!(far < 4.0, "the icon of {} is out of date ({far:.1})", set.name);
    }
}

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

/// Each shape cuts a red photo on a blue page: red where the mask is white, blue where black.
#[test]
fn every_shape_cuts_a_photo_on_the_page() {
    let Some(mut gpu) = gpu() else { return };
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("builtin-shapes");
    fs::create_dir_all(&dir).unwrap();
    let photo = dir.join("red.png");
    RgbaImage::from_pixel(30, 20, Px([255, 0, 0, 255])).save(&photo).unwrap();
    for picture in category().sets.iter().flat_map(|set| &set.pictures) {
        let name = &picture.name;
        let mut page = Page::new(Size::new(3.0, 2.0));
        page.background = Paper::Solid(Rgba { r: 0, g: 0, b: 255, a: 255 });
        let id = page.add(
            ItemKind::Photo { source: photo.to_string_lossy().into_owned() },
            Placement::new(0.0, 0.0, 3.0, 2.0),
        );
        let source = picture.path.to_string_lossy().into_owned();
        let shape = Some(Mask { source, invert: false });
        page.set_look(id, PictureLook { shape, ..PictureLook::default() }).unwrap();
        let out = render_page(&mut gpu, &page, &mut Images::new(), 100.0).unwrap();
        out.save(dir.join(format!("{name}.png"))).unwrap();

        let red: u64 = out.pixels().map(|p| u64::from(p[0])).sum();
        let red = red as f64 / 255.0 / f64::from(out.width() * out.height());
        let share = kept(&picture.load().unwrap().to_luma8());
        assert!((red - share).abs() < 0.02, "{name}: {red:.3} is shown, not {share:.3}");
        assert_eq!(out.get_pixel(0, 0).0, [0, 0, 255, 255], "{name}: the corner is cut away");
    }
}

#[test]
#[ignore = "writes the files in assets/Gallery/Images/Shapes"]
fn write_the_shapes() {
    shapes::write_all(&images().join("Shapes")).unwrap();
}
