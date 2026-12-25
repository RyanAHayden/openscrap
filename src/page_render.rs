//! The page renderer: a [`Page`] drawn through vello, with its real pictures.
//!
//! As `research/gui-stack.md` picks: one vello scene per page ([`scene`]), rendered on the GPU
//! into a texture ([`Gpu`]); the editor shows that texture through egui, and a readback of it is
//! the page as an image ([`render_page`]).
//!
//! Pictures are named by the paths the project file keeps (`AutoPlay\Images\beach.jpg`, relative
//! to the project's `Resources` folder) or by paths in the user's install or their own files.
//! [`Images`] finds each one on disk, decodes it once and keeps it. A picture that cannot be found
//! or read is drawn as a placeholder, as the editor drew every picture before.
//!
//! A picture is drawn with its item's look ([`crate::model::PictureLook`]): mirrored by its flips,
//! then cut by its eraser (mirrored with it) and by its shape (not mirrored), each a mask
//! stretched over the frame ([`Images::mask`]).
//!
//! Text items are drawn here too, in their layer order among the pictures: parley lays the words
//! out ([`TextLayouts`]) and vello draws its glyph runs, turned with the item. Journal text wraps
//! inside its box; a caption is one line stretched to fill its box; ribbon text stands
//! along its curve ([`ribbon_path`]) from its start. An empty photo frame shows the original's prompt.
//! Fonts are the system's and the user's install's ([`font_folders_for`]), so a template's text is
//! drawn in the font it names.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use vello::kurbo::{Affine, Rect as KRect};
use vello::peniko::{
    Blob, Color, Extend, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality,
    Mix,
};
use vello::wgpu;
use vello::{AaConfig, AaSupport, Glyph, RenderParams, Renderer, RendererOptions, Scene};

use parley::fontique::FontInfoOverride;
use parley::{
    Alignment, AlignmentOptions, FontContext, FontFamily, FontFamilyName, FontWeight,
    GenericFamily, Layout, LayoutContext, LineHeight, PositionedLayoutItem, StyleProperty,
};

use crate::model::{ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, TextItem, TextKind};

/// The placeholder a picture that is not found is drawn with: a warm tone, far from the
/// blue-grey selected outline.
pub const PLACEHOLDER: [u8; 4] = [214, 200, 176, 255];

/// The fill of an empty photo frame (a template's photo slot with no file chosen yet): the
/// original's light grey, read from its own page images (the crafty template's `_pgImage_0.jpg`
/// shows 201,201,201 inside both frames).
pub const EMPTY_FRAME: [u8; 4] = [201, 201, 201, 255];

/// The prompt an empty photo frame shows, in two centred lines, level whatever the frame's turn,
/// as the original's page images show it.
pub const EMPTY_FRAME_PROMPT: &str = "Double-click to\nselect a photo";

/// The prompt's colour: 128 grey, as the running original draws it at 100% zoom
/// (`research/empty-frame-prompt.md`).
pub const EMPTY_FRAME_PROMPT_COLOUR: [u8; 4] = [128, 128, 128, 255];

/// The prompt's font: the running original's prompt has Arial's shapes and widths (Liberation
/// Sans, its metric twin, where Arial is not installed; the default sans-serif when neither is).
pub const EMPTY_FRAME_PROMPT_FONT: &str = "Arial, Liberation Sans";

/// The prompt's size in points in a frame of the crafty template's size: the running original's
/// prompt at 100% zoom is 71 page pixels to the em (its first line's ink 457 pixels wide) on a 200
/// pixels per inch page. In a frame of another size it is scaled ([`EMPTY_FRAME_PROMPT_BOX`]).
pub const EMPTY_FRAME_PROMPT_POINTS: f32 = 25.6;

