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
use super::save::{self, Dialog, Next};
use super::{App, menus, thumbnails};
use crate::editor::Editor;

/// Where deleted scrapbooks go, by the name this system gives it.
pub(super) const BIN: &str = if cfg!(windows) { "Recycle Bin" } else { "Trash" };

/// The folder the original keeps its scrapbooks in, in the user's documents.
const ORIGINAL: [&str; 2] = [crate::install::INSTALL_FOLDER, "Projects"];

/// A thumbnail's place in the list: how far apart they are, and the room round the picture.
const ACROSS: f32 = 169.0;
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
    /// Asks for a project file somewhere else, starting in this folder.
    pub browse: fn(Option<&Path>) -> Browsing,
    /// Puts a file or a folder in the system's trash.
    pub trash: fn(&Path) -> Result<(), String>,
    /// The Browse window's answer, while it is open.
    browsing: Option<Browsing>,
}

impl Default for Open {
    fn default() -> Open {
        Open { originals: Vec::new(), browse: ask_system, trash: to_trash, browsing: None }
    }
}

/// The answer the system's file window will give: the file picked, or `None` for Cancel.
#[derive(Debug, Clone)]
pub struct Browsing(Arc<Mutex<Receiver<Option<PathBuf>>>>);

impl Browsing {
    /// An answer that comes from this channel. A sender that is gone is a Cancel.
    pub fn new(answer: Receiver<Option<PathBuf>>) -> Browsing {
        Browsing(Arc::new(Mutex::new(answer)))
    }

    /// The answer, once it is there.
    fn answer(&self) -> Option<Option<PathBuf>> {
        let Ok(answer) = self.0.lock() else { return Some(None) };
        match answer.try_recv() {
            Ok(file) => Some(file),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
}

fn ask_system(folder: Option<&Path>) -> Browsing {
    let (tell, answer) = channel();
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title("Open Scrapbook")
        .add_filter("Scrapbooks (*.sbm)", &["sbm", "SBM"])
        .add_filter("All files (*.*)", &["*"]);
    if let Some(folder) = folder.filter(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    // Made here, as macOS wants it, and waited for elsewhere, so that the app stays alive.
    let picked = dialog.pick_file();
    std::thread::spawn(move || {
        let file = pollster::block_on(picked).map(|file| file.path().to_path_buf());
        // The person may have closed the Open window meanwhile.
        let _ = tell.send(file);
    });
    Browsing::new(answer)
}

fn to_trash(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|e| e.to_string())
}

/// The original's scrapbooks folders that exist: in the user's documents, and in the documents of
/// the users of the Windows drive (a Wine prefix has one) that the original is installed on.
pub fn original_folders(install: Option<&Path>, documents: Option<&Path>) -> Vec<PathBuf> {
    let mut places: Vec<PathBuf> = documents.map(Path::to_path_buf).into_iter().collect();
    let drive = install.and_then(|install| {
        let programs = install.ancestors().find(|folder| {
            let name = folder.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
            name.starts_with("program files")
        });
        programs?.parent()
    });
    // On Windows itself the other users' scrapbooks are not this user's to open.
    if let Some(drive) = drive.filter(|_| cfg!(not(windows))) {
        let users = std::fs::read_dir(drive.join("users")).into_iter().flatten().flatten();
        let mut users: Vec<PathBuf> = users.map(|user| user.path()).collect();
        users.sort();
        for user in users {
            places.extend(["Documents", "My Documents"].map(|name| user.join(name)));
        }
    }
    let mut seen = HashSet::new();
    places
        .into_iter()
        .map(|place| ORIGINAL.iter().fold(place, |path, part| path.join(part)))
        .filter(|folder| folder.is_dir() && seen.insert(real(folder)))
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
enum Picture {
    NotRead,
    Missing,
    Shown(TextureHandle),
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

/// The folders whose scrapbooks are listed: openscrap's own, then the original's.
fn folders(app: &App) -> Vec<PathBuf> {
    app.save.folder.iter().chain(&app.open.originals).cloned().collect()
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
            app.save.close();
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
            app.open.browsing = Some((app.open.browse)(app.save.folder.as_deref()));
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
        return notice(app, &format!("The scrapbook could not be deleted.\n{why}"), chooser);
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
            columns = ((ui.available_width() - 8.0) / ACROSS).floor().max(1.0) as usize;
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
            ui.label(RichText::new(text).size(13.0).color(Color32::BLACK));
        });
        return None;
    }
    let mut answer = None;
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let rows = chooser.scrapbooks.len().div_ceil(columns);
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
        if std::mem::take(&mut chooser.follow)
            && let Some(at) = chooser.picked
        {
            ui.scroll_to_rect(place(at), None);
        }
        let last = (shown.end * columns).min(chooser.scrapbooks.len());
        for at in shown.start * columns..last {
            answer = scrapbook(ui, chooser, at, place(at)).or(answer.take());
        }
    });
    answer
}

