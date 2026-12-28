//! The saved project file (`.sbm`): read it into a [`Document`] and write it back.
//!
//! A project is one XML text file (ISO-8859-1, CRLF line ends, one element per
//! line) plus a folder of copied pictures; a template's `_sbm_template.sbm` uses
//! the same schema with a few older spellings, which the reader accepts and the
//! writer keeps. The layout is in `research/project-format.md`.
//!
//! The model here is the file as the original writes it: page pixels, corner
//! points, colours as hex text. It is not the inch-based page model of
//! [`crate::model`]; it is what that model is loaded from and saved to.
//!
//! Object kinds this reader does not know, and unknown child elements of the
//! kinds it does, are kept as plain elements and written back as they were read.

use std::fmt;
use std::path::Path;

use roxmltree::Node;

mod copied;
pub use copied::{CopiedObjects, read_path, written_path};

/// The product id every Scrapbook MAX! 2.0 project and template carries. The
/// original refuses to open a file with another one, so a writer keeps it.
pub const PRODUCT_ID: &str = "{464A3546-6B47-4F3D-B18D-259B29D19F30}";

/// The version a project saved by Scrapbook MAX! 2.0.7.0 says it is.
pub const PRODUCT_VERSION: &str = "2.0.7.0";

/// Why a project file could not be read or written.
#[derive(Debug)]
pub enum ProjectError {
    /// Reading or writing the file failed.
    Io(std::io::Error),
    /// The text is not well-formed XML.
    Xml(String),
    /// The root element is not `<DocumentData>`.
    NotAProject { root: String },
    /// A required element is missing.
    Missing { parent: String, element: String },
    /// A required attribute is missing.
    MissingAttribute { element: String, attribute: String },
    /// A value is not what the format allows (a number, a 0/1 flag).
    BadValue { element: String, attribute: String, value: String },
}

impl fmt::Display for ProjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProjectError::Io(e) => write!(f, "project file: {e}"),
            ProjectError::Xml(m) => write!(f, "project file is not valid XML: {m}"),
            ProjectError::NotAProject { root } => {
                write!(
                    f,
                    "not a scrapbook project (.sbm): the root element is <{root}>, not <DocumentData>"
                )
            }
            ProjectError::Missing { parent, element } => {
                write!(f, "project file: <{parent}> has no <{element}>")
            }
            ProjectError::MissingAttribute { element, attribute } => {
                write!(f, "project file: <{element}> has no {attribute} attribute")
            }
            ProjectError::BadValue { element, attribute, value } => {
                write!(f, "project file: <{element}> {attribute}=\"{value}\" is not a valid value")
            }
        }
    }
}

impl std::error::Error for ProjectError {}

impl From<std::io::Error> for ProjectError {
    fn from(e: std::io::Error) -> Self {
        ProjectError::Io(e)
    }
}

/// A colour as the file writes it: hex digits, normally 8 (RRGGBBAA, lowercase).
///
/// Kept as text because the original also writes shorter values (`BGColor="0000"`
/// on unused eraser and shape transforms), whose meaning is unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexColour(pub String);

impl HexColour {
    /// The 8-digit form of a colour.
    pub fn from_rgba(c: crate::model::Rgba) -> Self {
        HexColour(format!("{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a))
    }

    /// The colour, when the text is 8 hex digits.
    pub fn rgba(&self) -> Option<crate::model::Rgba> {
        let s = &self.0;
        if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
        Some(crate::model::Rgba { r: byte(0)?, g: byte(2)?, b: byte(4)?, a: byte(6)? })
    }
}

/// An element kept as it was read: for parts of the file this reader does not
/// model (music tracks, group objects, handle and segment lists).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Element {
    pub name: String,
    /// Attributes in file order.
    pub attributes: Vec<(String, String)>,
    /// Text content, for an element with no child elements.
    pub text: String,
    pub children: Vec<Element>,
}

/// A whole project (or template) file.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// Whether the file starts with the `<?xml ...?>` declaration (a project
    /// always does; the Blank Scrapbook template does not).
    pub declaration: bool,
    pub product_version: String,
    pub product_id: String,
    pub ir_product_name: String,
    pub product_type: String,
    pub project_info: ProjectInfo,
    /// Where the project was last published; only a saved project has it.
    pub publish_locations: Option<PublishLocations>,
    /// Stroke defaults of the drawing engine; only a saved project has them.
    pub master_pipeline_settings: Option<MasterPipelineSettings>,
    /// The pages, in tab order.
    pub pages: Vec<Page>,
}

/// `<ProjectInfo>`: music, the template the project came from, and its tags.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectInfo {
    pub shuffle_music: bool,
    /// Background music tracks, as read (no sample has one yet).
    pub tracks: Vec<Element>,
    /// Absolute Windows path of the template the project started from (information only).
    pub template_name: String,
    /// Comma list of tags.
    pub tags: String,
    /// The Blank Scrapbook template spells the element `<tags>`; kept so it writes back the same.
    pub lowercase_tags: bool,
}

/// `<PublishLocations>`: the six output paths, empty until the user publishes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PublishLocations {
    pub ssexe_filename: String,
    pub pdf_filename: String,
    pub images_folder: String,
    pub scnsaver_filename: String,
    pub html_output_folder: String,
    pub video_filename: String,
}

/// `<MasterPipelineSettings>`: the same numbers in every saved sample.
#[derive(Debug, Clone, PartialEq)]
pub struct MasterPipelineSettings {
    pub world_units: f64,
    pub miter_limit: f64,
    pub inner_miter_limit: f64,
    pub stroke_width: f64,
    pub stroke_stroke_width: f64,
    pub stroke_cap: f64,
    pub stroke_join: f64,
    pub stroke_inner_join: f64,
    pub contour_width: f64,
    pub contour_join: f64,
    pub contour_inner_join: f64,
}

impl Default for MasterPipelineSettings {
    fn default() -> Self {
        Self {
            world_units: 0.0,
            miter_limit: 4.0,
            inner_miter_limit: 1.01,
            stroke_width: 0.0,
            stroke_stroke_width: 0.0,
            stroke_cap: 0.0,
            stroke_join: 0.0,
            stroke_inner_join: 1.0,
            contour_width: 0.0,
            contour_join: 0.0,
            contour_inner_join: 1.0,
        }
    }
}

/// One page.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// The tab text ("Page 1").
    pub name: String,
    /// Size in pixels at the page's resolution.
    pub width: f64,
    pub height: f64,
    /// Absolute path of the page's picture; may name another project's folder
    /// after Save As, so a reader should not trust it.
    pub thumbnail: String,
    pub size: PageSizeData,
    pub background: Background,
    /// The page-wide shadow used by objects with `global_shadow_enabled`.
    pub shadow: Shadow,
    /// The Blank Scrapbook template writes the page shadow as `<Shadow>`, not
    /// `<GlobalShadow>`; kept so it writes back the same.
    pub shadow_spelled_short: bool,
    /// Objects, back to front: the first is drawn first.
    pub objects: Vec<Object>,
}

/// `<PageSizeData>`: the page size in inches and its resolution.
#[derive(Debug, Clone, PartialEq)]
pub struct PageSizeData {
    pub height: f64,
    pub width: f64,
    /// Dots per inch.
    pub resolution: f64,
    pub resolution_unit: i32,
    pub height_width_unit: i32,
}

