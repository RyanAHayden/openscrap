//! Reader for the original's project XML: a saved project (`.sbm`) and the page
//! data inside a template (`_sbm_template.sbm` in a `.sm2t`).
//!
//! Both use one schema, rooted at `<DocumentData>`, written as ISO-8859-1 text
//! with CRLF line ends. See `research/content-formats.md`.
//!
//! The reader is in two layers: [`parse_xml`] turns the bytes into a plain
//! element tree ([`Element`]), and [`read`] turns that tree into a typed
//! [`Document`]. Fields the typed layer does not model yet stay reachable
//! through [`Object::element`], the object's own tree.
//!
//! Lenient on what is missing (an absent attribute takes the value the
//! original's templates write), strict on what is wrong (a number that is not
//! a number, a colour that is not RRGGBBAA hex, XML that does not close).

use std::fmt;

use crate::model::Rgba;

/// Why a project file could not be read.
#[derive(Debug, Clone, PartialEq)]
pub struct SbmError {
    /// What went wrong, in plain words.
    pub message: String,
    /// The 1-based line it went wrong on, when known.
    pub line: Option<usize>,
}

impl SbmError {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), line: None }
    }

    fn at(message: impl Into<String>, line: usize) -> Self {
        Self { message: message.into(), line: Some(line) }
    }
}

impl fmt::Display for SbmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for SbmError {}

// ---------------------------------------------------------------------------
// XML layer
// ---------------------------------------------------------------------------

/// One XML element: its name, attributes in file order, child elements in
/// file order, and its text (all text directly inside it, joined).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Element>,
    pub text: String,
}

impl Element {
    /// The value of attribute `name`, if present.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// The first child named `name`.
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }

    /// Every child named `name`, in file order.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The trimmed text of the first child named `name`.
    pub fn child_text(&self, name: &str) -> Option<&str> {
        self.child(name).map(|c| c.text.trim())
    }
}

/// Decodes ISO-8859-1 bytes: each byte is the Unicode code point of the same
/// number, so no byte is ever invalid.
pub fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// Parses XML bytes (ISO-8859-1, as the original writes them) into the root
/// element. Skips the `<?xml ...?>` declaration, other processing
/// instructions, comments and a doctype; keeps CDATA as text; turns CRLF into
/// LF in text; resolves the five named entities and numeric character
/// references.
pub fn parse_xml(bytes: &[u8]) -> Result<Element, SbmError> {
    let text = decode_latin1(bytes).replace("\r\n", "\n").replace('\r', "\n");
    let mut parser = XmlParser { src: text.chars().collect(), pos: 0, line: 1 };
    parser.document()
}

struct XmlParser {
    src: Vec<char>,
    pos: usize,
    line: usize,
}

impl XmlParser {
    fn peek(&self) -> Option<char> {
        self.src.get(self.pos).copied()
    }

    fn starts_with(&self, s: &str) -> bool {
        (self.pos..).zip(s.chars()).all(|(i, c)| self.src.get(i) == Some(&c))
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn advance(&mut self, n: usize) {
        for _ in 0..n {
            self.bump();
        }
    }

    fn err(&self, message: impl Into<String>) -> SbmError {
        SbmError::at(message, self.line)
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.bump();
        }
    }

    /// Skips up to and past `end`; errors with `what` if the input ends first.
    fn skip_past(&mut self, end: &str, what: &str) -> Result<String, SbmError> {
        let mut out = String::new();
        loop {
            if self.starts_with(end) {
                self.advance(end.chars().count());
                return Ok(out);
            }
            match self.bump() {
                Some(c) => out.push(c),
                None => return Err(self.err(format!("{what} is not closed"))),
            }
        }
    }

    /// Skips declarations, comments, doctypes and space outside the root.
    fn skip_misc(&mut self) -> Result<(), SbmError> {
        loop {
            self.skip_space();
            if self.starts_with("\u{feff}") {
                self.bump();
            } else if self.starts_with("<?") {
                self.skip_past("?>", "a processing instruction")?;
            } else if self.starts_with("<!--") {
                self.skip_past("-->", "a comment")?;
            } else if self.starts_with("<!DOCTYPE") {
                self.skip_past(">", "a doctype")?;
            } else {
                return Ok(());
            }
        }
    }

