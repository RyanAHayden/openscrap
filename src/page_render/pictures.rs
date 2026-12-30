//! Pictures: reading and keeping them ([`Images`]), changing their colours, and drawing one
//! stretched, tiled, flipped, cropped, see-through and cut by its shape and eraser.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use vello::Scene;
use vello::kurbo::{Affine, Rect as KRect};
use vello::peniko::{
    Blob, Color, Extend, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality,
    Mix,
};

use super::copies::Copies;
use super::follow::Follow;
use super::halves::Halves;
use super::in_view::View;
use super::loading::{Loading, What};
use super::recolour::Recolouring;
use super::reshaped::SmallShadows;
use super::shadow::{KEPT_SHADOWS, ShadowPicture};
use super::steps::{Step, during};
use crate::gallery;
use crate::model::{AdjustColour, ItemKind, Mask, Page, Paper, PictureLook, TextFill};

/// The placeholder a picture that is not found is drawn with: a warm tone, far from the
/// blue-grey selected outline.
pub const PLACEHOLDER: [u8; 4] = [214, 200, 176, 255];
/// The longest side a picture is kept at, in pixels. Bigger photos are scaled down when read, to
/// stay inside the GPU's image limits and memory; the page never shows more than this.
pub const MAX_SIDE: u32 = 4096;
/// How many pictures with changed colours [`Images`] keeps.
const KEPT_ADJUSTED: usize = 32;

/// A picture, decoded: its pixels as vello takes them.
#[derive(Debug, Clone)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// The file's own width and height, which are more when it was scaled down to [`MAX_SIDE`].
    pub own_size: (u32, u32),
    /// Straight (not premultiplied) RGBA, row by row.
    pub data: ImageData,
}

/// How the pixels between a picture's own are made when it is drawn larger or smaller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sampling {
    /// The nearest pixel: fast, with hard steps.
    Nearest,
    /// A mix of the nearest four.
    #[default]
    Bilinear,
    /// A mix of the nearest sixteen: the smoothest.
    Bicubic,
}

