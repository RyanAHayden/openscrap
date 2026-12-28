//! Load the page model from a project file and save it back.
//!
//! The project file ([`crate::project::Document`]) keeps page pixels and corner
//! points; the page model ([`crate::model::Page`]) keeps inches, a top-left
//! placement and a clockwise rotation. [`ProjectPages::load`] turns each project
//! page into a page model; [`ProjectPages::save`] turns the page models back into
//! a project file.
//!
//! The file holds much more than the page model does (text's shadows, fills and
//! outlines, object names, kinds of text, groups, objects this reader does not
//! know). Those are kept aside at load, keyed by item id, and written back as they
//! were. An item whose placement and content did not change is written exactly as
//! read, so loading and saving an untouched project gives the same bytes.
//!
//! What the page model has, and how it maps:
//! - The page's size, with the unit it is given in and the resolution; its background's colour,
//!   picture and transparency. A resolution changed since the load leaves the objects' pixels as
//!   they were read ([`LoadedPage::as_read`]).
//! - Photos, paper scraps and embellishments (object type 3) become
//!   [`ItemKind::Photo`], [`ItemKind::Paper`] (with [`Paper::Image`]) and
//!   [`ItemKind::Embellishment`].
//! - Captions, journal text and ribbon text become [`ItemKind::Text`]: the words,
//!   the font family, the size in points (the file's font height is in page
//!   pixels), the fill's first colour and which of the three it is
//!   ([`TextKind`]). New text of each kind is saved as the original writes a
//!   caption, journal text or ribbon text it adds itself.
//! - A picture's look ([`crate::model::PictureLook`]): its flips and crop come from its two
//!   matrices (the original draws by those, and may leave `FlipX`/`FlipY` at 0 beside a mirrored
//!   one), its transparency, shape, eraser, shadow and colour change from their attributes.
//!   What changed is written back; the rest stays as read.
//! - A text's look ([`crate::model::TextStyle`]): its fill, outline, font style, alignment and
//!   spacing, a ribbon's smoothness, connected ends and overlap mode; and its shadow, as a
//!   picture's. What changed is written back. A shown outline has an `<OutlinePipeline>` element
//!   beside `<Outline>`: journal and ribbon text keep the thickness there, a caption draws by
//!   `<Outline>`'s own `Thickness`, a part of the font's height.
//! - The page's global shadow, which each object marked global has a copy of.
//! - A caption's box runs from the ends of its top line to the ends of its bottom
//!   line; ribbon text's box is the unrotated bounds of its curve.
//! - Groups keep their box and are loaded with their members laid out flat on the page, in
//!   order ([`crate::model::Group`]). On save the members are put back inside, at the layer of
//!   the lowest one (members moved apart in the stack come back together). When
//!   a member moved and the group's box did not, the box is refitted round its
//!   members, keeping the box's turn. A group whose items were all removed is
//!   dropped; one that had no items to begin with is kept as read.
//! - Which objects are pinned and which are locked.
//! - Objects of a kind this reader does not know are kept aside, and saved just
//!   above the item that was below them.
//!
//! When an item's placement changed, all of its points (corners, caption lines,
//! ribbon curve) are moved, scaled and turned from the old box to the new one.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::gallery;
use crate::model::{
    self, Item, ItemId, ItemKind, OverlapMode, PATTERN_AS_IS, Paper, Placement, Resolution, Rgba,
    Size, SizeUnit, TextAlign, TextFill, TextItem, TextKind, TextStyle,
};
use crate::project::{
    AdjustColor, Caption, Document, Element, Eraser, Fill, Font, HexColour, Image,
    InteractiveRectangle, JournalText, Matrix, Object, ObjectBody, Outline, Picture, PictureKind,
    Point, PublishLocations, RectangleSettings, RibbonText, Segments, Shadow, SmoothedLine,
    Transforms,
};
use crate::text_metrics;

mod copied;
mod groups;
mod pattern;
mod rescale;

pub use groups::Group;
use groups::{GroupSource, Kept};

/// Points per inch, for font sizes.
const POINTS_PER_INCH: f64 = 72.0;

/// The `ResolutionUnit` of a resolution in pixels per centimetre.
const PER_CM: i32 = 1;

/// The resolution a page gets when its file gives none.
pub const DEFAULT_DPI: f64 = 200.0;

/// Finds the file on the disk of a picture that is named as a project file names it.
pub type FindFile<'a> = &'a dyn Fn(&str) -> Option<PathBuf>;

/// What can stop a page model from being saved to a project file.
#[derive(Debug, Clone, PartialEq)]
pub enum SaveError {
    /// A paper scrap of plain colour: the project file only knows paper scraps
    /// that are pictures.
    SolidPaperScrap { page: usize, item: ItemId },
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::SolidPaperScrap { page, item } => write!(
                f,
                "page {}: item {} is a paper scrap of plain colour, which a project file cannot hold",
                page + 1,
                item.0
            ),
        }
    }
}

impl std::error::Error for SaveError {}

/// One project page as a page model, with what the page model does not hold.
#[derive(Debug, Clone)]
pub struct LoadedPage {
    /// The page model: size in inches, background and items.
    pub page: model::Page,
    /// The page as read (or a new blank one), for what the page model lacks.
    source: crate::project::Page,
    /// The pixels per inch the page was read at: what `sources` and `group_sources` go by. The
    /// page's own may have changed since ([`LoadedPage::dpi`]).
    dpi: f64,
    /// The page model as loaded, to tell what changed.
    loaded_size: (Size, SizeUnit, Resolution),
    loaded_background: Paper,
    loaded_colour: Rgba,
    loaded_opacity: f64,
    loaded_global_shadow: model::ShadowStyle,
    /// Each loaded or pasted item's object as read, and its kind and placement then.
    sources: BTreeMap<ItemId, Source>,
    /// Each loaded or pasted group as read.
    group_sources: BTreeMap<ItemId, GroupSource>,
    /// The objects the page model does not show, in file order.
    kept: Vec<Kept>,
}

#[derive(Debug, Clone)]
struct Source {
    object: Object,
    kind: ItemKind,
    placement: Placement,
    look: model::PictureLook,
}

/// An object copied from a page, to paste on that page or another: an item, or a group with all in
/// it.
#[derive(Debug, Clone)]
pub struct CopiedItem {
    /// A page with only this object on it.
    page: model::Page,
    /// The object as the project file would hold it, with what the page model does not show;
    /// `None` for one from a lone page, or that no file can hold.
    object: Option<Object>,
    /// The pixels per inch of the page it is from.
    dpi: f64,
}

impl CopiedItem {
    /// A copy of an object of a page that is in no project. `None` when it is not on the page.
    pub fn new(page: &model::Page, id: ItemId) -> Option<CopiedItem> {
        page.placement(id)?;
        let mut only = page.clone();
        for other in page.objects() {
            if other != id {
                only.remove_object(other);
            }
        }
        Some(CopiedItem { dpi: only.dpi(), page: only, object: None })
    }

    /// Put it on top of a page of `dpi` pixels per inch, `shift` pixels right and down of where it
    /// was. Like the original, it keeps its place and size in pixels, and a global shadow that is
    /// on takes the page's settings.
    pub fn paste_on(&self, page: &mut model::Page, dpi: f64, shift: f64) -> ItemId {
        let scale = self.dpi / dpi;
        let place = |was: Placement| Placement {
            x: was.x * scale + shift / dpi,
            y: was.y * scale + shift / dpi,
            size: Size::new(was.size.width * scale, was.size.height * scale),
            rotation: was.rotation,
        };
        // The new id of each item and group.
        let mut ids = BTreeMap::new();
        let mut last = ItemId(0);
        for item in self.page.items() {
            last = paste_item_on(page, item, place(item.placement), scale);
            ids.insert(item.id, last);
        }
        for group in self.page.groups() {
            let members = group.members.iter().filter_map(|id| ids.get(id).copied()).collect();
            let name = match self.page.parent(group.id) {
                Some(_) => group.name.clone(),
                None => page.free_group_name(&group.name),
            };
            last = page.add_group(name, place(group.placement), members);
            ids.insert(group.id, last);
        }
        for (was, id) in ids {
            page.set_pinned(id, self.page.is_pinned(was));
            page.set_locked(id, self.page.is_locked(was));
        }
        // The outermost group comes after those inside it.
        last
    }
}

