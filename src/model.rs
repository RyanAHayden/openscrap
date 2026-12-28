//! The page model: a scrapbook page and the items laid out on it.
//!
//! Pure data, no GUI. A [`Page`] has a size, a background paper and a stack of
//! items (photos, papers, embellishments, text). Each item is one layer: the
//! stack's order is the z-order, the first item at the bottom and the last on top.
//! Items can be put in groups, and pinned or locked ([`Page::objects`]).
//!
//! Lengths are in inches, as the original sizes its pages (12 x 12, 8.5 x 11).
//! Positions are the item's top-left corner, measured from the page's top-left
//! corner; rotation is in degrees, clockwise, about the item's centre. Checked
//! against the original's save files (it saves pixels at the page's dpi, origin
//! top-left, and corner points that turn clockwise): `research/page-geometry.md`.

use std::collections::BTreeSet;
use std::fmt;

mod groups;
mod measure;

pub use groups::Group;
pub(crate) use measure::Scale;
pub use measure::{CM_PER_INCH, Resolution, SizeUnit, stated_length};

/// A page's or item's width and height, in inches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

/// Where an item sits on the page: top-left corner, size and rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// Left edge, in inches from the page's left edge.
    pub x: f64,
    /// Top edge, in inches from the page's top edge.
    pub y: f64,
    pub size: Size,
    /// Degrees clockwise about the item's centre, kept in `0.0..360.0`.
    pub rotation: f64,
}

impl Placement {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, size: Size::new(width, height), rotation: 0.0 }
    }

    /// The same placement, turned to `degrees` (normalised to `0.0..360.0`).
    pub fn rotated(mut self, degrees: f64) -> Self {
        self.rotation = normalise_degrees(degrees);
        self
    }

    /// Its middle, in inches.
    pub fn centre(&self) -> (f64, f64) {
        (self.x + self.size.width / 2.0, self.y + self.size.height / 2.0)
    }

    /// Its four corners in inches, turned with it: top-left, top-right, bottom-right, bottom-left
    /// of the unturned frame.
    pub fn corners(&self) -> [(f64, f64); 4] {
        let (w, h) = (self.size.width, self.size.height);
        let (cx, cy) = self.centre();
        let (sin, cos) = self.rotation.to_radians().sin_cos();
        let turn = |dx: f64, dy: f64| (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
        [
            turn(-w / 2.0, -h / 2.0),
            turn(w / 2.0, -h / 2.0),
            turn(w / 2.0, h / 2.0),
            turn(-w / 2.0, h / 2.0),
        ]
    }

    /// The placement the original saves as four corner points, in page pixels
    /// at `dpi` pixels per inch (the page's resolution, 200 by default).
    ///
    /// The original keeps no rotation number: it saves the item's corners,
    /// starting at the unrotated top-left and going round clockwise (top-right,
    /// bottom-right, bottom-left), with y growing downwards. The first edge
    /// is the item's width, the second its height; the edge's angle is the
    /// rotation, clockwise on screen. See `research/page-geometry.md`.
    pub fn from_corners(corners: [(f64, f64); 4], dpi: f64) -> Self {
        let [p0, p1, p2, _] = corners;
        let width = (p1.0 - p0.0).hypot(p1.1 - p0.1);
        let height = (p2.0 - p1.0).hypot(p2.1 - p1.1);
        let centre = ((p0.0 + p2.0) / 2.0, (p0.1 + p2.1) / 2.0);
        let rotation = (p1.1 - p0.1).atan2(p1.0 - p0.0).to_degrees();
        let x = (centre.0 - width / 2.0) / dpi;
        let y = (centre.1 - height / 2.0) / dpi;
        Placement::new(x, y, width / dpi, height / dpi).rotated(rotation)
    }
}

fn normalise_degrees(degrees: f64) -> f64 {
    let d = degrees.rem_euclid(360.0);
    // rem_euclid can round up to exactly 360.0 for tiny negative inputs.
    if d >= 360.0 { 0.0 } else { d }
}

/// A colour as red, green, blue and alpha, 0-255 each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };
    pub const WHITE: Rgba = Rgba { r: 255, g: 255, b: 255, a: 255 };
}

/// A paper: an image from the user's install (or their own), or a plain colour.
#[derive(Debug, Clone, PartialEq)]
pub enum Paper {
    /// A plain colour fill.
    Solid(Rgba),
    /// An image, named by its path (in the user's install or their own files).
    Image(String),
}