/// The box (inches, width and height) the prompt at [`EMPTY_FRAME_PROMPT_POINTS`] fills: the
/// prompt is scaled with its frame, as if it were a 4:3 picture fitted inside it, keeping its
/// shape. The crafty template's 1038.4-pixel (5.192-inch) square frames give it full size; in the
/// running original (T27) a 727-pixel square frame draws it at 0.70, a 519-pixel one at 0.50, a
/// frame 1038 wide and 519 tall at 0.665 and one 519 wide and 1038 tall at 0.50.
pub const EMPTY_FRAME_PROMPT_BOX: (f64, f64) = (5.192, 5.192 * 0.75);

/// The distance between the prompt's two baselines, a multiple of its size: 67 page pixels in the
/// running original, which is 0.942 of the 71.1 page pixels of 25.6 pt at 200 per inch: less than
/// the font's own line height.
pub const EMPTY_FRAME_PROMPT_LINE_SPACING: f32 = 0.942;

/// How far below the frame's centre the point midway between the prompt's two baselines sits, a
/// multiple of its size: in the running original at full size the first baseline is 16 page
/// pixels above the centre and the second 51 below (T27 found F24's reading 27 pixels too high),
/// and the scaled prompts of smaller frames sit 0.21 to 0.23 of their size below.
pub const EMPTY_FRAME_PROMPT_DROP: f64 = 0.24;

/// Journal text's line spacing, a multiple of the font size: the original's default
/// (`<Spacing LineSpacing="1.2"/>`).
pub const JOURNAL_LINE_SPACING: f32 = 1.2;

/// Points per inch: text sizes are in points.
const POINTS_PER_INCH: f64 = 72.0;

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

fn color(c: Rgba) -> Color {
    Color::from_rgba8(c.r, c.g, c.b, c.a)
}

/// The transform from an item's own frame (0..w, 0..h in inches, unturned) to page pixels.
fn item_transform(p: &Placement, pixels_per_inch: f64) -> Affine {
    let (w, h) = (p.size.width, p.size.height);
    Affine::scale(pixels_per_inch)
        * Affine::translate((p.x + w / 2.0, p.y + h / 2.0))
        * Affine::rotate(p.rotation.to_radians())
        * Affine::translate((-w / 2.0, -h / 2.0))
}