/// Put a copy of an item on top of a page, here, its lengths in pixels kept by `scale`.
fn paste_item_on(page: &mut model::Page, item: &Item, placement: Placement, scale: f64) -> ItemId {
    let mut kind = item.kind.clone();
    if let ItemKind::Text(text) = &mut kind {
        text.point_size *= scale;
        let style = &mut text.style;
        style.outline.thickness *= scale;
        style.below_curve *= scale;
        style.fill_place = style.fill_place.map(|v| v * scale);
    }
    let mut look = item.look.clone();
    if look.shadow.global && look.shadow.enabled {
        look.shadow.style = page.global_shadow;
    } else {
        look.shadow.style.distance *= scale;
        look.shadow.style.blur *= scale;
    }
    let id = page.add(kind, placement);
    let _ = page.set_look(id, look);
    id
}

/// A whole project as page models.
#[derive(Debug, Clone)]
pub struct ProjectPages {
    /// The project's pages, in order. Push [`LoadedPage::new`] to add a page;
    /// remove one to drop it.
    pub pages: Vec<LoadedPage>,
    /// The file as read, for everything outside the pages.
    document: Document,
}

impl ProjectPages {
    /// The page models of a project file.
    pub fn load(document: &Document) -> ProjectPages {
        let pages = document.pages.iter().map(LoadedPage::load).collect();
        let mut document = document.clone();
        document.pages.clear();
        ProjectPages { pages, document }
    }

    /// Where the project was last published; `None` when its file does not say.
    pub fn publish_locations(&self) -> Option<&PublishLocations> {
        self.document.publish_locations.as_ref()
    }

    /// The same, to write a place in.
    pub fn publish_locations_mut(&mut self) -> &mut PublishLocations {
        self.document.publish_locations.get_or_insert_default()
    }

    /// The project file with these page models in it. Untouched pages and items
    /// are written as they were read.
    ///
    /// New pictures get no source size (`SourceWidth="0"`): the original fills
    /// it in when it opens the file. Use [`ProjectPages::save_in`] to write it. A new picture's
    /// crop offset and flips are counted in its pixels, so they need `save_in` too.
    pub fn save(&self) -> Result<Document, SaveError> {
        self.save_with(&|_| None)
    }

    /// Like [`ProjectPages::save`], for a project kept in `folder` (the folder
    /// that holds the `.sbm` file and `Resources`): a new picture gets its
    /// file's pixel size as its source size, as the original writes. A picture
    /// file that cannot be read (or is no picture) gets none.
    pub fn save_in(&self, folder: &Path) -> Result<Document, SaveError> {
        self.save_with(&|name| Some(in_resources(folder, name)))
    }

    fn save_with(&self, files: FindFile<'_>) -> Result<Document, SaveError> {
        let mut doc = self.document.clone();
        for (i, page) in self.pages.iter().enumerate() {
            doc.pages.push(page.save(i, files)?);
        }
        Ok(doc)
    }
}

impl LoadedPage {
    /// A new page for a project, from a page model.
    pub fn new(name: &str, page: model::Page) -> LoadedPage {
        let source = crate::project::Page::new(name, page.size.width, page.size.height, page.dpi());
        let mut loaded = LoadedPage::load(&source);
        loaded.page = page;
        loaded
    }

    /// A new empty white page of another page's size and resolution.
    pub fn blank_like(name: &str, other: &LoadedPage) -> LoadedPage {
        let size = other.page.size;
        let mut page = crate::project::Page::new(name, size.width, size.height, other.dpi());
        other.write_size(&mut page);
        LoadedPage::load(&page)
    }

    /// How many pixels the page has.
    pub fn area(&self) -> f64 {
        self.page.size.width * self.page.size.height * self.dpi() * self.dpi()
    }

    /// Give the page this name.
    pub fn set_name(&mut self, name: &str) {
        self.source.name = name.to_string();
    }

    /// Name no thumbnail for the page: the one it names is another page's.
    pub fn forget_thumbnail(&mut self) {
        self.source.thumbnail.clear();
    }

    /// A copy of an object of the page, with all it holds. `files` finds a new
    /// picture's file, to read its size from.
    pub fn copy_item(&self, id: ItemId, files: FindFile<'_>) -> Option<CopiedItem> {
        let copied = CopiedItem::new(&self.page, id)?;
        let (z, page) = (self.layers(), self.as_read());
        let saver = Saver { page: &page, z: &z, dpi: self.dpi, index: 0, files };
        let object = saver.object(id, &mut self.names()).ok();
        Some(CopiedItem { object, ..copied })
    }

    /// Put a copied object on top of the page, `shift` page pixels right and down of where it was,
    /// and give back its new id. Like the original, it keeps its name when no other object of the
    /// page has it, its place and size in pixels, and a global shadow that is on takes the page's
    /// settings.
    pub fn paste_item(&mut self, copied: &CopiedItem, shift: f64) -> ItemId {
        if let Some(object) = &copied.object {
            let mut object = object.clone();
            self.fit_to_page(&mut object, shift);
            if let Some(id) = self.add_tree(&object) {
                return id;
            }
        }
        let dpi = self.dpi();
        copied.paste_on(&mut self.page, dpi, shift)
    }

    /// The page's pixels per inch.
    pub fn dpi(&self) -> f64 {
        self.page.dpi()
    }

    /// The page's tab text ("Page 1").
    pub fn name(&self) -> &str {
        &self.source.name
    }

    fn load(source: &crate::project::Page) -> LoadedPage {
        let given = source.size.resolution > 0.0;
        let pixels = if given { source.size.resolution } else { DEFAULT_DPI };
        let per_cm = given && source.size.resolution_unit == PER_CM;
        let resolution = Resolution { pixels, per_cm };
        let dpi = resolution.dpi();
        let size = Size::new(source.width / dpi, source.height / dpi);
        let mut page = model::Page::new(size);
        page.resolution = resolution;
        page.size_unit = match source.size.height_width_unit {
            0 => SizeUnit::Pixels,
            2 => SizeUnit::Centimeters,
            _ => SizeUnit::Inches,
        };
        let background = &source.background;
        let picture = Some(background.image_file.clone()).filter(|file| !file.is_empty());
        let colour = background.color.rgba().unwrap_or(Rgba::WHITE);
        page.set_background(colour, picture, background.show_image);
        page.background_look.opacity = (background.image_alpha / 255.0).clamp(0.0, 1.0);
        page.background_tiled = source.background.tile_image;
        page.global_shadow = shadow_style(&source.shadow, dpi);
        let mut source = source.clone();
        let objects = std::mem::take(&mut source.objects);
        let mut loaded = LoadedPage {
            loaded_size: (size, page.size_unit, page.resolution),
            loaded_background: page.background.clone(),
            loaded_colour: page.colour(),
            loaded_opacity: page.background_look.opacity,
            loaded_global_shadow: page.global_shadow,
            page,
            source,
            dpi,
            sources: BTreeMap::new(),
            group_sources: BTreeMap::new(),
            kept: Vec::new(),
        };
        loaded.add_objects(&objects);
        loaded
    }

    fn save(&self, index: usize, files: FindFile<'_>) -> Result<crate::project::Page, SaveError> {
        let mut out = self.source.clone();
        let dpi = self.dpi;

        self.write_size(&mut out);
        self.write_background(&mut out.background);
        let (z, page) = (self.layers(), self.as_read());
        if page.page.global_shadow != self.loaded_global_shadow {
            write_shadow_style(&mut out.shadow, &page.page.global_shadow, dpi);
        }

        let saver = Saver { page: &page, z: &z, dpi, index, files };
        out.objects = saver.objects(None, &mut self.names())?;
        Ok(out)
    }

    /// Write the page's size and resolution, when they changed.
    fn write_size(&self, out: &mut crate::project::Page) {
        let (size, unit, resolution) = (self.page.size, self.page.size_unit, self.page.resolution);
        if (size, unit, resolution) == self.loaded_size {
            let read = &self.source;
            (out.width, out.height, out.size) = (read.width, read.height, read.size.clone());
            return;
        }
        let dpi = resolution.dpi();
        (out.width, out.height) = ((size.width * dpi).round(), (size.height * dpi).round());
        let per_unit = unit.pixels(resolution);
        out.size = crate::project::PageSizeData {
            width: model::stated_length(out.width, per_unit),
            height: model::stated_length(out.height, per_unit),
            resolution: resolution.pixels,
            resolution_unit: if resolution.per_cm { PER_CM } else { 0 },
            height_width_unit: match unit {
                SizeUnit::Pixels => 0,
                SizeUnit::Inches => 1,
                SizeUnit::Centimeters => 2,
            },
        };
    }