/// What an item is, and what it shows.
// Text has the most to keep; a page has too few items for the room to matter.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum ItemKind {
    /// A photo, named by its image file's path.
    Photo { source: String },
    /// A piece of paper laid on the page (a mat, a strip).
    Paper { paper: Paper },
    /// An embellishment, named by its image file's path.
    Embellishment { source: String },
    /// A text box.
    Text(TextItem),
}

/// Which of the original's three kinds of text a text box is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextKind {
    /// A Caption: one line, stretched to fill its box (bold by default).
    Caption,
    /// Journal Text: lines that wrap inside the box.
    #[default]
    Journal,
    /// Ribbon Text: one line along a curve, an arch by default.
    Ribbon,
}

/// A text box's words and how they look.
#[derive(Debug, Clone, PartialEq)]
pub struct TextItem {
    pub text: String,
    /// Font family name.
    pub font: String,
    /// Font size, in points.
    pub point_size: f64,
    pub colour: Rgba,
    /// Caption, journal text or ribbon text.
    pub kind: TextKind,
    /// Ribbon text's curve: its control points, as fractions of the box's width and height
    /// (0,0 the top-left corner). Empty: the default arch, from the bottom-left corner over the
    /// top middle to the bottom-right corner. Other kinds of text leave it empty.
    pub curve: Vec<(f64, f64)>,
    /// Whether a caption is bendable: its top and bottom lines can be bent. Other kinds of text
    /// leave it off.
    pub bendable: bool,
    /// The two lines a bendable caption is stretched between. Any other text leaves them empty.
    pub lines: CaptionLines,
    pub style: TextStyle,
}

impl TextItem {
    /// Journal text with these words, font and size.
    pub fn new(text: impl Into<String>, font: impl Into<String>, point_size: f64) -> Self {
        Self {
            text: text.into(),
            font: font.into(),
            point_size,
            colour: Rgba::BLACK,
            kind: TextKind::Journal,
            curve: Vec::new(),
            bendable: false,
            lines: CaptionLines::default(),
            style: TextStyle::default(),
        }
    }

    /// A caption with these words, in the default font at the size the
    /// original gives every caption (36 pt: its caption dialog has no size), bold.
    pub fn caption(text: impl Into<String>) -> Self {
        let style = TextStyle { bold: true, ..TextStyle::default() };
        Self { kind: TextKind::Caption, style, ..Self::new(text, "", 36.0) }
    }

    /// Ribbon text with these words, in the default font at the original's
    /// default size (24 pt).
    pub fn ribbon(text: impl Into<String>) -> Self {
        Self { kind: TextKind::Ribbon, ..Self::new(text, "", 24.0) }
    }
}

/// A bendable caption's top and bottom lines: each one's control points from left to right, as
/// fractions of the box's width and height (0,0 the top-left corner). They may lie outside the box,
/// which goes by the lines' ends. An empty line is the box's own edge.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CaptionLines {
    pub top: Vec<(f64, f64)>,
    pub bottom: Vec<(f64, f64)>,
    /// How round the bottom line is, when that is not the text's own smoothness.
    pub bottom_smoothness: Option<f64>,
}

/// How a text box's letters are drawn and set, beside their font, size and first colour. Each kind
/// of text uses what its dialog has: only journal text aligns and spaces its lines, only ribbon
/// text has a smoothness, connected ends and overlap modes. A text's shadow is in its item's
/// look, as a picture's is.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    pub fill: TextFill,
    /// The colour a [`TextFill::Blend`] ends in.
    pub colour_two: Rgba,
    /// The picture of a [`TextFill::Image`], named as a picture's source is. Empty, or not
    /// found: the plain colour.
    pub fill_image: String,
    /// How that picture is scaled, turned and moved before it is repeated, in its own pixels (each
    /// a 200th of an inch): x' = a x + c y + e, y' = b x + d y + f.
    pub fill_place: [f64; 6],
    pub outline: TextOutline,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    /// Which of its font's scripts a text is in (Character Set, Script), as Windows numbers them: 1
    /// is the default. It is only kept: letters are found by themselves.
    pub script: i32,
    pub align: TextAlign,
    /// Room between letters: 1 is the font's own, 2 adds a space's width after each letter.
    pub character_spacing: f64,
    /// Journal text: from one line to the next, times the height of the text's letters.
    pub line_spacing: f64,
    /// Ribbon text and bendable captions: how round a curve goes through its points, 0 for
    /// straight lines.
    pub smoothness: f64,
    /// Ribbon text: its curve goes on from its last point to its first (connected ends).
    pub closed: bool,
    /// Ribbon text: letters move on along the curve until they do not overlap.
    pub prevent_overlapping: bool,
    /// Which letters are kept from overlapping, when any are.
    pub overlap_mode: OverlapMode,
    /// Ribbon text: how far below its curve the letters stand, in inches (above it when negative).
    pub below_curve: f64,
}

