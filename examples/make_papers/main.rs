//! Makes the backgrounds and paper scraps openscrap comes with, and each set's icon.
//!
//! `cargo run --release --example make_papers [-- <assets folder>]` writes them all again into
//! `assets/Gallery/Images`. Every picture is worked out from numbers in this program: no picture,
//! font or other file is read. See `assets/LICENSES.md`.

mod backgrounds;
mod canvas;
mod scraps;
mod textures;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::{JpegEncoder, PixelDensity};
use image::imageops::{self, FilterType};
use image::{Rgb, RgbImage};

/// A set icon's width and height.
const ICON: u32 = 100;

fn main() -> Result<(), Box<dyn Error>> {
    let assets = std::env::args_os()
        .nth(1)
        .map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"), PathBuf::from);
    let images = assets.join("Gallery").join("Images");
    // A scrap's icon shows a part of it at half size, so its texture can be seen; a background's
    // shows all of it.
    for (category, sets, shown, quality) in [
        ("Backgrounds", backgrounds::sets(), backgrounds::SIZE as u32, 85),
        ("Paper Scraps", scraps::sets(), ICON * 2, 88),
    ] {
        for (set, sheets) in sets {
            let folder = images.join(category).join(set);
            fs::create_dir_all(&folder)?;
            let mut small = Vec::new();
            for (name, sheet) in sheets {
                let picture = sheet.picture();
                save(&folder.join(format!("{name}.jpg")), &picture, quality)?;
                let part = imageops::crop_imm(&picture, 0, 0, shown, shown).to_image();
                small.push(imageops::resize(&part, ICON, ICON, FilterType::Triangle));
            }
            save(&folder.join(openscrap::gallery::FOLDER_ICON), &icon(&small), 90)?;
            println!("{category}/{set}: {}", small.len());
        }
    }
    Ok(())
}

/// A set's icon: a slanted band of each of its pictures, side by side.
fn icon(pictures: &[RgbImage]) -> RgbImage {
    RgbImage::from_fn(ICON, ICON, |x, y| {
        let across = (x as f32 + (y as f32 - 50.0) * 0.3) / ICON as f32 * pictures.len() as f32;
        let band = (across.max(0.0) as usize).min(pictures.len() - 1);
        let edge = (across - across.round()).abs() * ICON as f32 / pictures.len() as f32;
        let between = across.round() >= 1.0 && (across.round() as usize) < pictures.len();
        if between && edge < 1.0 { Rgb([255; 3]) } else { *pictures[band].get_pixel(x, y) }
    })
}

fn save(path: &Path, picture: &RgbImage, quality: u8) -> Result<(), Box<dyn Error>> {
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, quality);
    encoder.set_pixel_density(PixelDensity::dpi(200));
    encoder.encode_image(picture)?;
    fs::write(path, bytes)?;
    Ok(())
}
