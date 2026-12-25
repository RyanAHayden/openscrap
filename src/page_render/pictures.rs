//! Pictures: reading and keeping them ([`Images`]), and drawing one stretched, tiled, flipped and
//! cut by its shape and eraser.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use vello::Scene;
use vello::kurbo::{Affine, Rect as KRect};
use vello::peniko::{
    Blob, Color, Extend, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality,
    Mix,
};

use crate::model::{ItemKind, Mask, Page, Paper, PictureLook};

/// The placeholder a picture that is not found is drawn with: a warm tone, far from the
/// blue-grey selected outline.
pub const PLACEHOLDER: [u8; 4] = [214, 200, 176, 255];
/// The longest side a picture is kept at, in pixels. Bigger photos are scaled down when read, to
/// stay inside the GPU's image limits and memory; the page never shows more than this.
pub const MAX_SIDE: u32 = 4096;

/// A picture, decoded: its pixels as vello takes them.
#[derive(Debug, Clone)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Straight (not premultiplied) RGBA, row by row.
    pub data: ImageData,
}

/// The pictures a page names, found on disk and decoded once.
#[derive(Debug, Clone, Default)]
pub struct Images {
    /// Folders a relative picture path is looked up in, in order.
    roots: Vec<PathBuf>,
    /// Each source as named, and the picture read for it (`None`: not found or not readable).
    cache: HashMap<String, Option<Picture>>,
    /// Each mask as named and whether it is inverted, and the grey picture made from it.
    masks: HashMap<(String, bool), Option<Picture>>,
    /// Counts the changes to where pictures are looked for, so a page drawn before one can be
    /// drawn again.
    generation: u64,
}

impl Images {
    /// No folders: only absolute paths are found.
    pub fn new() -> Images {
        Images::default()
    }

    /// Look up relative paths for a project kept in `folder` (the folder that holds the `.sbm`
    /// file): in its `Resources` folder, where the original copies every picture, then in the
    /// folder itself.
    pub fn add_project(&mut self, folder: &Path) {
        self.add_root(folder.join("Resources"));
        self.add_root(folder.to_path_buf());
    }

    /// Look up relative paths in this folder too (the user's install, for its papers and
    /// embellishments), after the folders added before it.
    pub fn add_root(&mut self, root: PathBuf) {
        if !self.roots.contains(&root) {
            self.roots.push(root);
            // A source not found before may be found now.
            self.cache.retain(|_, found| found.is_some());
            self.masks.retain(|_, found| found.is_some());
            self.generation += 1;
        }
    }

    /// A number that changes whenever a folder is added, so pictures found may differ: a page
    /// drawn at another generation should be drawn again.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The folders relative paths are looked up in, in order.
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /// Where a picture named by `source` is on disk, if it is anywhere this looks. Backslashes
    /// (the original's separator) are read as folder separators.
    pub fn resolve(&self, source: &str) -> Option<PathBuf> {
        if source.is_empty() {
            return None;
        }
        let rel: PathBuf = source.split(['\\', '/']).filter(|s| !s.is_empty()).collect();
        let direct = Path::new(source);
        if direct.is_absolute() {
            return direct.is_file().then(|| direct.to_path_buf());
        }
        self.roots.iter().map(|root| root.join(&rel)).find(|p| p.is_file())
    }

    /// The picture named by `source`, read on first use. `None` when it is not found or cannot be
    /// read (not PNG or JPEG, or broken).
    pub fn get(&mut self, source: &str) -> Option<Picture> {
        if let Some(found) = self.cache.get(source) {
            return found.clone();
        }
        let found = self.resolve(source).and_then(|path| read_picture(&path).ok());
        self.cache.insert(source.to_string(), found.clone());
        found
    }

    /// A shape's or eraser's mask as a grey picture, read on first use: each pixel's brightness
    /// (times its opacity), turned the other way round when the mask is inverted. White shows the
    /// picture, black cuts it away. `None` when the file is not found or cannot be read.
    pub fn mask(&mut self, mask: &Mask) -> Option<Picture> {
        let key = (mask.source.clone(), mask.invert);
        if let Some(found) = self.masks.get(&key) {
            return found.clone();
        }
        let found = self.resolve(&mask.source).and_then(|path| read_mask(&path, mask.invert).ok());
        self.masks.insert(key, found.clone());
        found
    }

    /// The sources on this page whose picture is not found, in page order.
    pub fn missing(&mut self, page: &Page) -> Vec<String> {
        let mut out = Vec::new();
        for source in sources(page) {
            if self.get(&source).is_none() && !out.contains(&source) {
                out.push(source);
            }
        }
        out
    }
}

/// The picture sources a page names: its background paper's image, then each item's, bottom
/// first. An empty photo frame (a template's slot with no file chosen yet) names none.
pub fn sources(page: &Page) -> Vec<String> {
    let mut out = named_sources(page);
    out.retain(|s| !s.is_empty());
    out
}

fn named_sources(page: &Page) -> Vec<String> {
    let mut out = Vec::new();
    if let Paper::Image(s) = &page.background {
        out.push(s.clone());
    }
    for item in page.items() {
        match &item.kind {
            ItemKind::Photo { source } | ItemKind::Embellishment { source } => {
                out.push(source.clone())
            }
            ItemKind::Paper { paper: Paper::Image(s) } => out.push(s.clone()),
            ItemKind::Paper { paper: Paper::Solid(_) } | ItemKind::Text(_) => {}
        }
    }
    out
}

