//! The Help menu: its commands and what they do.
//!
//! Where the original's items name the original itself (its help, its About box), ours name
//! openscrap. The original's User's Guide and its items for buying and updating it (Ordering
//! Information, Buy Online, Check for Update) are left out: they are about the original.

use std::path::Path;

use egui::{
    Color32, CornerRadius, Event, FontId, Frame, Id, Key, Margin, Modal, Modifiers, RichText,
    Sense, Stroke, Ui,
};

use super::commands::{Command, Entry};
use super::save::Dialog;
use super::{App, icons};

mod page;
mod topics;

pub static HELP: Command = Command::new("openscrap Help", "Open the Help file")
    .key(Modifiers::NONE, Key::F1)
    .icon(icons::help)
    .on_app(open_help, |_| true);
pub static HOME_PAGE: Command =
    Command::new("Home Page", "Visit our web site using your system's default web browser")
        .icon(icons::home_page);
pub static COMMUNITY: Command =
    Command::new("Online Community", "Visit our web based community").icon(icons::community);
pub static ABOUT: Command =
    Command::new("About openscrap", "Display program information and version number")
        .key(Modifiers::NONE, Key::F12)
        .icon(icons::about)
        .on_app(|app| app.help.about = true, |_| true);

/// The Help menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&HELP),
    Entry::Line,
    Entry::Command(&HOME_PAGE),
    Entry::Command(&COMMUNITY),
    Entry::Line,
    Entry::Command(&ABOUT),
];

/// What the Help menu has open.
#[derive(Debug, Clone)]
pub struct Help {
    /// The Help window's topic, while the window is open.
    pub page: Option<usize>,
    /// Whether the About box is open.
    pub about: bool,
    /// Opens a file or folder in the system's program for it, and waits until that is done or
    /// fails.
    pub open_file: fn(&Path) -> Result<(), String>,
    /// The frames for which the Help window still comes to the top, over the window it is about.
    raise: u8,
}

impl Default for Help {
    fn default() -> Help {
        Help { page: None, about: false, open_file: open_in_system, raise: 0 }
    }
}

/// Open the Help window on its first topic; one that is open already stays on its own.
fn open_help(app: &mut App) {
    app.help.page.get_or_insert(0);
}

/// Open the Help window on the topic with this title.
pub(super) fn open_topic(app: &mut App, title: &str) {
    app.help.page = page::topic_named(title).or(Some(0));
    // A click on the window's Help button brings that window up too: once more after it.
    app.help.raise = 2;
}

/// Help's key in a window: open the Help window on its topic.
pub(super) fn key_in_window(app: &mut App, ctx: &egui::Context, title: &str) {
    if HELP.pressed(ctx) {
        open_topic(app, title);
        ctx.request_repaint();
    }
}

/// Help's key in the box that is open over the app.
pub(super) fn key_in_box(app: &mut App, ctx: &egui::Context, dialog: &Dialog) {
    key_in_window(app, ctx, topics::of(dialog));
}

/// While the About box is open, the rest of the app gets no keys: use them up, but for the Escape
/// that closes it. Help's key closes it too, and opens the Help window on it.
pub(super) fn hold_keys(app: &mut App, ctx: &egui::Context) {
    if app.help.about && HELP.pressed(ctx) {
        app.help.about = false;
        open_topic(app, "About box");
        ctx.request_repaint();
    }
    if !app.help.about {
        return;
    }
    ctx.input_mut(|input| {
        input.events.retain(|event| match event {
            Event::Key { key, .. } => *key == Key::Escape,
            Event::Copy | Event::Cut | Event::Paste(_) | Event::PasteImage(_) => false,
            Event::Text(_) => false,
            _ => true,
        });
    });
}

/// Show what the Help menu has open, over the app.
pub(super) fn show(app: &mut App, ctx: &egui::Context) {
    let over_box = app.save.is_asking() || app.customize.is_asking();
    let help = &mut app.help;
    let raise = help.raise > 0;
    if raise {
        help.raise -= 1;
        ctx.request_repaint();
    }
    page::show(&mut help.page, &app.editor.extras, ctx, over_box, raise);
    if help.about && boxed(ctx, "about", about) {
        help.about = false;
    }
}

/// A box in the middle of the window, over everything. Returns whether it was closed: by a click
/// anywhere, as the original's About, or by Escape.
fn boxed(ctx: &egui::Context, name: &str, contents: impl FnOnce(&mut Ui)) -> bool {
    let frame = Frame::new()
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0, Color32::from_gray(120)))
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(Margin::same(24));
    let id = Id::unique(name);
    let shown = Modal::new(id).frame(frame).show(ctx, |ui| {
        ui.set_width(340.0);
        // A click on the words closes the box too, rather than selecting them.
        ui.style_mut().interaction.selectable_labels = false;
        ui.vertical_centered(contents);
        ui.interact(ui.min_rect().expand(24.0), id.with("face"), Sense::click()).clicked()
    });
    shown.inner || shown.should_close()
}

/// What the About box says.
fn about(ui: &mut Ui) {
    let line = |ui: &mut Ui, text: &str, size: f32, grey: u8| {
        let font = FontId::proportional(size);
        ui.label(RichText::new(text).font(font).color(Color32::from_gray(grey)));
    };
    line(ui, crate::NAME, 34.0, 20);
    line(ui, &format!("Version {}", crate::VERSION), 14.0, 60);
    ui.add_space(14.0);
    line(ui, "A remake of Scrapbook MAX! 2, the digital scrapbooking app.", 13.0, 30);
    ui.add_space(8.0);
    line(
        ui,
        "openscrap is not made or endorsed by the makers of Scrapbook MAX!. That name and the \
         original's papers, embellishments and other content belong to their owners. openscrap \
         has content of its own and needs no copy of the original.",
        12.0,
        95,
    );
}

/// Open a file in the system's program for it.
fn open_in_system(file: &Path) -> Result<(), String> {
    let (program, first): (&str, &[&str]) = if cfg!(target_os = "windows") {
        ("rundll32", &["url.dll,FileProtocolHandler"])
    } else if cfg!(target_os = "macos") {
        ("open", &[])
    } else {
        ("xdg-open", &[])
    };
    let done = std::process::Command::new(program)
        .args(first)
        .arg(file)
        .stdin(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("{program}: {e}"))?;
    if done.success() { Ok(()) } else { Err(format!("{program} failed ({done})")) }
}