/// Draw a picture stretched over a w x h box (inches) placed by `t`, or the placeholder.
fn draw_picture(s: &mut Scene, t: Affine, w: f64, h: f64, picture: Option<&Picture>) {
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
fn draw_with_look(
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

/// The page resolution a paper scrap's picture is tiled at: one picture pixel is one page pixel,
/// and the page model keeps inches, so the original's default 200 pixels per inch is used.
pub const PAPER_TILE_DPI: f64 = 200.0;

/// Fill a paper scrap's w x h box (inches) placed by `t` with its picture repeated at its own
/// pixel size ([`PAPER_TILE_DPI`]) from the scrap's top-left corner, turned with the scrap, as the
/// original tiles paper scraps; or the placeholder.
fn draw_tiled(s: &mut Scene, t: Affine, w: f64, h: f64, picture: Option<&Picture>) {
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

/// Lays text out with parley: the fonts on this machine, found once, and parley's scratch space.
pub struct TextLayouts {
    fonts: FontContext,
    layouts: LayoutContext<()>,
    /// Font folders already added.
    folders: Vec<PathBuf>,
    /// Picture folders whose fonts were already looked for.
    roots: Vec<PathBuf>,
}

/// The Windows family names (name 1 of the Windows platform's names, as Windows programs name
/// fonts) of each font in a TrueType or OpenType file or collection, English first. Empty when
/// the file cannot be read as one.
pub fn windows_family_names(data: &[u8]) -> Vec<String> {
    let u16_at = |at: usize| data.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    let u32_at =
        |at: usize| data.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    // A collection lists where each font starts; a single font starts at 0.
    let fonts: Vec<usize> = if data.starts_with(b"ttcf") {
        let count = u32_at(8).unwrap_or(0) as usize;
        (0..count.min(256)).filter_map(|i| u32_at(12 + 4 * i).map(|o| o as usize)).collect()
    } else {
        vec![0]
    };
    let mut out: Vec<String> = Vec::new();
    for font in fonts {
        let Some(tables) = u16_at(font + 4) else { continue };
        let name_table = (0..tables as usize).find_map(|i| {
            let record = font + 12 + 16 * i;
            (data.get(record..record + 4)? == b"name").then(|| u32_at(record + 8))?
        });
        let Some(table) = name_table.map(|o| o as usize) else { continue };
        let (Some(count), Some(strings)) = (u16_at(table + 2), u16_at(table + 4)) else { continue };
        let mut found: Vec<(bool, String)> = Vec::new();
        for i in 0..count as usize {
            let r = table + 6 + 12 * i;
            let fields: Option<Vec<u16>> = (0..6).map(|k| u16_at(r + 2 * k)).collect();
            let Some([platform, encoding, language, name, len, offset]) =
                fields.and_then(|f| <[u16; 6]>::try_from(f).ok())
            else {
                break;
            };
            // Windows names are UTF-16 in every encoding: symbol (0), Unicode BMP (1) and full (10).
            if platform != 3 || ![0, 1, 10].contains(&encoding) || name != 1 {
                continue;
            }
            let start = table + strings as usize + offset as usize;
            let Some(bytes) = data.get(start..start + len as usize) else { continue };
            let units: Vec<u16> =
                bytes.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect();
            let text = String::from_utf16_lossy(&units).trim().to_string();
            if !text.is_empty() {
                found.push((language != 0x409, text));
            }
        }
        found.sort_by_key(|(other, _)| *other);
        for (_, text) in found {
            if !out.contains(&text) {
                out.push(text);
            }
        }
    }
    out
}

/// Whether a file's name says it is a font file the page renderer reads.
fn is_font_file(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    ["ttf", "otf", "ttc"].iter().any(|f| ext.eq_ignore_ascii_case(f))
}

/// The font folders that go with a folder pictures are looked up in: its own `Fonts` folder, and
/// for an install inside a Wine prefix, the prefix's `windows/Fonts` folder, where the original's
/// installer puts its fonts (`research/install-layout.md`). Only folders that are there.
pub fn font_folders_for(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.join("Fonts")];
    // An install at <prefix>/drive_c/Program Files (x86)/Scrapbook MAX! 2.0: up to drive_c.
    if let Some(drive) = root.ancestors().find(|a| {
        a.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case("drive_c"))
    }) {
        out.push(drive.join("windows").join("Fonts"));
    }
    out.retain(|f| f.is_dir());
    out
}

impl std::fmt::Debug for TextLayouts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TextLayouts")
    }
}

impl Default for TextLayouts {
    fn default() -> Self {
        TextLayouts::new()
    }
}

impl TextLayouts {
    /// Find the fonts on this machine (the system's font folders).
    pub fn new() -> TextLayouts {
        TextLayouts {
            fonts: FontContext::new(),
            layouts: LayoutContext::new(),
            folders: Vec::new(),
            roots: Vec::new(),
        }
    }

    /// Use the fonts in this file too (TrueType or OpenType, one font or a collection): its
    /// family names, as text items name them. An error when it cannot be read or holds no font.
    pub fn add_font_file(&mut self, path: &Path) -> Result<Vec<String>, String> {
        let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let windows_names = windows_family_names(&data);
        let blob = Blob::from(data);
        let families = self.fonts.collection.register_fonts(blob.clone(), None);
        let mut names: Vec<String> = Vec::new();
        for (id, _) in families {
            if let Some(name) = self.fonts.collection.family_name(id)
                && !names.iter().any(|n| n == name)
            {
                names.push(name.to_string());
            }
        }
        // The original names a font by its Windows family name (`Ubuntu Light`), which can
        // differ from the family the font calls itself (`Ubuntu`): register it under that too.
        // Not for a collection: a name given here would name every font in it.
        let collection = blob.data().starts_with(b"ttcf");
        if !names.is_empty() && !collection {
            for windows in windows_names {
                if names.iter().any(|n| n.eq_ignore_ascii_case(&windows)) {
                    continue;
                }
                let info = FontInfoOverride { family_name: Some(&windows), ..Default::default() };
                self.fonts.collection.register_fonts(blob.clone(), Some(info));
                names.push(windows);
            }
        }
        if names.is_empty() {
            return Err(format!("{}: no font in it", path.display()));
        }
        Ok(names)
    }

