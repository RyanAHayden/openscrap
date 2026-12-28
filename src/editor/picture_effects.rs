//! What the Effects menu does to the selected photo or embellishment: mirror it, change its
//! colours, and show the new picture file an effect made (`research/effects.md`).

use std::fs;
use std::hash::{BuildHasher, RandomState};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use image::{ExtendedColorType, GrayImage, ImageEncoder, RgbaImage, codecs::png::PngEncoder};

use super::Editor;
use super::pictures::{PICTURES, safe_name};
use crate::features::Extra;
use crate::model::{AdjustColour, ItemId, ItemKind, Mask, PictureLook};
use crate::page_render::Picture;

/// Effects > Grayscale: the colours the original gives.
const GRAYSCALE: AdjustColour = AdjustColour {
    enabled: true,
    hue: 0.0,
    hue_relative: true,
    saturation: 0.0,
    saturation_relative: false,
    lightness: 0.0,
};

/// Effects > Sepia.
const SEPIA: AdjustColour = AdjustColour {
    enabled: true,
    // 37 degrees, as the original writes it.
    hue: 0.1027777777777778,
    hue_relative: false,
    saturation: 0.25,
    saturation_relative: false,
    lightness: -0.1,
};

/// A new picture file for what an effect makes. It is deleted again unless an item was given it.
#[derive(Debug)]
pub struct EffectFile {
    /// What the page calls it.
    source: String,
    file: PathBuf,
    /// The project has no folder yet, so the file waits elsewhere.
    outside: bool,
    written: bool,
}

impl EffectFile {
    /// Where the file is, or will be.
    pub fn path(&self) -> &Path {
        &self.file
    }

    /// Write this picture, with its see-through part only when it has one. Can take a while.
    pub fn write(&mut self, picture: &RgbaImage) -> Result<(), String> {
        let (width, height) = picture.dimensions();
        let mut bytes = Vec::new();
        let encoder = PngEncoder::new(&mut bytes);
        let encoded = if see_through(picture) {
            encoder.write_image(picture, width, height, ExtendedColorType::Rgba8)
        } else {
            let rgb: Vec<u8> = picture.pixels().flat_map(|p| [p[0], p[1], p[2]]).collect();
            encoder.write_image(&rgb, width, height, ExtendedColorType::Rgb8)
        };
        encoded.map_err(|e| e.to_string())?;
        self.put(&bytes)
    }

    /// Write this eraser's mask. Can take a while.
    pub fn write_mask(&mut self, mask: &GrayImage) -> Result<(), String> {
        self.put(&grey_png(mask)?)
    }

    fn put(&mut self, bytes: &[u8]) -> Result<(), String> {
        let at = |e: std::io::Error| format!("{}: {e}", self.file.display());
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder).map_err(at)?;
        }
        let mut out = fs::File::create_new(&self.file).map_err(at)?;
        self.written = true;
        out.write_all(bytes).map_err(at)
    }
}

impl Drop for EffectFile {
    fn drop(&mut self) {
        if self.written {
            let _ = fs::remove_file(&self.file);
        }
    }
}

/// A PNG file of one grey per pixel, as the original keeps an eraser's mask.
pub fn grey_png(mask: &GrayImage) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let encoder = PngEncoder::new(&mut bytes);
    let encoded = encoder.write_image(mask, mask.width(), mask.height(), ExtendedColorType::L8);
    encoded.map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// Whether a picture has a pixel that is not solid.
pub fn see_through(picture: &RgbaImage) -> bool {
    picture.pixels().any(|p| p[3] < 255)
}

impl Editor {
    /// The dominant object, when the Effects menu works on it: a photo or an embellishment that has
    /// a picture and is not locked.
    pub fn effect_target(&self) -> Option<ItemId> {
        self.selected.filter(|id| {
            let kind = self.page.get(*id).map(|item| &item.kind);
            kind.and_then(source_of).is_some() && !self.page.is_locked(*id)
        })
    }

    /// Whether the Effects menu works on what is selected.
    pub fn can_use_effects(&self) -> bool {
        self.effect_target().is_some()
    }

    /// Mirror the picture left to right. The part a crop keeps stays the same part.
    pub fn flip_horizontal(&mut self) {
        self.change_look("flip horizontal", |look| {
            look.flip_x = !look.flip_x;
            look.crop.x = 1.0 - look.crop.x - look.crop.width;
        });
    }

    /// Mirror the picture top to bottom.
    pub fn flip_vertical(&mut self) {
        self.change_look("flip vertical", |look| {
            look.flip_y = !look.flip_y;
            look.crop.y = 1.0 - look.crop.y - look.crop.height;
        });
    }

    /// Show the picture in greys, as a setting of Adjust color: its file stays.
    pub fn grayscale(&mut self) {
        self.change_look("grayscale", |look| look.adjust = GRAYSCALE);
    }

    /// Show the picture in browns, as a setting of Adjust color.
    pub fn sepia(&mut self) {
        self.change_look("sepia", |look| look.adjust = SEPIA);
    }

