//! Pages and objects as picture files: JPG, PNG and TIF.
//!
//! A page is drawn at its full size, a square part at a time (a whole one can be bigger than a
//! texture may be), then made smaller when a smaller picture is asked for. What is decided here is
//! in `research/publishing-images.md`.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::tiff::TiffEncoder;
use image::imageops::{self, FilterType};
use image::{DynamicImage, RgbImage, RgbaImage};
use vello::Scene;
use vello::kurbo::Affine;
use vello::peniko::Color;

use super::{Part, Progress, PublishError};
use crate::app::save::replace_file;
use crate::model::{Item, ItemId, ItemKind, Page, Paper, Rgba};
use crate::page_render::{self, Gpu, Images};

/// The longest side of a picture that can be asked for, in pixels: that of the largest page.
pub const MOST_PIXELS: u32 = 30_000;

/// The sides of the parts a page is drawn in, in pixels.
const PART: u32 = 2048;

/// How much of the work on one picture its drawing is; the rest is making the file.
const DRAWING: f32 = 0.7;

/// The kinds of picture file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageType {
    Jpg,
    Png,
    Tif,
}

impl ImageType {
    /// All of them, with their names, in the window's order.
    pub const ALL: [(ImageType, &'static str); 3] =
        [(ImageType::Jpg, "JPG"), (ImageType::Png, "PNG"), (ImageType::Tif, "TIF")];

    /// The ending of its files, without the dot.
    pub fn ending(self) -> &'static str {
        match self {
            ImageType::Jpg => "jpg",
            ImageType::Png => "png",
            ImageType::Tif => "tif",
        }
    }

    /// The kind this file name ends as, if it is one of these.
    pub fn of(file: &Path) -> Option<ImageType> {
        match file.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => Some(ImageType::Jpg),
            "png" => Some(ImageType::Png),
            "tif" | "tiff" => Some(ImageType::Tif),
            _ => None,
        }
    }
}

/// The size of a page's picture: the page as large as fits in this width and height, in its own
/// shape. A side of 0 is as long as the other one makes it; with both 0 the page keeps its size.
pub fn size_within(page: (u32, u32), room: (u32, u32)) -> (u32, u32) {
    let scale = |room: u32, page: u32| match room {
        0 => f64::INFINITY,
        room => f64::from(room) / f64::from(page.max(1)),
    };
    let by = scale(room.0, page.0).min(scale(room.1, page.1));
    if by.is_infinite() {
        return page;
    }
    let side = |pixels: u32| ((f64::from(pixels) * by).round() as u32).clamp(1, MOST_PIXELS);
    (side(page.0), side(page.1))
}

/// A page's own size in pixels.
pub fn full_size(page: &Page) -> (u32, u32) {
    page_render::pixel_size(page, page.dpi())
}

const CLEAR: Rgba = Rgba { r: 0, g: 0, b: 0, a: 0 };

/// The page as others see it. A photo frame with no photo yet only asks for one: that is for the
/// person making the page.
pub(crate) fn without_empty_frames(page: &Page) -> Page {
    let mut shown = page.clone();
    let empty =
        |item: &&Item| matches!(&item.kind, ItemKind::Photo { source } if source.is_empty());
    for id in page.items().iter().filter(empty).map(|item| item.id) {
        let _ = shown.remove(id);
    }
    shown
}

/// Draw a page as a picture of this size. `transparent`: without its background.
pub fn page_image(
    gpu: &mut Gpu,
    page: &Page,
    images: &mut Images,
    size: (u32, u32),
    transparent: bool,
    part: Part,
) -> Result<DynamicImage, PublishError> {
    let mut shown = without_empty_frames(page);
    if transparent {
        shown.background = Paper::Solid(CLEAR);
    }
    let page = &shown;
    // At its full size at least: made smaller afterwards, thin lines and small pictures stay smooth.
    let own = full_size(page);
    let larger = f64::from(size.0) / f64::from(own.0);
    let larger = larger.max(f64::from(size.1) / f64::from(own.1)).max(1.0);
    let pixels_per_inch = page.dpi() * larger;
    let drawn_size = page_render::pixel_size(page, pixels_per_inch);
    part.at(0.0)?;
    let scene = page_render::scene(page, images, pixels_per_inch);
    let drawn = draw(gpu, &scene, drawn_size, transparent, part)?;
    Ok(if drawn_size == size { drawn } else { resized(drawn, size) })
}