    /// Use the fonts in this folder too (its `.ttf`, `.otf` and `.ttc` files, not its
    /// subfolders), once: the family names found, in file name order. A folder already added, or
    /// not there, adds none; a file that is not a font is passed over.
    pub fn add_font_folder(&mut self, folder: &Path) -> Vec<String> {
        if self.folders.iter().any(|f| f == folder) {
            return Vec::new();
        }
        // A folder not there (yet) is tried again next time.
        let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
        self.folders.push(folder.to_path_buf());
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_file() && is_font_file(p))
            .collect();
        files.sort();
        let mut names = Vec::new();
        for file in files {
            for name in self.add_font_file(&file).unwrap_or_default() {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names
    }

    /// Use the fonts that go with a folder pictures are looked up in ([`Images::add_root`]): the
    /// font folders [`font_folders_for`] finds for it, once per folder.
    pub fn add_fonts_for_root(&mut self, root: &Path) -> Vec<String> {
        if self.roots.iter().any(|r| r == root) {
            return Vec::new();
        }
        self.roots.push(root.to_path_buf());
        let mut names = Vec::new();
        for folder in font_folders_for(root) {
            names.extend(self.add_font_folder(&folder));
        }
        names
    }

    /// Lay `text` out in points: in the font family `font` (several names separated by commas are
    /// tried in order; the default sans-serif font when it is empty, or neither on this machine
    /// nor in a font file or folder added), `points` big, broken into lines no wider than `wrap`
    /// points (`None`: only at line breaks in the text), each line aligned as asked.
    #[allow(clippy::too_many_arguments)]
    pub fn layout(
        &mut self,
        text: &str,
        font: &str,
        points: f32,
        bold: bool,
        line_spacing: Option<f32>,
        wrap: Option<f32>,
        align: Alignment,
    ) -> Layout<()> {
        let mut b = self.layouts.ranged_builder(&mut self.fonts, text, 1.0, true);
        let sans = FontFamilyName::Generic(GenericFamily::SansSerif);
        let family = if font.trim().is_empty() {
            FontFamily::Single(sans)
        } else {
            // A list of names, separated by commas, is tried in order.
            let mut names: Vec<FontFamilyName> = font
                .split(',')
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .map(FontFamilyName::named)
                .collect();
            names.push(sans);
            FontFamily::List(names.into())
        };
        b.push_default(StyleProperty::FontFamily(family));
        b.push_default(StyleProperty::FontSize(points));
        if bold {
            b.push_default(StyleProperty::FontWeight(FontWeight::BOLD));
        }
        if let Some(spacing) = line_spacing {
            b.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(spacing)));
        }
        let mut l: Layout<()> = b.build(text);
        l.break_all_lines(wrap);
        l.align(align, AlignmentOptions::default());
        l
    }
}

thread_local! {
    /// The text layouts the page renderer uses on this thread: finding the fonts takes a while,
    /// so it is done once.
    static TEXT: RefCell<TextLayouts> = RefCell::new(TextLayouts::new());
}

/// Draw a laid-out text's glyph runs, placed by `t` (from layout points to page pixels).
fn draw_layout(s: &mut Scene, t: Affine, layout: &Layout<()>, colour: Color) {
    draw_lines(s, t, layout, colour, f32::INFINITY);
}

