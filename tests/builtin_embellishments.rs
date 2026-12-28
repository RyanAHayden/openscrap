//! The embellishments openscrap comes with (`assets/Gallery/Images/Embellishments`), read as the gallery reads them.

use std::path::{Path, PathBuf};

use image::ColorType;
use openscrap::gallery::ContentKind;
use openscrap::gallery::{GalleryCategory, PictureFormat, scan_gallery};

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

fn embellishments() -> GalleryCategory {
    let gallery = scan_gallery(&assets().join("Gallery").join("Images")).unwrap();
    gallery.category(ContentKind::Embellishments).expect("an Embellishments category").clone()
}

#[test]
fn there_are_at_least_thirty_in_three_or_four_sets() {
    let category = embellishments();
    assert!(category.picture_count() >= 30, "only {}", category.picture_count());
    assert!((3..=4).contains(&category.sets.len()), "{} sets", category.sets.len());
    assert!(category.pictures.is_empty(), "every picture is in a set");
    for set in &category.sets {
        assert!(set.pictures.len() >= 5, "{} has only {}", set.name, set.pictures.len());
        assert!(set.sets.is_empty(), "{} has folders in it", set.name);
    }
}

#[test]
fn every_picture_is_a_png_with_a_clear_background() {
    for picture in embellishments().sets.iter().flat_map(|set| &set.pictures) {
        let name = &picture.name;
        assert_eq!(picture.format, PictureFormat::Png, "{name}");
        let image = picture.load().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(image.color(), ColorType::Rgba8, "{name} has no alpha channel");

        let image = image.to_rgba8();
        let (w, h) = image.dimensions();
        // One picture pixel is one page pixel: big enough to see, and no bigger than a 12 inch page.
        assert!(w.max(h) >= 100 && w.max(h) <= 2400, "{name} is {w} x {h}");
        let edge = image
            .enumerate_pixels()
            .filter(|(x, y, _)| *x == 0 || *y == 0 || *x == w - 1 || *y == h - 1);
        for (x, y, pixel) in edge {
            assert_eq!(pixel[3], 0, "{name} is not clear at its edge ({x}, {y})");
        }
        assert!(image.pixels().any(|p| p[3] > 100), "{name} is empty");
    }
}

#[test]
fn a_photo_shows_through_every_frame() {
    let category = embellishments();
    let frames: Vec<_> = category
        .sets
        .iter()
        .flat_map(|set| &set.pictures)
        .filter(|picture| picture.name.starts_with("Frame "))
        .collect();
    assert!(!frames.is_empty());
    for frame in frames {
        let image = frame.load().unwrap().to_rgba8();
        let middle = image.get_pixel(image.width() / 2, image.height() / 2);
        assert_eq!(middle[3], 0, "{} is filled in", frame.name);
    }
}

#[test]
fn every_set_has_a_100_pixel_jpeg_icon() {
    for set in embellishments().sets {
        let icon = set.icon.unwrap_or_else(|| panic!("{} has no icon", set.name));
        let reader = image::ImageReader::open(&icon).unwrap().with_guessed_format().unwrap();
        assert_eq!(reader.format(), Some(image::ImageFormat::Jpeg), "{}", set.name);
        let image = reader.decode().unwrap();
        assert_eq!((image.width(), image.height()), (100, 100), "{}", set.name);
    }
}

#[test]
fn every_picture_is_in_the_licence_notes() {
    let notes = std::fs::read_to_string(assets().join("LICENSES-embellishments.md")).unwrap();
    for set in embellishments().sets {
        assert!(notes.contains(&set.name), "the set {} is not listed", set.name);
        for picture in &set.pictures {
            assert!(notes.contains(&picture.name), "{} is not listed", picture.name);
        }
    }
}