/// Draw a scene of this size in parts: over white, or over nothing.
fn draw(
    gpu: &mut Gpu,
    scene: &Scene,
    (width, height): (u32, u32),
    transparent: bool,
    progress: Part,
) -> Result<DynamicImage, PublishError> {
    let channels = if transparent { 4 } else { 3 };
    let row = width as usize * channels;
    let length = row * height as usize;
    let mut pixels: Vec<u8> = Vec::new();
    let too_big = |_| format!("A picture of {width} x {height} pixels does not fit in memory.");
    pixels.try_reserve_exact(length).map_err(too_big)?;
    pixels.resize(length, 0);
    let base = if transparent { Color::TRANSPARENT } else { Color::WHITE };
    let count = width.div_ceil(PART) * height.div_ceil(PART);
    let mut done = 0;
    for top in (0..height).step_by(PART as usize) {
        for left in (0..width).step_by(PART as usize) {
            let texture = gpu.texture(PART.min(width - left), PART.min(height - top));
            let mut here = Scene::new();
            here.append(scene, Some(Affine::translate((-f64::from(left), -f64::from(top)))));
            gpu.render_over(&here, &texture, base)?;
            let drawn = gpu.read_back(&texture)?;
            for (y, line) in drawn.rows().enumerate() {
                let from = (top as usize + y) * row + left as usize * channels;
                let to = &mut pixels[from..];
                for (to, pixel) in to.chunks_exact_mut(channels).zip(line) {
                    to.copy_from_slice(&pixel.0[..channels]);
                }
            }
            done += 1;
            progress.at(DRAWING * done as f32 / count as f32)?;
        }
    }
    let image = if transparent {
        RgbaImage::from_raw(width, height, pixels).map(DynamicImage::from)
    } else {
        RgbImage::from_raw(width, height, pixels).map(DynamicImage::from)
    };
    image.ok_or_else(|| PublishError::Failed("The picture is not whole.".to_string()))
}

/// The picture at another size.
fn resized(image: DynamicImage, (width, height): (u32, u32)) -> DynamicImage {
    let filter = FilterType::CatmullRom;
    match image {
        DynamicImage::ImageRgba8(mut image) => {
            // What is see-through has no colour to mix into its neighbours.
            for pixel in image.pixels_mut() {
                let [r, g, b, a] = pixel.0;
                let times = |c: u8| ((u32::from(c) * u32::from(a) + 127) / 255) as u8;
                pixel.0 = [times(r), times(g), times(b), a];
            }
            let mut small = imageops::resize(&image, width, height, filter);
            for pixel in small.pixels_mut() {
                let [r, g, b, a] = pixel.0;
                let whole = |c: u8| match u32::from(a) {
                    0 => 0,
                    a => ((u32::from(c) * 255 + a / 2) / a).min(255) as u8,
                };
                pixel.0 = [whole(r), whole(g), whole(b), a];
            }
            small.into()
        }
        image => imageops::resize(&image.into_rgb8(), width, height, filter).into(),
    }
}

/// A box on the page, in inches: left, top, right, bottom.
type Bounds = [f64; 4];