/// Draw a laid-out text's lines whose baseline is no lower than `bottom` (layout points), and
/// always the first.
fn draw_lines(s: &mut Scene, t: Affine, layout: &Layout<()>, colour: Color, bottom: f32) {
    for (n, line) in layout.lines().enumerate() {
        if n > 0 && line.metrics().baseline > bottom {
            break;
        }
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(run) = item else { continue };
            let font_run = run.run();
            let coords: Vec<i16> =
                font_run.normalized_coords().iter().map(|c| c.to_bits()).collect();
            s.draw_glyphs(font_run.font())
                .font_size(font_run.font_size())
                .transform(t)
                .normalized_coords(&coords)
                .brush(colour)
                .draw(
                    Fill::NonZero,
                    run.positioned_glyphs().map(|g| Glyph { id: g.id, x: g.x, y: g.y }),
                );
        }
    }
}

/// Draw a text item over its w x h box (inches) placed by `t`: journal text wrapped inside the
/// box from its top, only the lines whose baseline is inside the box (the original's page images
/// show whole lines, the words that do not fit left out), a caption
/// stretched to fill the box, ribbon text along its curve.
fn draw_text(s: &mut Scene, t: Affine, w: f64, h: f64, text: &TextItem, tl: &mut TextLayouts) {
    if text.text.trim().is_empty() {
        return;
    }
    let points = text.point_size.max(0.1) as f32;
    let colour = color(text.colour);
    // From layout points to the item's frame in inches.
    let to_inches = Affine::scale(1.0 / POINTS_PER_INCH);
    match text.kind {
        TextKind::Journal => {
            let wrap = (w * POINTS_PER_INCH) as f32;
            let l = tl.layout(
                &text.text,
                &text.font,
                points,
                false,
                Some(JOURNAL_LINE_SPACING),
                Some(wrap),
                Alignment::Start,
            );
            // Lines that end inside the box are drawn whole; the rest of the words are not shown.
            let bottom = (h * POINTS_PER_INCH) as f32;
            draw_lines(s, t * to_inches, &l, colour, bottom);
        }
        TextKind::Caption => {
            let l = tl.layout(&text.text, &text.font, points, true, None, None, Alignment::Start);
            let (lw, lh) = (f64::from(l.width()), f64::from(l.height()));
            if lw <= 0.0 || lh <= 0.0 {
                return;
            }
            let fill = Affine::scale_non_uniform(w / lw, h / lh);
            draw_layout(s, t * fill, &l, colour);
        }
        TextKind::Ribbon => {
            let l = tl.layout(&text.text, &text.font, points, false, None, None, Alignment::Start);
            let path = ribbon_path(&text.curve, w, h);
            draw_on_path(s, t, &l, colour, &path);
        }
    }
}

/// How many straight pieces each piece of a ribbon curve between two control points is drawn
/// with.
const RIBBON_STEPS: usize = 32;

/// A ribbon's curve in its item's frame (inches, 0..w and 0..h), as a line of many short
/// straight pieces: the smooth curve through its control points (`curve`, fractions of the box;
/// empty: the default arch from the bottom-left corner over the top middle to the bottom-right
/// corner, as the original gives new ribbon text).
pub fn ribbon_path(curve: &[(f64, f64)], w: f64, h: f64) -> Vec<(f64, f64)> {
    let arch = [(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)];
    let control: Vec<(f64, f64)> = if curve.len() >= 2 { curve.to_vec() } else { arch.to_vec() }
        .into_iter()
        .map(|(fx, fy)| (fx * w, fy * h))
        .collect();
    smooth_through(&control)
}

