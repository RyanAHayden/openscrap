//! Save, Save As, and the question New, Open and Exit ask first when something is not saved.
//!
//! What the original does, and where this differs, is in `research/saving.md`.

use std::path::{Path, PathBuf};

use egui::{
    Align, Align2, Button, CornerRadius, Event, FontId, Frame, Id, Key, LayerId, Layout, Margin,
    Modal, Modifiers, Order, RichText, Sense, Stroke, TextEdit, Ui, ViewportCommand, vec2,
};

use super::adjust_to_fit::{self, AdjustToFit};
use super::colours::first_screens;
use super::drop::{self, Dropped};
use super::eraser;
use super::image_effects::{self, MenuEffect};
use super::new_scrapbook::{self, Themes};
use super::open::{self, Chooser};
use super::page_dialogs::{self, PageDialog};
use super::picture_picker::{self, Picker};
use super::picture_properties::{self, Properties};
use super::remove_background::{self, Removing};
use super::{
    App, autosave, help, preferences, publish_images, red_eye, text_properties, thumbnails, welcome,
};
use crate::editor::Editor;

mod files;
mod opening;
pub(crate) use files::replace_file;
pub(super) use files::{Trash, create, save_backup, save_copy};

/// The name of a scrapbook that was never saved, as the original's New offers it.
pub(super) const FIRST_NAME: &str = "My Scrapbook";

/// What a scrapbook's name cannot hold: it names a folder and a file, on Windows too.
const NOT_IN_NAMES: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// What goes on once the scrapbook is saved, or need not be.
#[derive(Debug, Clone, PartialEq)]
pub enum Next {
    /// Show the themes, to start a new scrapbook.
    New,
    /// Open this project file.
    Open(PathBuf),
    /// Close the app.
    Exit,
}

/// The box that is open over the app.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Dialog {
    /// "Save changes to <name>.sbm?"
    Changes,
    /// The new scrapbook's name, for Save As.
    Name(String),
    /// Whether to replace the scrapbook that has this name.
    Overwrite(String),
    /// The scrapbooks, to open one.
    Open(Chooser),
    /// A scrapbook is being opened.
    Opening(opening::Opening),
    /// Whether to delete the scrapbook picked there.
    Delete(Chooser),
    /// What to do first, when the app starts.
    Welcome,
    /// Whether to close the app, asked when the welcome screen is closed.
    Quit,
    /// The themes, to make a new scrapbook from one.
    New(Themes),
    /// Whether that new scrapbook may replace the one that has its name.
    Replace(Themes),
    /// Whether to delete the theme picked there.
    DeleteTheme(Themes),
    /// One of the boxes of Export Template and Import Template.
    Template(super::templates::TemplateDialog),
    /// One of the Page menu's boxes.
    Page(PageDialog),
    /// Which picture to put on the page.
    Pictures(Picker),
    /// The properties of a picture on the page, or of a new one.
    Properties(Box<Properties>),
    /// The properties of a text on the page, or of a new one.
    Text(Box<text_properties::Properties>),
    /// Which part of a photo an empty photo frame gets.
    AdjustToFit(Box<AdjustToFit>),
    /// Effects > Advanced.
    ImageEffects(Box<image_effects::Window>),
    /// Effects > Red Eye Removal.
    RedEye(Box<red_eye::Window>),
    /// Effects > Eraser.
    Eraser(Box<eraser::Window>),
    /// An effect picked in the Effects menu is being worked out.
    Effect(MenuEffect),
    /// Effects > Remove Background is at work, or says why it changed nothing.
    RemoveBackground(Removing),
    /// What to make of a picture file dropped on the page.
    Dropped(Dropped),
    /// Edit > Preferences.
    Preferences(Box<preferences::Window>),
    /// One of the boxes of Save As Image, Publish To and Save As PNG.
    Publish(publish_images::PublishDialog),
    /// Something to know. Then the box it came from is back.
    Notice(String, Option<Box<Dialog>>),
}

