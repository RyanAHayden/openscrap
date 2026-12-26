//! The Page menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::icons;

pub static ADD: Command = Command::new("Add", "Add a new page to your project")
    .key(Modifiers::NONE, Key::Insert)
    .icon(icons::page_add);
pub static REMOVE: Command = Command::new("Remove", "Remove the current page")
    .key(Modifiers::COMMAND, Key::Delete)
    .icon(icons::page_remove);
pub static RENAME: Command = Command::new("Rename...", "Rename the current page");
pub static IMPORT: Command = Command::new("Import...", "Import a page from an external file");
pub static DUPLICATE: Command =
    Command::new("Duplicate", "Make a duplicate copy of the current page")
        .key(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::D);
pub static ORGANIZE: Command =
    Command::new("Organize...", "Organize the order of your pages").icon(icons::page_organize);
pub static SAVE_AS_IMAGE: Command =
    Command::new("Save As Image...", "Save the current page to an image");
pub static SETTINGS: Command =
    Command::new("Settings...", "View the page's background and size settings")
        .icon(icons::page_settings);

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