/// The smooth curve through these points (a Catmull-Rom spline, the original's smoothness 1),
/// as a line of short straight pieces.
fn smooth_through(p: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let n = p.len();
    if n < 3 {
        return p.to_vec();
    }
    // The direction the curve leaves each point in: along the line from the point before it to
    // the point after it (at the ends, towards the next or from the last).
    let tangent = |i: usize| {
        let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
        let k = if i == 0 || i == n - 1 { 1.0 } else { 0.5 };
        ((b.0 - a.0) * k, (b.1 - a.1) * k)
    };
    let mut out = vec![p[0]];
    for i in 0..n - 1 {
        let (p0, p1, m0, m1) = (p[i], p[i + 1], tangent(i), tangent(i + 1));
        for step in 1..=RIBBON_STEPS {
            let u = step as f64 / RIBBON_STEPS as f64;
            let (u2, u3) = (u * u, u * u * u);
            let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
            let h10 = u3 - 2.0 * u2 + u;
            let h01 = -2.0 * u3 + 3.0 * u2;
            let h11 = u3 - u2;
            out.push((
                h00 * p0.0 + h10 * m0.0 + h01 * p1.0 + h11 * m1.0,
                h00 * p0.1 + h10 * m0.1 + h01 * p1.1 + h11 * m1.1,
            ));
        }
    }
    out
}

/// The point at distance `d` along a line of straight pieces, and the angle of the piece it is on
/// (radians). Before the start or past the end, the line goes on straight.
fn point_along(path: &[(f64, f64)], d: f64) -> ((f64, f64), f64) {
    let mut left = d;
    // Only pieces with a length: a zero-length one has no direction.
    let pieces: Vec<usize> = (0..path.len().saturating_sub(1))
        .filter(|&i| (path[i + 1].0 - path[i].0).hypot(path[i + 1].1 - path[i].1) > 0.0)
        .collect();
    for (n, &i) in pieces.iter().enumerate() {
        let (a, b) = (path[i], path[i + 1]);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        if left <= len || n + 1 == pieces.len() {
            let f = left / len;
            let at = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            return (at, (b.1 - a.1).atan2(b.0 - a.0));
        }
        left -= len;
    }
    (path.first().copied().unwrap_or((0.0, 0.0)), 0.0)
}

/// How far below a ribbon's curve its letters' baseline sits, in ems of its font: 15 page pixels
/// for the crafty template's 166.7-pixel kawoszeh, measured in the running original at 100% zoom
/// (T26, `research/ribbon-text.md`).
pub const RIBBON_BASELINE_BELOW: f32 = 0.09;

/// Draw a one-line layout along a path in an item's frame (inches), placed on the page by `t`:
/// each glyph stands just below the path ([`RIBBON_BASELINE_BELOW`]), turned with it where its
/// middle is, and the words start at the path's start, as the original draws them.
fn draw_on_path(s: &mut Scene, t: Affine, layout: &Layout<()>, colour: Color, path: &[(f64, f64)]) {
    let start = 0.0;
    let Some(line) = layout.lines().next() else { return };
    let baseline = line.metrics().baseline;
    for item in line.items() {
        let PositionedLayoutItem::GlyphRun(run) = item else { continue };
        let font_run = run.run();
        let coords: Vec<i16> = font_run.normalized_coords().iter().map(|c| c.to_bits()).collect();
        for g in run.positioned_glyphs() {
            let half = f64::from(g.advance) / 2.0;
            let middle = start + (f64::from(g.x) + half) / POINTS_PER_INCH;
            let (at, angle) = point_along(path, middle);
            let below = RIBBON_BASELINE_BELOW * font_run.font_size();
            let place = t
                * Affine::translate(at)
                * Affine::rotate(angle)
                * Affine::scale(1.0 / POINTS_PER_INCH);
            s.draw_glyphs(font_run.font())
                .font_size(font_run.font_size())
                .transform(place)
                .normalized_coords(&coords)
                .brush(colour)
                .draw(
                    Fill::NonZero,
                    std::iter::once(Glyph { id: g.id, x: -half as f32, y: g.y - baseline + below }),
                );
        }
    }
}

/// How much an empty frame `w` by `h` inches scales its prompt: the largest that fits
/// [`EMPTY_FRAME_PROMPT_BOX`] inside it, keeping its shape.
pub fn empty_frame_prompt_scale(w: f64, h: f64) -> f64 {
    let (bw, bh) = EMPTY_FRAME_PROMPT_BOX;
    (w.abs() / bw).min(h.abs() / bh)
}