fn union(a: Bounds, b: Bounds) -> Bounds {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// The box round an item's turned frame.
fn frame(item: &Item) -> Bounds {
    let corners = item.placement.corners();
    let boxes = corners.map(|(x, y)| [x, y, x, y]);
    boxes.into_iter().reduce(union).unwrap_or_default()
}

/// A box with all in it that is drawn of an item: its letters and its shadow can be outside its
/// frame.
fn drawn_box(item: &Item, images: &Images) -> Bounds {
    let mut all = frame(item);
    if let ItemKind::Text(text) = &item.kind {
        if let Some([(left, top), (right, bottom)]) =
            page_render::text_ink(&item.placement, text, images)
        {
            all = union(all, [left, top, right, bottom]);
        }
        let line = text.style.outline.thickness.abs();
        all = [all[0] - line, all[1] - line, all[2] + line, all[3] + line];
    }
    let shadow = item.look.shadow;
    if shadow.enabled {
        let (dx, dy) = page_render::shadow_offset(&shadow.style);
        let blur = shadow.style.blur.abs();
        let [left, top, right, bottom] = all;
        let cast = [left + dx - blur, top + dy - blur, right + dx + blur, bottom + dy + blur];
        all = union(all, cast);
    }
    all
}

/// Draw these objects of a page as a picture with nothing behind them, one picture pixel for each
/// page pixel. It is as large as their frames, or larger where a shadow or letters are outside.
pub fn objects_image(
    gpu: &mut Gpu,
    page: &Page,
    objects: &[ItemId],
    images: &mut Images,
    part: Part,
) -> Result<DynamicImage, PublishError> {
    let nothing = || PublishError::Failed("There is nothing to see in it.".to_string());
    let shown: Vec<ItemId> = objects.iter().flat_map(|id| page.items_of(*id)).collect();
    let mut alone = page.clone();
    for id in page.ids().into_iter().filter(|id| !shown.contains(id)) {
        let _ = alone.remove(id);
    }
    alone.background = Paper::Solid(CLEAR);
    let frames = alone.items().iter().map(frame).reduce(union).ok_or_else(nothing)?;
    let all = alone.items().iter().map(|item| drawn_box(item, images)).fold(frames, union);

    // The frames start on a whole pixel, so straight edges stay sharp. Room for half pixels round it.
    let dpi = page.dpi();
    let pixels = |inches: f64| (inches * dpi - 1e-6).ceil().max(0.0);
    let left = pixels(frames[0] - all[0]) + 2.0;
    let top = pixels(frames[1] - all[1]) + 2.0;
    let width = left + pixels(all[2] - frames[0]) + 2.0;
    let height = top + pixels(all[3] - frames[1]) + 2.0;
    if width.max(height) > f64::from(MOST_PIXELS) {
        let text = format!("It is more than {MOST_PIXELS} pixels wide or high.");
        return Err(PublishError::Failed(text));
    }
    alone.size = crate::model::Size::new(width / dpi, height / dpi);
    alone.shift_contents(left / dpi - frames[0], top / dpi - frames[1]);
    let size = (width as u32, height as u32);
    let drawn = page_image(gpu, &alone, images, size, true, part)?.into_rgba8();

    let mut kept: Option<[u32; 4]> = None;
    for (x, y, pixel) in drawn.enumerate_pixels() {
        if pixel.0[3] > 0 {
            let [l, t, r, b] = kept.unwrap_or([x, y, x + 1, y + 1]);
            kept = Some([l.min(x), t.min(y), r.max(x + 1), b.max(y + 1)]);
        }
    }
    let [l, t, r, b] = kept.ok_or_else(nothing)?;
    let (l, t) = (l.min(left as u32), t.min(top as u32));
    let r = r.max((left + pixels(frames[2] - frames[0])) as u32);
    let b = b.max((top + pixels(frames[3] - frames[1])) as u32);
    Ok(imageops::crop_imm(&drawn, l, t, r - l, b - t).to_image().into())
}

/// The picture as a file of this kind. `quality`: of a JPG, 1 to 100.
pub fn encode(image: &DynamicImage, kind: ImageType, quality: u8) -> Result<Vec<u8>, String> {
    let mut bytes = Cursor::new(Vec::new());
    let done = match kind {
        ImageType::Jpg => {
            let encoder = JpegEncoder::new_with_quality(&mut bytes, quality.clamp(1, 100));
            image.write_with_encoder(encoder)
        }
        ImageType::Png => image.write_with_encoder(PngEncoder::new(&mut bytes)),
        ImageType::Tif => image.write_with_encoder(TiffEncoder::new(&mut bytes)),
    };
    done.map_err(|e| e.to_string())?;
    Ok(bytes.into_inner())
}

/// A page to save, the file it goes in and the size of its picture.
#[derive(Debug, Clone)]
pub struct PageFile {
    pub page: Page,
    pub file: PathBuf,
    pub size: (u32, u32),
}

/// What to make picture files of.
#[derive(Debug, Clone)]
pub enum Job {
    /// Pages, each in a file of its own.
    Pages {
        pages: Vec<PageFile>,
        kind: ImageType,
        /// Of a JPG, 1 to 100.
        quality: u8,
        /// Without the pages' background; for PNG alone.
        transparent: bool,
    },
    /// Objects of a page, together in one PNG file.
    Objects { page: Box<Page>, objects: Vec<ItemId>, file: PathBuf },
}

impl Job {
    /// How many files it makes.
    pub fn count(&self) -> usize {
        match self {
            Job::Pages { pages, .. } => pages.len(),
            Job::Objects { .. } => 1,
        }
    }

    /// Make the files, with the pictures from `images`. Returns how many were made, and why the
    /// others were not. A file is written whole or not at all.
    pub fn run(
        &self,
        gpu: &mut Gpu,
        images: &Images,
        progress: &Progress,
    ) -> (usize, Result<(), PublishError>) {
        match self {
            Job::Pages { pages, kind, quality, transparent } => {
                let transparent = *transparent && *kind == ImageType::Png;
                for (at, one) in pages.iter().enumerate() {
                    let part = progress.part(at, pages.len());
                    // Copies of its own: the pictures of one page are let go before the next.
                    let mut images = images.clone();
                    let done = page_image(gpu, &one.page, &mut images, one.size, transparent, part)
                        .and_then(|image| write(&image, *kind, *quality, &one.file, part));
                    if done.is_err() {
                        return (at, done);
                    }
                }
                (pages.len(), Ok(()))
            }
            Job::Objects { page, objects, file } => {
                let part = progress.part(0, 1);
                let done = objects_image(gpu, page, objects, &mut images.clone(), part)
                    .and_then(|image| write(&image, ImageType::Png, 100, file, part));
                (usize::from(done.is_ok()), done)
            }
        }
    }
}

/// Write this file whole or not at all, in a folder that is made when it is not there.
pub(crate) fn write_file(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let folder = file.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(folder)
        .and_then(|()| replace_file(file, bytes))
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// Draw a page as a JPG of this size, as `part` of the work.
pub(super) fn page_jpeg(
    gpu: &mut Gpu,
    page: &Page,
    images: &Images,
    size: (u32, u32),
    quality: u8,
    part: Part,
) -> Result<Vec<u8>, PublishError> {
    // Copies of its own: the pictures of one page are let go before the next.
    let image = page_image(gpu, page, &mut images.clone(), size, false, part)?;
    part.at(DRAWING)?;
    let bytes = encode(&image, ImageType::Jpg, quality)?;
    part.at(1.0)?;
    Ok(bytes)
}

fn write(
    image: &DynamicImage,
    kind: ImageType,
    quality: u8,
    file: &Path,
    part: Part,
) -> Result<(), PublishError> {
    part.at(DRAWING)?;
    let bytes = encode(image, kind, quality)?;
    // The last moment to stop: nothing is written yet.
    part.at(0.95)?;
    write_file(file, &bytes)?;
    // It is there now, whether or not the work is to stop.
    let _ = part.at(1.0);
    Ok(())
}
