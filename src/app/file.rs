//! The File menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::save::{self, Next};
use super::{App, icons, open, print, publish_images, publish_pdf_html, recent, templates};

pub static NEW: Command = Command::new("New", "Create a new scrapbook")
    .key(Modifiers::COMMAND, Key::N)
    .icon(icons::new)
    .on_app(|app| save::ask(app, Next::New), |_| true);
pub static OPEN: Command = Command::new("Open...", "Open an existing scrapbook")
    .key(Modifiers::COMMAND, Key::O)
    .icon(icons::open)
    .on_app(open::open, |_| true);
pub static SAVE: Command = Command::new("Save", "Save the scrapbook")
    .key(Modifiers::COMMAND, Key::S)
    .icon(icons::save)
    .on_app(save::save, |app: &App| app.editor.changed());
pub static SAVE_AS: Command =
    Command::new("Save As...", "Save the current scrapbook to a different name")
        .on_app(save::save_as, |_| true);
pub static EMAIL: Command =
    Command::new("Email...", "Email your scrapbook pages to a friend").icon(icons::email);
pub static PRINT_SETUP: Command = Command::new(
    "Print Setup...",
    "Set up the printer, page orientation and layout options for printing",
)
.on_app(print::set_up, |_| true);
pub static PRINT_PREVIEW: Command =
    Command::new("Print Preview", "Preview how this scrapbook will print")
        .icon(icons::print_preview)
        .on_app(print::preview, |_| true);
pub static PRINT: Command = Command::new("Print...", "Print all or part of the scrapbook")
    .icon(icons::print)
    .on_app(print::print, |_| true);
pub static ORDER_PRINTS: Command =
    Command::new("Order Prints Online...", "Order prints of your scrapbook online");
pub static EXPORT_TEMPLATE: Command =
    Command::new("Export Template...", "Export your scrapbook project to a template")
        .on_app(templates::export, |_| true);
pub static IMPORT_TEMPLATE: Command =
    Command::new("Import Template...", "Import a project template")
        .on_app(templates::import, |_| true);
pub static EXIT: Command = Command::new("Exit", "Quit the application")
    .key(Modifiers::COMMAND, Key::Q)
    .on_app(|app| save::ask(app, Next::Exit), |_| true);

pub static IMAGES: Command =
    Command::new("Images...", "Publish your scrapbook to images in a folder")
        .icon(icons::images)
        .on_app(publish_images::publish, |_| true);
pub static PDF: Command = Command::new("PDF...", "Publish your scrapbook to a PDF file")
    .icon(icons::pdf)
    .on_app(publish_pdf_html::publish_pdf, |_| true);
pub static HTML: Command = Command::new("HTML...", "Publish your scrapbook to HTML pages")
    .icon(icons::html)
    .on_app(publish_pdf_html::publish_html, |_| true);

/// File > Publish To, also the Publish button's list.
pub static PUBLISH_TO: &[Entry] = &[
    Entry::Command(&PRINT),
    Entry::Command(&ORDER_PRINTS),
    Entry::Line,
    Entry::Command(&IMAGES),
    Entry::Line,
    Entry::Command(&PDF),
    Entry::Command(&HTML),
];

/// The File menu, with the recent projects list above Exit once there is one.
pub static MENU: &[Entry] = &[
    Entry::Command(&NEW),
    Entry::Command(&OPEN),
    Entry::Command(&SAVE),
    Entry::Command(&SAVE_AS),
    Entry::Line,
    Entry::Command(&EMAIL),
    Entry::Menu("Publish To", PUBLISH_TO),
    Entry::Line,
    Entry::Command(&PRINT_SETUP),
    Entry::Command(&PRINT_PREVIEW),
    Entry::Command(&PRINT),
    Entry::Command(&ORDER_PRINTS),
    Entry::Line,
    Entry::Command(&EXPORT_TEMPLATE),
    Entry::Command(&IMPORT_TEMPLATE),
    Entry::Line,
    Entry::Recent(&recent::ROWS),
    Entry::Command(&EXIT),
];
