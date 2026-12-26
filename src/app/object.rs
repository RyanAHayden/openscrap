//! The Object menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::{App, icons, picture_picker};
use crate::editor::Editor;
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
    .on_editor(add_caption, always);
pub static RIBBON_TEXT: Command = Command::new("Ribbon Text", "Add Ribbon Text to the page")
    .key(CTRL, Key::Num5)
    .icon(icons::ribbon_text)
    .on_editor(add_ribbon_text, always);
pub static JOURNAL_TEXT: Command = Command::new("Journal Text", "Add Journal Text to the page")
    .key(CTRL, Key::Num6)
    .icon(icons::journal_text);
pub static PROPERTIES: Command =
    Command::new("Properties", "View the selected object's properties")
        .key(CTRL, Key::Enter)
        .icon(icons::properties);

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

fn always(_: &Editor) -> bool {
    true
}

fn add_caption(editor: &mut Editor) {
    editor.add_caption();
}

fn add_ribbon_text(editor: &mut Editor) {
    editor.add_ribbon_text();
}