    fn document(&mut self) -> Result<Element, SbmError> {
        self.skip_misc()?;
        if self.peek() != Some('<') {
            return Err(self.err("no root element"));
        }
        let root = self.element()?;
        self.skip_misc()?;
        if self.peek().is_some() {
            return Err(self.err("content after the root element"));
        }
        Ok(root)
    }

    fn name(&mut self) -> Result<String, SbmError> {
        let mut name = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') {
                name.push(c);
                self.bump();
            } else {
                break;
            }
        }
        if name.is_empty() {
            return Err(self.err("expected a name"));
        }
        Ok(name)
    }

    /// Parses one element; the cursor is on its `<`.
    fn element(&mut self) -> Result<Element, SbmError> {
        self.bump(); // '<'
        let mut el = Element { name: self.name()?, ..Element::default() };
        loop {
            self.skip_space();
            match self.peek() {
                Some('/') => {
                    self.bump();
                    if self.bump() != Some('>') {
                        return Err(self.err(format!("expected '>' after '/' in <{}>", el.name)));
                    }
                    return Ok(el);
                }
                Some('>') => {
                    self.bump();
                    break;
                }
                Some(_) => {
                    let key = self.name()?;
                    self.skip_space();
                    if self.bump() != Some('=') {
                        return Err(self.err(format!("expected '=' after {key} in <{}>", el.name)));
                    }
                    self.skip_space();
                    let quote = match self.bump() {
                        Some(q @ ('"' | '\'')) => q,
                        _ => return Err(self.err(format!("expected a quoted value for {key}"))),
                    };
                    let mut raw = String::new();
                    loop {
                        match self.bump() {
                            Some(c) if c == quote => break,
                            Some(c) => raw.push(c),
                            None => return Err(self.err(format!("value of {key} is not closed"))),
                        }
                    }
                    let value = self.unescape(&raw)?;
                    el.attributes.push((key, value));
                }
                None => return Err(self.err(format!("<{}> is not closed", el.name))),
            }
        }
        // Content, up to the matching end tag.
        let mut raw_text = String::new();
        loop {
            if self.starts_with("</") {
                self.advance(2);
                let end = self.name()?;
                self.skip_space();
                if self.bump() != Some('>') {
                    return Err(self.err(format!("expected '>' in </{end}>")));
                }
                if end != el.name {
                    return Err(self.err(format!("<{}> is closed by </{end}>", el.name)));
                }
                el.text.push_str(&self.unescape(&raw_text)?);
                return Ok(el);
            } else if self.starts_with("<!--") {
                self.skip_past("-->", "a comment")?;
            } else if self.starts_with("<![CDATA[") {
                el.text.push_str(&self.unescape(&raw_text)?);
                raw_text.clear();
                self.advance(9);
                let cdata = self.skip_past("]]>", "a CDATA section")?;
                el.text.push_str(&cdata);
            } else if self.starts_with("<?") {
                self.skip_past("?>", "a processing instruction")?;
            } else if self.peek() == Some('<') {
                el.text.push_str(&self.unescape(&raw_text)?);
                raw_text.clear();
                let child = self.element()?;
                el.children.push(child);
            } else {
                match self.bump() {
                    Some(c) => raw_text.push(c),
                    None => return Err(self.err(format!("<{}> is not closed", el.name))),
                }
            }
        }
    }

    fn unescape(&self, raw: &str) -> Result<String, SbmError> {
        if !raw.contains('&') {
            return Ok(raw.to_string());
        }
        let mut out = String::with_capacity(raw.len());
        let mut rest = raw;
        while let Some(i) = rest.find('&') {
            out.push_str(&rest[..i]);
            rest = &rest[i + 1..];
            let Some(end) = rest.find(';') else {
                return Err(self.err("an '&' with no ';'"));
            };
            let entity = &rest[..end];
            let c = match entity {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                _ => {
                    let code = if let Some(hex) =
                        entity.strip_prefix("#x").or_else(|| entity.strip_prefix("#X"))
                    {
                        u32::from_str_radix(hex, 16).ok()
                    } else if let Some(dec) = entity.strip_prefix('#') {
                        dec.parse().ok()
                    } else {
                        None
                    };
                    code.and_then(char::from_u32)
                        .ok_or_else(|| self.err(format!("unknown entity &{entity};")))?
                }
            };
            out.push(c);
            rest = &rest[end + 1..];
        }
        out.push_str(rest);
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// Typed layer
// ---------------------------------------------------------------------------

/// A whole project or template: the `<DocumentData>` root.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// `ProductVersion`: 2.0.7.0 in a project saved by the full build.
    pub product_version: String,
    /// `ProductID`, a GUID.
    pub product_id: String,
    /// `IRProductName`, the original's product name.
    pub product_name: String,
    /// `ProductType`, "Commercial".
    pub product_type: String,
    pub project_info: ProjectInfo,
    /// The pages, in file order.
    pub pages: Vec<Page>,
}