/// Where scrapbooks are saved, and what is asked about saving.
#[derive(Debug, Clone)]
pub struct Save {
    /// The folder Save As makes each scrapbook's own folder in; `None` when the user has no home.
    pub folder: Option<PathBuf>,
    dialog: Option<Dialog>,
    /// Whether the box was not shown yet: the key that opened it is not meant for it.
    fresh: bool,
    /// What waits for the save.
    next: Option<Next>,
    /// The scrapbook that was being opened when the window was asked to close: it goes on if the
    /// window stays.
    opening: Option<opening::Opening>,
    /// The app is to close, and nothing more is asked.
    closing: bool,
    /// The window is not told yet.
    tell_window: bool,
    /// The welcome screen comes back when the window opened from it is cancelled.
    pub(super) welcomed: bool,
}

impl Default for Save {
    fn default() -> Save {
        Save {
            folder: scrapbooks_folder(),
            dialog: None,
            fresh: false,
            next: None,
            opening: None,
            closing: false,
            tell_window: false,
            welcomed: false,
        }
    }
}

impl Save {
    /// Put right what a Save As that was cut off left in the scrapbooks folder.
    pub fn restore(&self) {
        if let Some(folder) = &self.folder {
            files::restore_moved_aside(folder);
        }
    }

    pub(super) fn show(&mut self, dialog: Dialog) {
        self.dialog = Some(dialog);
        self.fresh = true;
    }

    /// Whether a box is open.
    pub(super) fn is_asking(&self) -> bool {
        self.dialog.is_some()
    }

    /// Keep the box that is open, as it is now.
    pub(super) fn keep(&mut self, dialog: Dialog) {
        self.dialog = Some(dialog);
    }

    /// Whether a box is open over the app.
    pub(super) fn is_open(&self) -> bool {
        self.dialog.is_some()
    }

    /// Whether dropped pictures are being added with no question.
    pub(super) fn is_adding_dropped(&self) -> bool {
        matches!(&self.dialog, Some(Dialog::Dropped(dropped)) if dropped.is_unasked())
    }

    pub(super) fn close(&mut self) {
        self.dialog = None;
    }

    /// Close the window that is open with nothing done: the welcome screen is back if it came
    /// from there.
    pub(super) fn leave(&mut self) {
        self.close();
        if self.welcomed {
            self.show(Dialog::Welcome);
        }
    }

    /// Say this, then show `back` again.
    pub(super) fn notice(&mut self, text: &str, back: Option<Dialog>) {
        self.show(Dialog::Notice(text.to_string(), back.map(Box::new)));
    }
}

/// The user's scrapbooks folder: `openscrap/Projects` in their documents.
fn scrapbooks_folder() -> Option<PathBuf> {
    Some(user_documents()?.join(crate::NAME).join("Projects"))
}

/// The user's documents folder; `None` when they have no home.
pub(crate) fn user_documents() -> Option<PathBuf> {
    let (home, dirs) = home_and_dirs();
    documents_or_home(windows_documents(), home.as_deref(), &dirs)
}

/// The user's pictures folder; `None` when they have no home.
pub(super) fn user_pictures() -> Option<PathBuf> {
    let (home, dirs) = home_and_dirs();
    let home = home?;
    Some(named_folder(&home, &dirs, "PICTURES").unwrap_or_else(|| home.join("Pictures")))
}

/// The user's home, and the text of the desktop's `user-dirs.dirs`: empty when there is none.
fn home_and_dirs() -> (Option<PathBuf>, String) {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = set("HOME").or_else(|| set("USERPROFILE"));
    let config = set("XDG_CONFIG_HOME").or_else(|| Some(home.as_ref()?.join(".config")));
    let dirs =
        config.and_then(|config| std::fs::read_to_string(config.join("user-dirs.dirs")).ok());
    (home, dirs.unwrap_or_default())
}

/// Where Windows says the documents are: the person, or OneDrive, may have moved them out of the
/// home folder.
#[cfg(windows)]
fn windows_documents() -> Option<PathBuf> {
    dirs::document_dir()
}

/// Only Windows is asked.
#[cfg(not(windows))]
fn windows_documents() -> Option<PathBuf> {
    None
}

/// The documents folder the system told, or else the one in this home (see [`documents_folder`]).
pub fn documents_or_home(
    told: Option<PathBuf>,
    home: Option<&Path>,
    user_dirs: &str,
) -> Option<PathBuf> {
    told.or_else(|| Some(documents_folder(home?, user_dirs)))
}