    /// Write what changed in the page's background. As in the original, a picture that is turned
    /// off is still named.
    fn write_background(&self, out: &mut crate::project::Background) {
        let (page, look) = (&self.page, &self.page.background_look);
        if page.colour() != self.loaded_colour {
            out.color = HexColour::from_rgba(page.colour());
        }
        if page.background != self.loaded_background {
            out.show_image = matches!(page.background, Paper::Image(_));
        }
        match (&page.background, &look.turned_off) {
            (Paper::Image(file), _) | (Paper::Solid(_), Some(file)) => {
                out.image_file = file.clone();
            }
            (Paper::Solid(_), None) => {}
        }
        if look.opacity != self.loaded_opacity {
            // Cut down, as the original does: 50% transparency is 127.
            out.image_alpha = (look.opacity * 255.0 + 1e-6).floor().clamp(0.0, 255.0);
        }
        out.tile_image = page.background_tiled;
    }
}

// ---------------------------------------------------------------- loading

/// Add the item an object is to a page, on top. `None` for a kind the page model does not show.
fn add_object(page: &mut model::Page, object: &Object, dpi: f64) -> Option<(ItemId, Source)> {
    let (kind, placement) = item_of(object, dpi)?;
    let id = page.add(kind.clone(), placement);
    let global = object.global_shadow_enabled;
    let look = match &object.body {
        ObjectBody::Picture(p) => Some(picture_look(p, global, dpi)),
        text => text_shadow(text).map(|shadow| model::PictureLook {
            shadow: shadow_of(shadow, global, dpi),
            ..model::PictureLook::default()
        }),
    };
    if let Some(look) = look {
        let _ = page.set_look(id, look);
    }
    let item = page.get(id);
    let placement = item.map(|i| i.placement).unwrap_or(placement);
    let look = item.map(|i| i.look.clone()).unwrap_or_default();
    Some((id, Source { object: object.clone(), kind, placement, look }))
}

/// How a picture object shows its picture. A shape or eraser that is not applied, or names no
/// file, is left out.
fn picture_look(picture: &Picture, global: bool, dpi: f64) -> model::PictureLook {
    let image = &picture.image;
    let mask = |apply: bool, invert: bool, file: &str| {
        (apply && !file.is_empty()).then(|| model::Mask { source: file.to_string(), invert })
    };
    let (flip_x, flip_y, crop) = shown_part(&image.transforms);
    let ((flip_x, flip_y), pattern) = match image.kind {
        PictureKind::PaperScrap => pattern::read(&image.transforms),
        _ => ((flip_x, flip_y), PATTERN_AS_IS),
    };
    let adjust = &picture.adjust_color;
    model::PictureLook {
        crop,
        opacity: (image.alpha / 255.0).clamp(0.0, 1.0),
        shadow: shadow_of(&picture.shadow, global, dpi),
        adjust: model::AdjustColour {
            enabled: adjust.enabled,
            hue: adjust.hue,
            hue_relative: adjust.relative_hue != 0.0,
            saturation: adjust.saturation,
            saturation_relative: adjust.relative_saturation != 0.0,
            lightness: adjust.lightness,
        },
        flip_x,
        flip_y,
        shape: mask(image.apply_shape, image.invert_shape, &image.shape_file),
        eraser: image.eraser.as_ref().and_then(|e| mask(e.apply, e.invert, &e.file)),
        pattern,
    }
}

/// Which part of its picture a transform shows: mirrored left to right, top to bottom, and the
/// crop. The crop's offset is in picture pixels; with no picture size it is unknown, and 0.
fn shown_part(t: &Transforms) -> (bool, bool, model::Crop) {
    let part = |pixels: f64, size: Option<f64>| match size {
        Some(size) if size > 0.0 => pixels / size,
        _ => 0.0,
    };
    let m = &t.crop_matrix;
    let crop = model::Crop {
        x: part(m.tx, t.source_width),
        y: part(m.ty, t.source_height),
        width: m.sx,
        height: m.sy,
    };
    (t.preadjust_matrix.sx < 0.0, t.preadjust_matrix.sy < 0.0, crop)
}

/// Make a transform show this part of its picture, whose size it already has.
fn write_shown_part(t: &mut Transforms, (flip_x, flip_y, crop): (bool, bool, model::Crop)) {
    let (w, h) = (t.source_width.unwrap_or(0.0), t.source_height.unwrap_or(0.0));
    let m = &mut t.preadjust_matrix;
    if flip_x != (m.sx < 0.0) {
        t.flip_x = flip_x;
        (m.sx, m.tx) = (-m.sx, 0.0);
    }
    if flip_y != (m.sy < 0.0) {
        t.flip_y = flip_y;
        (m.sy, m.ty) = (-m.sy, 0.0);
    }
    if flip_x {
        m.tx = w;
    }
    if flip_y {
        m.ty = h;
    }
    t.crop_scale_x = as_written(crop.width);
    t.crop_scale_y = as_written(crop.height);
    let m = &mut t.crop_matrix;
    (m.sx, m.tx) = (t.crop_scale_x, as_written(crop.x * w));
    (m.sy, m.ty) = (t.crop_scale_y, as_written(crop.y * h));
}

/// An object's shadow in the page model.
fn shadow_of(shadow: &Shadow, global: bool, dpi: f64) -> model::Shadow {
    model::Shadow { enabled: shadow.enabled, global, style: shadow_style(shadow, dpi) }
}

/// A shadow's settings in the page model's units. The file's angle is a quarter turn more than
/// the dialog's, in radians; its lengths are page pixels.
fn shadow_style(shadow: &Shadow, dpi: f64) -> model::ShadowStyle {
    let default = model::ShadowStyle::default();
    let degrees = shadow.angle.to_degrees() - 90.0;
    // The file's radians give 314.99999999999994 for the dialog's 315.
    let whole = degrees.round();
    let degrees = if (degrees - whole).abs() < 1e-6 { whole } else { degrees };
    model::ShadowStyle {
        angle: degrees.rem_euclid(360.0),
        distance: shadow.distance / dpi,
        blur: shadow.blur_radius / dpi,
        colour: shadow.color.rgba().unwrap_or(default.colour),
    }
}

fn write_shadow_style(shadow: &mut Shadow, style: &model::ShadowStyle, dpi: f64) {
    shadow.angle = as_written((style.angle + 90.0).to_radians());
    shadow.distance = as_written(style.distance * dpi);
    shadow.blur_radius = as_written(style.blur * dpi);
    shadow.color = HexColour::from_rgba(style.colour);
}

fn text_shadow(body: &ObjectBody) -> Option<&Shadow> {
    match body {
        ObjectBody::Caption(c) => Some(&c.shadow),
        ObjectBody::JournalText(j) => Some(&j.shadow),
        ObjectBody::RibbonText(r) => Some(&r.shadow),
        _ => None,
    }
}

/// An object's shadow, a picture's or a text's.
fn object_shadow(body: &mut ObjectBody) -> Option<&mut Shadow> {
    match body {
        ObjectBody::Picture(p) => Some(&mut p.shadow),
        ObjectBody::Caption(c) => Some(&mut c.shadow),
        ObjectBody::JournalText(j) => Some(&mut j.shadow),
        ObjectBody::RibbonText(r) => Some(&mut r.shadow),
        ObjectBody::Group(_) | ObjectBody::Other { .. } => None,
    }
}

/// The name a new object of this kind gets, before its number.
fn default_name(body: &ObjectBody) -> &'static str {
    match body {
        ObjectBody::Caption(_) => "Caption",
        ObjectBody::JournalText(_) => "Journal Text",
        ObjectBody::RibbonText(_) => "Ribbon Text",
        ObjectBody::Picture(p) => match p.image.kind {
            PictureKind::Embellishment => "Embellishment",
            PictureKind::PaperScrap => "Paper Scrap",
            _ => "Photo",
        },
        ObjectBody::Group(_) => "Group",
        ObjectBody::Other { .. } => "Object",
    }
}

