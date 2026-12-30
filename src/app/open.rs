//! File > Open: the "Select A Scrapbook" window, with every scrapbook in the scrapbooks folders.
//!
//! What the original does, and where this differs, is in `research/opening.md`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align, Align2, Color32, ColorImage, CornerRadius, FontId, Key, Layout, Modifiers, Popup, Rect,
    RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui,
    WidgetInfo, pos2, vec2,
};

use super::artwork::{self, Lean};
use super::colours::first_screens;
use super::save::{self, Dialog, Next};
use super::{App, menus, refusal, thumbnails};
use crate::editor::Editor;

/// Where deleted scrapbooks go, by the name this system gives it.
pub(super) const BIN: &str = if cfg!(windows) { "Recycle Bin" } else { "Trash" };

/// The folder the original keeps its scrapbooks in, in the user's documents.
const ORIGINAL: [&str; 2] = ["Scrapbook MAX! 2.0", "Projects"];

/// A thumbnail's place in the list: how far apart they are, and the room round the picture.
pub(super) const ACROSS: f32 = 169.0;
const DOWN: f32 = 179.0;
const PICTURE: f32 = thumbnails::SIDE as f32;

/// A scrapbook in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scrapbook {
    /// Its project file's name, without `.sbm`.
    pub name: String,
    /// Its project file.
    pub file: PathBuf,
}

/// What Open works with, apart from the window itself.
#[derive(Debug, Clone)]
pub struct Open {
    /// The original's own scrapbooks folders. Its scrapbooks are listed with openscrap's.
    pub originals: Vec<PathBuf>,
    /// Asks for a project file somewhere else, with this file window, starting in this folder.
    pub browse: fn(rfd::AsyncFileDialog, Option<&Path>) -> Browsing,
    /// Puts a file or a folder in the system's trash.
    pub trash: fn(&Path) -> Result<(), trash::Error>,
    /// How long the window waits for a project file before it says that it is being opened: most are
    /// read by then, and the box would only flash by.
    pub at_once: Duration,
    /// The Browse window's answer, while it is open.
    browsing: Option<Browsing>,
}

impl Default for Open {
    fn default() -> Open {
        Open {
            originals: Vec::new(),
            browse: ask_system,
            trash: |path| trash::delete(path),
            at_once: Duration::from_millis(50),
            browsing: None,
        }
    }
}

/// The answer the system's file window will give: the file picked, or `None` for Cancel.
#[derive(Debug, Clone)]
pub struct Browsing(Arc<Mutex<Receiver<Option<PathBuf>>>>);

impl Browsing {
    /// Wait for this picker elsewhere, so that the app stays alive.
    pub(super) fn wait_for(
        picked: impl Future<Output = Option<rfd::FileHandle>> + Send + 'static,
    ) -> Browsing {
        let (tell, answer) = channel();
        std::thread::spawn(move || {
            let file = pollster::block_on(picked).map(|file| file.path().to_path_buf());
            // The person may have closed the window meanwhile.
            let _ = tell.send(file);
        });
        Browsing::new(answer)
    }

    /// An answer that comes from this channel. A sender that is gone is a Cancel.
    pub fn new(answer: Receiver<Option<PathBuf>>) -> Browsing {
        Browsing(Arc::new(Mutex::new(answer)))
    }