/// `<ProjectInfo>`: music, the template used, and tags.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProjectInfo {
    /// `AudioBGMusic/ShuffleMode`.
    pub shuffle_mode: i64,
    /// `AudioBGMusic/Tracks`: each child element, kept as a tree (no sample
    /// with tracks has been seen yet).
    pub tracks: Vec<Element>,
    /// `TemplateName`: an absolute Windows path to the `.sm2t` used.
    pub template_name: String,
    /// `<Tags>` (or `<tags/>`), split on commas and trimmed.
    pub tags: Vec<String>,
}

/// One `<Page>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub name: String,
    /// Width in pixels (the `Width` attribute).
    pub width_px: f64,
    /// Height in pixels (the `Height` attribute).
    pub height_px: f64,
    pub thumbnail: String,
    pub size: PageSizeData,
    pub background: Background,
    /// The page's shadow: `<GlobalShadow>` in a template, `<Shadow>` in a
    /// project or the Blank template.
    pub shadow: Shadow,
    /// The objects, in file order (assumed back to front).
    pub objects: Vec<Object>,
}

/// `<PageSizeData>`: the page's size and its resolution, each in the unit the
/// user picked in Page > Settings > Size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSizeData {
    /// In `height_width_unit`.
    pub width: f64,
    /// In `height_width_unit`.
    pub height: f64,
    /// In `resolution_unit`.
    pub resolution: f64,
    /// 0 = pixels per inch, 1 = pixels per centimetre.
    pub resolution_unit: i64,
    /// 0 = pixels, 1 = inches, 2 = centimetres.
    pub height_width_unit: i64,
}

impl PageSizeData {
    /// The resolution in pixels per inch, or `None` for an unknown unit.
    pub fn dpi(&self) -> Option<f64> {
        match self.resolution_unit {
            0 => Some(self.resolution),
            1 => Some(self.resolution * 2.54),
            _ => None,
        }
    }

    /// A length in `height_width_unit` as pixels, or `None` for an unknown unit.
    pub fn to_pixels(&self, length: f64) -> Option<f64> {
        match self.height_width_unit {
            0 => Some(length),
            1 => Some(length * self.dpi()?),
            2 => Some(length / 2.54 * self.dpi()?),
            _ => None,
        }
    }
}

/// `<Background>`: a colour, and an optional image over it.
#[derive(Debug, Clone, PartialEq)]
pub struct Background {
    pub color: Rgba,
    pub show_image: bool,
    pub tile_image: bool,
    /// Relative path with backslashes, against the project's `Resources/`.
    pub image_file: String,
    pub image_alpha: u8,
}

/// `<Shadow>` or `<GlobalShadow>`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub enabled: bool,
    /// As written (the samples hold 7.0686, so likely radians).
    pub angle: f64,
    pub distance: f64,
    pub blur_radius: f64,
    pub color: Rgba,
}

/// What an `<Object Type="N">` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    /// `2`: journal text.
    JournalText,
    /// `3`: a picture: a photo frame or an embellishment.
    Picture,
    /// `6`: ribbon (bendable) text.
    RibbonText,
    /// Any other number (the app has more tools; none seen yet).
    Other(i64),
}

impl ObjectType {
    pub fn from_code(code: i64) -> Self {
        match code {
            2 => Self::JournalText,
            3 => Self::Picture,
            6 => Self::RibbonText,
            n => Self::Other(n),
        }
    }