/// The page-model kind and placement of an object, or `None` for a kind the
/// page model does not show (groups are handled by the caller).
fn item_of(object: &Object, dpi: f64) -> Option<(ItemKind, Placement)> {
    match &object.body {
        ObjectBody::Picture(p) => {
            let file = p.image.file.clone();
            let kind = match p.image.kind {
                PictureKind::Photo => ItemKind::Photo { source: file },
                PictureKind::PaperScrap => ItemKind::Paper { paper: Paper::Image(file) },
                PictureKind::Embellishment => ItemKind::Embellishment { source: file },
                PictureKind::Other(_) => return None,
            };
            Some((kind, corners_placement(&p.rectangle.points, dpi)))
        }
        ObjectBody::Caption(c) => {
            let placement = corners_placement(&caption_corners(c), dpi);
            let mut kind = text_kind(TextKind::Caption, &c.text, &c.font, &c.fill, object, dpi);
            if let ItemKind::Text(t) = &mut kind {
                t.bendable = c.rectangle_mode == 0;
                t.style.smoothness = c.top.smoothness;
                if t.bendable {
                    t.lines = caption_lines(c, &placement, dpi);
                }
            }
            Some((kind, placement))
        }
        ObjectBody::JournalText(j) => {
            let kind = text_kind(TextKind::Journal, &j.text, &j.font, &j.fill, object, dpi);
            Some((kind, corners_placement(&j.rectangle.points, dpi)))
        }
        ObjectBody::RibbonText(r) => {
            let mut kind = text_kind(TextKind::Ribbon, &r.text, &r.font, &r.fill, object, dpi);
            let (placement, curve) = ribbon_placement(&r.curve.points, dpi);
            if let ItemKind::Text(t) = &mut kind {
                t.curve = curve;
            }
            Some((kind, placement))
        }
        ObjectBody::Group(_) | ObjectBody::Other { .. } => None,
    }
}

fn text_kind(
    kind: TextKind,
    text: &str,
    font: &Font,
    fill: &Fill,
    object: &Object,
    dpi: f64,
) -> ItemKind {
    ItemKind::Text(TextItem {
        text: text.to_string(),
        font: font.typeface.clone(),
        point_size: font.height.abs() / dpi * POINTS_PER_INCH,
        colour: fill.color_one.rgba().unwrap_or(Rgba::BLACK),
        kind,
        curve: Vec::new(),
        bendable: false,
        lines: model::CaptionLines::default(),
        style: text_style(object, dpi),
    })
}

/// The parts of a text object that every kind has.
fn text_parts(body: &mut ObjectBody) -> Option<(&mut Fill, &mut Outline, &mut Font)> {
    match body {
        ObjectBody::Caption(c) => Some((&mut c.fill, &mut c.outline, &mut c.font)),
        ObjectBody::JournalText(j) => Some((&mut j.fill, &mut j.outline, &mut j.font)),
        ObjectBody::RibbonText(r) => Some((&mut r.fill, &mut r.outline, &mut r.font)),
        ObjectBody::Picture(_) | ObjectBody::Group(_) | ObjectBody::Other { .. } => None,
    }
}

/// A weight above this is bold.
const BOLD_ABOVE: i32 = 550;
/// The element a shown outline's thickness is in, and the thickness with none.
const OUTLINE_PIPELINE: &str = "OutlinePipeline";
const OUTLINE_THICKNESS: f64 = 5.0;

/// How a text object's letters look, in the page model's units.
fn text_style(object: &Object, dpi: f64) -> TextStyle {
    let default = TextStyle::default();
    let (fill, outline, font) = match &object.body {
        ObjectBody::Caption(c) => (&c.fill, &c.outline, &c.font),
        ObjectBody::JournalText(j) => (&j.fill, &j.outline, &j.font),
        ObjectBody::RibbonText(r) => (&r.fill, &r.outline, &r.font),
        ObjectBody::Picture(_) | ObjectBody::Group(_) | ObjectBody::Other { .. } => return default,
    };
    let thickness = if let ObjectBody::Caption(_) = &object.body {
        outline.thickness * font.height.abs()
    } else {
        let pipeline = object.extra.iter().find(|e| e.name == OUTLINE_PIPELINE);
        let width = pipeline.and_then(|e| e.attributes.iter().find(|(n, _)| n == "ContourWidth"));
        width.and_then(|(_, v)| v.trim().parse().ok()).unwrap_or(OUTLINE_THICKNESS)
    };
    let m = &fill.transforms.preadjust_matrix;
    let place = [m.sx, m.shy, m.shx, m.sy, m.tx, m.ty];
    let mut style = TextStyle {
        fill: match fill.fill_style {
            1 => TextFill::Blend,
            2 => TextFill::Image,
            _ => TextFill::Solid,
        },
        colour_two: fill.color_two.rgba().unwrap_or(default.colour_two),
        fill_image: fill.pattern_image.clone(),
        fill_place: place.map(|v| v * DEFAULT_DPI / dpi),
        outline: model::TextOutline {
            visible: outline.visible,
            colour: outline.color.rgba().unwrap_or(default.outline.colour),
            thickness: thickness / dpi,
        },
        bold: font.weight > BOLD_ABOVE,
        italic: font.italic,
        underline: font.underline,
        strikethrough: font.strikeout,
        script: font.charset.unwrap_or(default.script),
        ..default
    };
    match &object.body {
        ObjectBody::Caption(c) => style.character_spacing = c.spacing,
        ObjectBody::JournalText(j) => {
            style.align = if j.align < 0.25 {
                TextAlign::Left
            } else if j.align <= 0.75 {
                TextAlign::Centre
            } else {
                TextAlign::Right
            };
            style.character_spacing = j.character_spacing;
            style.line_spacing = j.line_spacing;
        }
        ObjectBody::RibbonText(r) => {
            style.character_spacing = r.spacing;
            style.smoothness = r.curve.smoothness;
            style.closed = r.curve.closed;
            style.prevent_overlapping = r.prevent_overlapping;
            style.overlap_mode = match r.overlap_mode {
                1 => OverlapMode::WithinWords,
                2 => OverlapMode::AdjacentWords,
                3 => OverlapMode::WholeText,
                _ => OverlapMode::AdjacentCharacters,
            };
            style.below_curve = r.dist_below_path / dpi;
        }
        _ => {}
    }
    style
}

/// Write what changed in the look of a text object's letters into it, once its font has its size.
fn write_text_style(
    object: &mut Object,
    was: &TextStyle,
    now: &TextStyle,
    dpi: f64,
    files: FindFile<'_>,
) {
    let caption = matches!(object.body, ObjectBody::Caption(_));
    let Some((fill, outline, font)) = text_parts(&mut object.body) else { return };
    if now.fill != was.fill {
        fill.fill_style = match now.fill {
            TextFill::Solid => 0,
            TextFill::Blend => 1,
            TextFill::Image => 2,
        };
    }
    if now.colour_two != was.colour_two {
        fill.color_two = HexColour::from_rgba(now.colour_two);
    }
    if now.fill_image != was.fill_image {
        fill.pattern_image = now.fill_image.clone();
        let (width, height) = source_size(files, &now.fill_image);
        fill.transforms.source_width = Some(width);
        fill.transforms.source_height = Some(height);
    }
    if now.fill_place != was.fill_place {
        let [sx, shy, shx, sy, tx, ty] = now.fill_place.map(|v| as_written(v * dpi / DEFAULT_DPI));
        fill.transforms.preadjust_matrix = Matrix { sx, shy, shx, sy, tx, ty };
    }
    let line = &now.outline;
    if line.colour != was.outline.colour {
        outline.color = HexColour::from_rgba(line.colour);
    }
    outline.visible = line.visible;
    // A part of the font's height, which may have changed too.
    let height = font.height.abs();
    let drawn = outline.thickness * height / dpi;
    if caption && height > 0.0 && (line.thickness - drawn).abs() > 1e-9 {
        outline.thickness = as_written(line.thickness * dpi / height);
    }
    if now.bold != was.bold {
        font.weight = if now.bold { 700 } else { 400 };
    }
    font.italic = now.italic;
    font.underline = now.underline;
    font.strikeout = now.strikethrough;
    if now.script != was.script {
        font.charset = Some(now.script);
    }
    match &mut object.body {
        ObjectBody::Caption(c) => {
            c.spacing = now.character_spacing;
            if now.smoothness != was.smoothness {
                // The bottom line has it too, unless it has one of its own.
                if c.bottom.smoothness == c.top.smoothness {
                    c.bottom.smoothness = now.smoothness;
                }
                c.top.smoothness = now.smoothness;
            }
        }
        ObjectBody::JournalText(j) => {
            if now.align != was.align {
                j.align = match now.align {
                    TextAlign::Left => 0.0,
                    TextAlign::Centre => 0.5,
                    TextAlign::Right => 1.0,
                };
            }
            j.character_spacing = now.character_spacing;
            j.line_spacing = now.line_spacing;
        }
        ObjectBody::RibbonText(r) => {
            r.spacing = now.character_spacing;
            r.curve.smoothness = now.smoothness;
            r.curve.closed = now.closed;
            r.prevent_overlapping = now.prevent_overlapping;
            if now.overlap_mode != was.overlap_mode {
                r.overlap_mode = match now.overlap_mode {
                    OverlapMode::AdjacentCharacters => 0,
                    OverlapMode::WithinWords => 1,
                    OverlapMode::AdjacentWords => 2,
                    OverlapMode::WholeText => 3,
                };
            }
            if now.below_curve != was.below_curve {
                r.dist_below_path = as_written(now.below_curve * dpi);
            }
        }
        _ => {}
    }
    if *line != was.outline {
        write_outline_pipeline(&mut object.extra, line, dpi);
    }
}

