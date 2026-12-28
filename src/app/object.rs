//! The Object menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::{App, icons, picture_picker, picture_properties, publish_images, text_properties};
use crate::editor::Editor;
use crate::model::TextKind;
use crate::project::PictureKind;

const CTRL: Modifiers = Modifiers::COMMAND;

pub static PHOTO: Command = Command::new("Photo", "Add a Photo to the page")
    .key(CTRL, Key::Num1)
    .icon(icons::photo)
    .on_app(add_photo, always_app);
pub static EMBELLISHMENT: Command =
    Command::new("Embellishment", "Add an Embellishment to the page")
        .key(CTRL, Key::Num2)
        .icon(icons::embellishment)
        .on_app(add_embellishment, always_app);
pub static PAPER_SCRAP: Command = Command::new("Paper Scrap", "Add a Paper Scrap to the page")
    .key(CTRL, Key::Num3)
    .icon(icons::paper_scrap)
    .on_app(add_paper_scrap, always_app);
pub static CAPTION: Command = Command::new("Caption", "Add a Caption to the page")
    .key(CTRL, Key::Num4)
    .icon(icons::caption)
    .on_app(add_caption, always_app);
pub static RIBBON_TEXT: Command = Command::new("Ribbon Text", "Add Ribbon Text to the page")
    .key(CTRL, Key::Num5)
    .icon(icons::ribbon_text)
    .on_app(add_ribbon_text, always_app);
pub static JOURNAL_TEXT: Command = Command::new("Journal Text", "Add Journal Text to the page")
    .key(CTRL, Key::Num6)
    .icon(icons::journal_text)
    .on_app(add_journal_text, always_app);
pub static PROPERTIES: Command =
    Command::new("Properties", "View the selected object's properties")
        .key(CTRL, Key::Enter)
        .icon(icons::properties)
        .on_app(open_properties, can_open_properties);

// These are only in an object's right-click menu.
pub static UNLOCK: Command = Command::new("Unlock", "Unlock the selected object(s)")
    .on_editor(Editor::unlock, Editor::can_unlock);
pub static RESTORE_ASPECT: Command =
    Command::new("Restore aspect", "Give the selected object(s) the shape of their picture again")
        .on_editor(Editor::restore_aspect, Editor::can_restore_aspect);
pub static CLEAR_IMAGE: Command =
    Command::new("Clear image", "Take the picture out of the selected object(s)")
        .on_editor(Editor::clear_image, Editor::can_clear_image);
pub static BENDABLE: Command =
    Command::new("Bendable", "Turn bending of the selected text on or off")
        .on_editor(Editor::switch_bendable, Editor::can_switch_bendable)
        .ticked(|app| app.editor.is_bendable());
pub static SAVE_AS_PNG: Command =
    Command::new("Save As PNG...", "Save the selected object as a PNG picture")
        .on_app(publish_images::save_png, publish_images::can_save_png);

/// The Object menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&PHOTO),
    Entry::Command(&EMBELLISHMENT),
    Entry::Command(&PAPER_SCRAP),
    Entry::Line,
    Entry::Command(&CAPTION),
    Entry::Command(&RIBBON_TEXT),
    Entry::Command(&JOURNAL_TEXT),
    Entry::Line,
    Entry::Command(&PROPERTIES),
];

fn always_app(_: &App) -> bool {
    true
}

fn add_photo(app: &mut App) {
    picture_picker::add(app, PictureKind::Photo);
}

fn add_embellishment(app: &mut App) {
    picture_picker::add(app, PictureKind::Embellishment);
}

fn add_paper_scrap(app: &mut App) {
    picture_picker::add(app, PictureKind::PaperScrap);
}

fn add_caption(app: &mut App) {
    text_properties::add(app, TextKind::Caption);
}

fn add_ribbon_text(app: &mut App) {
    text_properties::add(app, TextKind::Ribbon);
}

fn add_journal_text(app: &mut App) {
    text_properties::add(app, TextKind::Journal);
}

fn can_open_properties(app: &App) -> bool {
    picture_properties::can_open(app) || app.editor.text_selected().is_some()
}

fn open_properties(app: &mut App) {
    if picture_properties::can_open(app) {
        picture_properties::open(app);
    } else {
        text_properties::open(app);
    }
}
