//! The Effects menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::icons;

pub static RED_EYE: Command =
    Command::new("Red Eye Removal...", "Remove red-eye from the selected image");
pub static REMOVE_SCRATCHES: Command =
    Command::new("Remove Scratches", "Remove scratches from the selected image");
pub static ERASER: Command =
    Command::new("Eraser", "Erase portions of the selected object's image")
        .key(Modifiers::NONE, Key::E)
        .icon(icons::eraser);
pub static FLIP_HORIZONTAL: Command =
    Command::new("Flip Horizontal", "Flip the selected image horizontally");
pub static FLIP_VERTICAL: Command =
    Command::new("Flip Vertical", "Flip the selected image vertically");
pub static ADJUST_COLOR: Command =
    Command::new("Adjust Color", "Change the selected image's hue, saturation and lightness");
pub static GRAYSCALE: Command =
    Command::new("Grayscale", "Apply a grayscale effect to the selected image");
pub static SEPIA: Command = Command::new("Sepia", "Apply a sepia effect to the selected image");
pub static BLUR: Command = Command::new("Blur", "Apply a blur effect to the selected image");
pub static SHARPEN: Command =
    Command::new("Sharpen", "Apply a sharpen effect to the selected image");
pub static CRACKLE: Command =
    Command::new("Crackle", "Apply a crackle effect to the selected image");
pub static EMBOSS: Command = Command::new("Emboss", "Apply an emboss effect to the selected image");
pub static GAUZE: Command = Command::new("Gauze", "Apply a gauze effect to the selected image");
pub static MOSAIC: Command = Command::new("Mosaic", "Apply a mosaic effect to the selected image");
pub static OIL_PAINTING: Command =
    Command::new("Oil Painting", "Apply an oil painting effect to the selected image");
pub static SOLARIZE: Command =
    Command::new("Solarize", "Apply a solarize effect to the selected image");
pub static WATERCOLOR: Command =
    Command::new("Watercolor", "Apply a watercolor effect to the selected image");
pub static ADVANCED: Command =
    Command::new("Advanced...", "Apply an advanced image effect to the selected image");

/// The Effects menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&RED_EYE),
    Entry::Command(&REMOVE_SCRATCHES),
    Entry::Command(&ERASER),
    Entry::Line,
    Entry::Command(&FLIP_HORIZONTAL),
    Entry::Command(&FLIP_VERTICAL),
    Entry::Line,
    Entry::Command(&ADJUST_COLOR),
    Entry::Command(&GRAYSCALE),
    Entry::Command(&SEPIA),
    Entry::Line,
    Entry::Command(&BLUR),
    Entry::Command(&SHARPEN),
    Entry::Line,
    Entry::Command(&CRACKLE),
    Entry::Command(&EMBOSS),
    Entry::Command(&GAUZE),
    Entry::Command(&MOSAIC),
    Entry::Command(&OIL_PAINTING),
    Entry::Command(&SOLARIZE),
    Entry::Command(&WATERCOLOR),
    Entry::Line,
    Entry::Command(&ADVANCED),
];