impl Default for TextStyle {
    /// What the original gives a new text: its plain first colour, no outline, plain letters.
    fn default() -> Self {
        TextStyle {
            fill: TextFill::Solid,
            colour_two: Rgba { r: 0, g: 0, b: 255, a: 255 },
            fill_image: String::new(),
            fill_place: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            outline: TextOutline::default(),
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            script: 1,
            align: TextAlign::Left,
            character_spacing: 1.0,
            line_spacing: 1.2,
            smoothness: 1.0,
            closed: false,
            prevent_overlapping: false,
            overlap_mode: OverlapMode::AdjacentCharacters,
            below_curve: -0.015,
        }
    }
}

/// What a text's letters are filled with. The alpha of the text's colour is 1 less the dialog's
/// Transparency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextFill {
    /// The text's colour.
    #[default]
    Solid,
    /// From the text's colour at the top of the letters to its second colour at their bottom.
    Blend,
    /// A picture or pattern, repeated at its own size, as see-through as the text's colour.
    Image,
}

/// The line round a text's letters: outside them, never under a see-through fill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextOutline {
    pub visible: bool,
    pub colour: Rgba,
    /// The dialog's Thickness, in inches; half of it shows outside the letters.
    pub thickness: f64,
}

impl Default for TextOutline {
    /// The original's: none, and 5 pixels of pink at 200 pixels per inch once shown.
    fn default() -> Self {
        let colour = Rgba { r: 255, g: 153, b: 204, a: 255 };
        TextOutline { visible: false, colour, thickness: 0.025 }
    }
}

/// Where journal text's lines sit across its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Centre,
    Right,
}

/// Which of a ribbon text's letters are kept from overlapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlapMode {
    /// Each letter and the one before it.
    #[default]
    AdjacentCharacters,
    /// Each letter and those before it in its word.
    WithinWords,
    /// Each letter and those before it in its word and the word before.
    AdjacentWords,
    /// Each letter and all those before it.
    WholeText,
}

/// An item's id: unique on its page, never reused once removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(pub u64);

/// One item on a page: one layer.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: ItemId,
    pub kind: ItemKind,
    pub placement: Placement,
    /// How its picture is shown in its frame (photos, papers and embellishments). A text box has
    /// only its shadow here; how its letters look is in its [`TextStyle`].
    pub look: PictureLook,
}

/// How a picture is shown in its frame: mirrored (Effects > Flip Horizontal and Flip
/// Vertical), cropped (Crop), cut by a shape (Custom shape) and by the eraser (Effects > Eraser),
/// see-through (Transparency), with a shadow (Shadow) and its colours changed (Adjust color).
#[derive(Debug, Clone, PartialEq)]
pub struct PictureLook {
    /// The part of the (mirrored) picture that fills the frame.
    pub crop: Crop,
    /// 1 is solid, 0 fully see-through: 1 less the dialog's Transparency. The shadow fades with it.
    pub opacity: f64,
    pub shadow: Shadow,
    pub adjust: AdjustColour,
    /// Mirrored left to right.
    pub flip_x: bool,
    /// Mirrored top to bottom.
    pub flip_y: bool,
    /// The shape: stretched over the frame, not mirrored with the picture.
    pub shape: Option<Mask>,
    /// The eraser's mask: stretched over the frame and mirrored with the picture.
    pub eraser: Option<Mask>,
    /// Where a paper scrap's (mirrored) picture is repeated from, turned and as large as this, in
    /// page pixels: `[a, b, c, d, e, f]` puts (x, y) at (a x + c y + e, b x + d y + f). Other
    /// pictures have none.
    pub pattern: [f64; 6],
}

