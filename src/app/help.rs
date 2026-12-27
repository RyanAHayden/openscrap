//! The Help menu: its commands and what they do.
//!
//! Where the original's items name the original itself (its help, its About box), ours name
//! openscrap. The User's Guide keeps its name: it is the original's own book, opened from the
//! user's own install. The original's items for buying and updating it (Ordering Information, Buy
//! Online, Check for Update) are left out: openscrap is not sold, and they are about the original.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use egui::{
    Color32, CornerRadius, Event, FontId, Frame, Id, Key, Margin, Modal, Modifiers, RichText,
    Sense, Stroke, Ui,
};

use super::commands::{Command, Entry};
use super::{App, icons};

mod page;

pub static HELP: Command = Command::new("openscrap Help", "Open the Help file")
    .key(Modifiers::NONE, Key::F1)
    .icon(icons::help)
    .on_app(open_help, |_| true);
pub static USERS_GUIDE: Command =
    Command::new("Scrapbook MAX! User's Guide", "Open the User's Guide")
        .icon(icons::users_guide)
        .on_app(|app| app.help.guide_asked = true, |app| app.help.users_guide.is_some());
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
    Entry::Command(&USERS_GUIDE),
    Entry::Line,
    Entry::Command(&HOME_PAGE),
    Entry::Command(&COMMUNITY),
    Entry::Line,
    Entry::Command(&ABOUT),
];

/// The User's Guide in the original's install folder.
const GUIDE: [&str; 2] = ["Docs", "User Guide.pdf"];

/// What the Help menu has open, and what it needs to open the User's Guide.
#[derive(Debug, Clone)]
pub struct Help {
    /// The Help window's topic, while the window is open.
    pub page: Option<usize>,
    /// Whether the About box is open.
    pub about: bool,
    /// The User's Guide of the user's own install, when it is there.
    pub users_guide: Option<PathBuf>,
    /// Opens a file in the system's program for it, and waits until that is done or fails.
    pub open_file: fn(&Path) -> Result<(), String>,
    /// The User's Guide was asked for, and is opened by the next [`show`].
    guide_asked: bool,
    /// Why the User's Guide did not open, until the message about it is closed.
    problem: Arc<Mutex<Option<String>>>,
}

impl Default for Help {
    fn default() -> Help {
        Help {
            page: None,
            about: false,
            users_guide: None,
            open_file: open_in_system,
            guide_asked: false,
            problem: Arc::default(),
        }
    }
}

impl Help {
    /// Use the User's Guide in this install of the original, if it has one.
    pub fn find_users_guide(&mut self, install: &Path) {
        let guide = GUIDE.iter().fold(install.to_path_buf(), |path, part| path.join(part));
        self.users_guide = guide.is_file().then_some(guide);
    }

    fn problem(&self) -> Option<String> {
        self.problem.lock().unwrap().clone()
    }
}

/// Open the Help window on its first topic; one that is open already stays on its own.
fn open_help(app: &mut App) {
    app.help.page.get_or_insert(0);
}

/// Open the Help window on the topic with this title.
pub(super) fn open_topic(app: &mut App, title: &str) {
    app.help.page = page::topic_named(title).or(Some(0));
}

/// While the About box or a message is open, the rest of the app gets no keys: use them up, but
/// for the Escape that closes it.
pub(super) fn hold_keys(app: &App, ctx: &egui::Context) {
    if !app.help.about && app.help.problem().is_none() {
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
    let help = &mut app.help;
    if std::mem::take(&mut help.guide_asked)
        && let Some(guide) = help.users_guide.clone()
    {
        let (open_file, problem, ctx) = (help.open_file, help.problem.clone(), ctx.clone());
        // Some systems' openers run until the guide is closed: the app does not wait for them.
        std::thread::spawn(move || {
            if let Err(why) = open_file(&guide) {
                let text = format!("Cannot open {}: {why}", guide.display());
                *problem.lock().unwrap() = Some(text);
                ctx.request_repaint();
            }
        });
    }
    page::show(&mut help.page, ctx, app.save.is_asking());
    if help.about && boxed(ctx, "about", about) {
        help.about = false;
    }
    if let Some(text) = help.problem()
        && boxed(ctx, "help problem", |ui| {
            ui.label(RichText::new(text).font(FontId::proportional(13.0)));
        })
    {
        *help.problem.lock().unwrap() = None;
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
         reads them from your own copy.",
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