    /// The answer, once it is there.
    pub(super) fn answer(&self) -> Option<Option<PathBuf>> {
        let Ok(answer) = self.0.lock() else { return Some(None) };
        match answer.try_recv() {
            Ok(file) => Some(file),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
}

fn ask_system(dialog: rfd::AsyncFileDialog, folder: Option<&Path>) -> Browsing {
    let mut dialog = dialog
        .set_title("Open Scrapbook")
        .add_filter("Scrapbooks (*.sbm)", &["sbm", "SBM"])
        .add_filter("All files (*.*)", &["*"]);
    if let Some(folder) = folder.filter(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    // Made here, as macOS wants it.
    Browsing::wait_for(dialog.pick_file())
}

/// The original's scrapbooks folder in the user's documents, if it exists.
pub fn original_folders(documents: Option<&Path>) -> Vec<PathBuf> {
    documents
        .map(|documents| {
            ORIGINAL.iter().fold(documents.to_path_buf(), |path, part| path.join(part))
        })
        .filter(|folder| folder.is_dir())
        .into_iter()
        .collect()
}

/// A path with its links followed, to tell whether two are the same.
fn real(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or(path.to_path_buf())
}

/// Every scrapbook in these folders and the folders in them, by name.
pub fn scrapbooks(folders: &[PathBuf]) -> Vec<Scrapbook> {
    let mut found: Vec<Scrapbook> = project_files(folders, false)
        .into_iter()
        .map(|file| {
            let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            Scrapbook { name, file }
        })
        .collect();
    found.sort_by_cached_key(|one| (one.name.to_lowercase(), one.file.clone()));
    found
}

/// Every project file in these folders and the folders in them. Unless `everywhere`, a scrapbook's
/// own pictures and hidden folders (a save that was cut off) are passed over.
fn project_files(folders: &[PathBuf], everywhere: bool) -> Vec<PathBuf> {
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    let mut left = folders.to_vec();
    while let Some(folder) = left.pop() {
        // A link can lead back up.
        if !seen.insert(real(&folder)) {
            continue;
        }
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let (path, name) = (entry.path(), entry.file_name());
            let own = ["Resources", "Pages"].iter().any(|own| name.eq_ignore_ascii_case(own));
            let passed = own || name.to_string_lossy().starts_with('.');
            if passed && !everywhere {
                continue;
            }
            if path.is_dir() {
                left.push(path);
            } else if path.extension().is_some_and(|end| end.eq_ignore_ascii_case("sbm")) {
                found.push(path);
            }
        }
    }
    found
}

/// What a scrapbook's folder holds besides its project file.
const OWN: [&str; 3] = ["Resources", "Pages", "thumbnail.dat"];

/// What deleting this scrapbook removes: its folder when that holds nothing else, else what in it is
/// the scrapbook's, and the project file alone when another scrapbook may use the rest. The project
/// file comes last: a delete that stops halfway leaves the scrapbook in the list.
fn what_goes(file: &Path, folders: &[PathBuf]) -> Vec<PathBuf> {
    let only_file = vec![file.to_path_buf()];
    let Some(folder) = file.parent() else { return only_file };
    let inner = real(folder);
    let inside = folders.iter().map(|folder| real(folder)).any(|outer| {
        // The scrapbooks folder itself never goes, nor one that holds it.
        inner != outer && inner.starts_with(outer)
    });
    let holds_a_list = folders.iter().any(|folder| real(folder).starts_with(&inner));
    let alone = project_files(&[folder.to_path_buf()], true) == [file];
    let Ok(entries) = std::fs::read_dir(folder) else { return only_file };
    if !inside || holds_a_list || !alone {
        return only_file;
    }
    let (mut own, others): (Vec<PathBuf>, Vec<PathBuf>) =
        entries.flatten().map(|entry| entry.path()).filter(|path| path != file).partition(|path| {
            let name = path.file_name().unwrap_or_default();
            OWN.iter().any(|own| name.eq_ignore_ascii_case(own))
        });
    if others.is_empty() {
        return vec![folder.to_path_buf()];
    }
    own.push(file.to_path_buf());
    own
}

/// A scrapbook's thumbnail, read when it first comes into view.
#[derive(Clone, PartialEq)]
pub(super) enum Picture {
    NotRead,
    Missing,
    Shown(TextureHandle),
}

impl Picture {
    /// This thumbnail, if there is one, ready to draw. `name` tells it from the others.
    pub(super) fn load(ctx: &egui::Context, name: &str, read: Option<image::RgbaImage>) -> Picture {
        let Some(read) = read else { return Picture::Missing };
        let size = [read.width() as usize, read.height() as usize];
        let read = ColorImage::from_rgba_unmultiplied(size, read.as_raw());
        Picture::Shown(ctx.load_texture(name, read, TextureOptions::LINEAR))
    }
}

/// The window's list, and what is picked in it.
#[derive(Clone, PartialEq)]
pub(super) struct Chooser {
    scrapbooks: Vec<(Scrapbook, Picture)>,
    picked: Option<usize>,
    /// Whether to scroll to the picked one.
    follow: bool,
}

impl std::fmt::Debug for Chooser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.scrapbooks.iter().map(|(one, _)| one.name.as_str()).collect();
        f.debug_struct("Chooser").field("names", &names).field("picked", &self.picked).finish()
    }
}