/// A paper scrap's pattern that was not moved, turned or zoomed.
pub const PATTERN_AS_IS: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

impl Default for PictureLook {
    /// The whole picture, solid, with no shadow and its own colours.
    fn default() -> Self {
        PictureLook {
            crop: Crop::WHOLE,
            opacity: 1.0,
            shadow: Shadow::default(),
            adjust: AdjustColour::default(),
            flip_x: false,
            flip_y: false,
            shape: None,
            eraser: None,
            pattern: PATTERN_AS_IS,
        }
    }
}

/// The part of a picture kept by a crop, as fractions of the picture's width and height, measured
/// from the top-left corner of the picture as shown (after its flips).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crop {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Crop {
    /// Nothing cut off.
    pub const WHOLE: Crop = Crop { x: 0.0, y: 0.0, width: 1.0, height: 1.0 };
}

/// A shadow's angle, distance, blur and colour, as the Shadow Settings dialog has them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowStyle {
    /// Degrees, as the dialog shows them, `0.0..360.0`: 0 casts the shadow straight down, 90 to
    /// the left, 180 up, 270 to the right.
    pub angle: f64,
    /// Inches from the picture.
    pub distance: f64,
    /// Inches the edge is softened to each side.
    pub blur: f64,
    /// Its alpha is 1 less the dialog's Transparency.
    pub colour: Rgba,
}

impl Default for ShadowStyle {
    /// What a new object gets: 10 and 8 pixels at the default 200 pixels per inch, black at 25%
    /// transparency, to the bottom right.
    fn default() -> Self {
        ShadowStyle {
            angle: 315.0,
            distance: 0.05,
            blur: 0.04,
            colour: Rgba { a: 191, ..Rgba::BLACK },
        }
    }
}

/// An item's shadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub enabled: bool,
    /// Shares the page's shadow settings (Global): see [`Page::set_shadow`].
    pub global: bool,
    /// The style it is drawn with, for a global shadow too.
    pub style: ShadowStyle,
}

impl Default for Shadow {
    fn default() -> Self {
        Shadow { enabled: false, global: true, style: ShadowStyle::default() }
    }
}

/// Changes to a picture's colours (Adjust color; also what Grayscale and Sepia set).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdjustColour {
    pub enabled: bool,
    /// A share of the colour circle (1 is 360 degrees): added to each hue when relative, else the
    /// hue every pixel gets.
    pub hue: f64,
    pub hue_relative: bool,
    /// -1 to 1 when relative: the share of the way to grey (below 0) or to full colour (above 0).
    /// Else the saturation every pixel gets, 0 to 1.
    pub saturation: f64,
    pub saturation_relative: bool,
    /// -1 to 1, always relative: the share of the way to black (below 0) or white (above 0).
    pub lightness: f64,
}

impl Default for AdjustColour {
    fn default() -> Self {
        AdjustColour {
            enabled: false,
            hue: 0.0,
            hue_relative: true,
            saturation: 0.0,
            saturation_relative: true,
            lightness: 0.0,
        }
    }
}

/// A mask picture: where it is white the picture shows, where black it is cut away, and grey
/// shows it partly; inverted, the other way round.
#[derive(Debug, Clone, PartialEq)]
pub struct Mask {
    /// The mask's picture file, named as a picture's source is.
    pub source: String,
    /// Black keeps and white cuts.
    pub invert: bool,
}

/// What can go wrong when changing a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// No item on the page has this id.
    NoSuchItem(ItemId),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelError::NoSuchItem(id) => write!(f, "no item {} on this page", id.0),
        }
    }
}

impl std::error::Error for ModelError {}

/// How a page's background picture is shown, and what is kept while none is.
#[derive(Debug, Clone, PartialEq)]
pub struct BackgroundLook {
    /// The page's colour behind its background picture. White, and of no use, while the background
    /// is a plain colour: that is the page's colour then ([`Page::colour`]).
    pub behind: Rgba,
    /// 1 is solid, 0 fully see-through: 1 less the dialog's Transparency.
    pub opacity: f64,
    /// The picture that was the background before it was turned off, to turn it on again.
    pub turned_off: Option<String>,
}

impl Default for BackgroundLook {
    fn default() -> Self {
        BackgroundLook { behind: Rgba::WHITE, opacity: 1.0, turned_off: None }
    }
}

