//! Text measured as the original measures it, for the numbers it writes for new captions and
//! ribbon text (`Baseheight`, `yFontAdjustment`, the ribbon's length).
//!
//! The original lays text out from glyph outlines with its font made 100 pixels high (an em of
//! 100), not hinted, and scales the result by the text's font height over 100. A glyph's box
//! is the smallest whole-pixel box round all its outline points (control points too), with y
//! growing downwards; a glyph with no outline (a space) has an empty box at the origin. Under
//! Wine a bold font that has no bold face is made bold by thickening its outlines, which makes
//! each glyph taller by a 24th of the em (rounded to a 64th of a pixel). See
//! `research/text-metrics.md`.
//!
//! Fonts are the system's and any font folder added ([`add_fonts_for_root`]), as for the page
//! renderer: the user's install brings the original's fonts.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use parley::fontique::{
    Blob, Collection, FontInfoOverride, FontStyle, FontWeight, FontWidth, SourceCache,
};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

/// The height, in pixels, the original makes its fonts for measuring text.
pub const MEASURE_HEIGHT: f64 = 100.0;

/// What the original adds to a caption's words before measuring their height: a bar and a
/// `y`, so every caption reaches at least as far up and down as those do.
pub const HEIGHT_SAMPLE: &str = "|y";

/// The font families the default font (an empty name) stands for: the original names it Arial
/// when it saves a file again, and Wine draws Arial with Liberation Sans, its metric twin.
const DEFAULT_FAMILIES: [&str; 2] = ["Arial", "Liberation Sans"];

/// A text's extent at [`MEASURE_HEIGHT`], in whole pixels as the original rounds them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extent {
    /// How far the highest glyph box reaches above the baseline (0 or more).
    pub above: f64,
    /// How far the lowest glyph box reaches below the baseline (0 or more).
    pub below: f64,
    /// The glyphs' advances added up, each rounded to a whole pixel.
    pub advance: f64,
}

impl Extent {
    /// From the top of the highest glyph box to the bottom of the lowest.
    pub fn height(&self) -> f64 {
        self.above + self.below
    }
}

/// The text's extent in the font family `font` (the default font when empty) at weight
/// `weight` (400 regular, 700 bold), measured as the original does. `None` when the font is
/// not on this machine nor in a font folder added.
pub fn measure(text: &str, font: &str, weight: f32) -> Option<Extent> {
    FONTS.lock().ok()?.measure(text, font, weight)
}

/// How long the text is on one line, measured as [`measure`] does, with its letters this many times
/// a space's width apart (1: as the font sets them).
pub fn line_length(text: &str, font: &str, weight: f32, spacing: f64) -> Option<f64> {
    let gaps = text.chars().count().saturating_sub(1) as f64;
    let gap = (spacing - 1.0) * measure(" ", font, weight)?.advance;
    Some((measure(text, font, weight)?.advance + gaps * gap).max(0.0))
}

/// Use the fonts in this folder too (its `.ttf`, `.otf` and `.ttc` files), once.
pub fn add_font_folder(folder: &Path) {
    if let Ok(mut fonts) = FONTS.lock() {
        fonts.add_folder(folder);
    }
}

/// Use the fonts that go with a folder pictures are looked up in (an install of the original:
/// its Wine prefix's `windows/Fonts`), as the page renderer does
/// ([`crate::page_render::font_folders_for`]).
pub fn add_fonts_for_root(root: &Path) {
    for folder in crate::page_render::font_folders_for(root) {
        add_font_folder(&folder);
    }
}

/// Find the system's fonts and those that go with these folders ([`add_fonts_for_root`]), and read
/// the default one, on a thread of their own: together they take long enough to be seen as a stop.
/// Whoever measures text before that is done waits for it.
pub fn prepare_beside(roots: Vec<PathBuf>) {
    let prepare = move || {
        for root in roots {
            add_fonts_for_root(&root);
        }
        measure(HEIGHT_SAMPLE, "", 700.0);
    };
    // Without a thread they are found when text is first measured.
    let _ = std::thread::Builder::new().name("fonts".to_string()).spawn(prepare);
}

/// Whether this machine has a font to take a glyph from that the text's own font lacks: one of
/// the system's or an added folder's, or the Tahoma of the Wine on the `PATH`. Without one, such
/// a glyph measures as the font's missing-glyph box, unlike the original.
pub fn has_fallback_font() -> bool {
    FONTS.lock().is_ok_and(|mut fonts| fonts.load_fallback(400.0).is_some())
}