/// `<Background>`: the page colour and an optional picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Background {
    pub color: HexColour,
    pub show_image: bool,
    pub tile_image: bool,
    /// Relative to the project's `Resources` folder, with backslashes.
    pub image_file: String,
    /// 0-255.
    pub image_alpha: f64,
}

/// A shadow: the page's `<GlobalShadow>` or an object's own `<Shadow>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Shadow {
    pub enabled: bool,
    /// Radians.
    pub angle: f64,
    /// Pixels.
    pub distance: f64,
    /// Pixels.
    pub blur_radius: f64,
    pub color: HexColour,
}

impl Shadow {
    /// The shadow a new page and a new object get.
    pub fn default_with(enabled: bool) -> Self {
        Shadow {
            enabled,
            angle: 7.06858347057703,
            distance: 10.0,
            blur_radius: 8.0,
            color: HexColour("000000bf".into()),
        }
    }
}

/// One object on a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    /// Default name plus a counter ("Photo1", "Caption1").
    pub name: String,
    pub locked: bool,
    pub pinned: bool,
    /// Uses the page's shadow.
    pub global_shadow_enabled: bool,
    pub body: ObjectBody,
    /// Child elements this reader does not know for the object's kind (an
    /// older template's journal text has `<OutlinePipeline>`), kept as read
    /// and written after the known ones.
    pub extra: Vec<Element>,
}

/// What an object is, with what only that kind has.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectBody {
    /// Type 1: a caption (text stretched between two lines).
    Caption(Caption),
    /// Type 2: journal text (a paragraph wrapped in a box).
    JournalText(JournalText),
    /// Type 3: a photo, paper scrap or embellishment.
    Picture(Picture),
    /// Type 6: ribbon text (text along a curve).
    RibbonText(RibbonText),
    /// Type 30: a group of objects.
    Group(Group),
    /// Any other type, with its child elements as read.
    Other { type_code: i32, children: Vec<Element> },
}

impl ObjectBody {
    /// The `Type` number the file uses for this kind.
    pub fn type_code(&self) -> i32 {
        match self {
            ObjectBody::Caption(_) => 1,
            ObjectBody::JournalText(_) => 2,
            ObjectBody::Picture(_) => 3,
            ObjectBody::RibbonText(_) => 6,
            ObjectBody::Group(_) => 30,
            ObjectBody::Other { type_code, .. } => *type_code,
        }
    }
}

/// A point in page pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// `<Segments>`: the closed flag (absent on a polyline's) and any children.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Segments {
    pub closed: Option<bool>,
    pub children: Vec<Element>,
}

/// `<RectangleSettings>`.
#[derive(Debug, Clone, PartialEq)]
pub struct RectangleSettings {
    /// Width / height.
    pub aspect_ratio: f64,
    /// Written by pictures, not by text boxes.
    pub maintain_aspect_ratio: Option<bool>,
}

/// `<InteractiveRectangle>`: four corner points, top-left first, then clockwise.
#[derive(Debug, Clone, PartialEq)]
pub struct InteractiveRectangle {
    pub points: Vec<Point>,
    pub handles: Vec<Element>,
    pub segments: Segments,
    pub settings: RectangleSettings,
}

/// A line through points (`<InteractivePolyline>`) and how much it is smoothed:
/// a caption's top and bottom lines, a ribbon text's curve.
#[derive(Debug, Clone, PartialEq)]
pub struct SmoothedLine {
    pub closed: bool,
    pub points: Vec<Point>,
    pub handles: Vec<Element>,
    pub segments: Segments,
    pub smoothness: f64,
}

/// A 2D affine matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub sx: f64,
    pub shy: f64,
    pub shx: f64,
    pub sy: f64,
    pub tx: f64,
    pub ty: f64,
}

impl Matrix {
    pub const IDENTITY: Matrix = Matrix { sx: 1.0, shy: 0.0, shx: 0.0, sy: 1.0, tx: 0.0, ty: 0.0 };
}

/// Crop, zoom, pan and flip of a picture (also of a pattern fill, an eraser, a shape).
#[derive(Debug, Clone, PartialEq)]
pub struct Transforms {
    pub flip_x: bool,
    pub flip_y: bool,
    pub bg_color: HexColour,
    /// The picture's own size in pixels (0 when unused; absent in the oldest templates).
    pub source_width: Option<f64>,
    pub source_height: Option<f64>,
    pub zoom: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub pattern_scale_x: f64,
    pub pattern_scale_y: f64,
    pub preadjust_matrix: Matrix,
    pub crop_scale_x: f64,
    pub crop_scale_y: f64,
    pub crop_matrix: Matrix,
}

impl Transforms {
    /// No crop, zoom or flip, for a picture of `width` x `height` pixels.
    pub fn identity(bg_color: &str, width: f64, height: f64) -> Self {
        Transforms {
            flip_x: false,
            flip_y: false,
            bg_color: HexColour(bg_color.into()),
            source_width: Some(width),
            source_height: Some(height),
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            pattern_scale_x: 1.0,
            pattern_scale_y: 1.0,
            preadjust_matrix: Matrix::IDENTITY,
            crop_scale_x: 1.0,
            crop_scale_y: 1.0,
            crop_matrix: Matrix::IDENTITY,
        }
    }
}

/// What a picture object shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureKind {
    Photo,
    PaperScrap,
    Embellishment,
    Other(i32),
}

impl PictureKind {
    pub fn code(self) -> i32 {
        match self {
            PictureKind::Photo => 0,
            PictureKind::PaperScrap => 1,
            PictureKind::Embellishment => 2,
            PictureKind::Other(n) => n,
        }
    }

    pub fn from_code(n: i32) -> Self {
        match n {
            0 => PictureKind::Photo,
            1 => PictureKind::PaperScrap,
            2 => PictureKind::Embellishment,
            n => PictureKind::Other(n),
        }
    }
}

/// The eraser mask fields, which 2.0.7 writes and the older templates do not.
#[derive(Debug, Clone, PartialEq)]
pub struct Eraser {
    pub apply: bool,
    pub invert: bool,
    pub file: String,
}

/// `<Image>`: the picture, its mask and its transforms.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub kind: PictureKind,
    /// Relative to the project's `Resources` folder, with backslashes; empty for an empty photo frame.
    pub file: String,
    /// 0-255 opacity.
    pub alpha: f64,
    pub apply_shape: bool,
    pub invert_shape: bool,
    pub shape_file: String,
    pub eraser: Option<Eraser>,
    pub transforms: Transforms,
    /// A template writes `<Transforms>`, a 2.0.7 project `<ImageTransforms>`.
    pub transforms_spelled_short: bool,
    pub eraser_transforms: Option<Transforms>,
    pub shape_transforms: Option<Transforms>,
}

/// `<AdjustColor>`.
#[derive(Debug, Clone, PartialEq)]
pub struct AdjustColor {
    pub enabled: bool,
    pub hue: f64,
    pub relative_hue: f64,
    pub saturation: f64,
    pub relative_saturation: f64,
    pub lightness: f64,
}