impl Sampling {
    fn quality(self) -> ImageQuality {
        match self {
            Sampling::Nearest => ImageQuality::Low,
            Sampling::Bilinear => ImageQuality::Medium,
            Sampling::Bicubic => ImageQuality::High,
        }
    }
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
    /// Each source with changed colours, and the change made to it.
    adjusted: Vec<(String, AdjustColour, Picture)>,
    /// The shadows made, by what they were made from.
    shadows: HashMap<String, (u64, ShadowPicture)>,
    /// Small ones of pictures being resized.
    pub(super) small_shadows: SmallShadows,
    /// Whether a picture has see-through pixels, by the id of its pixels: looking takes long.
    see_through: HashMap<u64, bool>,
    /// Counts the scenes made; each shadow has the number of the last one it was in.
    scenes: u64,
    /// Scaled-down copies, for pages with too much picture.
    pub(super) copies: Copies,
    /// Smaller pictures for the screen.
    pub(super) halves: Halves,
    /// What of the page is in view.
    pub(super) view: View,
    /// What the scene for the screen waits for, stretched until it is there.
    pub(super) follow: Follow,
    /// The pictures recoloured beside the window.
    pub(super) recolouring: Recolouring,
    /// The page being opened, and what is read for it beside the window.
    pub(super) loading: Loading,
    /// Pictures of a project that has no folder yet: each source, and the file it is still in.
    outside: HashMap<String, PathBuf>,
    /// Counts the changes to where pictures are looked for and the pictures recoloured beside the
    /// window, so a page drawn before one can be drawn again.
    generation: u64,
    /// How the pictures are drawn.
    pub sampling: Sampling,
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
            self.shadows.clear();
            self.small_shadows.clear();
            self.loading.folders_changed();
            self.generation += 1;
        }
    }

    /// The project moved from the folder `old` to `new`, its pictures copied along: look there
    /// first, and no longer in the old one.
    pub fn move_project(&mut self, old: Option<&Path>, new: &Path) {
        let mut roots = vec![new.join("Resources"), new.to_path_buf()];
        let gone = old.map(|old| [old.join("Resources"), old.to_path_buf()]);
        let left = |root: &PathBuf| !gone.as_ref().is_some_and(|gone| gone.contains(root));
        for root in self.roots.drain(..).filter(left) {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
        self.roots = roots;
        // They were copied along.
        self.outside.clear();
        self.cache.retain(|_, found| found.is_some());
        self.masks.retain(|_, found| found.is_some());
        self.loading.folders_changed();
        self.generation += 1;
    }

    /// A number that changes whenever a folder is added, so pictures found may differ, or a
    /// picture was recoloured: a page drawn at another generation should be drawn again.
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
        let outside = self.outside.get(source).filter(|file| file.is_file()).cloned();
        outside.or_else(|| self.roots.iter().map(|root| root.join(&rel)).find(|p| p.is_file()))
    }

    /// The picture named by `source`, read on first use. `None` when it is not found or cannot be
    /// read (no picture, or broken).
    pub fn get(&mut self, source: &str) -> Option<Picture> {
        if let Some(found) = self.cache.get(source) {
            return found.clone();
        }
        if self.wait_for(&What::Picture(source.to_string())) {
            return self.cache.get(source).cloned().flatten();
        }
        let found =
            during(Step::Read, || self.resolve(source).and_then(|path| read_picture(&path).ok()));
        self.cache.insert(source.to_string(), found.clone());
        found
    }

    /// The picture named by `source` with its colours changed as Adjust color does, worked out on
    /// first use; as [`Images::get`] gives it when `adjust` is off.
    pub fn adjusted(&mut self, source: &str, adjust: &AdjustColour) -> Option<Picture> {
        let plain = self.get(source)?;
        if !adjust.enabled {
            return Some(plain);
        }
        if let Some(made) = self.kept_adjusted(source, adjust) {
            return Some(made.clone());
        }
        let made = adjust_picture(&plain, adjust);
        self.keep_adjusted(source, adjust, &made);
        Some(made)
    }

    pub(super) fn kept_adjusted(&self, source: &str, adjust: &AdjustColour) -> Option<&Picture> {
        let mut kept = self.adjusted.iter();
        kept.find(|(s, a, _)| s == source && a == adjust).map(|(_, _, made)| made)
    }

    pub(super) fn keep_adjusted(&mut self, source: &str, adjust: &AdjustColour, made: &Picture) {
        // A slider dragged along makes many; the oldest go first.
        if self.adjusted.len() >= KEPT_ADJUSTED {
            self.adjusted.remove(0);
        }
        self.adjusted.push((source.to_string(), *adjust, made.clone()));
    }

    /// What was found for this source, when it was looked for.
    pub(super) fn kept_picture(&self, source: &str) -> Option<Option<Picture>> {
        self.cache.get(source).cloned()
    }

    pub(super) fn keep_picture(&mut self, source: String, picture: Option<Picture>) {
        self.cache.insert(source, picture);
    }

    /// The same for a mask, by its source and whether it is inverted.
    pub(super) fn kept_mask(&self, key: &(String, bool)) -> Option<Option<Picture>> {
        self.masks.get(key).cloned()
    }

    pub(super) fn keep_mask(&mut self, key: (String, bool), mask: Option<Picture>) {
        self.masks.insert(key, mask);
    }

    /// A page drawn before now should be drawn again.
    pub(super) fn redraw(&mut self) {
        self.generation += 1;
    }

    /// The file `source` names is there now, in the project's `Resources` or, with `file`, at that
    /// place until the project has a folder. `picture` is what is in it.
    pub fn picture_added(&mut self, source: &str, file: Option<PathBuf>, picture: Picture) {
        self.file_added(source, file);
        self.cache.insert(source.to_string(), Some(picture));
    }

    /// The same for a file that is read when it is first drawn: a picture, a shape or an eraser.
    pub fn file_added(&mut self, source: &str, file: Option<PathBuf>) {
        if let Some(file) = file {
            self.outside.insert(source.to_string(), file);
        }
        self.cache.remove(source);
        self.masks.retain(|(name, _), _| name != source);
        self.adjusted.retain(|(name, _, _)| name != source);
        self.recolouring.file_changed(source);
        self.loading.file_changed(source);
        self.shadows.clear();
        self.small_shadows.clear();
        self.generation += 1;
    }

    /// The file `mask` names is there now, in the project's `Resources` or, with `file`, at that
    /// place until the project has a folder. `picture` is what [`read_mask`] gives for it. A
    /// picture the page shows from the same file stays as it was read.
    pub fn mask_added(&mut self, mask: &Mask, file: Option<PathBuf>, picture: Picture) {
        let source = &mask.source;
        let missing = matches!(self.cache.get(source), Some(None))
            || self.masks.iter().any(|((name, _), found)| name == source && found.is_none());
        if missing {
            self.file_added(source, None);
        }
        if self.masks.keys().any(|(name, _)| name == source) {
            // The file may have been changed since: what was made from it is of no use then.
            self.masks.retain(|(name, _), _| name != source);
            self.shadows.clear();
            self.small_shadows.clear();
        }
        if let Some(file) = file {
            self.outside.insert(source.clone(), file);
        }
        self.masks.insert((source.clone(), mask.invert), Some(picture));
        self.generation += 1;
    }

    /// `source` is this mask from now on, as it is and inverted; `None` when it cannot be read.
    pub(crate) fn masks_read(&mut self, source: &str, masks: Option<[Picture; 2]>) {
        self.file_added(source, None);
        let masks = masks.map_or([None, None], |masks| masks.map(Some));
        for (invert, mask) in [false, true].into_iter().zip(masks) {
            self.masks.insert((source.to_string(), invert), mask);
        }
    }

    /// The files added while the project has no folder, by the names the page has for them.
    pub fn outside(&self) -> &HashMap<String, PathBuf> {
        &self.outside
    }

    pub(super) fn kept_shadow(&mut self, key: &str) -> Option<ShadowPicture> {
        let (scene, shadow) = self.shadows.get_mut(key)?;
        *scene = self.scenes;
        Some(shadow.clone())
    }

    pub(super) fn keep_shadow(&mut self, key: String, shadow: ShadowPicture) {
        self.shadows.insert(key, (self.scenes, shadow));
    }

    /// The shadows kept whose names start so, and their names.
    pub(super) fn shadows_of(&self, same: &str) -> impl Iterator<Item = (&String, &ShadowPicture)> {
        let shadows = self.shadows.iter().filter(move |(name, _)| name.starts_with(same));
        shadows.map(|(name, (_, shadow))| (name, shadow))
    }

    /// Whether any pixel of the picture lets the page through.
    pub(super) fn see_through(&mut self, picture: &ImageData) -> bool {
        *self.see_through.entry(picture.data.id()).or_insert_with(|| any_see_through(picture))
    }

    /// The same when that was looked at before.
    pub(super) fn known_see_through(&self, picture: &ImageData) -> Option<bool> {
        self.see_through.get(&picture.data.id()).copied()
    }

    pub(super) fn note_see_through(&mut self, picture: &ImageData, see_through: bool) {
        self.see_through.insert(picture.data.id(), see_through);
    }

    /// A scene is made: of too many shadows, let go of those not drawn for longest.
    pub(super) fn end_scene(&mut self) {
        let mut old: Vec<u64> = self.shadows.values().map(|(scene, _)| *scene).collect();
        if let Some(more) = old.len().checked_sub(KEPT_SHADOWS).filter(|more| *more > 0) {
            old.sort_unstable();
            // Never one of this scene.
            let last = old[more - 1].min(self.scenes.saturating_sub(1));
            self.shadows.retain(|_, (scene, _)| *scene > last || *scene == self.scenes);
        }
        self.scenes += 1;
    }

    /// A shape's or eraser's mask as a grey picture, read on first use: each pixel's brightness
    /// (times its opacity), turned the other way round when the mask is inverted. White shows the
    /// picture, black cuts it away. `None` when the file is not found or cannot be read.
    pub fn mask(&mut self, mask: &Mask) -> Option<Picture> {
        let key = (mask.source.clone(), mask.invert);
        if let Some(found) = self.masks.get(&key) {
            return found.clone();
        }
        if self.wait_for(&What::Mask(key.0.clone(), key.1)) {
            return self.masks.get(&key).cloned().flatten();
        }
        let found = during(Step::Read, || {
            self.resolve(&mask.source).and_then(|path| read_mask(&path, mask.invert).ok())
        });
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

/// Whether any pixel of the picture lets the page through.
pub(super) fn any_see_through(picture: &ImageData) -> bool {
    picture.data.data().as_chunks::<4>().0.iter().any(|px| px[3] < 255)
}

/// The picture sources a page names: its background paper's image, turned off or not, then each item's, bottom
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
    // Still in the project, to be turned on again.
    out.extend(page.background_look.turned_off.clone());
    for item in page.items() {
        match &item.kind {
            ItemKind::Photo { source } | ItemKind::Embellishment { source } => {
                out.push(source.clone())
            }
            ItemKind::Paper { paper: Paper::Image(s) } => out.push(s.clone()),
            // The picture its letters are filled with.
            ItemKind::Text(text) if text.style.fill == TextFill::Image => {
                out.extend(Some(text.style.fill_image.clone()).filter(|s| !s.is_empty()));
            }
            ItemKind::Paper { paper: Paper::Solid(_) } | ItemKind::Text(_) => {}
        }
    }
    out
}