/// One scrapbook of the list, here.
fn scrapbook(ui: &mut Ui, chooser: &mut Chooser, at: usize, place: Rect) -> Option<Answer> {
    let frame = Rect::from_min_size(
        place.min + vec2(((ACROSS - PICTURE) / 2.0).floor(), 5.0),
        vec2(PICTURE, PICTURE),
    );
    let name_at = pos2(place.center().x, frame.bottom() + 10.0);
    let hot = Rect::from_min_max(frame.min, pos2(frame.right(), name_at.y + 8.0));
    let (one, picture) = &mut chooser.scrapbooks[at];
    let response = ui.interact(hot, ui.scope_id().with(&one.file), Sense::click());
    if response.clicked() || response.secondary_clicked() {
        chooser.picked = Some(at);
    }
    let picked = chooser.picked == Some(at);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, enabled, picked, &one.name));

    if *picture == Picture::NotRead {
        *picture = match thumbnails::read(&one.file) {
            Some(read) => {
                let size = [read.width() as usize, read.height() as usize];
                let read = ColorImage::from_rgba_unmultiplied(size, read.as_raw());
                let name = one.file.to_string_lossy();
                Picture::Shown(ui.ctx().load_texture(name, read, TextureOptions::LINEAR))
            }
            None => Picture::Missing,
        };
    }
    let painter = ui.painter();
    match picture {
        Picture::Shown(texture) => {
            let shown = Rect::from_center_size(frame.center(), texture.resolution_vec2());
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id(), shown, whole, Color32::WHITE);
        }
        _ => blank_page(painter, frame.shrink(12.0)),
    }
    let edge = Stroke::new(1.0, Color32::from_gray(225));
    painter.rect_stroke(frame, CornerRadius::ZERO, edge, StrokeKind::Outside);
    if picked {
        let tint = Color32::from_rgba_unmultiplied(48, 150, 250, 130);
        painter.rect_filled(frame, CornerRadius::ZERO, tint);
    }

    let ink = if picked { Color32::WHITE } else { Color32::BLACK };
    let mut words = LayoutJob::simple_singleline(one.name.clone(), FontId::proportional(12.0), ink);
    words.wrap = TextWrapping::truncate_at_width(ACROSS - 14.0);
    let words = painter.layout_job(words);
    let name = Align2::CENTER_CENTER.anchor_size(name_at, words.size());
    if picked {
        let box_ = name.expand2(vec2(5.0, 1.0));
        painter.rect_filled(box_, CornerRadius::ZERO, Color32::from_rgb(48, 150, 250));
    }
    if response.has_focus() {
        let edge = Stroke::new(1.0, Color32::BLACK);
        painter.rect_stroke(hot.expand(3.0), CornerRadius::ZERO, edge, StrokeKind::Outside);
    }
    painter.galley(name.min, words, ink);

    let mut answer = response.double_clicked().then_some(Answer::Ok);
    Popup::context_menu(&response).style(menus::menu_look as fn(&mut egui::Style)).show(|ui| {
        ui.set_width(84.0);
        if menus::plain_row(ui, "Delete").clicked() {
            answer = Some(Answer::Delete);
            ui.close();
        }
    });
    // Two scrapbooks can have the same name.
    response.on_hover_text(one.file.display().to_string());
    answer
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