    pub fn code(self) -> i64 {
        match self {
            Self::JournalText => 2,
            Self::Picture => 3,
            Self::RibbonText => 6,
            Self::Other(n) => n,
        }
    }
}

/// One `<Object>` on a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub kind: ObjectType,
    pub name: String,
    pub locked: bool,
    pub pinned: bool,
    pub global_shadow_enabled: bool,
    /// The object's own `<Shadow>`.
    pub shadow: Option<Shadow>,
    /// `<Image>`, on pictures.
    pub image: Option<Image>,
    /// `<InteractiveRectangle>`, on pictures and journal text.
    pub rectangle: Option<InteractiveRectangle>,
    /// `<Text>`, on journal text; the `Text` attribute of
    /// `<InteractiveBendableText>` on ribbon text.
    pub text: Option<String>,
    /// The whole `<Object>` tree, for what is not modelled above (font, fill,
    /// outline, ribbon path).
    pub element: Element,
}

/// `<Image>` inside a picture object.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    /// `Type`: 0 for an empty photo frame, 2 for an embellishment (as seen).
    pub kind: i64,
    /// Relative path with backslashes; empty for an empty frame.
    pub file: String,
    pub alpha: u8,
    pub apply_shape: bool,
    pub invert_shape: bool,
    pub shape_file: String,
    /// `ApplyEraser`, `InvertEraser`, `EraserFile`: written by 2.0.7 projects,
    /// absent from templates (read as off and empty).
    pub apply_eraser: bool,
    pub invert_eraser: bool,
    pub eraser_file: String,
    /// `<Transforms>` in a template, `<ImageTransforms>` in a saved project.
    pub transforms: Option<Transforms>,
    /// `<EraserTransforms>`, in saved projects only.
    pub eraser_transforms: Option<Transforms>,
}

/// `<Transforms>`: flips, source size, and the two matrices.
#[derive(Debug, Clone, PartialEq)]
pub struct Transforms {
    pub flip_x: bool,
    pub flip_y: bool,
    pub bg_color: Rgba,
    pub source_width: f64,
    pub source_height: f64,
    pub preadjust: Preadjust,
    pub crop: CropTransform,
}

/// `<Preadjust>` inside `<Transforms>`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preadjust {
    pub zoom: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub pattern_scale_x: f64,
    pub pattern_scale_y: f64,
    pub matrix: Matrix,
}

/// `<CropTransform>` inside `<Transforms>`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropTransform {
    pub scale_x: f64,
    pub scale_y: f64,
    pub matrix: Matrix,
}

/// `<Matrix sx shy shx sy tx ty>`: a 2D affine transform.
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

/// `<InteractiveRectangle>`: an object's corners in page pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct InteractiveRectangle {
    /// `<Points>`: four corners, clockwise from the unrotated top-left.
    pub points: Vec<(f64, f64)>,
    /// `<Segments Closed>`.
    pub closed: bool,
    /// `<RectangleSettings AspectRatio>`.
    pub aspect_ratio: Option<f64>,
    /// `<RectangleSettings MaintainAspectRatio>`; absent counts as false.
    pub maintain_aspect_ratio: bool,
}

impl InteractiveRectangle {
    /// The four points as an array, when there are exactly four.
    pub fn corners(&self) -> Option<[(f64, f64); 4]> {
        <[(f64, f64); 4]>::try_from(self.points.as_slice()).ok()
    }
}

/// Reads a project or template page file from its bytes.
pub fn read(bytes: &[u8]) -> Result<Document, SbmError> {
    let root = parse_xml(bytes)?;
    document_from(&root)
}

/// Reads a project or template page file from disk.
pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Document, SbmError> {
    let path = path.as_ref();
    let bytes = std::fs::read(path)
        .map_err(|e| SbmError::new(format!("cannot read {}: {e}", path.display())))?;
    read(&bytes)
}