static FONTS: LazyLock<Mutex<Fonts>> = LazyLock::new(|| Mutex::new(Fonts::new()));

struct Fonts {
    collection: Collection,
    cache: SourceCache,
    folders: Vec<PathBuf>,
}

impl Fonts {
    fn new() -> Fonts {
        Fonts {
            collection: crate::system_fonts::collection(),
            cache: SourceCache::default(),
            folders: Vec::new(),
        }
    }

    fn add_folder(&mut self, folder: &Path) {
        if self.folders.iter().any(|f| f == folder) {
            return;
        }
        let Ok(entries) = std::fs::read_dir(folder) else { return };
        self.folders.push(folder.to_path_buf());
        let mut files: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
        files.sort();
        for file in files {
            let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !["ttf", "otf", "ttc"].iter().any(|f| ext.eq_ignore_ascii_case(f)) {
                continue;
            }
            let Ok(data) = std::fs::read(&file) else { continue };
            let windows_names = crate::page_render::windows_family_names(&data);
            let collection = data.starts_with(b"ttcf");
            let blob = Blob::from(data);
            let families = self.collection.register_fonts(blob.clone(), None);
            // The original names a font by its Windows family name: register it under that too
            // (not for a collection, where a name given would name every font in it).
            if families.is_empty() || collection {
                continue;
            }
            let own: Vec<String> = families
                .iter()
                .filter_map(|(id, _)| self.collection.family_name(*id).map(str::to_string))
                .collect();
            for name in windows_names {
                if !own.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                    let info = FontInfoOverride { family_name: Some(&name), ..Default::default() };
                    self.collection.register_fonts(blob.clone(), Some(info));
                }
            }
        }
    }

    fn measure(&mut self, text: &str, font: &str, weight: f32) -> Option<Extent> {
        let names: Vec<&str> =
            if font.trim().is_empty() { DEFAULT_FAMILIES.to_vec() } else { vec![font.trim()] };
        let main = self.load(&names, weight)?;
        let fallback = self.load_fallback(weight);
        let mut faces = vec![face(&main)?];
        faces.extend(fallback.as_ref().and_then(face));
        Some(extent(&faces, text))
    }

    /// The font for glyphs the text's own font lacks: a family of [`FALLBACK_FAMILIES`], else
    /// Wine's own Tahoma, which Wine keeps out of the system's fonts.
    fn load_fallback(&mut self, weight: f32) -> Option<Loaded> {
        self.load(&FALLBACK_FAMILIES, weight).or_else(|| {
            let blob = wine_tahoma(weight > 550.0)?;
            Some(Loaded { blob, index: 0, fake_bold: false })
        })
    }

    /// The first of these families on this machine, in the face nearest `weight`.
    fn load(&mut self, names: &[&str], weight: f32) -> Option<Loaded> {
        let family = names.iter().find_map(|n| self.collection.family_by_name(n))?;
        let info = family
            .match_font(FontWidth::NORMAL, FontStyle::Normal, FontWeight::new(weight), false)?
            .clone();
        let blob = info.load(Some(&mut self.cache))?;
        // Wine thickens a regular face asked for bold (weight over 550).
        let fake_bold = weight > 550.0 && info.weight().value() <= 550.0;
        Some(Loaded { blob, index: info.index(), fake_bold })
    }
}

/// Where Wine finds a glyph the font lacks (BuilderMarker has no `|`): its own Tahoma, which is
/// made from DejaVu Sans (the same `|`).
const FALLBACK_FAMILIES: [&str; 2] = ["Tahoma", "DejaVu Sans"];

/// Wine's own Tahoma, regular and bold, read once from the Wine on the `PATH`.
static WINE_TAHOMA: LazyLock<[Option<Blob<u8>>; 2]> = LazyLock::new(|| {
    let folder = std::env::var_os("PATH").and_then(|path| wine_font_folder(&path));
    ["tahoma.ttf", "tahomabd.ttf"]
        .map(|file| std::fs::read(folder.as_ref()?.join(file)).ok().map(Blob::from))
});

/// Wine's own Tahoma, which it keeps out of the system's fonts: where it finds a letter that a
/// text's own font lacks.
pub(crate) fn wine_tahoma(bold: bool) -> Option<Blob<u8>> {
    let [regular, heavy] = &*WINE_TAHOMA;
    if bold { heavy } else { regular }.clone()
}