impl Default for AdjustColor {
    fn default() -> Self {
        AdjustColor {
            enabled: false,
            hue: 0.0,
            relative_hue: 1.0,
            saturation: 0.0,
            relative_saturation: 1.0,
            lightness: 0.0,
        }
    }
}

/// Type 3: a photo, paper scrap or embellishment.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub shadow: Shadow,
    pub image: Image,
    pub adjust_color: AdjustColor,
    pub rectangle: InteractiveRectangle,
}

/// `<Fill>`: the colour or pattern inside text.
#[derive(Debug, Clone, PartialEq)]
pub struct Fill {
    pub color_one: HexColour,
    pub color_two: HexColour,
    pub fill_style: i32,
    pub pattern_image: String,
    pub transforms: Transforms,
}

/// `<Outline>`: the line round text.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    pub color: HexColour,
    pub thickness: f64,
    pub visible: bool,
}

/// `<Font>`: a font by family name (nothing is embedded).
#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    pub typeface: String,
    /// Pixels at the page's resolution.
    pub height: f64,
    pub width: f64,
    pub weight: i32,
    /// Each written only when on.
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
    /// Written by captions, not by journal or ribbon text.
    pub charset: Option<i32>,
}

/// Type 1: a caption.
#[derive(Debug, Clone, PartialEq)]
pub struct Caption {
    pub shadow: Shadow,
    pub fill: Fill,
    pub outline: Outline,
    pub text: String,
    pub spacing: f64,
    pub dist_below_path: f64,
    pub y_font_adjustment: f64,
    pub baseheight: f64,
    pub text_width: f64,
    pub rectangle_mode: i32,
    pub stretch_text_to_fit: bool,
    pub preserve_x_scale: bool,
    pub font: Font,
    /// The top line of the text box.
    pub top: SmoothedLine,
    /// The bottom line of the text box.
    pub bottom: SmoothedLine,
    pub handles: Vec<Element>,
    pub segments: Segments,
    pub settings: RectangleSettings,
}

/// Type 2: journal text.
#[derive(Debug, Clone, PartialEq)]
pub struct JournalText {
    pub shadow: Shadow,
    pub text: String,
    pub fill: Fill,
    pub outline: Outline,
    /// Where lines sit across the box: 0 left, 0.5 centre, 1 right (the
    /// shipped templates use these three; the centre and right meanings are
    /// read from the numbers, not checked in the app).
    pub align: f64,
    pub character_spacing: f64,
    pub line_spacing: f64,
    pub rectangle: InteractiveRectangle,
    pub font: Font,
}

/// Type 30: a group. Its rectangle is the group's box in page pixels; its
/// objects are written whole inside it, back to front, with their own points.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub shadow: Shadow,
    pub rectangle: InteractiveRectangle,
    pub objects: Vec<Object>,
}

/// Type 6: ribbon text.
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonText {
    pub shadow: Shadow,
    pub fill: Fill,
    pub outline: Outline,
    pub text: String,
    pub spacing: f64,
    pub dist_below_path: f64,
    pub y_font_adjustment: f64,
    pub prevent_overlapping: bool,
    pub overlap_mode: i32,
    pub font: Font,
    /// The curve the text follows.
    pub curve: SmoothedLine,
}

impl Document {
    /// A new project with one empty 8 x 8 inch page at 200 dpi, as the New
    /// dialog's Blank Scrapbook writes it. `template_name` is the template's path.
    pub fn new_blank(template_name: &str) -> Self {
        Document {
            declaration: true,
            product_version: PRODUCT_VERSION.into(),
            product_id: PRODUCT_ID.into(),
            ir_product_name: "Scrapbook MAX! 2.0".into(),
            product_type: "Commercial".into(),
            project_info: ProjectInfo {
                shuffle_music: false,
                tracks: Vec::new(),
                template_name: template_name.into(),
                tags: String::new(),
                lowercase_tags: false,
            },
            publish_locations: Some(PublishLocations::default()),
            master_pipeline_settings: Some(MasterPipelineSettings::default()),
            pages: vec![Page::new("Page 1", 8.0, 8.0, 200.0)],
        }
    }

    /// Reads a project file.
    pub fn read(path: &Path) -> Result<Self, ProjectError> {
        Self::parse(&std::fs::read(path)?)
    }

    /// Writes the project file.
    pub fn write(&self, path: &Path) -> Result<(), ProjectError> {
        std::fs::write(path, self.to_bytes())?;
        Ok(())
    }

    /// Parses the file's bytes (ISO-8859-1).
    pub fn parse(bytes: &[u8]) -> Result<Self, ProjectError> {
        let text: String = bytes.iter().map(|&b| b as char).collect();
        Self::parse_str(&text)
    }

    /// Parses the file's text.
    pub fn parse_str(text: &str) -> Result<Self, ProjectError> {
        let xml = roxmltree::Document::parse(text).map_err(|e| ProjectError::Xml(e.to_string()))?;
        let root = xml.root_element();
        if root.tag_name().name() != "DocumentData" {
            return Err(ProjectError::NotAProject { root: root.tag_name().name().to_string() });
        }
        let info = child(root, "ProjectInfo")?;
        let music = child(info, "AudioBGMusic")?;
        let (tags, lowercase_tags) = match opt_child(info, "Tags") {
            Some(n) => (text_of(n), false),
            None => (opt_child(info, "tags").map(text_of).unwrap_or_default(), true),
        };
        let project_info = ProjectInfo {
            shuffle_music: parse_bool("ShuffleMode", "", &text_of(child(music, "ShuffleMode")?))?,
            tracks: opt_child(music, "Tracks").map(|t| raw_children(t)).unwrap_or_default(),
            template_name: opt_child(info, "TemplateName").map(text_of).unwrap_or_default(),
            tags,
            lowercase_tags,
        };
        let publish_locations = match opt_child(root, "PublishLocations") {
            None => None,
            Some(p) => {
                let t = |name: &str| opt_child(p, name).map(text_of).unwrap_or_default();
                Some(PublishLocations {
                    ssexe_filename: t("SSEXE_Filename"),
                    pdf_filename: t("PDF_Filename"),
                    images_folder: t("Images_Folder"),
                    scnsaver_filename: t("SCNSAVER_Filename"),
                    html_output_folder: t("HTML_OutputFolder"),
                    video_filename: t("Video_Filename"),
                })
            }
        };
        let master_pipeline_settings = match opt_child(root, "MasterPipelineSettings") {
            None => None,
            Some(m) => Some(MasterPipelineSettings {
                world_units: num(m, "WorldUnits")?,
                miter_limit: num(m, "MiterLimit")?,
                inner_miter_limit: num(m, "InnerMiterLimit")?,
                stroke_width: num(m, "StrokeWidth")?,
                stroke_stroke_width: num(m, "StrokeStrokeWidth")?,
                stroke_cap: num(m, "StrokeCap")?,
                stroke_join: num(m, "StrokeJoin")?,
                stroke_inner_join: num(m, "StrokeInnerJoin")?,
                contour_width: num(m, "ContourWidth")?,
                contour_join: num(m, "ContourJoin")?,
                contour_inner_join: num(m, "ContourInnerJoin")?,
            }),
        };
        let pages = elements(root)
            .filter(|n| n.has_tag_name("Page"))
            .map(read_page)
            .collect::<Result<_, _>>()?;
        Ok(Document {
            declaration: text.trim_start().starts_with("<?xml"),
            product_version: opt_child(root, "ProductVersion").map(text_of).unwrap_or_default(),
            product_id: opt_child(root, "ProductID").map(text_of).unwrap_or_default(),
            ir_product_name: opt_child(root, "IRProductName").map(text_of).unwrap_or_default(),
            product_type: opt_child(root, "ProductType").map(text_of).unwrap_or_default(),
            project_info,
            publish_locations,
            master_pipeline_settings,
            pages,
        })
    }