/// Draw an empty photo frame's prompt, level and centred on the frame's centre (`centre`, in
/// inches on the page), scaled by `scale` ([`empty_frame_prompt_scale`]).
fn draw_prompt(
    s: &mut Scene,
    centre: (f64, f64),
    scale: f64,
    pixels_per_inch: f64,
    tl: &mut TextLayouts,
) {
    let l = tl.layout(
        EMPTY_FRAME_PROMPT,
        EMPTY_FRAME_PROMPT_FONT,
        EMPTY_FRAME_PROMPT_POINTS,
        false,
        Some(EMPTY_FRAME_PROMPT_LINE_SPACING),
        None,
        Alignment::Center,
    );
    // Placed by its baselines: their midpoint a little below the frame's centre.
    let baselines: Vec<f64> = l.lines().map(|line| f64::from(line.metrics().baseline)).collect();
    let middle = match (baselines.first(), baselines.last()) {
        (Some(a), Some(b)) => (a + b) / 2.0,
        _ => 0.0,
    };
    let drop = EMPTY_FRAME_PROMPT_DROP * f64::from(EMPTY_FRAME_PROMPT_POINTS);
    let lw = f64::from(l.width());
    let t = Affine::scale(pixels_per_inch)
        * Affine::translate(centre)
        * Affine::scale(scale / POINTS_PER_INCH)
        * Affine::translate((-lw / 2.0, -middle + drop));
    let [r, g, b, a] = EMPTY_FRAME_PROMPT_COLOUR;
    draw_layout(s, t, &l, Color::from_rgba8(r, g, b, a));
}

/// The vello scene of a page at this many pixels per inch: the background paper, then each paper,
/// photo, embellishment and text, bottom first, each turned with its item.
pub fn scene(page: &Page, images: &mut Images, pixels_per_inch: f64) -> Scene {
    TEXT.with(|tl| scene_with(page, images, &mut tl.borrow_mut(), pixels_per_inch))
}

/// [`scene`], laying text out with these text layouts.
pub fn scene_with(
    page: &Page,
    images: &mut Images,
    text_layouts: &mut TextLayouts,
    pixels_per_inch: f64,
) -> Scene {
    // The fonts of the user's install (found where its pictures are) as well as the system's.
    for root in images.roots() {
        text_layouts.add_fonts_for_root(root);
    }
    let mut s = Scene::new();
    let (pw, ph) = (page.size.width, page.size.height);
    let root = Affine::scale(pixels_per_inch);
    let page_box = KRect::new(0.0, 0.0, pw, ph);
    match &page.background {
        Paper::Solid(c) => s.fill(Fill::NonZero, root, color(*c), None, &page_box),
        Paper::Image(source) => {
            let pic = images.get(source);
            draw_picture(&mut s, root, pw, ph, pic.as_ref());
        }
    }
    for item in page.items() {
        let p = &item.placement;
        let t = item_transform(p, pixels_per_inch);
        let (w, h) = (p.size.width, p.size.height);
        match &item.kind {
            ItemKind::Paper { paper: Paper::Solid(c) } => {
                s.fill(Fill::NonZero, t, color(*c), None, &KRect::new(0.0, 0.0, w, h));
            }
            ItemKind::Photo { source } if source.is_empty() => {
                let [r, g, b, a] = EMPTY_FRAME;
                let fill = Color::from_rgba8(r, g, b, a);
                s.fill(Fill::NonZero, t, fill, None, &KRect::new(0.0, 0.0, w, h));
                let centre = (p.x + w / 2.0, p.y + h / 2.0);
                let scale = empty_frame_prompt_scale(w, h);
                draw_prompt(&mut s, centre, scale, pixels_per_inch, text_layouts);
            }
            ItemKind::Paper { paper: Paper::Image(source) } => {
                let pic = images.get(source);
                draw_with_look(&mut s, t, w, h, &item.look, images, |s, t| {
                    draw_tiled(s, t, w, h, pic.as_ref())
                });
            }
            ItemKind::Photo { source }
            | ItemKind::Embellishment { source } => {
                let pic = images.get(source);
                draw_with_look(&mut s, t, w, h, &item.look, images, |s, t| {
                    draw_picture(s, t, w, h, pic.as_ref())
                });
            }
            ItemKind::Text(text) => draw_text(&mut s, t, w, h, text, text_layouts),
        }
    }
    s
}

