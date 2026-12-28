//! The Effects menu: its commands and what they do. All but the flips, Adjust Color, Grayscale and
//! Sepia make a new picture file (`research/effects.md`).

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::{App, eraser, icons, image_effects, picture_properties, red_eye, remove_background};
use crate::editor::Editor;
use crate::effects::basic::Blur;
use crate::features::Extra;

pub static RED_EYE: Command =
    Command::new("Red Eye Removal...", "Remove red-eye from the selected image")
        .on_app(red_eye::open, can_use);
pub static REMOVE_SCRATCHES: Command =
    Command::new("Remove Scratches", "Remove scratches from the selected image")
        .on_app(|app| run(app, &REMOVE_SCRATCHES), can_use);
pub static ERASER: Command =
    Command::new("Eraser", "Erase portions of the selected object's image")
        .key(Modifiers::NONE, Key::E)
        .icon(icons::eraser)
        .on_app(eraser::open, can_use);
/// An extra: the original has nothing like it.
pub static REMOVE_BACKGROUND: Command =
    Command::new("Remove Background", "Erase the background of the selected image")
        .extra(Extra::RemoveBackground)
        .on_app(remove_background::run, remove_background::can_use);
pub static FLIP_HORIZONTAL: Command =
    Command::new("Flip Horizontal", "Flip the selected image horizontally")
        .on_editor(Editor::flip_horizontal, Editor::can_use_effects);
pub static FLIP_VERTICAL: Command =
    Command::new("Flip Vertical", "Flip the selected image vertically")
        .on_editor(Editor::flip_vertical, Editor::can_use_effects);
pub static ADJUST_COLOR: Command =
    Command::new("Adjust Color", "Change the selected image's hue, saturation and lightness")
        .on_app(picture_properties::open_colours, can_use);
pub static GRAYSCALE: Command =
    Command::new("Grayscale", "Apply a grayscale effect to the selected image")
        .on_editor(Editor::grayscale, Editor::can_use_effects);
pub static SEPIA: Command = Command::new("Sepia", "Apply a sepia effect to the selected image")
    .on_editor(Editor::sepia, Editor::can_use_effects);
pub static BLUR: Command =
    Command::new("Blur", "Apply a blur effect to the selected image").on_app(blur, can_use);
pub static SHARPEN: Command =
    Command::new("Sharpen", "Apply a sharpen effect to the selected image")
        .on_app(|app| run(app, &SHARPEN), can_use);
pub static CRACKLE: Command =
    Command::new("Crackle", "Apply a crackle effect to the selected image")
        .on_app(|app| run(app, &CRACKLE), can_use);
pub static EMBOSS: Command = Command::new("Emboss", "Apply an emboss effect to the selected image")
    .on_app(|app| run(app, &EMBOSS), can_use);
pub static GAUZE: Command = Command::new("Gauze", "Apply a gauze effect to the selected image")
    .on_app(|app| run(app, &GAUZE), can_use);
pub static MOSAIC: Command = Command::new("Mosaic", "Apply a mosaic effect to the selected image")
    .on_app(|app| run(app, &MOSAIC), can_use);
pub static OIL_PAINTING: Command =
    Command::new("Oil Painting", "Apply an oil painting effect to the selected image")
        .on_app(|app| run(app, &OIL_PAINTING), can_use);
pub static SOLARIZE: Command =
    Command::new("Solarize", "Apply a solarize effect to the selected image")
        .on_app(|app| run(app, &SOLARIZE), can_use);
pub static WATERCOLOR: Command =
    Command::new("Watercolor", "Apply a watercolor effect to the selected image")
        .on_app(|app| run(app, &WATERCOLOR), can_use);
pub static ADVANCED: Command =
    Command::new("Advanced...", "Apply an advanced image effect to the selected image")
        .on_app(image_effects::open, can_use);

/// The Effects menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&RED_EYE),
    Entry::Command(&REMOVE_SCRATCHES),
    Entry::Command(&ERASER),
    Entry::Command(&REMOVE_BACKGROUND),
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

fn can_use(app: &App) -> bool {
    app.editor.can_use_effects()
}

/// Run the effect that has this command's name, with its default settings.
fn run(app: &mut App, command: &Command) {
    image_effects::run_from_menu(app, command.name, None);
}

/// The menu's Blur is stronger than the window's default.
fn blur(app: &mut App) {
    let Blur { filter_size, intensity } = Blur::MENU;
    let values = vec![filter_size as i32, intensity as i32];
    image_effects::run_from_menu(app, BLUR.name, Some(values));
}