    /// The file's bytes: ISO-8859-1, CRLF line ends, one element per line.
    /// Characters outside ISO-8859-1 are written as character references.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.to_xml().chars().map(|c| c as u32 as u8).collect()
    }

    /// The file's text. Every character is ISO-8859-1 (others are escaped).
    pub fn to_xml(&self) -> String {
        let mut w = Writer::default();
        if self.declaration {
            w.out.push_str("<?xml version=\"1.0\" encoding=\"iso-8859-1\"?>");
        }
        w.open("DocumentData", &[]);
        w.text("ProductVersion", &self.product_version);
        w.text("ProductID", &self.product_id);
        w.text("IRProductName", &self.ir_product_name);
        w.text("ProductType", &self.product_type);
        let info = &self.project_info;
        w.open("ProjectInfo", &[]);
        w.open("AudioBGMusic", &[]);
        w.text("ShuffleMode", flag(info.shuffle_music));
        w.raw_parent("Tracks", &info.tracks);
        w.close("AudioBGMusic");
        w.text("TemplateName", &info.template_name);
        w.text(if info.lowercase_tags { "tags" } else { "Tags" }, &info.tags);
        w.close("ProjectInfo");
        if let Some(p) = &self.publish_locations {
            w.open("PublishLocations", &[]);
            w.text("SSEXE_Filename", &p.ssexe_filename);
            w.text("PDF_Filename", &p.pdf_filename);
            w.text("Images_Folder", &p.images_folder);
            w.text("SCNSAVER_Filename", &p.scnsaver_filename);
            w.text("HTML_OutputFolder", &p.html_output_folder);
            w.text("Video_Filename", &p.video_filename);
            w.close("PublishLocations");
        }
        if let Some(m) = &self.master_pipeline_settings {
            w.empty(
                "MasterPipelineSettings",
                &[
                    ("WorldUnits", number(m.world_units)),
                    ("MiterLimit", number(m.miter_limit)),
                    ("InnerMiterLimit", number(m.inner_miter_limit)),
                    ("StrokeWidth", number(m.stroke_width)),
                    ("StrokeStrokeWidth", number(m.stroke_stroke_width)),
                    ("StrokeCap", number(m.stroke_cap)),
                    ("StrokeJoin", number(m.stroke_join)),
                    ("StrokeInnerJoin", number(m.stroke_inner_join)),
                    ("ContourWidth", number(m.contour_width)),
                    ("ContourJoin", number(m.contour_join)),
                    ("ContourInnerJoin", number(m.contour_inner_join)),
                ],
            );
        }
        for page in &self.pages {
            write_page(&mut w, page);
        }
        w.close("DocumentData");
        w.out
    }
}