/// A scrapbook page: size, background paper and its items, bottom to top.
#[derive(Debug, Clone)]
pub struct Page {
    pub size: Size,
    pub background: Paper,
    /// Whether a background picture is repeated at its own size, not stretched over the page.
    pub background_tiled: bool,
    /// The rest of what Page Settings has for the background.
    pub background_look: BackgroundLook,
    /// What the page's width and height are given in. [`Page::size`] is in inches whatever it is.
    pub size_unit: SizeUnit,
    /// The page's pixels per inch or centimetre.
    pub resolution: Resolution,
    /// The style every shadow marked Global shares. Change it with [`Page::set_shadow`].
    pub global_shadow: ShadowStyle,
    items: Vec<Item>,
    /// Each after the groups inside it.
    groups: Vec<Group>,
    /// The objects that are pinned, and those that are locked.
    pinned: BTreeSet<ItemId>,
    locked: BTreeSet<ItemId>,
    next_id: u64,
}

impl PartialEq for Page {
    /// Whether they show the same, in the same groups, pinned and locked alike. The ids their next items get do not count.
    fn eq(&self, other: &Page) -> bool {
        self.size == other.size
            && self.background == other.background
            && self.background_tiled == other.background_tiled
            && self.background_look == other.background_look
            && self.size_unit == other.size_unit
            && self.resolution == other.resolution
            && self.global_shadow == other.global_shadow
            && self.items == other.items
            && self.groups == other.groups
            && self.pinned == other.pinned
            && self.locked == other.locked
    }
}

impl Page {
    /// An empty page of this size, on plain white.
    pub fn new(size: Size) -> Self {
        Self {
            size,
            background: Paper::Solid(Rgba::WHITE),
            background_tiled: false,
            background_look: BackgroundLook::default(),
            size_unit: SizeUnit::default(),
            resolution: Resolution::default(),
            global_shadow: ShadowStyle::default(),
            items: Vec::new(),
            groups: Vec::new(),
            pinned: BTreeSet::new(),
            locked: BTreeSet::new(),
            next_id: 1,
        }
    }

    /// The page's colour: its background, or what is behind its background picture.
    pub fn colour(&self) -> Rgba {
        match self.background {
            Paper::Solid(colour) => colour,
            Paper::Image(_) => self.background_look.behind,
        }
    }

    /// Give the page this colour and background picture, which is not shown unless `shown`.
    pub fn set_background(&mut self, colour: Rgba, picture: Option<String>, shown: bool) {
        let look = &mut self.background_look;
        (self.background, look.behind, look.turned_off) = match picture {
            Some(picture) if shown => (Paper::Image(picture), colour, None),
            picture => (Paper::Solid(colour), Rgba::WHITE, picture),
        };
    }