impl Chooser {
    fn new(folders: &[PathBuf]) -> Chooser {
        let scrapbooks: Vec<_> =
            scrapbooks(folders).into_iter().map(|one| (one, Picture::NotRead)).collect();
        Chooser { picked: (!scrapbooks.is_empty()).then_some(0), scrapbooks, follow: false }
    }

    fn picked(&self) -> Option<&Scrapbook> {
        self.scrapbooks.get(self.picked?).map(|(one, _)| one)
    }

    /// The question Delete asks about the picked one.
    pub(super) fn delete_question(&self) -> String {
        let name = self.picked().map(|one| one.name.as_str()).unwrap_or_default();
        format!("Send project \"{name}\" to the {BIN}?")
    }

    /// Move the pick by this many, if there is one there.
    fn step(&mut self, by: isize) {
        let to = match self.picked {
            Some(at) => at.saturating_add_signed(by),
            None => 0,
        };
        let there =
            to < self.scrapbooks.len() && self.picked.is_none_or(|at| at as isize + by >= 0);
        if there {
            self.picked = Some(to);
            self.follow = true;
        }
    }
}

/// The folders whose scrapbooks are listed: openscrap's own, then the original's unless
/// Preferences leaves them out.
pub(super) fn folders(app: &App) -> Vec<PathBuf> {
    let originals = app.open.originals.iter().filter(|_| app.preferences.content.projects);
    app.save.folder.iter().chain(originals).cloned().collect()
}

/// Show the scrapbooks to open one.
pub fn open(app: &mut App) {
    app.editor.end_drag();
    let chooser = Chooser::new(&folders(app));
    app.open.browsing = None;
    app.save.show(Dialog::Open(chooser));
}

/// What was done in the window.
enum Answer {
    Ok,
    Cancel,
    Browse,
    Delete,
}

/// Show the window and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut chooser: Chooser, fresh: bool) {
    if let Some(answer) = app.open.browsing.as_ref().and_then(Browsing::answer) {
        app.open.browsing = None;
        if let Some(file) = answer {
            app.save.close();
            // What it leads to is drawn next, without waiting for the pointer.
            ctx.request_repaint();
            return save::ask(app, Next::Open(file));
        }
    }
    let browsing = app.open.browsing.is_some();
    if browsing {
        ctx.request_repaint_after(Duration::from_millis(100));
    }
    let answer = window(ctx, &mut chooser, !fresh, browsing);
    match answer {
        None => app.save.keep(Dialog::Open(chooser)),
        Some(Answer::Cancel) => {
            app.open.browsing = None;
            app.save.leave();
        }
        Some(Answer::Ok) => match chooser.picked() {
            Some(one) => {
                let file = one.file.clone();
                app.save.close();
                save::ask(app, Next::Open(file));
            }
            None => notice(app, "Please select a scrapbook.", chooser),
        },
        Some(Answer::Browse) => {
            app.open.browsing =
                Some((app.open.browse)(app.file_window.clone(), app.save.folder.as_deref()));
            app.save.keep(Dialog::Open(chooser));
        }
        Some(Answer::Delete) => app.save.show(Dialog::Delete(chooser)),
    }
}

/// The window as it stands, under a box that is open over it.
pub(super) fn behind(ctx: &egui::Context, chooser: &Chooser) {
    window(ctx, &mut chooser.clone(), false, false);
}

fn notice(app: &mut App, text: &str, back: Chooser) {
    app.save.show(Dialog::Notice(text.to_string(), Some(Box::new(Dialog::Open(back)))));
}