/// The documents folder in this home. `user_dirs` is the text of the desktop's `user-dirs.dirs`,
/// which can name another one.
pub fn documents_folder(home: &Path, user_dirs: &str) -> PathBuf {
    named_folder(home, user_dirs, "DOCUMENTS").unwrap_or_else(|| home.join("Documents"))
}

/// The folder that `user-dirs.dirs` names for this key.
fn named_folder(home: &Path, user_dirs: &str, key: &str) -> Option<PathBuf> {
    let key = format!("XDG_{key}_DIR=");
    user_dirs.lines().find_map(|line| {
        let value = line.trim().strip_prefix(&key)?.trim_matches('"');
        match value.strip_prefix("$HOME") {
            Some(rest) => Some(home.join(rest.trim_start_matches('/'))),
            None => Some(PathBuf::from(value)).filter(|path| path.is_absolute()),
        }
    })
}

/// The open scrapbook's name; `None` when it was never saved.
pub(super) fn name(editor: &Editor) -> Option<String> {
    editor.file()?.file_stem().map(|name| name.to_string_lossy().into_owned())
}

/// Save the scrapbook to its project file. One that has none yet is asked a name.
pub fn save(app: &mut App) {
    app.editor.finish_pastings();
    app.editor.end_drag();
    let file = app.editor.file().map(Path::to_path_buf);
    // An auto-save goes away in time: a scrapbook opened from one is saved elsewhere.
    let Some(file) = file.filter(|file| !app.autosave.holds(file)) else { return save_as(app) };
    match files::save(&app.editor, &file) {
        Ok(()) => saved(app, &file),
        Err(why) => failed(app, &why, None),
    }
}

/// Ask for the name to save the scrapbook under.
pub fn save_as(app: &mut App) {
    app.editor.finish_pastings();
    app.editor.end_drag();
    let name = name(&app.editor);
    let backup = app.editor.file().is_some_and(|file| app.autosave.holds(file));
    let offered = match name {
        // The scrapbook it was made of.
        Some(name) if backup => autosave::scrapbook_name(&name).unwrap_or(&name).to_string(),
        Some(name) => format!("Copy of {name}"),
        None => FIRST_NAME.to_string(),
    };
    app.save.show(Dialog::Name(offered));
}

/// Go on with this, once the person said what to do with unsaved changes, if there are any.
pub fn ask(app: &mut App, next: Next) {
    app.editor.finish_pastings();
    app.editor.end_drag();
    if app.editor.changed() {
        app.save.next = Some(next);
        app.save.show(Dialog::Changes);
    } else {
        go(app, next);
    }
}

fn go(app: &mut App, next: Next) {
    match next {
        Next::New => new_scrapbook::show_themes(app),
        Next::Open(file) => opening::start(app, file),
        Next::Exit => {
            app.save.closing = true;
            app.save.tell_window = true;
        }
    }
}

/// The scrapbook is in this file now: go on with what waited for it.
fn saved(app: &mut App, file: &Path) {
    app.editor.saved_to(file);
    app.recent.add(file);
    // The scrapbook is saved, with or without its picture.
    if let Err(why) = thumbnails::write(&mut app.editor, file) {
        eprintln!("the scrapbook's thumbnail could not be saved: {why}");
    }
    if let Some(next) = app.save.next.take() {
        go(app, next);
    }
}

/// Say why the save failed. What waited for it does not go on, unless `back` tries again.
fn failed(app: &mut App, why: &str, back: Option<Dialog>) {
    if back.is_none() {
        app.save.next = None;
    }
    let text = format!("The scrapbook could not be saved.\n{why}");
    app.save.show(Dialog::Notice(text, back.map(Box::new)));
}

/// What is wrong with this as a scrapbook's name, if anything.
pub(super) fn wrong_name(name: &str) -> Option<&'static str> {
    if name.trim_matches('.').is_empty() {
        Some("You must enter a scrapbook name.")
    } else if name.contains(NOT_IN_NAMES) || name.contains(char::is_control) {
        Some("Scrapbook names cannot contain the following characters: \\ / : * ? \" < > |")
    } else {
        None
    }
}