impl Page {
    /// An empty page of `width` x `height` inches at `dpi`, white, with the default shadow.
    pub fn new(name: &str, width: f64, height: f64, dpi: f64) -> Self {
        Page {
            name: name.into(),
            width: (width * dpi).round(),
            height: (height * dpi).round(),
            thumbnail: String::new(),
            size: PageSizeData {
                height,
                width,
                resolution: dpi,
                resolution_unit: 0,
                height_width_unit: 1,
            },
            background: Background {
                color: HexColour("ffffffff".into()),
                show_image: false,
                tile_image: false,
                image_file: String::new(),
                image_alpha: 255.0,
            },
            shadow: Shadow::default_with(true),
            shadow_spelled_short: false,
            objects: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------- reading

fn elements<'a, 'i>(node: Node<'a, 'i>) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children().filter(|n| n.is_element())
}

fn opt_child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    elements(node).find(|n| n.has_tag_name(name))
}

fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Result<Node<'a, 'i>, ProjectError> {
    opt_child(node, name).ok_or_else(|| ProjectError::Missing {
        parent: node.tag_name().name().to_string(),
        element: name.to_string(),
    })
}

fn text_of(node: Node<'_, '_>) -> String {
    node.text().unwrap_or_default().to_string()
}

fn string(node: Node<'_, '_>, name: &str) -> Result<String, ProjectError> {
    node.attribute(name).map(str::to_string).ok_or_else(|| ProjectError::MissingAttribute {
        element: node.tag_name().name().to_string(),
        attribute: name.to_string(),
    })
}

fn bad(node: Node<'_, '_>, name: &str, value: &str) -> ProjectError {
    ProjectError::BadValue {
        element: node.tag_name().name().to_string(),
        attribute: name.to_string(),
        value: value.to_string(),
    }
}

fn num(node: Node<'_, '_>, name: &str) -> Result<f64, ProjectError> {
    let s = string(node, name)?;
    s.trim().parse::<f64>().map_err(|_| bad(node, name, &s))
}

fn opt_num(node: Node<'_, '_>, name: &str) -> Result<Option<f64>, ProjectError> {
    node.attribute(name).map(|_| num(node, name)).transpose()
}

fn int(node: Node<'_, '_>, name: &str) -> Result<i32, ProjectError> {
    let s = string(node, name)?;
    s.trim().parse::<i32>().map_err(|_| bad(node, name, &s))
}

fn parse_bool(element: &str, attribute: &str, s: &str) -> Result<bool, ProjectError> {
    match s.trim() {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(ProjectError::BadValue {
            element: element.to_string(),
            attribute: attribute.to_string(),
            value: s.to_string(),
        }),
    }
}

fn boolean(node: Node<'_, '_>, name: &str) -> Result<bool, ProjectError> {
    parse_bool(node.tag_name().name(), name, &string(node, name)?)
}

fn opt_boolean(node: Node<'_, '_>, name: &str) -> Result<Option<bool>, ProjectError> {
    match node.attribute(name) {
        None => Ok(None),
        Some(_) => boolean(node, name).map(Some),
    }
}

fn colour(node: Node<'_, '_>, name: &str) -> Result<HexColour, ProjectError> {
    string(node, name).map(HexColour)
}

fn raw(node: Node<'_, '_>) -> Element {
    let children: Vec<Element> = raw_children(node);
    Element {
        name: node.tag_name().name().to_string(),
        attributes: node
            .attributes()
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect(),
        text: if children.is_empty() { text_of(node) } else { String::new() },
        children,
    }
}

fn raw_children(node: Node<'_, '_>) -> Vec<Element> {
    elements(node).map(raw).collect()
}

fn read_page(node: Node<'_, '_>) -> Result<Page, ProjectError> {
    let size = child(node, "PageSizeData")?;
    let size_num = |name: &str| -> Result<f64, ProjectError> {
        let n = child(size, name)?;
        let s = text_of(n);
        s.trim().parse::<f64>().map_err(|_| bad(n, "", &s))
    };
    let size_int = |name: &str| -> Result<i32, ProjectError> {
        let n = child(size, name)?;
        let s = text_of(n);
        s.trim().parse::<i32>().map_err(|_| bad(n, "", &s))
    };
    let bg = child(node, "Background")?;
    let (shadow_node, shadow_spelled_short) = match opt_child(node, "GlobalShadow") {
        Some(s) => (s, false),
        None => (child(node, "Shadow")?, true),
    };
    Ok(Page {
        name: string(node, "Name")?,
        width: num(node, "Width")?,
        height: num(node, "Height")?,
        thumbnail: node.attribute("Thumbnail").unwrap_or_default().to_string(),
        size: PageSizeData {
            height: size_num("Height")?,
            width: size_num("Width")?,
            resolution: size_num("Resolution")?,
            resolution_unit: size_int("ResolutionUnit")?,
            height_width_unit: size_int("HeightWidthUnit")?,
        },
        background: Background {
            color: colour(bg, "Color")?,
            show_image: boolean(bg, "ShowImage")?,
            tile_image: boolean(bg, "TileImage")?,
            image_file: string(bg, "ImageFile")?,
            image_alpha: num(bg, "ImageAlpha")?,
        },
        shadow: read_shadow(shadow_node)?,
        shadow_spelled_short,
        objects: elements(node)
            .filter(|n| n.has_tag_name("Object"))
            .map(read_object)
            .collect::<Result<_, _>>()?,
    })
}

fn read_shadow(n: Node<'_, '_>) -> Result<Shadow, ProjectError> {
    Ok(Shadow {
        enabled: boolean(n, "Enabled")?,
        angle: num(n, "Angle")?,
        distance: num(n, "Distance")?,
        blur_radius: num(n, "BlurRadius")?,
        color: colour(n, "Color")?,
    })
}

fn read_object(node: Node<'_, '_>) -> Result<Object, ProjectError> {
    let type_code = int(node, "Type")?;
    let shadow = || child(node, "Shadow").and_then(read_shadow);
    let body = match type_code {
        1 => {
            let t = child(node, "InteractiveStretchableText")?;
            ObjectBody::Caption(Caption {
                shadow: shadow()?,
                fill: read_fill(child(node, "Fill")?)?,
                outline: read_outline(child(node, "Outline")?)?,
                text: string(t, "Text")?,
                spacing: num(t, "Spacing")?,
                dist_below_path: num(t, "DistBelowPath")?,
                y_font_adjustment: num(t, "yFontAdjustment")?,
                baseheight: num(t, "Baseheight")?,
                text_width: num(t, "TextWidth")?,
                rectangle_mode: int(t, "RectangleMode")?,
                stretch_text_to_fit: boolean(t, "StretchTextToFit")?,
                preserve_x_scale: boolean(t, "PreserveXScale")?,
                font: read_font(child(t, "Font")?)?,
                top: read_line(child(t, "Poly1")?)?,
                bottom: read_line(child(t, "Poly2")?)?,
                handles: opt_child(t, "Handles").map(raw_children).unwrap_or_default(),
                segments: read_segments(opt_child(t, "Segments"))?,
                settings: read_settings(child(t, "RectangleSettings")?)?,
            })
        }
        2 => {
            let spacing = child(node, "Spacing")?;
            ObjectBody::JournalText(JournalText {
                shadow: shadow()?,
                text: text_of(child(node, "Text")?),
                fill: read_fill(child(node, "Fill")?)?,
                outline: read_outline(child(node, "Outline")?)?,
                align: num(child(node, "Alignment")?, "Align")?,
                character_spacing: num(spacing, "CharacterSpacing")?,
                line_spacing: num(spacing, "LineSpacing")?,
                rectangle: read_rectangle(child(node, "InteractiveRectangle")?)?,
                font: read_font(child(node, "Font")?)?,
            })
        }
        3 => {
            let a = child(node, "AdjustColor")?;
            ObjectBody::Picture(Picture {
                shadow: shadow()?,
                image: read_image(child(node, "Image")?)?,
                adjust_color: AdjustColor {
                    enabled: boolean(a, "Enabled")?,
                    hue: num(a, "Hue")?,
                    relative_hue: num(a, "RelativeHue")?,
                    saturation: num(a, "Saturation")?,
                    relative_saturation: num(a, "RelativeSaturation")?,
                    lightness: num(a, "Lightness")?,
                },
                rectangle: read_rectangle(child(node, "InteractiveRectangle")?)?,
            })
        }
        6 => {
            let t = child(node, "InteractiveBendableText")?;
            ObjectBody::RibbonText(RibbonText {
                shadow: shadow()?,
                fill: read_fill(child(node, "Fill")?)?,
                outline: read_outline(child(node, "Outline")?)?,
                text: string(t, "Text")?,
                spacing: num(t, "Spacing")?,
                dist_below_path: num(t, "DistBelowPath")?,
                y_font_adjustment: num(t, "yFontAdjustment")?,
                prevent_overlapping: boolean(t, "PreventOverlapping")?,
                overlap_mode: int(t, "OverlapMode")?,
                font: read_font(child(t, "Font")?)?,
                curve: read_line(child(t, "InteractiveSmoothedPolyline")?)?,
            })
        }
        30 => ObjectBody::Group(Group {
            shadow: shadow()?,
            rectangle: read_rectangle(child(node, "InteractiveRectangle")?)?,
            objects: elements(child(node, "Children")?)
                .filter(|n| n.has_tag_name("Object"))
                .map(read_object)
                .collect::<Result<_, _>>()?,
        }),
        n => ObjectBody::Other { type_code: n, children: raw_children(node) },
    };
    let known: &[&str] = match type_code {
        1 => &["Shadow", "Fill", "Outline", "InteractiveStretchableText"],
        2 => &[
            "Shadow",
            "Text",
            "Fill",
            "Outline",
            "Alignment",
            "Spacing",
            "InteractiveRectangle",
            "Font",
        ],
        3 => &["Shadow", "Image", "AdjustColor", "InteractiveRectangle"],
        6 => &["Shadow", "Fill", "Outline", "InteractiveBendableText"],
        30 => &["Shadow", "InteractiveRectangle", "Children"],
        _ => &[],
    };
    let extra = if known.is_empty() {
        Vec::new()
    } else {
        elements(node).filter(|n| !known.contains(&n.tag_name().name())).map(raw).collect()
    };
    Ok(Object {
        name: string(node, "Name")?,
        locked: boolean(node, "Locked")?,
        pinned: boolean(node, "Pinned")?,
        global_shadow_enabled: boolean(node, "GlobalShadowEnabled")?,
        body,
        extra,
    })
}

fn read_points(node: Node<'_, '_>) -> Result<Vec<Point>, ProjectError> {
    elements(child(node, "Points")?)
        .filter(|n| n.has_tag_name("Point"))
        .map(|p| Ok(Point { x: num(p, "x")?, y: num(p, "y")? }))
        .collect()
}

fn read_segments(node: Option<Node<'_, '_>>) -> Result<Segments, ProjectError> {
    match node {
        None => Ok(Segments::default()),
        Some(n) => Ok(Segments { closed: opt_boolean(n, "Closed")?, children: raw_children(n) }),
    }
}

fn read_settings(n: Node<'_, '_>) -> Result<RectangleSettings, ProjectError> {
    Ok(RectangleSettings {
        aspect_ratio: num(n, "AspectRatio")?,
        maintain_aspect_ratio: opt_boolean(n, "MaintainAspectRatio")?,
    })
}

fn read_rectangle(n: Node<'_, '_>) -> Result<InteractiveRectangle, ProjectError> {
    Ok(InteractiveRectangle {
        points: read_points(n)?,
        handles: opt_child(n, "Handles").map(raw_children).unwrap_or_default(),
        segments: read_segments(opt_child(n, "Segments"))?,
        settings: read_settings(child(n, "RectangleSettings")?)?,
    })
}

fn read_line(n: Node<'_, '_>) -> Result<SmoothedLine, ProjectError> {
    let poly = child(n, "InteractivePolyline")?;
    Ok(SmoothedLine {
        closed: boolean(n, "Closed")?,
        points: read_points(poly)?,
        handles: opt_child(poly, "Handles").map(raw_children).unwrap_or_default(),
        segments: read_segments(opt_child(poly, "Segments"))?,
        smoothness: num(child(n, "SmoothedPolyline")?, "Smoothness")?,
    })
}

fn read_matrix(n: Node<'_, '_>) -> Result<Matrix, ProjectError> {
    let m = child(n, "Matrix")?;
    Ok(Matrix {
        sx: num(m, "sx")?,
        shy: num(m, "shy")?,
        shx: num(m, "shx")?,
        sy: num(m, "sy")?,
        tx: num(m, "tx")?,
        ty: num(m, "ty")?,
    })
}

fn read_transforms(n: Node<'_, '_>) -> Result<Transforms, ProjectError> {
    let pre = child(n, "Preadjust")?;
    let crop = child(n, "CropTransform")?;
    Ok(Transforms {
        flip_x: boolean(n, "FlipX")?,
        flip_y: boolean(n, "FlipY")?,
        bg_color: colour(n, "BGColor")?,
        source_width: opt_num(n, "SourceWidth")?,
        source_height: opt_num(n, "SourceHeight")?,
        zoom: num(pre, "Zoom")?,
        offset_x: num(pre, "OffsetX")?,
        offset_y: num(pre, "OffsetY")?,
        pattern_scale_x: num(pre, "PatternScaleX")?,
        pattern_scale_y: num(pre, "PatternScaleY")?,
        preadjust_matrix: read_matrix(pre)?,
        crop_scale_x: num(crop, "ScaleX")?,
        crop_scale_y: num(crop, "ScaleY")?,
        crop_matrix: read_matrix(crop)?,
    })
}

/// The `<ImageTransforms>` of a project or the `<Transforms>` of a template.
fn read_either_transforms(n: Node<'_, '_>) -> Result<(Transforms, bool), ProjectError> {
    match opt_child(n, "ImageTransforms") {
        Some(t) => Ok((read_transforms(t)?, false)),
        None => Ok((read_transforms(child(n, "Transforms")?)?, true)),
    }
}

fn read_image(n: Node<'_, '_>) -> Result<Image, ProjectError> {
    let (transforms, transforms_spelled_short) = read_either_transforms(n)?;
    let eraser = match n.attribute("ApplyEraser") {
        None => None,
        Some(_) => Some(Eraser {
            apply: boolean(n, "ApplyEraser")?,
            invert: boolean(n, "InvertEraser")?,
            file: string(n, "EraserFile")?,
        }),
    };
    Ok(Image {
        kind: PictureKind::from_code(int(n, "Type")?),
        file: string(n, "File")?,
        alpha: num(n, "Alpha")?,
        apply_shape: boolean(n, "ApplyShape")?,
        invert_shape: boolean(n, "InvertShape")?,
        shape_file: string(n, "ShapeFile")?,
        eraser,
        transforms,
        transforms_spelled_short,
        eraser_transforms: opt_child(n, "EraserTransforms").map(read_transforms).transpose()?,
        shape_transforms: opt_child(n, "ShapeTransforms").map(read_transforms).transpose()?,
    })
}

fn read_fill(n: Node<'_, '_>) -> Result<Fill, ProjectError> {
    Ok(Fill {
        color_one: colour(n, "ColorOne")?,
        color_two: colour(n, "ColorTwo")?,
        fill_style: int(n, "FillStyle")?,
        pattern_image: string(n, "PatternImage")?,
        transforms: read_either_transforms(n)?.0,
    })
}

fn read_outline(n: Node<'_, '_>) -> Result<Outline, ProjectError> {
    Ok(Outline {
        color: colour(n, "Color")?,
        thickness: num(n, "Thickness")?,
        visible: boolean(n, "Visible")?,
    })
}

fn read_font(n: Node<'_, '_>) -> Result<Font, ProjectError> {
    let flag = |name| n.attribute(name).map_or(Ok(false), |_| boolean(n, name));
    Ok(Font {
        typeface: string(n, "Typeface")?,
        height: num(n, "Height")?,
        width: num(n, "Width")?,
        weight: int(n, "Weight")?,
        italic: flag("Italic")?,
        underline: flag("Underline")?,
        strikeout: flag("Strikeout")?,
        charset: n.attribute("CharSet").map(|_| int(n, "CharSet")).transpose()?,
    })
}

// ---------------------------------------------------------------- writing

type Attrs<'a> = [(&'a str, String)];