/// Write a text's outline thickness into the element the original keeps it in, which it writes
/// for a shown outline only.
fn write_outline_pipeline(extra: &mut Vec<Element>, line: &model::TextOutline, dpi: f64) {
    if !line.visible {
        extra.retain(|e| e.name != OUTLINE_PIPELINE);
        return;
    }
    let width = as_written(line.thickness * dpi).to_string();
    let Some(pipeline) = extra.iter_mut().find(|e| e.name == OUTLINE_PIPELINE) else {
        let attributes = [
            ("WorldUnits", "1"),
            ("ContourWidth", &width),
            ("ContourJoin", "2"),
            ("ContourInnerJoin", "3"),
        ];
        extra.push(Element {
            name: OUTLINE_PIPELINE.into(),
            attributes: attributes.map(|(n, v)| (n.to_string(), v.to_string())).to_vec(),
            ..Element::default()
        });
        return;
    };
    match pipeline.attributes.iter_mut().find(|(name, _)| name == "ContourWidth") {
        Some((_, value)) => *value = width,
        None => pipeline.attributes.push(("ContourWidth".into(), width)),
    }
}

/// A ribbon curve's control points as fractions of their bounds (a flat side counts as 0.5).
fn curve_in_box(points: &[Point]) -> Vec<(f64, f64)> {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in points {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    let frac = |v: f64, lo: f64, hi: f64| if hi - lo > 1e-9 { (v - lo) / (hi - lo) } else { 0.5 };
    points.iter().map(|p| (frac(p.x, x0, x1), frac(p.y, y0, y1))).collect()
}

/// A ribbon curve's box and its control points as fractions of it. The original keeps no turn
/// for ribbon text: a turned one is its curve turned, so the turn is that of the chord from the
/// first curve point to the last (none for a flat chord, as a new one has), and the box is the
/// smallest one turned that way round the points (for a new arch, a tenth of the chord high).
fn ribbon_placement(points: &[Point], dpi: f64) -> (Placement, Vec<(f64, f64)>) {
    let angle = match (points.first(), points.last()) {
        (Some(a), Some(b)) if (b.x - a.x).hypot(b.y - a.y) > 1e-9 => (b.y - a.y).atan2(b.x - a.x),
        _ => 0.0,
    };
    if angle == 0.0 {
        return (bounds_placement(points, dpi), curve_in_box(points));
    }
    // The points in the turned box's own frame, where it is unturned.
    let local: Vec<Point> = points
        .iter()
        .map(|p| {
            let (x, y) = turn(p.x, p.y, -angle);
            Point { x, y }
        })
        .collect();
    let b = bounds_placement(&local, dpi);
    // The box's centre back on the page; the placement turns about it.
    let (cx, cy) = turn(centre(b, dpi).0, centre(b, dpi).1, angle);
    let (w, h) = (b.size.width, b.size.height);
    let placement =
        Placement::new(cx / dpi - w / 2.0, cy / dpi - h / 2.0, w, h).rotated(angle.to_degrees());
    (placement, curve_in_box(&local))
}

/// Ribbon text's control points on the page, in inches, from its box and its curve (fractions of
/// the box; empty: the default arch).
pub(crate) fn ribbon_points(p: &Placement, curve: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let arch = [(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)];
    let curve = if curve.len() >= 2 { curve } else { &arch };
    let (w, h) = (p.size.width, p.size.height);
    let (cx, cy) = centre(*p, 1.0);
    let place = |&(across, down): &(f64, f64)| {
        let (x, y) = turn((across - 0.5) * w, (down - 0.5) * h, p.rotation.to_radians());
        (cx + x, cy + y)
    };
    curve.iter().map(place).collect()
}

/// The box and curve of ribbon text with these control points on the page, in inches.
pub(crate) fn ribbon_box(points: &[(f64, f64)]) -> (Placement, Vec<(f64, f64)>) {
    let points: Vec<Point> = points.iter().map(|&(x, y)| Point { x, y }).collect();
    ribbon_placement(&points, 1.0)
}

/// Ribbon text's control points as its object keeps them, in page pixels.
fn ribbon_pixels(p: &Placement, curve: &[(f64, f64)], dpi: f64) -> Vec<Point> {
    let points = ribbon_points(p, curve).into_iter();
    points.map(|(x, y)| Point { x: as_written(x * dpi), y: as_written(y * dpi) }).collect()
}

/// A caption's box: the ends of its top line, then of its bottom line.
fn caption_corners(c: &crate::project::Caption) -> Vec<Point> {
    let (top, bottom) = (&c.top.points, &c.bottom.points);
    match (top.first(), top.last(), bottom.last(), bottom.first()) {
        (Some(a), Some(b), Some(c), Some(d)) => vec![*a, *b, *c, *d],
        _ => top.iter().chain(bottom).copied().collect(),
    }
}

/// A bendable caption's two lines, as fractions of its box.
fn caption_lines(c: &crate::project::Caption, p: &Placement, dpi: f64) -> model::CaptionLines {
    let (cx, cy) = centre(*p, dpi);
    let fraction = |v: f64, side: f64| if side > 1e-9 { v / (side * dpi) + 0.5 } else { 0.5 };
    let line = |points: &[Point]| {
        let place = |q: &Point| {
            let (x, y) = turn(q.x - cx, q.y - cy, -p.rotation.to_radians());
            (fraction(x, p.size.width), fraction(y, p.size.height))
        };
        points.iter().map(place).collect()
    };
    let bottom_smoothness =
        (c.bottom.smoothness != c.top.smoothness).then_some(c.bottom.smoothness);
    model::CaptionLines {
        top: line(&c.top.points),
        bottom: line(&c.bottom.points),
        bottom_smoothness,
    }
}

/// Write a caption's two lines, and whether it is bendable, into its object. A line that is not
/// bent is its box's edge: its two ends, and the middle between them when the caption is bendable,
/// as the original gives one.
fn write_caption_lines(c: &mut Caption, t: &TextItem, p: &Placement, dpi: f64) {
    c.rectangle_mode = i32::from(!t.bendable);
    let points = |line: &[(f64, f64)], y: f64| {
        let edge: &[(f64, f64)] = &[(0.0, y), (0.5, y), (1.0, y)];
        let line = match t.bendable {
            true if line.len() >= 2 => line,
            true => edge,
            false => &[(0.0, y), (1.0, y)],
        };
        ribbon_pixels(p, line, dpi)
    };
    c.top.points = points(&t.lines.top, 0.0);
    c.bottom.points = points(&t.lines.bottom, 1.0);
    c.bottom.smoothness = t.lines.bottom_smoothness.unwrap_or(c.top.smoothness);
}

/// The placement of four corners (top-left first, clockwise); any other count
/// gives the unrotated bounds.
fn corners_placement(points: &[Point], dpi: f64) -> Placement {
    match points {
        [a, b, c, d] => {
            Placement::from_corners([(a.x, a.y), (b.x, b.y), (c.x, c.y), (d.x, d.y)], dpi)
        }
        _ => bounds_placement(points, dpi),
    }
}

/// The unrotated bounds of some points.
fn bounds_placement(points: &[Point], dpi: f64) -> Placement {
    if points.is_empty() {
        return Placement::new(0.0, 0.0, 0.0, 0.0);
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in points {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    Placement::new(x0 / dpi, y0 / dpi, (x1 - x0) / dpi, (y1 - y0) / dpi)
}

// ---------------------------------------------------------------- saving

struct Saver<'a> {
    page: &'a LoadedPage,
    z: &'a BTreeMap<ItemId, usize>,
    dpi: f64,
    index: usize,
    /// Finds pictures, to read their sizes.
    files: FindFile<'a>,
}

/// A saved object, its layer in the page model's stack, and its id.
type Placed = (usize, ItemId, Object);

impl Saver<'_> {
    fn item_object(&self, item: &Item, names: &mut Names) -> Result<Object, SaveError> {
        if let Some(src) = self.page.sources.get(&item.id)
            && same_family(&src.kind, &item.kind)
        {
            let mut object = src.object.clone();
            if item.kind != src.kind {
                set_content(&mut object, &src.kind, &item.kind, self.dpi, self.files);
            }
            if item.placement != src.placement {
                let map = Mapping::new(src.placement, item.placement, self.dpi);
                map.object(&mut object);
            }
            // A curve of another shape is more than its old one moved.
            if let (ItemKind::Text(was), ItemKind::Text(now)) = (&src.kind, &item.kind)
                && was.curve != now.curve
                && let ObjectBody::RibbonText(r) = &mut object.body
            {
                r.curve.points = ribbon_pixels(&item.placement, &now.curve, self.dpi);
            }
            if let (ItemKind::Text(was), ItemKind::Text(now)) = (&src.kind, &item.kind) {
                write_text_style(&mut object, &was.style, &now.style, self.dpi, self.files);
                if let ObjectBody::Caption(c) = &mut object.body {
                    write_caption_measures(c, was, now, item.placement.size.width * self.dpi);
                }
            }
            if let (ItemKind::Text(was), ItemKind::Text(now)) = (&src.kind, &item.kind)
                && (was.bendable, &was.lines) != (now.bendable, &now.lines)
                && let ObjectBody::Caption(c) = &mut object.body
            {
                write_caption_lines(c, now, &item.placement, self.dpi);
            }
            write_look(&mut object, &src.look, &item.look, self.dpi, self.files);
            return Ok(object);
        }
        new_object(item, self.dpi, self.files, names)
            .ok_or(SaveError::SolidPaperScrap { page: self.index, item: item.id })
    }
}

/// Whether two kinds save as the same kind of object (a picture, or the same
/// kind of text: a caption that becomes ribbon text is a new object).
fn same_family(a: &ItemKind, b: &ItemKind) -> bool {
    let family = |k: &ItemKind| match k {
        ItemKind::Text(t) => Some(Some(t.kind)),
        ItemKind::Paper { paper: Paper::Solid(_) } => None,
        _ => Some(None),
    };
    family(a).is_some() && family(a) == family(b)
}

/// Write what changed in the item's content into its object.
///
/// A picture whose file changed gets the new file's pixel size as its source
/// size, read from what `files` finds as for a new picture (0 when it cannot be read,
/// which the original fills in on open). A file without the size fields (the
/// oldest templates) stays without them.
fn set_content(object: &mut Object, old: &ItemKind, new: &ItemKind, dpi: f64, files: FindFile<'_>) {
    match (&mut object.body, new) {
        (ObjectBody::Picture(p), kind) => {
            let (pk, file) = match kind {
                ItemKind::Photo { source } => (PictureKind::Photo, source),
                ItemKind::Embellishment { source } => (PictureKind::Embellishment, source),
                ItemKind::Paper { paper: Paper::Image(file) } => (PictureKind::PaperScrap, file),
                _ => return,
            };
            p.image.kind = pk;
            if p.image.file != *file {
                p.image.file = file.clone();
                let t = &mut p.image.transforms;
                if t.source_width.is_some() || t.source_height.is_some() {
                    let (w, h) = source_size(files, file);
                    // The matrices count in picture pixels: keep the same part of the new one.
                    let shown = shown_part(t);
                    let placed = (pk == PictureKind::PaperScrap).then(|| pattern::read(t));
                    t.source_width = Some(w);
                    t.source_height = Some(h);
                    match placed {
                        Some((flips, place)) => pattern::write(t, flips, shown.2, place),
                        None => write_shown_part(t, shown),
                    }
                }
            }
        }
        (body, ItemKind::Text(t)) => {
            let ItemKind::Text(was) = old else { return };
            let (text, font, fill) = match body {
                ObjectBody::Caption(c) => (&mut c.text, &mut c.font, &mut c.fill),
                ObjectBody::JournalText(j) => (&mut j.text, &mut j.font, &mut j.fill),
                ObjectBody::RibbonText(r) => (&mut r.text, &mut r.font, &mut r.fill),
                _ => return,
            };
            if t.text != was.text {
                *text = t.text.clone();
            }
            if t.font != was.font {
                font.typeface = t.font.clone();
            }
            if t.point_size != was.point_size {
                // Keep the sign: a negative height is a Windows font's character height.
                let sign = if font.height < 0.0 { -1.0 } else { 1.0 };
                font.height = sign * font_height(t.point_size, dpi);
            }
            if t.colour != was.colour {
                fill.color_one = HexColour::from_rgba(t.colour);
            }
        }
        _ => {}
    }
}

/// Write what changed in an item's look into its object: a text has only a shadow.
fn write_look(
    object: &mut Object,
    old: &model::PictureLook,
    new: &model::PictureLook,
    dpi: f64,
    files: FindFile<'_>,
) {
    if new == old {
        return;
    }
    let Some(shadow) = object_shadow(&mut object.body) else { return };
    object.global_shadow_enabled = new.shadow.global;
    shadow.enabled = new.shadow.enabled;
    if new.shadow.style != old.shadow.style {
        write_shadow_style(shadow, &new.shadow.style, dpi);
    }
    let ObjectBody::Picture(p) = &mut object.body else { return };
    if new.adjust != old.adjust {
        let flag = |on: bool| if on { 1.0 } else { 0.0 };
        p.adjust_color = AdjustColor {
            enabled: new.adjust.enabled,
            hue: as_written(new.adjust.hue),
            relative_hue: flag(new.adjust.hue_relative),
            saturation: as_written(new.adjust.saturation),
            relative_saturation: flag(new.adjust.saturation_relative),
            lightness: as_written(new.adjust.lightness),
        };
    }
    let image = &mut p.image;
    if new.opacity != old.opacity {
        // Cut down, as the original does: 30% transparency is 178, not 179.
        image.alpha = (new.opacity * 255.0 + 1e-6).floor().clamp(0.0, 255.0);
    }
    // Only a paper scrap's picture is a pattern.
    let scrap = image.kind == PictureKind::PaperScrap;
    let part = |l: &model::PictureLook| (l.flip_x, l.flip_y, l.crop);
    let placed = scrap && new.pattern != old.pattern;
    if part(new) != part(old) || placed {
        let t = &mut image.transforms;
        if scrap {
            pattern::write(t, (new.flip_x, new.flip_y), new.crop, new.pattern);
        } else {
            write_shown_part(t, part(new));
        }
    }
    if new.shape != old.shape {
        image.apply_shape = new.shape.is_some();
        // One that is turned off is still named, as in the original.
        if let Some(shape) = &new.shape {
            image.invert_shape = shape.invert;
            if image.shape_file != shape.source {
                image.shape_file = shape.source.clone();
                let (w, h) = source_size(files, &shape.source);
                image.shape_transforms = Some(Transforms::identity("0000", w, h));
            }
        }
    }
    if new.eraser != old.eraser {
        if let Some(mask) = &new.eraser {
            let none = || Eraser { apply: false, invert: false, file: String::new() };
            let eraser = image.eraser.get_or_insert_with(none);
            (eraser.apply, eraser.invert) = (true, mask.invert);
            if eraser.file != mask.source {
                eraser.file = mask.source.clone();
                // The mask has the picture's own size.
                let (w, h) = source_size(files, &image.file);
                image.eraser_transforms = Some(Transforms::identity("0000", w, h));
            }
        } else if let Some(eraser) = &mut image.eraser {
            // One that is turned off is still named, as a shape is.
            eraser.apply = false;
        }
    }
    // The eraser has a mirror of its own, which the original turns over with the picture's.
    if let (Some(_), Some(t)) = (&new.eraser, &mut image.eraser_transforms)
        && (placed
            || new.eraser != old.eraser
            || (new.flip_x, new.flip_y) != (old.flip_x, old.flip_y))
    {
        let (.., crop) = shown_part(t);
        if scrap {
            pattern::write(t, (new.flip_x, new.flip_y), crop, new.pattern);
        } else {
            write_shown_part(t, (new.flip_x, new.flip_y, crop));
        }
    }
}

/// Moves, scales and turns points from one box to another, in page pixels.
struct Mapping {
    from_centre: (f64, f64),
    from_rotation: f64,
    to_centre: (f64, f64),
    to_rotation: f64,
    scale: (f64, f64),
    /// Same size and turn: only a shift, in pixels (keeps whole-pixel moves whole).
    shift: Option<(f64, f64)>,
}

impl Mapping {
    fn new(from: Placement, to: Placement, dpi: f64) -> Mapping {
        let ratio = |new: f64, old: f64| if old.abs() > 1e-12 { new / old } else { 1.0 };
        let shift = (from.size == to.size && from.rotation == to.rotation)
            .then_some(((to.x - from.x) * dpi, (to.y - from.y) * dpi));
        Mapping {
            from_centre: centre(from, dpi),
            from_rotation: from.rotation.to_radians(),
            to_centre: centre(to, dpi),
            to_rotation: to.rotation.to_radians(),
            scale: (ratio(to.size.width, from.size.width), ratio(to.size.height, from.size.height)),
            shift,
        }
    }

    /// Only a shift, by this many page pixels.
    fn shift(dx: f64, dy: f64) -> Mapping {
        let at = Placement::new(0.0, 0.0, 0.0, 0.0);
        Mapping { shift: Some((dx, dy)), ..Mapping::new(at, at, DEFAULT_DPI) }
    }

    fn point(&self, p: &mut Point) {
        if let Some((dx, dy)) = self.shift {
            p.x = as_written(p.x + dx);
            p.y = as_written(p.y + dy);
            return;
        }
        let (x, y) = turn(p.x - self.from_centre.0, p.y - self.from_centre.1, -self.from_rotation);
        let (x, y) = turn(x * self.scale.0, y * self.scale.1, self.to_rotation);
        p.x = as_written(self.to_centre.0 + x);
        p.y = as_written(self.to_centre.1 + y);
    }

    fn points(&self, points: &mut [Point]) {
        points.iter_mut().for_each(|p| self.point(p));
    }

    fn object(&self, object: &mut Object) {
        match &mut object.body {
            ObjectBody::Picture(p) => {
                self.points(&mut p.rectangle.points);
                set_aspect(&mut p.rectangle.settings, &p.rectangle.points);
            }
            ObjectBody::JournalText(j) => {
                self.points(&mut j.rectangle.points);
                set_aspect(&mut j.rectangle.settings, &j.rectangle.points);
            }
            ObjectBody::Caption(c) => {
                self.points(&mut c.top.points);
                self.points(&mut c.bottom.points);
            }
            ObjectBody::RibbonText(r) => self.points(&mut r.curve.points),
            ObjectBody::Group(g) => {
                self.points(&mut g.rectangle.points);
                g.objects.iter_mut().for_each(|member| self.object(member));
            }
            ObjectBody::Other { .. } => {}
        }
    }
}

/// Turn (x, y) by `angle` radians, clockwise on a page whose y grows downwards.
fn turn(x: f64, y: f64, angle: f64) -> (f64, f64) {
    let (s, c) = angle.sin_cos();
    (x * c - y * s, x * s + y * c)
}

fn centre(p: Placement, dpi: f64) -> (f64, f64) {
    ((p.x + p.size.width / 2.0) * dpi, (p.y + p.size.height / 2.0) * dpi)
}

/// A placement's four corners in page pixels: top-left first, then clockwise.
fn placement_corners(p: Placement, dpi: f64) -> Vec<Point> {
    let (cx, cy) = centre(p, dpi);
    let (hw, hh) = (p.size.width * dpi / 2.0, p.size.height * dpi / 2.0);
    let angle = p.rotation.to_radians();
    [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
        .into_iter()
        .map(|(x, y)| {
            let (x, y) = turn(x, y, angle);
            Point { x: as_written(cx + x), y: as_written(cy + y) }
        })
        .collect()
}

/// The smallest box turned `degrees` clockwise round some points, as four corners.
fn box_round(points: &[Point], degrees: f64) -> Vec<Point> {
    let angle = degrees.to_radians();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in points {
        let (x, y) = turn(p.x, p.y, -angle);
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        .into_iter()
        .map(|(x, y)| {
            let (x, y) = turn(x, y, angle);
            Point { x: as_written(x), y: as_written(y) }
        })
        .collect()
}

/// Width over height of four corners, into a rectangle's settings.
fn set_aspect(settings: &mut RectangleSettings, points: &[Point]) {
    if let [a, b, c, _] = points {
        let width = (b.x - a.x).hypot(b.y - a.y);
        let height = (c.x - b.x).hypot(c.y - b.y);
        if height > 0.0 {
            settings.aspect_ratio = as_written(width / height);
        }
    }
}

/// The value the original reads back after writing `v`. Its writer always
/// prints 16 significant digits (`%.16g`, rounded from 17 digits, half up; see
/// [`crate::project::number`]), so a value that needs 17 digits changes when
/// it saves the file again. Numbers this module works out are rounded the
/// same way, so the original's save of our file matches ours (seen in T12: a
/// refitted group's `AspectRatio` came back one digit shorter).
fn as_written(v: f64) -> f64 {
    if !v.is_finite() || v == 0.0 {
        return v;
    }
    // 17 correctly rounded digits, then half up to 16.
    let e_form = format!("{:.16e}", v);
    let Some((mantissa, exp)) = e_form.split_once('e') else { return v };
    let Ok(exp) = exp.parse::<i32>() else { return v };
    let negative = mantissa.starts_with('-');
    let digits: Vec<u8> = mantissa.bytes().filter(u8::is_ascii_digit).collect();
    let Some((&last, first)) = digits.split_last() else { return v };
    let mut n: u64 = first.iter().fold(0, |n, d| n * 10 + u64::from(d - b'0'));
    if last >= b'5' {
        n += 1;
    }
    let sign = if negative { "-" } else { "" };
    format!("{sign}{n}e{}", exp - 15).parse().unwrap_or(v)
}

/// A font's height in page pixels, worked out as the original does (its own
/// 12 pt journal text at 200 dpi is `33.33333333333334`, not `...33`).
fn font_height(point_size: f64, dpi: f64) -> f64 {
    as_written(point_size * dpi / POINTS_PER_INCH)
}

/// Where a project kept in this folder has a picture: `File` is relative to its `Resources`, with
/// backslashes.
fn in_resources(folder: &Path, file: &str) -> PathBuf {
    let parts = file.split(['\\', '/']).filter(|part| !part.is_empty());
    parts.fold(folder.join("Resources"), |path, part| path.join(part))
}

/// A picture's pixel size, read from its file. `(0, 0)` when it is not found or cannot be read.
fn source_size(files: FindFile<'_>, file: &str) -> (f64, f64) {
    match files(file).map(|path| gallery::picture_size(&path)) {
        Some(Ok((w, h))) => (f64::from(w), f64::from(h)),
        _ => (0.0, 0.0),
    }
}

// ---------------------------------------------------------------- new objects

/// The counters already used in object names on a page, by name prefix.
#[derive(Default)]
struct Names(BTreeMap<String, u64>);

impl Names {
    fn note(&mut self, name: &str) {
        let digits = name.len() - name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        let (prefix, n) = name.split_at(name.len() - digits);
        if let Ok(n) = n.parse::<u64>() {
            let top = self.0.entry(prefix.to_string()).or_insert(0);
            *top = (*top).max(n);
        }
    }

    /// The next free name with this prefix ("Photo3").
    fn next(&mut self, prefix: &str) -> String {
        let top = self.0.entry(prefix.to_string()).or_insert(0);
        *top += 1;
        format!("{prefix}{top}")
    }
}

/// An empty transform, as the original writes for unused erasers and shapes.
fn unused_transforms() -> Transforms {
    Transforms::identity("0000", 0.0, 0.0)
}

/// A new object for an item that was not read from the file. `None` for a
/// paper scrap of plain colour.
///
/// The defaults are what the original writes for an object it adds itself
/// (checked in T12 by adding journal text in the original and saving).
fn new_object(item: &Item, dpi: f64, files: FindFile<'_>, names: &mut Names) -> Option<Object> {
    let points = placement_corners(item.placement, dpi);
    let aspect = if item.placement.size.height > 0.0 {
        as_written(item.placement.size.width / item.placement.size.height)
    } else {
        1.0
    };
    let (prefix, body) = match &item.kind {
        ItemKind::Text(t) if t.kind == TextKind::Caption => {
            ("Caption", new_caption(t, item.placement, points, dpi))
        }
        ItemKind::Text(t) if t.kind == TextKind::Ribbon => {
            ("Ribbon Text", new_ribbon_text(t, &item.placement, &points, dpi))
        }
        ItemKind::Text(t) => {
            let rectangle = InteractiveRectangle {
                points,
                handles: Vec::new(),
                segments: Segments { closed: Some(true), children: Vec::new() },
                settings: RectangleSettings { aspect_ratio: aspect, maintain_aspect_ratio: None },
            };
            let body = ObjectBody::JournalText(JournalText {
                shadow: Shadow::default_with(false),
                text: t.text.clone(),
                fill: new_text_fill(t),
                outline: new_text_outline(),
                align: 0.0,
                character_spacing: 1.0,
                line_spacing: 1.2,
                rectangle,
                font: new_text_font(t, 400, dpi),
            });
            ("Journal Text", body)
        }
        kind => {
            let (prefix, pk, file) = match kind {
                ItemKind::Photo { source } => ("Photo", PictureKind::Photo, source),
                ItemKind::Embellishment { source } => {
                    ("Embellishment", PictureKind::Embellishment, source)
                }
                ItemKind::Paper { paper: Paper::Image(file) } => {
                    ("Paper Scrap", PictureKind::PaperScrap, file)
                }
                _ => return None,
            };
            let rectangle = InteractiveRectangle {
                points,
                handles: Vec::new(),
                segments: Segments { closed: Some(true), children: Vec::new() },
                settings: RectangleSettings {
                    aspect_ratio: aspect,
                    maintain_aspect_ratio: Some(true),
                },
            };
            let body = ObjectBody::Picture(Picture {
                shadow: Shadow::default_with(false),
                image: Image {
                    kind: pk,
                    file: file.clone(),
                    alpha: 255.0,
                    apply_shape: false,
                    invert_shape: false,
                    shape_file: String::new(),
                    eraser: Some(Eraser { apply: false, invert: false, file: String::new() }),
                    transforms: {
                        let (w, h) = source_size(files, file);
                        Transforms::identity("00000000", w, h)
                    },
                    transforms_spelled_short: false,
                    eraser_transforms: Some(unused_transforms()),
                    shape_transforms: Some(unused_transforms()),
                },
                adjust_color: AdjustColor::default(),
                rectangle,
            });
            (prefix, body)
        }
    };
    let mut object = Object {
        name: names.next(prefix),
        locked: false,
        pinned: false,
        global_shadow_enabled: true,
        body,
        extra: Vec::new(),
    };
    // The file's defaults are in pixels, the page model's in inches.
    let style = shadow_style(&Shadow::default_with(false), dpi);
    let shadow = model::Shadow { style, ..model::Shadow::default() };
    let written = model::PictureLook { shadow, ..model::PictureLook::default() };
    write_look(&mut object, &written, &item.look, dpi, files);
    if let ItemKind::Text(t) = &item.kind {
        let written = text_style(&object, dpi);
        write_text_style(&mut object, &written, &t.style, dpi, files);
        if t.bendable
            && let ObjectBody::Caption(c) = &mut object.body
        {
            write_caption_lines(c, t, &item.placement, dpi);
        }
    }
    Some(object)
}

/// A new text object's fill: solid, in the item's colour; the second colour is
/// the original's default blue (used only by a colour blend).
fn new_text_fill(t: &TextItem) -> Fill {
    Fill {
        color_one: HexColour::from_rgba(t.colour),
        color_two: HexColour("0000ffff".into()),
        fill_style: 0,
        pattern_image: String::new(),
        transforms: Transforms::identity("00000000", 0.0, 0.0),
    }
}

/// A new text object's outline: the original's default, hidden.
fn new_text_outline() -> Outline {
    Outline { color: HexColour("ff99ccff".into()), thickness: 0.05, visible: false }
}

fn new_text_font(t: &TextItem, weight: i32, dpi: f64) -> Font {
    Font {
        typeface: t.font.clone(),
        height: font_height(t.point_size, dpi),
        width: 0.0,
        weight,
        italic: false,
        underline: false,
        strikeout: false,
        charset: Some(1),
    }
}

/// The font height every caption gets in the original (its caption dialog has
/// no size), and the line height and baseline shift it writes for it with the
/// default font. Checked in F15 against a caption added in the original; used
/// where the caption's font is not on this machine to measure.
const CAPTION_FONT_HEIGHT: f64 = 100.0;
const CAPTION_BASEHEIGHT: f64 = 96.0;
const CAPTION_Y_FONT_ADJUSTMENT: f64 = 23.0;

/// A new caption's `Baseheight` and `yFontAdjustment` for a font `height` pixels high: the
/// height of its words (with the original's `|y` added) and how far they reach below the
/// baseline, measured in its font as the original measures them ([`text_metrics`]). Where the
/// font is not on this machine, the default font's values, scaled with the font height.
fn caption_metrics(t: &TextItem, height: f64) -> (f64, f64) {
    let scale = height / text_metrics::MEASURE_HEIGHT;
    let weight = if t.style.bold { 700.0 } else { 400.0 };
    let words = format!("{}{}", t.text, text_metrics::HEIGHT_SAMPLE);
    match text_metrics::measure(&words, &t.font, weight) {
        Some(e) => (as_written(e.height() * scale), as_written(e.below * scale)),
        None => (
            (CAPTION_BASEHEIGHT * height / CAPTION_FONT_HEIGHT).round(),
            (CAPTION_Y_FONT_ADJUSTMENT * height / CAPTION_FONT_HEIGHT).round(),
        ),
    }
}

/// Measure a caption again when its letters changed, as a new one with them is. `wide`: its box's
/// width in pixels, for a font that is not on this machine.
fn write_caption_measures(c: &mut Caption, was: &TextItem, now: &TextItem, wide: f64) {
    let letters = |t: &TextItem| (t.point_size, t.style.bold, t.style.character_spacing);
    if (&was.text, &was.font, letters(was)) == (&now.text, &now.font, letters(now)) {
        return;
    }
    let height = c.font.height.abs();
    (c.baseheight, c.y_font_adjustment) = caption_metrics(now, height);
    let weight = if now.style.bold { 700.0 } else { 400.0 };
    let long = text_metrics::line_length(&now.text, &now.font, weight, now.style.character_spacing);
    let long = long.map(|long| long * height / text_metrics::MEASURE_HEIGHT);
    c.text_width = long.unwrap_or(wide).round();
}

/// A line of a caption or ribbon curve, as the original writes it.
fn new_line(points: Vec<Point>) -> SmoothedLine {
    SmoothedLine {
        closed: false,
        points,
        handles: Vec::new(),
        segments: Segments { closed: None, children: Vec::new() },
        smoothness: 1.0,
    }
}

/// A new caption: its box's top and bottom edges are the two lines the text is
/// stretched between, as the original makes one (Caption, then OK).
///
/// `TextWidth` is the box's width in whole pixels (the original's own new caption
/// has its box from its words measured in the default font, and keeps it when its
/// font is changed); `Baseheight` and `yFontAdjustment` are measured in the
/// caption's font ([`caption_metrics`]).
fn new_caption(t: &TextItem, placement: Placement, corners: Vec<Point>, dpi: f64) -> ObjectBody {
    let font = new_text_font(t, 700, dpi);
    let (baseheight, y_font_adjustment) = caption_metrics(t, font.height);
    // The original's caption aspect is that of its written corners
    // (953.9999999999999 / 96 gave 9.937499999999998, not 9.9375).
    let mut settings = RectangleSettings { aspect_ratio: 1.0, maintain_aspect_ratio: None };
    set_aspect(&mut settings, &corners);
    let (top, bottom) = match corners.as_slice() {
        [a, b, c, d] => (vec![*a, *b], vec![*d, *c]),
        _ => (Vec::new(), Vec::new()),
    };
    ObjectBody::Caption(Caption {
        shadow: Shadow::default_with(false),
        fill: new_text_fill(t),
        outline: new_text_outline(),
        text: t.text.clone(),
        spacing: 1.0,
        dist_below_path: 0.0,
        y_font_adjustment,
        baseheight,
        text_width: (placement.size.width * dpi).round(),
        rectangle_mode: 1,
        stretch_text_to_fit: true,
        preserve_x_scale: true,
        font,
        top: new_line(top),
        bottom: new_line(bottom),
        handles: Vec::new(),
        segments: Segments { closed: Some(true), children: Vec::new() },
        settings,
    })
}

/// New ribbon text: an arch across the item's box, from its bottom-left corner
/// up to the middle of its top edge and down to its bottom-right corner, the
/// shape the original gives new ribbon text (Ribbon Text, then OK), or along its own curve.
fn new_ribbon_text(t: &TextItem, placement: &Placement, corners: &[Point], dpi: f64) -> ObjectBody {
    let curve = match corners {
        _ if t.curve.len() >= 2 => ribbon_pixels(placement, &t.curve, dpi),
        [a, b, c, d] => {
            let top = Point { x: as_written((a.x + b.x) / 2.0), y: as_written((a.y + b.y) / 2.0) };
            vec![*d, top, *c]
        }
        _ => Vec::new(),
    };
    ObjectBody::RibbonText(RibbonText {
        shadow: Shadow::default_with(false),
        fill: new_text_fill(t),
        outline: new_text_outline(),
        text: t.text.clone(),
        spacing: 1.0,
        dist_below_path: -3.0,
        y_font_adjustment: 0.0,
        prevent_overlapping: false,
        overlap_mode: 0,
        font: new_text_font(t, 400, dpi),
        curve: new_line(curve),
    })
}