/// Save As was given this name. `overwrite`: a scrapbook that has it may be replaced.
fn save_named(app: &mut App, text: String, overwrite: bool) {
    app.editor.finish_pastings();
    let name = text.trim();
    let back = Dialog::Name(text.clone());
    if let Some(wrong) = wrong_name(name) {
        return app.save.show(Dialog::Notice(wrong.to_string(), Some(Box::new(back))));
    }
    let Some(folder) = app.save.folder.as_ref().map(|folder| folder.join(name)) else {
        return failed(app, "There is no documents folder to save it in.", None);
    };
    if folder.exists() {
        if holds_open_project(&app.editor, &folder) {
            let same = "That is already the name and save location of the scrapbook. You cannot \
                        save it as itself.";
            return app.save.show(Dialog::Notice(same.to_string(), Some(Box::new(back))));
        }
        if !overwrite {
            return app.save.show(Dialog::Overwrite(text));
        }
    }
    match files::save_copy(&app.editor, &folder, app.open.trash) {
        Ok(file) => saved(app, &file),
        Err(why) => failed(app, &why, Some(back)),
    }
}

/// Whether the open project is in this folder, so replacing the folder would delete it.
fn holds_open_project(editor: &Editor, folder: &Path) -> bool {
    let real = |path: &Path| path.canonicalize().ok();
    let open = editor.folder().and_then(real);
    open.zip(real(folder)).is_some_and(|(open, folder)| open.starts_with(folder))
}

/// The window is asked to close: keep it open while there is something to ask first.
pub(super) fn watch_close(app: &mut App, ctx: &egui::Context) {
    if app.save.closing || !ctx.input(|input| input.viewport().close_requested()) {
        return;
    }
    if publish_images::is_working(app) {
        // Its box stays, with the way to stop it: closing now would cut the pictures off.
        ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        return;
    }
    app.editor.end_drag();
    if app.editor.changed() {
        ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        if let Some(Dialog::Opening(opening)) = &app.save.dialog {
            app.save.opening = Some(opening.clone());
        }
        ask(app, Next::Exit);
    }
}

/// While a box is open, the rest of the app gets no keys: they are kept for the box.
pub(super) fn hold_keys(app: &App, ctx: &egui::Context) -> Vec<Event> {
    if app.save.dialog.is_none() {
        return Vec::new();
    }
    ctx.input_mut(|input| {
        let (keys, others) = std::mem::take(&mut input.events).into_iter().partition(|event| {
            matches!(
                event,
                Event::Key { .. }
                    | Event::Text(_)
                    | Event::Ime(_)
                    | Event::Copy
                    | Event::Cut
                    | Event::Paste(_)
                    | Event::PasteImage(_)
            )
        });
        input.events = others;
        keys
    })
}