/// The fonts folder of the first Wine on this `PATH` that has one: `share/wine/fonts` beside the
/// `bin` folder the `wine` command is really in (it is often a link).
fn wine_font_folder(path: &OsStr) -> Option<PathBuf> {
    std::env::split_paths(path).find_map(|dir| {
        let wine = dir.join("wine").canonicalize().ok()?;
        let fonts = wine.parent()?.parent()?.join("share/wine/fonts");
        fonts.is_dir().then_some(fonts)
    })
}

/// A font file's data and which font in it.
struct Loaded {
    blob: Blob<u8>,
    index: u32,
    fake_bold: bool,
}

/// A font to measure with, and whether Wine would thicken it.
struct Face<'a> {
    font: FontRef<'a>,
    fake_bold: bool,
}

fn face(l: &Loaded) -> Option<Face<'_>> {
    let font = FontRef::from_index(l.blob.data(), l.index).ok()?;
    Some(Face { font, fake_bold: l.fake_bold })
}

/// The highest and lowest outline points of a glyph, y up.
#[derive(Default)]
struct Bounds {
    top: Option<f32>,
    bottom: Option<f32>,
}

impl Bounds {
    fn point(&mut self, y: f32) {
        self.top = Some(self.top.map_or(y, |t| t.max(y)));
        self.bottom = Some(self.bottom.map_or(y, |b| b.min(y)));
    }
}

impl OutlinePen for Bounds {
    fn move_to(&mut self, _x: f32, y: f32) {
        self.point(y);
    }
    fn line_to(&mut self, _x: f32, y: f32) {
        self.point(y);
    }
    fn quad_to(&mut self, _cx0: f32, cy0: f32, _x: f32, y: f32) {
        self.point(cy0);
        self.point(y);
    }
    fn curve_to(&mut self, _cx0: f32, cy0: f32, _cx1: f32, cy1: f32, _x: f32, y: f32) {
        self.point(cy0);
        self.point(cy1);
        self.point(y);
    }
    fn close(&mut self) {}
}

/// A value in pixels as Wine gives it: in 64ths of a pixel.
fn to_64ths(v: f64) -> f64 {
    (v * 64.0).round() / 64.0
}

/// The text's extent: each character from the first face that has it (the first face's
/// missing-glyph box when none has).
fn extent(faces: &[Face], text: &str) -> Extent {
    let size = Size::new(MEASURE_HEIGHT as f32);
    // Wine's thickening: a 24th of the em, in 64ths of a pixel (rounded as MulDiv rounds).
    let bold = ((MEASURE_HEIGHT * 64.0 / 24.0).round()) / 64.0;
    let (mut above, mut below, mut advance) = (0.0_f64, 0.0_f64, 0.0_f64);
    for ch in text.chars() {
        let found = faces.iter().find_map(|f| f.font.charmap().map(ch).map(|g| (f, g)));
        let Some((face, glyph)) = found.or_else(|| faces.first().map(|f| (f, Default::default())))
        else {
            break;
        };
        let (font, fake_bold) = (&face.font, face.fake_bold);
        let outlines = font.outline_glyphs();
        let metrics = font.glyph_metrics(size, LocationRef::default());
        let mut width = to_64ths(f64::from(metrics.advance_width(glyph).unwrap_or(0.0)));
        let mut b = Bounds::default();
        if let Some(outline) = outlines.get(glyph) {
            let _ = outline.draw(DrawSettings::unhinted(size, LocationRef::default()), &mut b);
        }
        if let (Some(top), Some(bottom)) = (b.top, b.bottom) {
            let mut top = to_64ths(f64::from(top));
            let bottom = to_64ths(f64::from(bottom));
            if fake_bold {
                top += bold;
            }
            // y down: the box's top is the floor of -top, its bottom the ceiling of -bottom.
            above = above.max(top.ceil());
            below = below.max((-bottom).ceil());
        }
        if fake_bold {
            width += 1.0;
        }
        advance += width.ceil();
    }
    Extent { above, below, advance }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn wines_fonts_are_found_through_a_link_to_wine() {
        let root =
            std::env::temp_dir().join(format!("openscrap-wine-fonts-{}", std::process::id()));
        let (links, bin) = (root.join("links"), root.join("wine/bin"));
        let fonts = root.join("wine/share/wine/fonts");
        for dir in [&links, &bin, &fonts] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(bin.join("wine"), "").unwrap();
        std::os::unix::fs::symlink(bin.join("wine"), links.join("wine")).unwrap();
        let path = std::env::join_paths([root.join("empty"), links]).unwrap();
        let found = wine_font_folder(&path);
        let expected = fonts.canonicalize().unwrap();
        let none = wine_font_folder(root.join("empty").as_os_str());
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, Some(expected));
        assert_eq!(none, None);
    }
}