/// Turns a parsed `<DocumentData>` tree into a [`Document`].
pub fn document_from(root: &Element) -> Result<Document, SbmError> {
    if root.name != "DocumentData" {
        return Err(SbmError::new(format!("root is <{}>, not <DocumentData>", root.name)));
    }
    let text = |name: &str| root.child_text(name).unwrap_or("").to_string();
    let project_info = match root.child("ProjectInfo") {
        Some(info) => project_info_from(info)?,
        None => ProjectInfo::default(),
    };
    let pages = root.children_named("Page").map(page_from).collect::<Result<_, _>>()?;
    Ok(Document {
        product_version: text("ProductVersion"),
        product_id: text("ProductID"),
        product_name: text("IRProductName"),
        product_type: text("ProductType"),
        project_info,
        pages,
    })
}

fn project_info_from(info: &Element) -> Result<ProjectInfo, SbmError> {
    let music = info.child("AudioBGMusic");
    let shuffle_mode = match music.and_then(|m| m.child_text("ShuffleMode")) {
        Some(s) if !s.is_empty() => parse_int(s, "ShuffleMode")?,
        _ => 0,
    };
    let tracks =
        music.and_then(|m| m.child("Tracks")).map(|t| t.children.clone()).unwrap_or_default();
    let tags = info
        .child("Tags")
        .or_else(|| info.child("tags"))
        .map(|t| split_tags(&t.text))
        .unwrap_or_default();
    Ok(ProjectInfo {
        shuffle_mode,
        tracks,
        template_name: info.child_text("TemplateName").unwrap_or("").to_string(),
        tags,
    })
}

/// Splits a comma list of tags, trimming each and dropping empty ones.
pub fn split_tags(list: &str) -> Vec<String> {
    list.split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect()
}

fn page_from(page: &Element) -> Result<Page, SbmError> {
    let size = match page.child("PageSizeData") {
        Some(s) => {
            let num = |name: &str, default: f64| match s.child_text(name) {
                Some(v) if !v.is_empty() => parse_f64(v, name),
                _ => Ok(default),
            };
            let int = |name: &str, default: i64| match s.child_text(name) {
                Some(v) if !v.is_empty() => parse_int(v, name),
                _ => Ok(default),
            };
            PageSizeData {
                width: num("Width", 0.0)?,
                height: num("Height", 0.0)?,
                resolution: num("Resolution", 200.0)?,
                resolution_unit: int("ResolutionUnit", 0)?,
                height_width_unit: int("HeightWidthUnit", 1)?,
            }
        }
        None => return Err(SbmError::new("a <Page> has no <PageSizeData>")),
    };
    let background = match page.child("Background") {
        Some(b) => Background {
            color: attr_color(b, "Color", Rgba::WHITE)?,
            show_image: attr_bool(b, "ShowImage", false)?,
            tile_image: attr_bool(b, "TileImage", false)?,
            image_file: b.attr("ImageFile").unwrap_or("").to_string(),
            image_alpha: attr_u8(b, "ImageAlpha", 255)?,
        },
        None => Background {
            color: Rgba::WHITE,
            show_image: false,
            tile_image: false,
            image_file: String::new(),
            image_alpha: 255,
        },
    };
    let shadow = match page.child("GlobalShadow").or_else(|| page.child("Shadow")) {
        Some(s) => shadow_from(s)?,
        None => Shadow::default(),
    };
    let objects = page.children_named("Object").map(object_from).collect::<Result<_, _>>()?;
    Ok(Page {
        name: page.attr("Name").unwrap_or("").to_string(),
        width_px: attr_f64(page, "Width", size.to_pixels(size.width).unwrap_or(0.0))?,
        height_px: attr_f64(page, "Height", size.to_pixels(size.height).unwrap_or(0.0))?,
        thumbnail: page.attr("Thumbnail").unwrap_or("").to_string(),
        size,
        background,
        shadow,
        objects,
    })
}

impl Default for Shadow {
    /// The shadow every sample writes.
    fn default() -> Self {
        Shadow {
            enabled: false,
            angle: 7.06858347057703,
            distance: 10.0,
            blur_radius: 8.0,
            color: Rgba { r: 0, g: 0, b: 0, a: 0xbf },
        }
    }
}

fn shadow_from(s: &Element) -> Result<Shadow, SbmError> {
    let d = Shadow::default();
    Ok(Shadow {
        enabled: attr_bool(s, "Enabled", d.enabled)?,
        angle: attr_f64(s, "Angle", d.angle)?,
        distance: attr_f64(s, "Distance", d.distance)?,
        blur_radius: attr_f64(s, "BlurRadius", d.blur_radius)?,
        color: attr_color(s, "Color", d.color)?,
    })
}