/// Show the box that is open, over the app, and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut held: Vec<Event>) {
    // A key held down answers one box, not the next one too.
    held.retain(|event| {
        let answers = [Key::Enter, Key::Space, Key::Escape];
        !matches!(event, Event::Key { key, repeat: true, .. } if answers.contains(key))
    });
    ctx.input_mut(|input| input.events.extend(held));
    if let Some(dialog) = app.save.dialog.clone() {
        help::key_in_box(app, ctx, &dialog);
        let fresh = std::mem::take(&mut app.save.fresh);
        let answer = match dialog {
            Dialog::Changes => {
                let name = name(&app.editor).unwrap_or(FIRST_NAME.to_string());
                let text = format!("Save changes to {name}.sbm?");
                message(ctx, crate::NAME, Sign::Question, &text, &["Yes", "No", "Cancel"], fresh)
                    .map(|picked| (dialog, picked))
            }
            Dialog::Overwrite(ref name) => {
                let text = format!(
                    "A scrapbook called \"{}\" already exists. Saving this scrapbook with the \
                     same name will delete the existing scrapbook.\n\nDo you want to overwrite \
                     the existing scrapbook?",
                    name.trim()
                );
                message(ctx, "Confirm Overwrite", Sign::Question, &text, &["Yes", "No"], fresh)
                    .map(|picked| (dialog, picked))
            }
            Dialog::Open(chooser) => {
                open::show(app, ctx, chooser, fresh);
                None
            }
            Dialog::Opening(opening) => {
                opening::show(app, ctx, opening, fresh);
                None
            }
            Dialog::Delete(ref chooser) => {
                open::behind(ctx, chooser);
                let text = chooser.delete_question();
                let buttons = ["OK", "Cancel"];
                message(ctx, "Confirm Delete", Sign::Question, &text, &buttons, fresh)
                    .map(|picked| (dialog, picked))
            }
            Dialog::Welcome => {
                welcome::show(app, ctx, fresh);
                None
            }
            Dialog::Quit => {
                welcome::behind(ctx);
                let text = "Do you really want to close this program?";
                message(ctx, crate::NAME, Sign::Question, text, &["Yes", "No"], fresh)
                    .map(|picked| (dialog, picked))
            }
            Dialog::New(themes) => {
                new_scrapbook::show(app, ctx, themes, fresh);
                None
            }
            Dialog::Replace(ref themes) => {
                new_scrapbook::behind(ctx, themes);
                let text = format!(
                    "A scrapbook called \"{}\" already exists. Creating a new scrapbook with the \
                     same name will delete the existing project.\n\nDo you want to overwrite the \
                     existing scrapbook?",
                    themes.name.trim()
                );
                message(ctx, "Confirm Overwrite", Sign::Question, &text, &["Yes", "No"], fresh)
                    .map(|picked| (dialog, picked))
            }
            Dialog::DeleteTheme(ref themes) => {
                new_scrapbook::behind(ctx, themes);
                let text = themes.delete_question();
                let buttons = ["OK", "Cancel"];
                message(ctx, "Confirm Delete", Sign::Question, &text, &buttons, fresh)
                    .map(|picked| (dialog, picked))
            }
            Dialog::Template(dialog) => {
                super::templates::show(app, ctx, dialog, fresh);
                None
            }
            Dialog::Page(page) => {
                page_dialogs::show(app, ctx, page, fresh);
                None
            }
            Dialog::Pictures(picker) => {
                picture_picker::show(app, ctx, picker, fresh);
                None
            }
            Dialog::Properties(properties) => {
                picture_properties::show(app, ctx, properties, fresh);
                None
            }
            Dialog::Text(properties) => {
                text_properties::show(app, ctx, properties, fresh);
                None
            }
            Dialog::AdjustToFit(fit) => {
                adjust_to_fit::show(app, ctx, fit, fresh);
                None
            }
            Dialog::ImageEffects(window) => {
                image_effects::show(app, ctx, window, fresh);
                None
            }
            Dialog::RedEye(window) => {
                red_eye::show(app, ctx, window, fresh);
                None
            }
            Dialog::Eraser(window) => {
                eraser::show(app, ctx, window, fresh);
                None
            }
            Dialog::Effect(effect) => {
                image_effects::show_working(app, ctx, effect, fresh);
                None
            }
            Dialog::RemoveBackground(removing) => {
                remove_background::show(app, ctx, removing, fresh);
                None
            }
            Dialog::Dropped(dropped) => {
                drop::show(app, ctx, dropped, fresh);
                None
            }
            Dialog::Preferences(window) => {
                preferences::show(app, ctx, window, fresh);
                None
            }
            Dialog::Publish(dialog) => {
                publish_images::show(app, ctx, dialog, fresh);
                None
            }
            Dialog::Notice(ref text, ref back) => {
                match back.as_deref() {
                    Some(Dialog::Open(chooser)) => open::behind(ctx, chooser),
                    Some(Dialog::New(themes)) => new_scrapbook::behind(ctx, themes),
                    Some(Dialog::Welcome) => welcome::behind(ctx),
                    Some(Dialog::Page(page)) => page_dialogs::behind(app, ctx, page),
                    Some(Dialog::Pictures(picker)) => picture_picker::behind(app, ctx, picker),
                    Some(Dialog::Properties(properties)) => {
                        picture_properties::behind(app, ctx, properties);
                    }
                    Some(Dialog::Text(properties)) => {
                        text_properties::behind(app, ctx, properties);
                    }
                    Some(Dialog::AdjustToFit(fit)) => adjust_to_fit::behind(app, ctx, fit),
                    Some(Dialog::ImageEffects(window)) => image_effects::behind(ctx, window),
                    Some(Dialog::RedEye(window)) => red_eye::behind(ctx, window),
                    Some(Dialog::Eraser(window)) => eraser::behind(ctx, window),
                    Some(Dialog::Preferences(window)) => preferences::behind(ctx, window),
                    Some(Dialog::Publish(dialog)) => publish_images::behind(app, ctx, dialog),
                    _ => {}
                }
                message(ctx, "Notice", Sign::Warning, text, &["OK"], fresh)
                    .map(|picked| (dialog, picked))
            }
            Dialog::Name(mut text) => {
                let picked =
                    line(ctx, "Save Scrapbook As", "New scrapbook name:", &mut text, fresh);
                app.save.dialog = Some(Dialog::Name(text.clone()));
                picked.map(|picked| (Dialog::Name(text), picked))
            }
        };
        if let Some((dialog, picked)) = answer {
            app.save.dialog = None;
            answered(app, dialog, picked);
            ctx.request_repaint();
        }
    }
    if app.save.dialog.is_none()
        && !app.save.closing
        && let Some(opening) = app.save.opening.take()
    {
        app.save.show(Dialog::Opening(opening));
    }
    if app.save.fresh && matches!(app.save.dialog, Some(Dialog::Opening(_))) {
        // Its box is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
    if std::mem::take(&mut app.save.tell_window) {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

/// Do what the box was answered: `picked` is the button's place from the left.
fn answered(app: &mut App, dialog: Dialog, picked: usize) {
    match (dialog, picked) {
        (Dialog::Changes, 0) => save(app),
        (Dialog::Changes, 1) => {
            if let Some(next) = app.save.next.take() {
                go(app, next);
            }
        }
        (Dialog::Name(text), 0) => save_named(app, text, false),
        (Dialog::Changes | Dialog::Name(_), _) => app.save.next = None,
        (Dialog::Overwrite(text), 0) => save_named(app, text, true),
        (Dialog::Overwrite(text), _) => app.save.show(Dialog::Name(text)),
        (Dialog::Delete(chooser), 0) => open::delete(app, chooser),
        (Dialog::Delete(chooser), _) => app.save.show(Dialog::Open(chooser)),
        (Dialog::Open(_) | Dialog::New(_) | Dialog::Page(_) | Dialog::Welcome, _) => {}
        (Dialog::Pictures(_) | Dialog::Properties(_) | Dialog::AdjustToFit(_), _) => {}
        (Dialog::Text(_) | Dialog::ImageEffects(_) | Dialog::Effect(_), _) => {}
        (Dialog::RedEye(_) | Dialog::Eraser(_) | Dialog::RemoveBackground(_), _) => {}
        (Dialog::Dropped(_) | Dialog::Preferences(_) | Dialog::Opening(_), _) => {}
        (Dialog::Quit, 0) => go(app, Next::Exit),
        (Dialog::Quit, _) => app.save.show(Dialog::Welcome),
        (Dialog::Replace(themes), 0) => new_scrapbook::create(app, themes, true),
        (Dialog::Replace(themes), _) => app.save.show(Dialog::New(themes)),
        (Dialog::DeleteTheme(themes), 0) => new_scrapbook::delete_theme(app, themes),
        (Dialog::DeleteTheme(themes), _) => app.save.show(Dialog::New(themes)),
        (Dialog::Template(_) | Dialog::Publish(_), _) => {}
        (Dialog::Notice(_, back), _) => {
            if let Some(back) = back {
                app.save.show(*back);
            }
        }
    }
}

/// The picture beside a message.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Sign {
    Question,
    Warning,
    Information,
}

/// A box in the middle of the window with a title bar, over everything.
pub(super) fn boxed<T>(ctx: &egui::Context, title: &str, contents: impl FnOnce(&mut Ui) -> T) -> T {
    let colours = first_screens::of(ctx);
    let frame = Frame::new()
        .fill(colours.face)
        .stroke(Stroke::new(1.0, colours.window_edge))
        .corner_radius(CornerRadius::ZERO);
    let shown = Modal::new(Id::unique(title)).frame(frame).show(ctx, |ui| {
        ui.set_width(350.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        // Buttons and the field have an edge, as in the original.
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, colours.field_edge);
        let (bar, _) = ui.allocate_exact_size(vec2(350.0, 26.0), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, colours.title_bar);
        let font = FontId::proportional(13.0);
        let at = bar.left_center() + vec2(8.0, 0.0);
        ui.painter().text(at, Align2::LEFT_CENTER, title, font, colours.title);
        Frame::new().inner_margin(Margin::same(14)).show(ui, contents).inner
    });
    shown.inner
}

/// A message with these buttons. Returns the one picked: the first by Enter, the last by Escape,
/// Yes and No by their first letter.
pub(super) fn message(
    ctx: &egui::Context,
    title: &str,
    sign: Sign,
    text: &str,
    buttons: &[&str],
    fresh: bool,
) -> Option<usize> {
    // The window it is about may have been clicked since this box was last open, and would come
    // over it.
    let layer = LayerId::new(Order::Foreground, Id::unique(title));
    let top = ctx.memory(|memory| memory.top_modal_layer());
    if let Some(top) = top.filter(|top| *top != layer) {
        ctx.set_sublayer(top, layer);
        let place = |one| ctx.memory(|memory| memory.layer_ids().position(|layer| layer == one));
        if !fresh && place(layer) < place(top) {
            ctx.request_repaint();
        }
    }
    boxed(ctx, title, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
            let colours = first_screens::of(ui.ctx());
            let (mark, fill) = match sign {
                Sign::Question => ("?", colours.sign),
                Sign::Warning => ("!", colours.warning),
                Sign::Information => ("i", colours.sign),
            };
            ui.painter().circle_filled(rect.center(), 15.0, fill);
            let font = FontId::proportional(20.0);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, mark, font, colours.mark);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new(text).size(13.0).color(colours.words));
            });
        });
        let picked = button_row(ui, buttons, fresh);
        if fresh {
            return picked;
        }
        let letter = |key, name| {
            let at = buttons.iter().position(|button| *button == name);
            at.filter(|_| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key)))
        };
        let escape = || {
            let pressed = ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
            pressed.then_some(buttons.len() - 1)
        };
        let enter = || ui.input(|input| input.key_pressed(Key::Enter)).then_some(0);
        picked
            .or_else(|| letter(Key::Y, "Yes"))
            .or_else(|| letter(Key::N, "No"))
            .or_else(escape)
            .or_else(enter)
    })
}

