//! A scrapbook's thumbnail: the small picture of its first page that is kept beside its project
//! file in `thumbnail.dat`, as the original writes and shows it.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use image::{ImageReader, Limits, Rgb, RgbImage, RgbaImage};

use super::save::replace_file;
use crate::editor::Editor;

/// A thumbnail's width and height in pixels.
pub const SIDE: u32 = 136;

/// The page is drawn this many times bigger first, so that thin lines and letters stay smooth.
const FINER: u32 = 4;

/// The thumbnail's file for this project file.
fn beside(project: &Path) -> PathBuf {
    project.with_file_name("thumbnail.dat")
}

/// Whether another project file is in the same folder: the one thumbnail there could be either's.
fn shared(project: &Path) -> bool {
    let entries = project.parent().and_then(|folder| std::fs::read_dir(folder).ok());
    entries.into_iter().flatten().flatten().map(|entry| entry.path()).any(|path| {
        path.extension().is_some_and(|end| end.eq_ignore_ascii_case("sbm"))
            && path.file_name() != project.file_name()
    })
}

/// The thumbnail kept beside this project file, [`SIDE`] pixels at most each way; `None` when
/// there is none that can be read, or it may be another scrapbook's.
pub fn read(project: &Path) -> Option<RgbaImage> {
    if shared(project) {
        return None;
    }
    from_bytes(&std::fs::read(beside(project)).ok()?)
}

/// The thumbnail in these bytes, a JPEG or PNG, [`SIDE`] pixels at most each way.
pub fn from_bytes(bytes: &[u8]) -> Option<RgbaImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    let picture = reader.decode().ok()?;
    let fits = picture.width() <= SIDE && picture.height() <= SIDE;
    Some(if fits { picture } else { picture.thumbnail(SIDE, SIDE) }.into_rgba8())
}

/// Draw the editor's first page and keep it as the thumbnail beside this project file. Without a
/// page renderer, or with another scrapbook in the folder, the thumbnail stays as it is.
pub fn write(editor: &mut Editor, project: &Path) -> Result<(), String> {
    if shared(project) {
        return Ok(());
    }
    if !editor.on_gpu() {
        return Ok(());
    }
    let bytes = of_page(editor, 0)?;
    let file = beside(project);
    replace_file(&file, &bytes).map_err(|e| format!("{}: {e}", file.display()))
}

/// The thumbnail of this page of the editor's, as its file has it. Without a page renderer it is
/// plain white.
pub(super) fn of_page(editor: &mut Editor, page: usize) -> Result<Vec<u8>, String> {
    match editor.page_picture(page, SIDE * FINER) {
        Some(page) => jpeg(&page?),
        None => jpeg(&RgbaImage::from_pixel(SIDE, SIDE, image::Rgba([255; 4]))),
    }
}

/// A page's picture as a thumbnail's file: in the middle of a white square.
fn jpeg(page: &RgbaImage) -> Result<Vec<u8>, String> {
    let scale = f64::from(SIDE) / f64::from(page.width().max(page.height()));
    let side = |pixels: u32| ((f64::from(pixels) * scale).round() as u32).clamp(1, SIDE);
    let (width, height) = (side(page.width()), side(page.height()));
    let small = imageops::resize(page, width, height, FilterType::Triangle);
    let mut square = RgbImage::from_pixel(SIDE, SIDE, Rgb([255; 3]));
    let small = image::DynamicImage::ImageRgba8(small).into_rgb8();
    let (left, top) = ((SIDE - width) / 2, (SIDE - height) / 2);
    imageops::replace(&mut square, &small, left.into(), top.into());
    let mut bytes = Cursor::new(Vec::new());
    let encoder = JpegEncoder::new_with_quality(&mut bytes, 90);
    square.write_with_encoder(encoder).map_err(|e| e.to_string())?;
    Ok(bytes.into_inner())
}
