//! Fonts and text layout: the fonts on this machine and in the user's install, and parley laying
//! text out in them.

use std::path::{Path, PathBuf};

use vello::peniko::Blob;

use parley::fontique::{FontInfoOverride, SourceCache};
use parley::{
    Alignment, AlignmentOptions, FontContext, FontFamily, FontFamilyName, FontWeight,
    GenericFamily, Layout, LayoutContext, LineHeight, StyleProperty,
};

use super::glyphs::LetterFonts;
#[allow(unused_imports)]
use super::pictures::Images;

/// Lays text out with parley: the fonts on this machine, found once, and parley's scratch space.
pub struct TextLayouts {
    pub(super) fonts: FontContext,
    layouts: LayoutContext<()>,
    /// Font folders already added.
    folders: Vec<PathBuf>,
    /// Picture folders whose fonts were already looked for.
    roots: Vec<PathBuf>,
    /// The letters made for text items, by font.
    pub(super) letter_fonts: LetterFonts,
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
            fonts: FontContext {
                collection: crate::system_fonts::collection(),
                source_cache: SourceCache::default(),
            },
            layouts: LayoutContext::new(),
            folders: Vec::new(),
            roots: Vec::new(),
            letter_fonts: LetterFonts::new(),
        }
    }

    /// Use the fonts in this file too (TrueType or OpenType, one font or a collection): its
    /// family names, as text items name them. An error when it cannot be read or holds no font.
    pub fn add_font_file(&mut self, path: &Path) -> Result<Vec<String>, String> {
        let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let windows_names = windows_family_names(&data);
        // A font named before this file was added may be in it.
        self.letter_fonts.clear();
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