/// A box that asks for one line of text, all of it selected at first. Returns 0 for OK or Enter, 1
/// for Cancel or Escape.
pub(super) fn line(
    ctx: &egui::Context,
    title: &str,
    label: &str,
    text: &mut String,
    fresh: bool,
) -> Option<usize> {
    // Before the field sees it: Escape would only leave the field.
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let enter = !fresh && ctx.input(|input| input.key_pressed(Key::Enter));
    let picked = boxed(ctx, title, |ui| {
        let ink = first_screens::of(ui.ctx()).words;
        let label = ui.label(RichText::new(label).size(13.0).color(ink));
        ui.add_space(4.0);
        let mut field = TextEdit::singleline(text).desired_width(f32::INFINITY).show(ui);
        if fresh {
            let all = egui::text::CCursorRange::select_all(&field.galley);
            field.state.cursor.set_char_range(Some(all));
            field.state.store(ui.ctx(), field.response.id);
            field.response.request_focus();
        }
        let _ = field.response.response.clone().labelled_by(label.id);
        button_row(ui, &["OK", "Cancel"], false)
    });
    // Enter on a focused Cancel picks that.
    picked.or(escape.then_some(1)).or(enter.then_some(0))
}

/// Buttons in the middle of a box, under what is above. Returns the one clicked. The first takes
/// the focus when the box is new and has no text field.
pub(super) fn button_row(ui: &mut Ui, buttons: &[&str], fresh: bool) -> Option<usize> {
    ui.add_space(14.0);
    let (width, gap) = (76.0, 12.0);
    let row = width * buttons.len() as f32 + gap * (buttons.len() - 1) as f32;
    let mut picked = None;
    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space((ui.available_width() - row) / 2.0 - gap / 2.0);
        for (at, name) in buttons.iter().enumerate() {
            let button = ui.add(Button::new(*name).min_size(vec2(width, 26.0)));
            if button.clicked() {
                picked = Some(at);
            }
            if at == 0 && fresh {
                button.request_focus();
            }
        }
    });
    picked
}