/// Delete the picked scrapbook, and show those that are left.
pub(super) fn delete(app: &mut App, chooser: Chooser) {
    let Some(file) = chooser.picked().map(|one| one.file.clone()) else { return };
    let goes = what_goes(&file, &folders(app));
    if goes.iter().any(|path| is_open(&app.editor, path)) {
        let text = "That scrapbook is open. Open another one or start a new one, then delete it.";
        return notice(app, text, chooser);
    }
    if let Err(why) = goes.iter().try_for_each(|path| (app.open.trash)(path)) {
        eprintln!("cannot delete {}: {why}", file.display());
        let because = refusal::because(&why);
        let text = format!("The scrapbook could not be sent to the {BIN} {because}");
        return notice(app, &text, chooser);
    }
    app.recent.remove(&file);
    // None is picked now: Enter held down does not open the next one.
    let mut left = Chooser::new(&folders(app));
    left.picked = None;
    app.save.show(Dialog::Open(left));
}

/// Whether the open scrapbook is this project file, or is in this folder.
fn is_open(editor: &Editor, goes: &Path) -> bool {
    editor.file().is_some_and(|open| real(open).starts_with(real(goes)))
}

/// Draw the window. `live`: it takes keys and clicks. While `browsing`, only Cancel does.
fn window(
    ctx: &egui::Context,
    chooser: &mut Chooser,
    live: bool,
    browsing: bool,
) -> Option<Answer> {
    let mut columns = 1;
    // Read before the list sees them: an open right-click menu has Escape and Enter to itself.
    let keys = live && !Popup::is_any_open(ctx);
    let pressed = |key| keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let escape = pressed(Key::Escape);
    let steps = [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown].map(pressed);
    let enter = keys && !browsing && ctx.input(|input| input.key_pressed(Key::Enter));

    let (picked, button) = artwork::window(
        ctx,
        "Open Scrapbook",
        "Select A Scrapbook:",
        |ui| {
            if browsing {
                ui.disable();
            }
            columns = columns_in(ui);
            let across = columns as isize;
            for (stepped, by) in steps.into_iter().zip([-1, 1, -across, across]) {
                if stepped && !browsing {
                    chooser.step(by);
                }
            }
            list(ui, chooser, columns)
        },
        |ui| {
            let mut picked = None;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if artwork::button(ui, "Cancel", 120.0, Lean::Right) {
                    picked = Some(Answer::Cancel);
                }
                if browsing {
                    ui.disable();
                }
                if artwork::button(ui, "OK", 120.0, Lean::Left) {
                    picked = Some(Answer::Ok);
                }
                ui.add_space((ui.available_width() - 120.0).max(0.0));
                if artwork::button(ui, "Browse...", 120.0, Lean::None) {
                    picked = Some(Answer::Browse);
                }
            });
            picked
        },
    );
    if !live {
        return None;
    }
    // Enter on a focused Cancel or Browse is that button's.
    button.or(picked).or(escape.then_some(Answer::Cancel)).or(enter.then_some(Answer::Ok))
}

/// The scrapbooks, in rows. Double-clicking one opens it.
fn list(ui: &mut Ui, chooser: &mut Chooser, columns: usize) -> Option<Answer> {
    if chooser.scrapbooks.is_empty() {
        ui.centered_and_justified(|ui| {
            let text = "No saved scrapbooks yet. Browse opens one from another folder.";
            let ink = first_screens::of(ui.ctx()).words;
            ui.label(RichText::new(text).size(13.0).color(ink));
        });
        return None;
    }
    let mut answer = None;
    let follow = chooser.picked.filter(|_| std::mem::take(&mut chooser.follow));
    grid(ui, chooser.scrapbooks.len(), columns, follow, |ui, at, place| {
        answer = scrapbook(ui, chooser, at, place).or(answer.take());
    });
    answer
}

/// How many thumbnails fit in a row here.
pub(super) fn columns_in(ui: &Ui) -> usize {
    ((ui.available_width() - 8.0) / ACROSS).floor().max(1.0) as usize
}

/// Rows of thumbnails that scroll: `each` draws the one at this place in the list, here. `follow`
/// is scrolled to.
pub(super) fn grid(
    ui: &mut Ui,
    count: usize,
    columns: usize,
    follow: Option<usize>,
    mut each: impl FnMut(&mut Ui, usize, Rect),
) {
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let rows = count.div_ceil(columns);
    let area = ScrollArea::vertical().auto_shrink(false);
    area.show_rows(ui, DOWN, rows, |ui, shown| {
        let width = ui.available_width();
        let (all, _) =
            ui.allocate_exact_size(vec2(width, DOWN * shown.len() as f32), Sense::hover());
        let place = |at: usize| {
            let row = (at / columns) as f32 - shown.start as f32;
            let corner = all.min + vec2((at % columns) as f32 * ACROSS, row * DOWN);
            Rect::from_min_size(corner, vec2(ACROSS, DOWN))
        };
        if let Some(at) = follow {
            ui.scroll_to_rect(place(at), None);
        }
        for at in shown.start * columns..(shown.end * columns).min(count) {
            each(ui, at, place(at));
        }
    });
}