    /// Change how the picture the Effects menu works on is shown. One change to undo.
    fn change_look(&mut self, name: &'static str, change: impl FnOnce(&mut PictureLook)) {
        self.end_drag();
        let target = self.effect_target();
        let Some(item) = target.and_then(|id| self.page.get(id)) else { return };
        let (id, mut look) = (item.id, item.look.clone());
        change(&mut look);
        let before = self.page.clone();
        // It is there.
        let _ = self.page.set_look(id, look);
        self.remember_as(name, before);
    }

    /// The picture file an item shows. `None` when it is not found.
    pub fn picture_file(&self, id: ItemId) -> Option<PathBuf> {
        self.images.resolve(source_of(&self.page.get(id)?.kind)?)
    }

    /// A name for the picture an effect makes of an item's: that of its file with the first number
    /// that is free, in the project's pictures, or in `waiting` while the project has no folder.
    pub fn effect_file(&self, id: ItemId, waiting: &Path) -> Result<EffectFile, String> {
        let source = self.page.get(id).and_then(|item| source_of(&item.kind));
        let source = source.ok_or("the object is no longer on the page")?;
        let own = source.rsplit(['\\', '/']).next().unwrap_or_default();
        let (stem, _) = safe_name(Path::new(own));
        let names = (1..).map(|number: u32| format!("{stem}_{number}.png"));
        self.first_free(names, waiting)
    }

    /// A new file for an eraser's mask, named as the original does, in the same place.
    pub fn eraser_file(&self, waiting: &Path) -> Result<EffectFile, String> {
        // Any number will do: a new state gives another one each time.
        let number = |_| RandomState::new().hash_one(0) as u32;
        self.first_free((0..).map(number).map(|n| format!("eraser_{n:08x}.png")), waiting)
    }

    /// A file with the first of these names that is free.
    fn first_free(
        &self,
        mut names: impl Iterator<Item = String>,
        waiting: &Path,
    ) -> Result<EffectFile, String> {
        let resources = self.folder().map(|folder| folder.join("Resources"));
        let outside = resources.is_none();
        let folder =
            resources.map(|own| PICTURES.iter().fold(own, |folder, part| folder.join(part)));
        let folder = folder.unwrap_or_else(|| waiting.to_path_buf());
        // Windows takes names in capitals or not for the same one.
        let small = |e: fs::DirEntry| e.file_name().to_string_lossy().to_lowercase();
        let there: Vec<String> = match fs::read_dir(&folder) {
            Ok(there) => there.flatten().map(small).collect(),
            Err(e) if e.kind() == ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("{}: {e}", folder.display())),
        };
        let source = |name: &str| format!("{}\\{}\\{name}", PICTURES[0], PICTURES[1]);
        let waits = |name: &str| {
            let source = source(name).to_lowercase();
            self.images.outside().keys().any(|other| other.to_lowercase() == source)
        };
        let free = names.find(|name| !there.contains(&name.to_lowercase()) && !waits(name));
        let name = free.unwrap_or_default();
        Ok(EffectFile { source: source(&name), file: folder.join(&name), outside, written: false })
    }

    /// Erase what the mask in this written file says from an item's picture, or nothing. One
    /// change to undo; the file of the mask it had stays for that.
    pub fn use_eraser(&mut self, id: ItemId, made: Option<EffectFile>) {
        self.end_drag();
        let Some(mut look) = self.page.get(id).map(|item| item.look.clone()) else { return };
        let erases = made.is_some();
        look.eraser = made.map(|mut made| {
            made.written = false;
            let outside = made.outside.then(|| made.file.clone());
            self.images.file_added(&made.source, outside);
            Mask { source: made.source.clone(), invert: false }
        });
        let before = self.page.clone();
        // It is there.
        let _ = self.page.set_look(id, look);
        self.remember_as("change eraser", before);
        if !erases {
            // The background is back.
            self.uses.retain(|used| *used != (id, Extra::RemoveBackground));
        }
    }

    /// Show the picture in this written file, `picture`, in place of the item's own. How it is shown
    /// stays. One change to undo; the old file stays for that.
    pub fn use_effect(&mut self, id: ItemId, mut made: EffectFile, picture: Picture) {
        self.end_drag();
        let before = self.page.clone();
        let Some(ItemKind::Photo { source } | ItemKind::Embellishment { source }) =
            self.page.kind_mut(id)
        else {
            return;
        };
        *source = made.source.clone();
        made.written = false;
        let outside = made.outside.then(|| made.file.clone());
        self.images.picture_added(&made.source, outside, picture);
        self.remember_as("picture effect", before);
    }
}

/// The picture of a photo or an embellishment that has one.
fn source_of(kind: &ItemKind) -> Option<&str> {
    match kind {
        ItemKind::Photo { source } | ItemKind::Embellishment { source } => {
            Some(source.as_str()).filter(|source| !source.is_empty())
        }
        ItemKind::Paper { .. } | ItemKind::Text(_) => None,
    }
}