#[derive(Default)]
struct Writer {
    out: String,
}

impl Writer {
    fn start(&mut self, name: &str, attrs: &Attrs<'_>) {
        self.out.push('<');
        self.out.push_str(name);
        for (k, v) in attrs {
            self.out.push(' ');
            self.out.push_str(k);
            self.out.push_str("=\"");
            escape_into(&mut self.out, v, true);
            self.out.push('"');
        }
    }

    fn open(&mut self, name: &str, attrs: &Attrs<'_>) {
        self.start(name, attrs);
        self.out.push_str(">\r\n");
    }

    fn empty(&mut self, name: &str, attrs: &Attrs<'_>) {
        self.start(name, attrs);
        self.out.push_str("/>\r\n");
    }

    fn close(&mut self, name: &str) {
        self.out.push_str("</");
        self.out.push_str(name);
        self.out.push_str(">\r\n");
    }

    /// `<Name>text</Name>`, or `<Name/>` when the text is empty.
    fn text(&mut self, name: &str, text: &str) {
        if text.is_empty() {
            self.empty(name, &[]);
            return;
        }
        self.start(name, &[]);
        self.out.push('>');
        escape_into(&mut self.out, text, false);
        self.close(name);
    }

    /// An element holding `children` as read, `<Name/>` when there are none.
    fn raw_parent(&mut self, name: &str, children: &[Element]) {
        if children.is_empty() {
            self.empty(name, &[]);
        } else {
            self.open(name, &[]);
            for c in children {
                self.raw(c);
            }
            self.close(name);
        }
    }

    fn raw(&mut self, e: &Element) {
        let attrs: Vec<(&str, String)> =
            e.attributes.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
        if !e.children.is_empty() {
            self.open(&e.name, &attrs);
            for c in &e.children {
                self.raw(c);
            }
            self.close(&e.name);
        } else if !e.text.is_empty() {
            self.start(&e.name, &attrs);
            self.out.push('>');
            escape_into(&mut self.out, &e.text, false);
            self.close(&e.name);
        } else {
            self.empty(&e.name, &attrs);
        }
    }
}