/// The page's size in pixels at this many pixels per inch (at least 1 x 1).
pub fn pixel_size(page: &Page, pixels_per_inch: f64) -> (u32, u32) {
    let px = |inches: f64| ((inches * pixels_per_inch).round() as u32).max(1);
    (px(page.size.width), px(page.size.height))
}

/// A GPU device with a vello renderer on it.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    renderer: Renderer,
}

impl std::fmt::Debug for Gpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Gpu")
    }
}

impl Gpu {
    /// A vello renderer on this device (the editor passes egui's, so both share it).
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Result<Gpu, String> {
        let options =
            RendererOptions { antialiasing_support: AaSupport::area_only(), ..Default::default() };
        let renderer = Renderer::new(&device, options).map_err(|e| e.to_string())?;
        Ok(Gpu { device, queue, renderer })
    }

    /// A device of its own, with no window: for export and tests. An error when this machine has
    /// no GPU adapter (nor a software one).
    pub fn headless() -> Result<Gpu, String> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .map_err(|e| format!("no GPU adapter: {e}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("openscrap page renderer"),
            ..Default::default()
        }))
        .map_err(|e| format!("no GPU device: {e}"))?;
        Gpu::new(device, queue)
    }

    /// A texture vello can render a page into and egui can show: `Rgba8Unorm`, so egui samples
    /// the colours as written (an sRGB view would darken the page, see `research/gui-stack.md`).
    pub fn texture(&self, width: u32, height: u32) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("page"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    /// Render a scene into a texture made by [`Gpu::texture`], over white.
    pub fn render(&mut self, scene: &Scene, texture: &wgpu::Texture) -> Result<(), String> {
        let view = texture.create_view(&Default::default());
        let size = texture.size();
        let params = RenderParams {
            base_color: Color::WHITE,
            width: size.width,
            height: size.height,
            antialiasing_method: AaConfig::Area,
        };
        self.renderer
            .render_to_texture(&self.device, &self.queue, scene, &view, &params)
            .map_err(|e| e.to_string())
    }

    /// The texture's pixels, read back from the GPU.
    pub fn read_back(&self, texture: &wgpu::Texture) -> Result<image::RgbaImage, String> {
        let wgpu::Extent3d { width: w, height: h, .. } = texture.size();
        let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("page readback"),
            size: u64::from(row) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| {
            if let Err(e) = r {
                eprintln!("page readback: {e}");
            }
        });
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = slice.get_mapped_range().map_err(|e| format!("page readback: {e}"))?;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as usize {
            let start = y * row as usize;
            out.extend_from_slice(&data[start..start + (w * 4) as usize]);
        }
        drop(data);
        buffer.unmap();
        image::RgbaImage::from_raw(w, h, out).ok_or_else(|| "page readback: short".to_string())
    }
}

/// A page as an image at this many pixels per inch, through vello on this GPU.
pub fn render_page(
    gpu: &mut Gpu,
    page: &Page,
    images: &mut Images,
    pixels_per_inch: f64,
) -> Result<image::RgbaImage, String> {
    let (w, h) = pixel_size(page, pixels_per_inch);
    let texture = gpu.texture(w, h);
    gpu.render(&scene(page, images, pixels_per_inch), &texture)?;
    gpu.read_back(&texture)
}