/// Read a picture file, scaled down to at most [`MAX_SIDE`] on its longest side.
pub fn read_picture(path: &Path) -> Result<Picture, String> {
    let img = gallery::open_picture(path).map_err(|e| e.to_string())?;
    let own_size = (img.width(), img.height());
    let img = if img.width().max(img.height()) > MAX_SIDE {
        img.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    Ok(Picture { own_size, ..picture_from_rgba(img.to_rgba8()) })
}

/// Read a mask file (grey or colour) as an opaque grey picture: each pixel's
/// brightness times its opacity, or 255 less that when `invert`. Scaled down as
/// [`read_picture`] does.
pub fn read_mask(path: &Path, invert: bool) -> Result<Picture, String> {
    let img = gallery::open_picture(path).map_err(|e| e.to_string())?;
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

/// What [`read_mask`] gives for the same file with the other `invert`.
pub(crate) fn inverted_mask(mask: &Picture) -> Picture {
    let mut pixels = mask.data.data.data().to_vec();
    for [r, g, b, _] in pixels.as_chunks_mut::<4>().0 {
        (*r, *g, *b) = (255 - *r, 255 - *g, 255 - *b);
    }
    let data = ImageData { data: Blob::from(pixels), ..mask.data.clone() };
    Picture { data, ..*mask }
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
    Picture { width, height, own_size: (width, height), data }
}

/// The placeholder's colour, this see-through.
fn placeholder(opacity: f32) -> Color {
    let [r, g, b, a] = PLACEHOLDER;
    Color::from_rgba8(r, g, b, a).multiply_alpha(opacity)
}

/// Draw a picture stretched over a w x h box (inches) placed by `t`, or the placeholder, this
/// see-through.
pub(super) fn draw_picture(
    s: &mut Scene,
    t: Affine,
    (w, h): (f64, f64),
    picture: Option<&Picture>,
    opacity: f32,
    images: &mut Images,
) {
    match picture {
        Some(pic) => {
            let fit = Affine::scale_non_uniform(w / pic.width as f64, h / pic.height as f64);
            let (image, back) = images.sized(&pic.data, t * fit);
            let brush =
                ImageBrush::new(image).with_quality(images.sampling.quality()).with_alpha(opacity);
            s.draw_image(&brush, t * fit * back);
        }
        None => {
            s.fill(Fill::NonZero, t, placeholder(opacity), None, &KRect::new(0.0, 0.0, w, h));
        }
    }
}

/// The original's default page resolution, in pixels per inch: what the page model counts the
/// pixels of a text's fill picture in. Paper scraps and tiled backgrounds go by the page's own.
pub const PAPER_TILE_DPI: f64 = 200.0;

/// What fills an item's frame. A picture that is not found is `None`: the placeholder.
pub(super) enum Content<'a> {
    /// A picture whose crop fills the frame: a photo or an embellishment.
    Stretched(Option<&'a Picture>),
    /// A picture repeated at its own pixel size, at this many page pixels per inch, from the frame's
    /// top-left corner, turned with it: a paper scrap or a tiled background.
    Tiled(Option<&'a Picture>, f64),
    /// A plain colour: an empty photo frame.
    Plain(Color),
}

impl Content<'_> {
    pub(super) fn picture(&self) -> Option<&Picture> {
        match self {
            Content::Stretched(pic) | Content::Tiled(pic, _) => *pic,
            Content::Plain(_) => None,
        }
    }

    pub(super) fn tiled(&self) -> bool {
        matches!(self, Content::Tiled(..))
    }

    /// A name for which of the three this is, whether its picture was found, and the page's pixels
    /// per inch when that counts.
    pub(super) fn kind(&self) -> (&'static str, bool, f64) {
        let (name, dpi) = match self {
            Content::Stretched(_) => ("stretched", 0.0),
            Content::Tiled(_, dpi) => ("tiled", *dpi),
            Content::Plain(_) => ("plain", 0.0),
        };
        (name, self.picture().is_some(), dpi)
    }

    /// The transform from the pixels of `image` to the w x h frame (inches). `image` is this
    /// content's picture, or an eraser's mask, which covers that picture: both are mirrored about
    /// the picture's own size, then cropped. A paper scrap is not enlarged by a crop, as in the
    /// original, only moved along by it; its pattern is moved, turned and zoomed before that.
    pub(super) fn to_frame(&self, look: &PictureLook, w: f64, h: f64, image: &Picture) -> Affine {
        let unit =
            Affine::scale_non_uniform(1.0 / f64::from(image.width), 1.0 / f64::from(image.height));
        let flip = flip_transform(1.0, 1.0, look.flip_x, look.flip_y);
        let crop = &look.crop;
        if let Content::Tiled(_, dpi) = self {
            let tile = self.picture().unwrap_or(image);
            let size = (f64::from(tile.own_size.0), f64::from(tile.own_size.1));
            return Affine::translate((crop.x * w, crop.y * h))
                * Affine::scale(1.0 / dpi)
                * Affine::new(look.pattern)
                * Affine::scale_non_uniform(size.0, size.1)
                * flip
                * unit;
        }
        let kept = |v: f64| if v > 0.0 { v } else { 1.0 };
        Affine::scale_non_uniform(w / kept(crop.width), h / kept(crop.height))
            * Affine::translate((-crop.x, -crop.y))
            * flip
            * unit
    }

    fn draw(
        &self,
        s: &mut Scene,
        t: Affine,
        (w, h): (f64, f64),
        look: &PictureLook,
        images: &mut Images,
    ) {
        let opacity = look.opacity.clamp(0.0, 1.0) as f32;
        let frame = KRect::new(0.0, 0.0, w, h);
        match self.picture() {
            Some(pic) => {
                let extend = if self.tiled() { Extend::Repeat } else { Extend::Pad };
                let place = self.to_frame(look, w, h, pic);
                let (image, back) = images.sized(&pic.data, t * place);
                let brush = ImageBrush::new(image)
                    .with_quality(images.sampling.quality())
                    .with_extend(extend)
                    .with_alpha(opacity);
                s.fill(Fill::NonZero, t, &brush, Some(place * back), &frame);
            }
            None => {
                let colour = match self {
                    Content::Plain(c) => c.multiply_alpha(opacity),
                    _ => placeholder(opacity),
                };
                s.fill(Fill::NonZero, t, colour, None, &frame);
            }
        }
    }
}

/// The transform that mirrors a w x h box in itself: left to right for `flip_x`, top to bottom
/// for `flip_y`, as the original's Preadjust matrix mirrors a picture about its own size.
fn flip_transform(w: f64, h: f64, flip_x: bool, flip_y: bool) -> Affine {
    let (sx, tx) = if flip_x { (-1.0, w) } else { (1.0, 0.0) };
    let (sy, ty) = if flip_y { (-1.0, h) } else { (1.0, 0.0) };
    Affine::translate((tx, ty)) * Affine::scale_non_uniform(sx, sy)
}

/// Draw a picture's content into its w x h frame (inches) placed by `t`, with its look: the
/// content mirrored, cropped and see-through as the look says, cut by the eraser's mask, mirrored
/// and cropped with it, then by the shape's mask, stretched over the frame. A mask that is not
/// found cuts nothing. The shadow is drawn apart ([`super::shadow::draw_shadow`]), and the colours
/// are changed in the picture itself ([`Images::adjusted`]).
pub(super) fn draw_with_look(
    s: &mut Scene,
    t: Affine,
    w: f64,
    h: f64,
    look: &PictureLook,
    images: &mut Images,
    content: &Content,
) {
    let eraser = look.eraser.as_ref().and_then(|m| images.mask(m));
    let shape = look.shape.as_ref().and_then(|m| images.mask(m));
    let frame = KRect::new(0.0, 0.0, w, h);
    if !images.in_view(t.transform_rect_bbox(frame)) {
        // For when it is scrolled into view.
        for picture in [content.picture(), eraser.as_ref(), shape.as_ref()].into_iter().flatten() {
            images.halves.keep(&picture.data);
        }
        return;
    }
    // Each mask is a layer around what it cuts: the content (and the eraser) inside the shape's.
    if shape.is_some() {
        s.push_layer(Fill::NonZero, Mix::Normal, 1.0, t, &frame);
    }
    if eraser.is_some() {
        s.push_layer(Fill::NonZero, Mix::Normal, 1.0, t, &frame);
    }
    content.draw(s, t, (w, h), look, images);
    let eraser = eraser.map(|m| (content.to_frame(look, w, h, &m), m));
    let shape = shape
        .map(|m| (Affine::scale_non_uniform(w / f64::from(m.width), h / f64::from(m.height)), m));
    for (place, mask) in [eraser, shape].into_iter().flatten() {
        s.push_luminance_mask_layer(Fill::NonZero, 1.0, t, &frame);
        let (image, back) = images.sized(&mask.data, t * place);
        let brush = ImageBrush::new(image).with_quality(ImageQuality::Medium);
        s.fill(Fill::NonZero, t, &brush, Some(place * back), &frame);
        s.pop_layer();
        s.pop_layer();
    }
}

/// The look the original draws an embellishment with: its flips and eraser, but never a shape.
/// Embellishment Properties has no Custom shape, and an embellishment saved with `ApplyShape="1"`
/// is drawn whole (T31, checked in the running original), though its shadow is cut (F44). The
/// shape stays in the page model, so saving writes it back as read.
pub(super) fn embellishment_look(look: &PictureLook) -> PictureLook {
    PictureLook { shape: None, ..look.clone() }
}

/// A picture with its colours changed as Adjust color does, pixel by pixel in hue, saturation and
/// lightness. See-through pixels stay so.
pub fn adjust_picture(pic: &Picture, adjust: &AdjustColour) -> Picture {
    let mut pixels = pic.data.data.data().to_vec();
    let mut last: Option<([u8; 3], [u8; 3])> = None;
    for px in pixels.as_chunks_mut::<4>().0 {
        let from = [px[0], px[1], px[2]];
        let to = match last {
            Some((was, to)) if was == from => to,
            _ => adjust_rgb(from, adjust),
        };
        last = Some((from, to));
        px[..3].copy_from_slice(&to);
    }
    let data = ImageData { data: Blob::from(pixels), ..pic.data.clone() };
    Picture { data, ..*pic }
}

fn adjust_rgb(rgb: [u8; 3], adjust: &AdjustColour) -> [u8; 3] {
    // A relative change goes that share of the way to the end of the scale.
    let toward = |v: f64, by: f64| if by > 0.0 { v + by * (1.0 - v) } else { v * (1.0 + by) };
    let (h, s, l) = to_hsl(rgb.map(|c| f64::from(c) / 255.0));
    let h = if adjust.hue_relative { h + adjust.hue } else { adjust.hue };
    let s =
        if adjust.saturation_relative { toward(s, adjust.saturation) } else { adjust.saturation };
    let l = toward(l, adjust.lightness);
    let rgb = from_hsl(h.rem_euclid(1.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    // Cut down, not rounded, as the original does.
    rgb.map(|c| (c * 255.0 + 1e-6).clamp(0.0, 255.0) as u8)
}

/// Hue, saturation and lightness, 0 to 1 each; a grey has hue and saturation 0.
fn to_hsl([r, g, b]: [f64; 3]) -> (f64, f64, f64) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let (sum, range) = (max + min, max - min);
    if range == 0.0 {
        return (0.0, 0.0, max);
    }
    let s = if sum <= 1.0 { range / sum } else { range / (2.0 - sum) };
    let sixth = if max == r {
        (g - b) / range
    } else if max == g {
        2.0 + (b - r) / range
    } else {
        4.0 + (r - g) / range
    };
    ((sixth / 6.0).rem_euclid(1.0), s, sum / 2.0)
}

fn from_hsl(h: f64, s: f64, l: f64) -> [f64; 3] {
    let high = if l <= 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let low = 2.0 * l - high;
    [h + 1.0 / 3.0, h, h - 1.0 / 3.0].map(|h| {
        let sixths = h.rem_euclid(1.0) * 6.0;
        if sixths < 1.0 {
            low + (high - low) * sixths
        } else if sixths < 3.0 {
            high
        } else if sixths < 4.0 {
            low + (high - low) * (4.0 - sixths)
        } else {
            low
        }
    })
}