/// Read a PNG or JPEG file as a picture, scaled down to at most [`MAX_SIDE`] on its longest side.
pub fn read_picture(path: &Path) -> Result<Picture, String> {
    let img = image::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let img = if img.width().max(img.height()) > MAX_SIDE {
        img.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    Ok(picture_from_rgba(img.to_rgba8()))
}

/// Read a mask file (PNG or JPEG, grey or colour) as an opaque grey picture: each pixel's
/// brightness times its opacity, or 255 less that when `invert`. Scaled down as
/// [`read_picture`] does.
pub fn read_mask(path: &Path, invert: bool) -> Result<Picture, String> {
    let img = image::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let img = if img.width().max(img.height()) > MAX_SIDE {
        img.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let mut rgba = img.to_rgba8();
    for p in rgba.pixels_mut() {
        let [r, g, b, a] = p.0;
        let bright = 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b);
        let keep = (bright * f64::from(a) / 255.0).round().clamp(0.0, 255.0) as u8;
        let v = if invert { 255 - keep } else { keep };
        p.0 = [v, v, v, 255];
    }
    Ok(picture_from_rgba(rgba))
}

/// A picture from straight RGBA pixels.
pub fn picture_from_rgba(img: image::RgbaImage) -> Picture {
    let (width, height) = img.dimensions();
    let data = ImageData {
        data: Blob::from(img.into_raw()),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width,
        height,
    };
    Picture { width, height, data }
}
/// Draw a picture stretched over a w x h box (inches) placed by `t`, or the placeholder.
pub(super) fn draw_picture(s: &mut Scene, t: Affine, w: f64, h: f64, picture: Option<&Picture>) {
    match picture {
        Some(pic) => {
            let fit = Affine::scale_non_uniform(w / pic.width as f64, h / pic.height as f64);
            let brush = ImageBrush::new(pic.data.clone()).with_quality(ImageQuality::Medium);
            s.draw_image(&brush, t * fit);
        }
        None => {
            let [r, g, b, a] = PLACEHOLDER;
            s.fill(
                Fill::NonZero,
                t,
                Color::from_rgba8(r, g, b, a),
                None,
                &KRect::new(0.0, 0.0, w, h),
            );
        }
    }
}

/// The transform that mirrors a w x h box (inches) in itself: left to right for `flip_x`, top to
/// bottom for `flip_y`, as the original's Preadjust matrix mirrors a picture about its own size.
fn flip_transform(w: f64, h: f64, flip_x: bool, flip_y: bool) -> Affine {
    let (sx, tx) = if flip_x { (-1.0, w) } else { (1.0, 0.0) };
    let (sy, ty) = if flip_y { (-1.0, h) } else { (1.0, 0.0) };
    Affine::translate((tx, ty)) * Affine::scale_non_uniform(sx, sy)
}

/// Draw a picture's content into its w x h frame (inches) placed by `t`, with its look: the
/// content (drawn by `content`, given the transform to draw it with) mirrored by the look's
/// flips, then cut by the eraser's mask, mirrored with it, then by the shape's mask, stretched
/// over the frame and not mirrored. A mask that is not found cuts nothing.
pub(super) fn draw_with_look(
    s: &mut Scene,
    t: Affine,
    w: f64,
    h: f64,
    look: &PictureLook,
    images: &mut Images,
    content: impl FnOnce(&mut Scene, Affine),
) {
    let flip = flip_transform(w, h, look.flip_x, look.flip_y);
    let eraser = look.eraser.as_ref().and_then(|m| images.mask(m));
    let shape = look.shape.as_ref().and_then(|m| images.mask(m));
    let frame = KRect::new(0.0, 0.0, w, h);
    // Each mask is a layer around what it cuts: the content (and the eraser) inside the shape's.
    if shape.is_some() {
        s.push_layer(Fill::NonZero, Mix::Normal, 1.0, t, &frame);
    }
    if eraser.is_some() {
        s.push_layer(Fill::NonZero, Mix::Normal, 1.0, t, &frame);
    }
    content(s, t * flip);
    for (mask, mirror) in [(eraser, flip), (shape, Affine::IDENTITY)] {
        if let Some(mask) = mask {
            s.push_luminance_mask_layer(Fill::NonZero, 1.0, t, &frame);
            draw_picture(s, t * mirror, w, h, Some(&mask));
            s.pop_layer();
            s.pop_layer();
        }
    }
}

/// The look the original draws an embellishment with: its flips and eraser, but never a shape.
/// Embellishment Properties has no Custom shape, and an embellishment saved with `ApplyShape="1"`
/// is drawn whole (T31, checked in the running original). The shape stays in the page model, so
/// saving writes it back as read.
pub(super) fn embellishment_look(look: &PictureLook) -> PictureLook {
    PictureLook { shape: None, ..look.clone() }
}

/// The page resolution a paper scrap's picture is tiled at: one picture pixel is one page pixel,
/// and the page model keeps inches, so the original's default 200 pixels per inch is used.
pub const PAPER_TILE_DPI: f64 = 200.0;

/// Fill a paper scrap's w x h box (inches) placed by `t` with its picture repeated at its own
/// pixel size ([`PAPER_TILE_DPI`]) from the scrap's top-left corner, turned with the scrap, as the
/// original tiles paper scraps; or the placeholder.
pub(super) fn draw_tiled(s: &mut Scene, t: Affine, w: f64, h: f64, picture: Option<&Picture>) {
    let Some(pic) = picture else {
        draw_picture(s, t, w, h, None);
        return;
    };
    let brush = ImageBrush::new(pic.data.clone())
        .with_quality(ImageQuality::Medium)
        .with_extend(Extend::Repeat);
    let tile = Affine::scale(1.0 / PAPER_TILE_DPI);
    s.fill(Fill::NonZero, t, &brush, Some(tile), &KRect::new(0.0, 0.0, w, h));
}