/// One scrapbook of the list, here.
fn scrapbook(ui: &mut Ui, chooser: &mut Chooser, at: usize, place: Rect) -> Option<Answer> {
    let (one, picture) = &mut chooser.scrapbooks[at];
    if *picture == Picture::NotRead {
        let name = one.file.to_string_lossy();
        *picture = Picture::load(ui.ctx(), &name, thumbnails::read(&one.file));
    }
    let picked = chooser.picked == Some(at);
    let response = thumbnail(ui, place, &one.file, &one.name, picture, picked);
    if response.clicked() || response.secondary_clicked() {
        chooser.picked = Some(at);
    }
    let mut answer = double_clicked(&response).then_some(Answer::Ok);
    right_click_menu(&response, |ui| {
        if menus::plain_row(ui, "Delete").clicked() {
            answer = Some(Answer::Delete);
            ui.close();
        }
    });
    // Two scrapbooks can have the same name.
    response.on_hover_text(one.file.display().to_string());
    answer
}

/// The right-click menu of a thumbnail, with these rows.
pub(super) fn right_click_menu(response: &egui::Response, rows: impl FnOnce(&mut Ui)) {
    let look = menus::menu_look as fn(&mut egui::Style);
    let shown = Popup::context_menu(response).style(look).show(|ui| {
        ui.set_width(84.0);
        rows(ui);
    });
    if let Some(shown) = shown
        && response.secondary_clicked()
    {
        // The click brought the window to the front, over a menu that was open already.
        response.ctx.move_to_top(shown.response.layer_id);
    }
}

/// Whether this was double-clicked, on a machine that draws slowly too. egui gives a click the time
/// of the frame it arrives in, so a slow frame between two quick clicks makes them two single ones.
/// The second click came in after the frame before this one began, so that frame's time counts.
/// To be asked in every frame, not only in one with a click.
pub(crate) fn double_clicked(response: &egui::Response) -> bool {
    follow_clicks(response, false)
}

/// [`double_clicked`], but told when the button goes down for the second click, not when it is let
/// go. A second click that came in one frame, press and all, is told of then.
pub(crate) fn double_pressed(response: &egui::Response) -> bool {
    let pressed = response.is_pointer_button_down_on()
        && response.ctx.input(|input| input.pointer.primary_pressed());
    follow_clicks(response, pressed) || clicked_and_pressed(response)
}

/// Whether the first click was let go and the button went down again there, all in this frame: a
/// slow one.
fn clicked_and_pressed(response: &egui::Response) -> bool {
    let reach = response.ctx.options(|options| options.input_options.max_click_dist);
    response.clicked_by(egui::PointerButton::Primary)
        && response.ctx.input(|input| {
            let let_go = input.events.iter().rev().find_map(|event| match event {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    ..
                } => Some(*pos),
                _ => None,
            });
            let again = input.pointer.press_origin().filter(|_| input.pointer.primary_down());
            let_go.zip(again).is_some_and(|(first, second)| first.distance(second) < reach)
        })
}