fn object_from(obj: &Element) -> Result<Object, SbmError> {
    let code = match obj.attr("Type") {
        Some(t) => parse_int(t, "Object Type")?,
        None => return Err(SbmError::new("an <Object> has no Type")),
    };
    let kind = ObjectType::from_code(code);
    let text = match kind {
        ObjectType::RibbonText => {
            obj.child("InteractiveBendableText").and_then(|b| b.attr("Text")).map(String::from)
        }
        _ => obj.child("Text").map(|t| t.text.clone()),
    };
    Ok(Object {
        kind,
        name: obj.attr("Name").unwrap_or("").to_string(),
        locked: attr_bool(obj, "Locked", false)?,
        pinned: attr_bool(obj, "Pinned", false)?,
        global_shadow_enabled: attr_bool(obj, "GlobalShadowEnabled", true)?,
        shadow: obj.child("Shadow").map(shadow_from).transpose()?,
        image: obj.child("Image").map(image_from).transpose()?,
        rectangle: obj.child("InteractiveRectangle").map(rectangle_from).transpose()?,
        text,
        element: obj.clone(),
    })
}

fn image_from(img: &Element) -> Result<Image, SbmError> {
    Ok(Image {
        kind: match img.attr("Type") {
            Some(t) => parse_int(t, "Image Type")?,
            None => 0,
        },
        file: img.attr("File").unwrap_or("").to_string(),
        alpha: attr_u8(img, "Alpha", 255)?,
        apply_shape: attr_bool(img, "ApplyShape", false)?,
        invert_shape: attr_bool(img, "InvertShape", false)?,
        shape_file: img.attr("ShapeFile").unwrap_or("").to_string(),
        apply_eraser: attr_bool(img, "ApplyEraser", false)?,
        invert_eraser: attr_bool(img, "InvertEraser", false)?,
        eraser_file: img.attr("EraserFile").unwrap_or("").to_string(),
        transforms: img
            .child("Transforms")
            .or_else(|| img.child("ImageTransforms"))
            .map(transforms_from)
            .transpose()?,
        eraser_transforms: img.child("EraserTransforms").map(transforms_from).transpose()?,
    })
}

/// Reads a `<Transforms>` element (inside `<Image>`, and also inside `<Fill>`).
pub fn transforms_from(t: &Element) -> Result<Transforms, SbmError> {
    let preadjust = match t.child("Preadjust") {
        Some(p) => Preadjust {
            zoom: attr_f64(p, "Zoom", 1.0)?,
            offset_x: attr_f64(p, "OffsetX", 0.0)?,
            offset_y: attr_f64(p, "OffsetY", 0.0)?,
            pattern_scale_x: attr_f64(p, "PatternScaleX", 1.0)?,
            pattern_scale_y: attr_f64(p, "PatternScaleY", 1.0)?,
            matrix: matrix_in(p)?,
        },
        None => Preadjust {
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            pattern_scale_x: 1.0,
            pattern_scale_y: 1.0,
            matrix: Matrix::IDENTITY,
        },
    };
    let crop = match t.child("CropTransform") {
        Some(c) => CropTransform {
            scale_x: attr_f64(c, "ScaleX", 1.0)?,
            scale_y: attr_f64(c, "ScaleY", 1.0)?,
            matrix: matrix_in(c)?,
        },
        None => CropTransform { scale_x: 1.0, scale_y: 1.0, matrix: Matrix::IDENTITY },
    };
    Ok(Transforms {
        flip_x: attr_bool(t, "FlipX", false)?,
        flip_y: attr_bool(t, "FlipY", false)?,
        // A saved project's unused `<EraserTransforms>` holds `BGColor="0000"`
        // (four digits, meaning unknown): read any all-zero value as clear.
        bg_color: match t.attr("BGColor") {
            Some(v) if !v.is_empty() && v.bytes().all(|b| b == b'0') => {
                Rgba { r: 0, g: 0, b: 0, a: 0 }
            }
            _ => attr_color(t, "BGColor", Rgba { r: 0, g: 0, b: 0, a: 0 })?,
        },
        source_width: attr_f64(t, "SourceWidth", 0.0)?,
        source_height: attr_f64(t, "SourceHeight", 0.0)?,
        preadjust,
        crop,
    })
}