    /// The items, bottom layer first.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The item ids, bottom layer first.
    pub fn ids(&self) -> Vec<ItemId> {
        self.items.iter().map(|i| i.id).collect()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn get(&self, id: ItemId) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    /// What the item shows, to change it (a text box's words, a photo's file).
    /// Its id and placement change only through the page's ops.
    pub fn kind_mut(&mut self, id: ItemId) -> Option<&mut ItemKind> {
        self.get_mut(id).map(|i| &mut i.kind)
    }

    fn get_mut(&mut self, id: ItemId) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    /// The item's layer: 0 is the bottom.
    pub fn z_index(&self, id: ItemId) -> Option<usize> {
        self.items.iter().position(|i| i.id == id)
    }

    fn index(&self, id: ItemId) -> Result<usize, ModelError> {
        self.z_index(id).ok_or(ModelError::NoSuchItem(id))
    }

    fn item_mut(&mut self, id: ItemId) -> Result<&mut Item, ModelError> {
        self.get_mut(id).ok_or(ModelError::NoSuchItem(id))
    }

    /// Adds an item on top of the others and returns its new id.
    pub fn add(&mut self, kind: ItemKind, placement: Placement) -> ItemId {
        let id = ItemId(self.next_id);
        self.next_id += 1;
        let placement = placement.rotated(placement.rotation);
        // A new item's shadow is off and marked Global, so it has the page's style.
        let shadow = Shadow { style: self.global_shadow, ..Shadow::default() };
        let look = PictureLook { shadow, ..PictureLook::default() };
        self.items.push(Item { id, kind, placement, look });
        id
    }

    /// Never gives a new item an id that this other state of the page gave to one. For a page that
    /// goes back to how it was.
    pub fn keep_ids_of(&mut self, other: &Page) {
        self.next_id = self.next_id.max(other.next_id);
    }

    /// Takes the item off the page, and out of its group, and gives it back.
    pub fn remove(&mut self, id: ItemId) -> Result<Item, ModelError> {
        let at = self.index(id)?;
        let item = self.items.remove(at);
        self.forget(id);
        Ok(item)
    }

    /// Puts the item at this layer (0 is the bottom; past the top means the top).
    pub fn set_z_index(&mut self, id: ItemId, z: usize) -> Result<(), ModelError> {
        let at = self.index(id)?;
        let item = self.items.remove(at);
        let z = z.min(self.items.len());
        self.items.insert(z, item);
        Ok(())
    }

    /// Moves the item up one layer. Already on top: no change.
    pub fn bring_forward(&mut self, id: ItemId) -> Result<(), ModelError> {
        let at = self.index(id)?;
        if at + 1 < self.items.len() {
            self.items.swap(at, at + 1);
        }
        Ok(())
    }

    /// Moves the item down one layer. Already at the bottom: no change.
    pub fn send_backward(&mut self, id: ItemId) -> Result<(), ModelError> {
        let at = self.index(id)?;
        if at > 0 {
            self.items.swap(at, at - 1);
        }
        Ok(())
    }

    /// Puts the item above all the others.
    pub fn bring_to_front(&mut self, id: ItemId) -> Result<(), ModelError> {
        self.set_z_index(id, usize::MAX)
    }

    /// Puts the item below all the others.
    pub fn send_to_back(&mut self, id: ItemId) -> Result<(), ModelError> {
        self.set_z_index(id, 0)
    }

    /// Puts the item's top-left corner at (x, y).
    pub fn move_to(&mut self, id: ItemId, x: f64, y: f64) -> Result<(), ModelError> {
        let p = &mut self.item_mut(id)?.placement;
        p.x = x;
        p.y = y;
        Ok(())
    }

    /// Shifts the item, or the group with all in it, by (dx, dy).
    pub fn move_by(&mut self, id: ItemId, dx: f64, dy: f64) -> Result<(), ModelError> {
        if self.group(id).is_some() {
            return self.move_group_by(id, dx, dy);
        }
        let p = &mut self.item_mut(id)?.placement;
        p.x += dx;
        p.y += dy;
        Ok(())
    }

    /// Gives the item a new size; its top-left corner stays put.
    pub fn resize(&mut self, id: ItemId, size: Size) -> Result<(), ModelError> {
        self.item_mut(id)?.placement.size = size;
        Ok(())
    }

    /// Sets how the item's picture is shown in its frame. A global shadow set this way does not
    /// reach the page's other items: [`Page::set_shadow`] does that.
    pub fn set_look(&mut self, id: ItemId, look: PictureLook) -> Result<(), ModelError> {
        self.item_mut(id)?.look = look;
        Ok(())
    }

    /// Sets the item's shadow, as the original's Shadow Settings does: with Global on, its style
    /// becomes the page's and that of every other global shadow (each keeps its own on or off).
    pub fn set_shadow(&mut self, id: ItemId, shadow: Shadow) -> Result<(), ModelError> {
        self.item_mut(id)?.look.shadow = shadow;
        if shadow.global {
            self.global_shadow = shadow.style;
            for item in self.items.iter_mut().filter(|i| i.look.shadow.global) {
                item.look.shadow.style = shadow.style;
            }
        }
        Ok(())
    }

    /// Turns the item to `degrees` clockwise (normalised to `0.0..360.0`).
    pub fn rotate_to(&mut self, id: ItemId, degrees: f64) -> Result<(), ModelError> {
        self.item_mut(id)?.placement.rotation = normalise_degrees(degrees);
        Ok(())
    }

    /// Turns the item by `degrees` more, clockwise.
    pub fn rotate_by(&mut self, id: ItemId, degrees: f64) -> Result<(), ModelError> {
        let p = &mut self.item_mut(id)?.placement;
        p.rotation = normalise_degrees(p.rotation + degrees);
        Ok(())
    }
}
