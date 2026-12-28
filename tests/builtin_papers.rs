//! The backgrounds and paper scraps openscrap comes with, in `assets/`.

use std::path::Path;

use image::RgbImage;
use openscrap::gallery::{Gallery, GalleryCategory, open_picture, scan_gallery};
use openscrap::install::ContentKind;

fn assets() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))
}

fn gallery() -> Gallery {
    scan_gallery(&assets().join("Gallery/Images")).unwrap()
}

/// Every set has a 100 x 100 icon and pictures, and none sits outside a set.
fn check_sets(category: &GalleryCategory) {
    assert!(category.pictures.is_empty());
    for set in &category.sets {
        assert!(!set.pictures.is_empty(), "{} is empty", set.name);
        assert!(set.sets.is_empty(), "{} has sets inside", set.name);
        let icon = set.icon.as_ref().unwrap_or_else(|| panic!("{} has no icon", set.name));
        let icon = open_picture(icon).unwrap();
        assert_eq!((icon.width(), icon.height()), (100, 100), "{} icon", set.name);
    }
}

/// Decodes every picture of a category, several at once, and hands each to `check`.
fn each_picture(category: &GalleryCategory, check: impl Fn(&str, RgbImage) + Sync) {
    let pictures: Vec<_> = category.sets.iter().flat_map(|s| &s.pictures).collect();
    std::thread::scope(|scope| {
        for part in pictures.chunks(pictures.len().div_ceil(8)) {
            let check = &check;
            scope.spawn(move || {
                for picture in part {
                    let decoded = picture.load().unwrap_or_else(|e| panic!("{e}"));
                    check(&picture.name, decoded.to_rgb8());
                }
            });
        }
    });
}

#[test]
fn backgrounds_fill_a_page() {
    let gallery = gallery();
    let backgrounds = gallery.category(ContentKind::Backgrounds).unwrap();
    for set in ["Soft Pastels", "Linen & Kraft", "Watercolor Washes", "Botanical & Seasonal"] {
        assert!(backgrounds.set(set).is_some(), "no {set}");
    }
    assert!(backgrounds.picture_count() >= 15);
    check_sets(backgrounds);
    // A 12 inch page at 200 dots an inch.
    each_picture(backgrounds, |name, picture| {
        assert_eq!(picture.dimensions(), (2400, 2400), "{name}");
        assert_not_blank(name, &picture);
    });
}

#[test]
fn paper_scraps_repeat_without_a_seam() {
    let gallery = gallery();
    let scraps = gallery.category(ContentKind::PaperScraps).unwrap();
    for set in [
        "Canvas",
        "Linen",
        "Kraft",
        "Construction Paper",
        "Woodgrain",
        "Cork",
        "Watercolor",
        "Stripes",
        "Gingham",
        "Polka Dots",
        "Plaid",
        "Confetti",
    ] {
        assert!(scraps.set(set).is_some(), "no {set}");
    }
    assert!(scraps.picture_count() >= 30);
    check_sets(scraps);
    each_picture(scraps, |name, picture| {
        assert_eq!(picture.dimensions(), (800, 800), "{name}");
        assert_not_blank(name, &picture);
        // Where the last column meets the first is no sharper than the sharpest step inside.
        let turned = image::imageops::rotate90(&picture);
        for sheet in [&picture, &turned] {
            let inside = (0..799).map(|x| column_step(sheet, x, x + 1)).fold(0.0, f64::max);
            let seam = column_step(sheet, 799, 0);
            assert!(seam <= inside * 1.25 + 1.0, "{name}: seam {seam:.1}, inside {inside:.1}");
        }
    });
}

#[test]
fn every_set_has_its_licence_written_down() {
    let text = std::fs::read_to_string(assets().join("LICENSES.md")).unwrap();
    let gallery = gallery();
    for kind in [ContentKind::Backgrounds, ContentKind::PaperScraps] {
        for set in &gallery.category(kind).unwrap().sets {
            for picture in &set.pictures {
                assert!(text.contains(&picture.name), "{} / {}", set.name, picture.name);
            }
            assert!(text.contains(&set.name), "{}", set.name);
        }
    }
}

/// The mean difference between two columns of pixels.
fn column_step(picture: &RgbImage, a: u32, b: u32) -> f64 {
    let sum: u32 = (0..picture.height())
        .map(|y| {
            let (a, b) = (picture.get_pixel(a, y), picture.get_pixel(b, y));
            (0..3).map(|i| u32::from(a[i].abs_diff(b[i]))).sum::<u32>()
        })
        .sum();
    f64::from(sum) / f64::from(picture.height() * 3)
}

fn assert_not_blank(name: &str, picture: &RgbImage) {
    let first = picture.get_pixel(0, 0);
    assert!(picture.pixels().any(|p| p != first), "{name} is one flat colour");
}