fn matrix_in(parent: &Element) -> Result<Matrix, SbmError> {
    let Some(m) = parent.child("Matrix") else {
        return Ok(Matrix::IDENTITY);
    };
    let i = Matrix::IDENTITY;
    Ok(Matrix {
        sx: attr_f64(m, "sx", i.sx)?,
        shy: attr_f64(m, "shy", i.shy)?,
        shx: attr_f64(m, "shx", i.shx)?,
        sy: attr_f64(m, "sy", i.sy)?,
        tx: attr_f64(m, "tx", i.tx)?,
        ty: attr_f64(m, "ty", i.ty)?,
    })
}

fn rectangle_from(r: &Element) -> Result<InteractiveRectangle, SbmError> {
    let points = match r.child("Points") {
        Some(ps) => ps.children_named("Point").map(point_from).collect::<Result<_, _>>()?,
        None => Vec::new(),
    };
    let closed = match r.child("Segments") {
        Some(s) => attr_bool(s, "Closed", false)?,
        None => false,
    };
    let settings = r.child("RectangleSettings");
    let aspect_ratio = match settings.and_then(|s| s.attr("AspectRatio")) {
        Some(v) => Some(parse_f64(v, "AspectRatio")?),
        None => None,
    };
    let maintain_aspect_ratio = match settings {
        Some(s) => attr_bool(s, "MaintainAspectRatio", false)?,
        None => false,
    };
    Ok(InteractiveRectangle { points, closed, aspect_ratio, maintain_aspect_ratio })
}

/// Reads a `<Point x y>`.
pub fn point_from(p: &Element) -> Result<(f64, f64), SbmError> {
    let coord = |name: &str| match p.attr(name) {
        Some(v) => parse_f64(v, name),
        None => Err(SbmError::new(format!("a <Point> has no {name}"))),
    };
    Ok((coord("x")?, coord("y")?))
}

// ---------------------------------------------------------------------------
// Value parsing
// ---------------------------------------------------------------------------

fn parse_f64(v: &str, what: &str) -> Result<f64, SbmError> {
    v.trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or_else(|| SbmError::new(format!("{what} is not a number: {v:?}")))
}

fn parse_int(v: &str, what: &str) -> Result<i64, SbmError> {
    v.trim().parse().map_err(|_| SbmError::new(format!("{what} is not a whole number: {v:?}")))
}

/// Parses a colour as the original writes it: eight hex digits, RRGGBBAA.
pub fn parse_color(v: &str) -> Result<Rgba, SbmError> {
    let v = v.trim();
    let bad = || SbmError::new(format!("colour is not RRGGBBAA hex: {v:?}"));
    if v.len() != 8 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(bad());
    }
    let n = u32::from_str_radix(v, 16).map_err(|_| bad())?;
    let [r, g, b, a] = n.to_be_bytes();
    Ok(Rgba { r, g, b, a })
}

fn attr_f64(el: &Element, name: &str, default: f64) -> Result<f64, SbmError> {
    match el.attr(name) {
        Some(v) => parse_f64(v, &format!("{} {name}", el.name)),
        None => Ok(default),
    }
}

fn attr_bool(el: &Element, name: &str, default: bool) -> Result<bool, SbmError> {
    match el.attr(name).map(str::trim) {
        None => Ok(default),
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(v) => Err(SbmError::new(format!("{} {name} is not 0 or 1: {v:?}", el.name))),
    }
}

fn attr_u8(el: &Element, name: &str, default: u8) -> Result<u8, SbmError> {
    match el.attr(name) {
        Some(v) => v
            .trim()
            .parse()
            .map_err(|_| SbmError::new(format!("{} {name} is not 0-255: {v:?}", el.name))),
        None => Ok(default),
    }
}

fn attr_color(el: &Element, name: &str, default: Rgba) -> Result<Rgba, SbmError> {
    match el.attr(name) {
        Some(v) => parse_color(v),
        None => Ok(default),
    }
}