/// Whether this was double-clicked, or the button `pressed` on it now is the second click's.
fn follow_clicks(response: &egui::Response, pressed: bool) -> bool {
    /// What was clicked, when, and where.
    type First = (egui::Id, f64, egui::Pos2);
    let ctx = &response.ctx;
    let id = egui::Id::unique("first click of two");
    let (most, reach) = ctx.options(|options| {
        (options.input_options.max_double_click_delay, options.input_options.max_click_dist)
    });
    let (now, frame) = ctx.input(|input| (input.time, f64::from(input.unstable_dt)));
    let first = ctx.data(|data| data.get_temp::<First>(id));
    let first = first.filter(|(on, ..)| *on == response.id);
    // Space clicks a thumbnail too, but only the mouse double-clicks.
    let clicked = response.clicked_by(egui::PointerButton::Primary);
    let place = response.interact_pointer_pos().unwrap_or_default();
    // Two objects of the page can be clicked one after the other.
    let again = first
        .is_some_and(|(_, first, at)| now - frame - first < most && at.distance(place) < reach);
    let double = response.double_clicked() || (clicked || pressed) && again;
    if double {
        ctx.data_mut(|data| data.remove::<First>(id));
    } else if clicked {
        ctx.data_mut(|data| data.insert_temp::<First>(id, (response.id, now, place)));
        ctx.request_repaint();
    } else if first.is_some_and(|(_, first, _)| now - first < most) {
        // With no rest between frames, a long one is a slow one.
        ctx.request_repaint();
    }
    double
}

/// Where a thumbnail's name is changed, over the name.
pub(super) fn name_place(place: Rect) -> Rect {
    let middle = pos2(place.center().x, place.top() + 5.0 + PICTURE + 10.0);
    Rect::from_center_size(middle, vec2(PICTURE, 20.0))
}

/// Draw a thumbnail with its name under it, here. A click on it shows as picked at once.
pub(super) fn thumbnail(
    ui: &mut Ui,
    place: Rect,
    id: impl egui::AsIdSalt,
    name: &str,
    picture: &Picture,
    picked: bool,
) -> egui::Response {
    let frame = Rect::from_min_size(
        place.min + vec2(((ACROSS - PICTURE) / 2.0).floor(), 5.0),
        vec2(PICTURE, PICTURE),
    );
    let name_at = pos2(place.center().x, frame.bottom() + 10.0);
    let hot = Rect::from_min_max(frame.min, pos2(frame.right(), name_at.y + 8.0));
    let response = ui.interact(hot, ui.scope_id().with(id), Sense::click());
    let picked = picked || response.clicked() || response.secondary_clicked();
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, enabled, picked, name));

    let colours = first_screens::of(ui.ctx());
    let painter = ui.painter();
    match picture {
        Picture::Shown(texture) => {
            let shown = Rect::from_center_size(frame.center(), texture.resolution_vec2());
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id(), shown, whole, Color32::WHITE);
        }
        _ => blank_page(painter, frame.shrink(12.0)),
    }
    let edge = Stroke::new(1.0, colours.thumbnail_edge);
    painter.rect_stroke(frame, CornerRadius::ZERO, edge, StrokeKind::Outside);
    if picked {
        painter.rect_filled(frame, CornerRadius::ZERO, colours.picked_tint);
    }

    let ink = if picked { colours.picked_words } else { colours.words };
    let mut words = LayoutJob::simple_singleline(name.to_string(), FontId::proportional(12.0), ink);
    words.wrap = TextWrapping::truncate_at_width(ACROSS - 14.0);
    let words = painter.layout_job(words);
    let name = Align2::CENTER_CENTER.anchor_size(name_at, words.size());
    if picked {
        let box_ = name.expand2(vec2(5.0, 1.0));
        painter.rect_filled(box_, CornerRadius::ZERO, colours.picked);
    }
    if response.has_focus() {
        let edge = Stroke::new(1.0, colours.thumbnail_focus);
        painter.rect_stroke(hot.expand(3.0), CornerRadius::ZERO, edge, StrokeKind::Outside);
    }
    painter.galley(name.min, words, ink);
    response
}

/// What stands for a scrapbook with no thumbnail: a sheet with a folded corner.
fn blank_page(painter: &egui::Painter, sheet: Rect) {
    let fold = 18.0;
    let (min, max) = (sheet.min, sheet.max);
    let notch = [pos2(max.x - fold, min.y), pos2(max.x, min.y + fold)];
    let page = vec![min, notch[0], notch[1], max, pos2(min.x, max.y)];
    let edge = Stroke::new(1.0, Color32::from_gray(185));
    painter.add(egui::Shape::convex_polygon(page, Color32::from_rgb(247, 243, 232), edge));
    let folded = vec![notch[0], notch[1], pos2(notch[0].x, notch[1].y)];
    painter.add(egui::Shape::convex_polygon(folded, Color32::from_gray(205), edge));
}
