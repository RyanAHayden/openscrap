//! The Page menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::{App, icons, import_pages, page_dialogs, page_settings, publish_images};

pub static ADD: Command = Command::new("Add", "Add a new page to your project")
    .key(Modifiers::NONE, Key::Insert)
    .icon(icons::page_add)
    .on_app(page_dialogs::add, always);
pub static REMOVE: Command = Command::new("Remove", "Remove the current page")
    .key(Modifiers::COMMAND, Key::Delete)
    .icon(icons::page_remove)
    .on_app(page_dialogs::remove, always);
pub static RENAME: Command =
    Command::new("Rename...", "Rename the current page").on_app(page_dialogs::rename, always);
pub static IMPORT: Command = Command::new("Import...", "Import a page from an external file")
    .on_app(import_pages::import, always);
pub static DUPLICATE: Command =
    Command::new("Duplicate", "Make a duplicate copy of the current page")
        .key(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::D)
        .on_app(page_dialogs::duplicate, always);
pub static ORGANIZE: Command = Command::new("Organize...", "Organize the order of your pages")
    .icon(icons::page_organize)
    .on_app(page_dialogs::organize, always);
pub static SAVE_AS_IMAGE: Command =
    Command::new("Save As Image...", "Save the current page to an image")
        .on_app(publish_images::save_page, always);
pub static SETTINGS: Command =
    Command::new("Settings...", "View the page's background and size settings")
        .icon(icons::page_settings)
        .on_app(page_settings::settings, always);

/// The original never greys these: what cannot be done is said when it is asked for.
fn always(_: &App) -> bool {
    true
}

/// The Page menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&ADD),
    Entry::Command(&REMOVE),
    Entry::Command(&RENAME),
    Entry::Line,
    Entry::Command(&IMPORT),
    Entry::Command(&DUPLICATE),
    Entry::Command(&ORGANIZE),
    Entry::Command(&SAVE_AS_IMAGE),
    Entry::Line,
    Entry::Command(&SETTINGS),
];