/// Escapes XML markup characters; in attributes also line breaks and tabs, so
/// they survive the parser's whitespace rules. Characters past U+00FF become
/// character references, so the text stays ISO-8859-1.
fn escape_into(out: &mut String, s: &str, attribute: bool) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            '\n' if attribute => out.push_str("&#10;"),
            '\r' if attribute => out.push_str("&#13;"),
            '\t' if attribute => out.push_str("&#9;"),
            '\n' => out.push_str("\r\n"),
            '\r' => out.push_str("&#13;"),
            c if (c as u32) > 0xFF => out.push_str(&format!("&#{};", c as u32)),
            c => out.push(c),
        }
    }
}

fn flag(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

fn b(v: bool) -> String {
    flag(v).to_string()
}

/// A number as the original writes it: C's `%.16g` with a three-digit
/// exponent (`4.286263797015737e-014`), so whole numbers have no point
/// (`1600`). When 16 digits do not read back to the same value, 17 are used.
pub fn number(v: f64) -> String {
    if !v.is_finite() {
        return v.to_string();
    }
    let s = g_format(v, 16);
    if s.parse::<f64>().ok() == Some(v) { s } else { g_format(v, 17) }
}

/// `%.<precision>g` as the original's C library prints it. That library works
/// from 17 correctly rounded significant digits and rounds those again, half
/// up, to the precision asked for; so 562.61845386533684632 (17 digits:
/// ...33685) prints as 562.6184538653369, where a correctly rounding printf
/// gives ...3368. Seen in the shipped templates.
fn g_format(v: f64, precision: usize) -> String {
    if v == 0.0 {
        return if v.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let e_form = format!("{:.16e}", v.abs());
    let (mantissa, exp) = e_form.split_once('e').expect("exponent form");
    let mut exp: i32 = exp.parse().expect("exponent");
    let mut digits: Vec<u8> = mantissa.bytes().filter(u8::is_ascii_digit).collect();
    if precision < digits.len() {
        let round_up = digits[precision] >= b'5';
        digits.truncate(precision);
        if round_up {
            let mut i = precision;
            loop {
                if i == 0 {
                    digits.insert(0, b'1');
                    digits.pop();
                    exp += 1;
                    break;
                }
                i -= 1;
                if digits[i] == b'9' {
                    digits[i] = b'0';
                } else {
                    digits[i] += 1;
                    break;
                }
            }
        }
    }
    while digits.len() > 1 && digits.last() == Some(&b'0') {
        digits.pop();
    }
    let digits = String::from_utf8(digits).expect("ascii digits");
    let sign = if v < 0.0 { "-" } else { "" };
    if exp < -4 || exp >= precision as i32 {
        let (first, rest) = digits.split_at(1);
        let point = if rest.is_empty() { "" } else { "." };
        let exp_sign = if exp < 0 { '-' } else { '+' };
        format!("{sign}{first}{point}{rest}e{exp_sign}{:03}", exp.abs())
    } else if exp < 0 {
        format!("{sign}0.{}{digits}", "0".repeat((-exp - 1) as usize))
    } else {
        let int_len = exp as usize + 1;
        if digits.len() <= int_len {
            format!("{sign}{digits}{}", "0".repeat(int_len - digits.len()))
        } else {
            format!("{sign}{}.{}", &digits[..int_len], &digits[int_len..])
        }
    }
}

fn write_page(w: &mut Writer, page: &Page) {
    w.open(
        "Page",
        &[
            ("Name", page.name.clone()),
            ("Width", number(page.width)),
            ("Height", number(page.height)),
            ("Thumbnail", page.thumbnail.clone()),
        ],
    );
    w.open("PageSizeData", &[]);
    w.text("Height", &format!("{:.6}", page.size.height));
    w.text("Width", &format!("{:.6}", page.size.width));
    w.text("Resolution", &format!("{:.6}", page.size.resolution));
    w.text("ResolutionUnit", &page.size.resolution_unit.to_string());
    w.text("HeightWidthUnit", &page.size.height_width_unit.to_string());
    w.close("PageSizeData");
    let bg = &page.background;
    w.empty(
        "Background",
        &[
            ("Color", bg.color.0.clone()),
            ("ShowImage", b(bg.show_image)),
            ("TileImage", b(bg.tile_image)),
            ("ImageFile", bg.image_file.clone()),
            ("ImageAlpha", number(bg.image_alpha)),
        ],
    );
    write_shadow(
        w,
        if page.shadow_spelled_short { "Shadow" } else { "GlobalShadow" },
        &page.shadow,
    );
    for object in &page.objects {
        write_object(w, object);
    }
    w.close("Page");
}

fn write_shadow(w: &mut Writer, name: &str, s: &Shadow) {
    w.empty(
        name,
        &[
            ("Enabled", b(s.enabled)),
            ("Angle", number(s.angle)),
            ("Distance", number(s.distance)),
            ("BlurRadius", number(s.blur_radius)),
            ("Color", s.color.0.clone()),
        ],
    );
}

fn write_object(w: &mut Writer, o: &Object) {
    w.open(
        "Object",
        &[
            ("Type", o.body.type_code().to_string()),
            ("Name", o.name.clone()),
            ("Locked", b(o.locked)),
            ("Pinned", b(o.pinned)),
            ("GlobalShadowEnabled", b(o.global_shadow_enabled)),
        ],
    );
    match &o.body {
        ObjectBody::Caption(c) => {
            write_shadow(w, "Shadow", &c.shadow);
            write_fill(w, &c.fill);
            write_outline(w, &c.outline);
            w.open(
                "InteractiveStretchableText",
                &[
                    ("Text", c.text.clone()),
                    ("Spacing", number(c.spacing)),
                    ("DistBelowPath", number(c.dist_below_path)),
                    ("yFontAdjustment", number(c.y_font_adjustment)),
                    ("Baseheight", number(c.baseheight)),
                    ("TextWidth", number(c.text_width)),
                    ("RectangleMode", c.rectangle_mode.to_string()),
                    ("StretchTextToFit", b(c.stretch_text_to_fit)),
                    ("PreserveXScale", b(c.preserve_x_scale)),
                ],
            );
            write_font(w, &c.font);
            write_line(w, "Poly1", &c.top);
            write_line(w, "Poly2", &c.bottom);
            w.raw_parent("Handles", &c.handles);
            write_segments(w, &c.segments);
            write_settings(w, &c.settings);
            w.close("InteractiveStretchableText");
        }
        ObjectBody::JournalText(j) => {
            write_shadow(w, "Shadow", &j.shadow);
            w.text("Text", &j.text);
            write_fill(w, &j.fill);
            write_outline(w, &j.outline);
            w.empty("Alignment", &[("Align", number(j.align))]);
            w.empty(
                "Spacing",
                &[
                    ("CharacterSpacing", number(j.character_spacing)),
                    ("LineSpacing", number(j.line_spacing)),
                ],
            );
            write_rectangle(w, &j.rectangle);
            write_font(w, &j.font);
        }
        ObjectBody::Picture(p) => {
            write_shadow(w, "Shadow", &p.shadow);
            write_image(w, &p.image);
            let a = &p.adjust_color;
            w.empty(
                "AdjustColor",
                &[
                    ("Enabled", b(a.enabled)),
                    ("Hue", number(a.hue)),
                    ("RelativeHue", number(a.relative_hue)),
                    ("Saturation", number(a.saturation)),
                    ("RelativeSaturation", number(a.relative_saturation)),
                    ("Lightness", number(a.lightness)),
                ],
            );
            write_rectangle(w, &p.rectangle);
        }
        ObjectBody::RibbonText(r) => {
            write_shadow(w, "Shadow", &r.shadow);
            write_fill(w, &r.fill);
            write_outline(w, &r.outline);
            w.open(
                "InteractiveBendableText",
                &[
                    ("Text", r.text.clone()),
                    ("Spacing", number(r.spacing)),
                    ("DistBelowPath", number(r.dist_below_path)),
                    ("yFontAdjustment", number(r.y_font_adjustment)),
                    ("PreventOverlapping", b(r.prevent_overlapping)),
                    ("OverlapMode", r.overlap_mode.to_string()),
                ],
            );
            write_font(w, &r.font);
            write_line(w, "InteractiveSmoothedPolyline", &r.curve);
            w.close("InteractiveBendableText");
        }
        ObjectBody::Group(g) => {
            write_shadow(w, "Shadow", &g.shadow);
            write_rectangle(w, &g.rectangle);
            if g.objects.is_empty() {
                w.empty("Children", &[]);
            } else {
                w.open("Children", &[]);
                for o in &g.objects {
                    write_object(w, o);
                }
                w.close("Children");
            }
        }
        ObjectBody::Other { children, .. } => {
            for c in children {
                w.raw(c);
            }
        }
    }
    for e in &o.extra {
        w.raw(e);
    }
    w.close("Object");
}

fn write_points(w: &mut Writer, points: &[Point]) {
    w.open("Points", &[]);
    for p in points {
        w.empty("Point", &[("x", number(p.x)), ("y", number(p.y))]);
    }
    w.close("Points");
}

fn write_segments(w: &mut Writer, s: &Segments) {
    let attrs: Vec<(&str, String)> = s.closed.map(|c| ("Closed", b(c))).into_iter().collect();
    if s.children.is_empty() {
        w.empty("Segments", &attrs);
    } else {
        w.open("Segments", &attrs);
        for c in &s.children {
            w.raw(c);
        }
        w.close("Segments");
    }
}

fn write_settings(w: &mut Writer, s: &RectangleSettings) {
    let mut attrs = vec![("AspectRatio", number(s.aspect_ratio))];
    if let Some(m) = s.maintain_aspect_ratio {
        attrs.push(("MaintainAspectRatio", b(m)));
    }
    w.empty("RectangleSettings", &attrs);
}

fn write_rectangle(w: &mut Writer, r: &InteractiveRectangle) {
    w.open("InteractiveRectangle", &[]);
    write_points(w, &r.points);
    w.raw_parent("Handles", &r.handles);
    write_segments(w, &r.segments);
    write_settings(w, &r.settings);
    w.close("InteractiveRectangle");
}

fn write_line(w: &mut Writer, name: &str, l: &SmoothedLine) {
    w.open(name, &[("Closed", b(l.closed))]);
    w.open("InteractivePolyline", &[]);
    write_points(w, &l.points);
    w.raw_parent("Handles", &l.handles);
    write_segments(w, &l.segments);
    w.close("InteractivePolyline");
    w.empty("SmoothedPolyline", &[("Smoothness", number(l.smoothness))]);
    w.close(name);
}

fn write_matrix(w: &mut Writer, m: &Matrix) {
    w.empty(
        "Matrix",
        &[
            ("sx", number(m.sx)),
            ("shy", number(m.shy)),
            ("shx", number(m.shx)),
            ("sy", number(m.sy)),
            ("tx", number(m.tx)),
            ("ty", number(m.ty)),
        ],
    );
}

fn write_transforms(w: &mut Writer, name: &str, t: &Transforms) {
    let mut attrs =
        vec![("FlipX", b(t.flip_x)), ("FlipY", b(t.flip_y)), ("BGColor", t.bg_color.0.clone())];
    if let Some(v) = t.source_width {
        attrs.push(("SourceWidth", number(v)));
    }
    if let Some(v) = t.source_height {
        attrs.push(("SourceHeight", number(v)));
    }
    w.open(name, &attrs);
    w.open(
        "Preadjust",
        &[
            ("Zoom", number(t.zoom)),
            ("OffsetX", number(t.offset_x)),
            ("OffsetY", number(t.offset_y)),
            ("PatternScaleX", number(t.pattern_scale_x)),
            ("PatternScaleY", number(t.pattern_scale_y)),
        ],
    );
    write_matrix(w, &t.preadjust_matrix);
    w.close("Preadjust");
    w.open(
        "CropTransform",
        &[("ScaleX", number(t.crop_scale_x)), ("ScaleY", number(t.crop_scale_y))],
    );
    write_matrix(w, &t.crop_matrix);
    w.close("CropTransform");
    w.close(name);
}

fn write_image(w: &mut Writer, i: &Image) {
    let mut attrs = vec![
        ("Type", i.kind.code().to_string()),
        ("File", i.file.clone()),
        ("Alpha", number(i.alpha)),
        ("ApplyShape", b(i.apply_shape)),
        ("InvertShape", b(i.invert_shape)),
        ("ShapeFile", i.shape_file.clone()),
    ];
    if let Some(e) = &i.eraser {
        attrs.push(("ApplyEraser", b(e.apply)));
        attrs.push(("InvertEraser", b(e.invert)));
        attrs.push(("EraserFile", e.file.clone()));
    }
    w.open("Image", &attrs);
    write_transforms(
        w,
        if i.transforms_spelled_short { "Transforms" } else { "ImageTransforms" },
        &i.transforms,
    );
    if let Some(t) = &i.eraser_transforms {
        write_transforms(w, "EraserTransforms", t);
    }
    if let Some(t) = &i.shape_transforms {
        write_transforms(w, "ShapeTransforms", t);
    }
    w.close("Image");
}

fn write_fill(w: &mut Writer, f: &Fill) {
    w.open(
        "Fill",
        &[
            ("ColorOne", f.color_one.0.clone()),
            ("ColorTwo", f.color_two.0.clone()),
            ("FillStyle", f.fill_style.to_string()),
            ("PatternImage", f.pattern_image.clone()),
        ],
    );
    write_transforms(w, "Transforms", &f.transforms);
    w.close("Fill");
}

fn write_outline(w: &mut Writer, o: &Outline) {
    w.empty(
        "Outline",
        &[
            ("Color", o.color.0.clone()),
            ("Thickness", number(o.thickness)),
            ("Visible", b(o.visible)),
        ],
    );
}

fn write_font(w: &mut Writer, f: &Font) {
    let mut attrs = vec![
        ("Typeface", f.typeface.clone()),
        ("Height", number(f.height)),
        ("Width", number(f.width)),
        ("Weight", f.weight.to_string()),
    ];
    for (name, on) in [("Italic", f.italic), ("Underline", f.underline), ("Strikeout", f.strikeout)]
    {
        if on {
            attrs.push((name, b(true)));
        }
    }
    if let Some(c) = f.charset {
        attrs.push(("CharSet", c.to_string()));
    }
    w.empty("Font", &attrs);
}
