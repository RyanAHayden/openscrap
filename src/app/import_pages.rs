//! Page > Import: the "Import Page" window, with the saved scrapbooks on the left and the pages of the
//! picked one on the right. The pages picked are added after the last page, with their pictures.
//!
//! What the original does, and where this differs, is in `research/import-pages.md`.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{
    Align, Color32, Key, Layout, Modifiers, Rect, Response, RichText, Stroke, Ui, UiBuilder,
};
use image::imageops::{self, FilterType};

use super::artwork::{self, Lean};
use super::open::{self, Picture, Scrapbook};
use super::page_dialogs::{self, PageDialog, ThemePictures};
use super::save::{Dialog, Sign};
use super::{App, thumbnails};
use crate::editor::{Editor, MAX_PAGES};
use crate::page_render::Images;
use crate::project::{Document, Object, ObjectBody, Page};
use crate::project_model::{LoadedPage, ProjectPages};

/// How wide the list of scrapbooks is, with its scroll bar.
const LEFT: f32 = open::ACROSS + 16.0;

/// How long pages may be drawn for the window before it is shown with those there are.
const DRAWING: Duration = Duration::from_millis(30);

/// The pages are drawn this many times bigger first, so that thin lines and letters stay smooth.
const FINER: u32 = 4;

/// Which of the two lists the arrow keys move in.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Side {
    Scrapbooks,
    Pages,
}

/// The scrapbook whose pages are shown, as it is on the disk.
#[derive(Clone)]
struct Source {
    /// Its folder.
    folder: PathBuf,
    document: Arc<Document>,
    pages: Arc<ProjectPages>,
    /// Its pictures, for drawing the pages.
    images: Arc<Mutex<Images>>,
}

/// The window's lists, and what is picked in them.
#[derive(Clone)]
pub(super) struct Import {
    scrapbooks: Vec<(Scrapbook, Picture)>,
    /// The picked scrapbook's place.
    at: usize,
    /// The picked scrapbook, or why it cannot be read; `None` when there is no scrapbook.
    source: Option<Result<Source, String>>,
    /// Its pages' names and pictures.
    pages: Vec<(String, Picture)>,
    picked: BTreeSet<usize>,
    /// The page a range picked with Shift starts at, and the one it ends at.
    from: usize,
    to: usize,
    side: Side,
    /// Whether to scroll to what the arrow keys picked.
    follow: bool,
}

impl std::fmt::Debug for Import {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.pages.iter().map(|(name, _)| name.as_str()).collect();
        f.debug_struct("Import")
            .field("scrapbook", &self.scrapbooks.get(self.at).map(|(one, _)| &one.name))
            .field("pages", &names)
            .field("picked", &self.picked)
            .finish()
    }
}

impl PartialEq for Import {
    fn eq(&self, other: &Import) -> bool {
        self.scrapbooks == other.scrapbooks
            && (self.at, self.from, self.to) == (other.at, other.from, other.to)
            && (self.side, self.follow) == (other.side, other.follow)
            && self.pages == other.pages
            && self.picked == other.picked
    }
}

impl Import {
    /// These scrapbooks, the first one and its first page picked.
    fn new(scrapbooks: Vec<Scrapbook>, editor: &Editor) -> Import {
        let mut import = Import {
            scrapbooks: scrapbooks.into_iter().map(|one| (one, Picture::NotRead)).collect(),
            at: 0,
            source: None,
            pages: Vec::new(),
            picked: BTreeSet::new(),
            from: 0,
            to: 0,
            side: Side::Pages,
            follow: false,
        };
        import.show_scrapbook(0, editor);
        import
    }

    /// Show the pages of the scrapbook at this place, the first one picked.
    fn show_scrapbook(&mut self, at: usize, editor: &Editor) {
        let Some((one, _)) = self.scrapbooks.get(at) else { return };
        let source = Source::read(&one.file, editor);
        self.pages = match &source {
            Ok(source) => {
                let pages = source.pages.pages.iter();
                pages.map(|page| (page.name().to_string(), Picture::NotRead)).collect()
            }
            Err(_) => Vec::new(),
        };
        self.picked = (0..self.pages.len().min(1)).collect();
        (self.at, self.from, self.to) = (at, 0, 0);
        self.source = Some(source);
    }

    /// Pick this page: alone, with Ctrl beside those picked (or no more, if it was), with Shift all
    /// from the one picked before.
    fn pick(&mut self, page: usize, modifiers: Modifiers) {
        self.to = page;
        if modifiers.shift {
            if !modifiers.command {
                self.picked.clear();
            }
            self.picked.extend(self.from.min(page)..=self.from.max(page));
            return;
        }
        self.from = page;
        if !modifiers.command {
            self.picked = BTreeSet::from([page]);
        } else if !self.picked.remove(&page) {
            self.picked.insert(page);
        }
    }

    /// Go this many places on in the list the arrow keys move in, if there is one there.
    fn step(&mut self, by: isize, shift: bool, editor: &Editor) {
        let (now, count) = match self.side {
            Side::Scrapbooks => (self.at, self.scrapbooks.len()),
            Side::Pages => (self.to, self.pages.len()),
        };
        let Some(to) = now.checked_add_signed(by).filter(|to| *to < count) else { return };
        self.follow = true;
        match self.side {
            Side::Scrapbooks => self.show_scrapbook(to, editor),
            Side::Pages => self.pick(to, if shift { Modifiers::SHIFT } else { Modifiers::NONE }),
        }
    }
}

impl Source {
    fn read(file: &Path, editor: &Editor) -> Result<Source, String> {
        let document = Document::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let folder = file.parent().unwrap_or(Path::new("")).to_path_buf();
        let mut images = Images::new();
        images.add_project(&folder);
        // The install's pictures. Not the open scrapbook's: one of its own could have the same name.
        let own = editor.folder();
        for root in editor.images.roots() {
            if !own.is_some_and(|own| root.starts_with(own)) {
                images.add_root(root.clone());
            }
        }
        let pages = Arc::new(ProjectPages::load(&document));
        let images = Arc::new(Mutex::new(images));
        Ok(Source { folder, document: Arc::new(document), pages, images })
    }

    /// The small picture of this page: drawn now, or else the one the original kept.
    fn picture(&self, page: usize, editor: &Editor) -> Option<image::RgbaImage> {
        let drawn = self.images.lock().ok().and_then(|mut images| {
            let page = &self.pages.pages.get(page)?.page;
            editor.picture_of(page, &mut images, thumbnails::SIDE * FINER)?.ok()
        });
        if let Some(drawn) = drawn {
            let scale = f64::from(thumbnails::SIDE) / f64::from(drawn.width().max(drawn.height()));
            let side = |pixels: u32| ((f64::from(pixels) * scale).round() as u32).max(1);
            let (width, height) = (side(drawn.width()), side(drawn.height()));
            return Some(imageops::resize(&drawn, width, height, FilterType::Triangle));
        }
        // The path is the one it had when it was saved: only the file's name still holds.
        let kept = self.document.pages.get(page)?.thumbnail.rsplit(['\\', '/']).next()?;
        thumbnails::from_bytes(&fs::read(self.folder.join("Pages").join(kept)).ok()?)
    }
}

/// Page > Import.
pub(super) fn import(app: &mut App) {
    app.editor.end_drag();
    if app.editor.is_full() {
        let text = format!("{} is limited to {MAX_PAGES} pages.", crate::NAME);
        return page_dialogs::tell(app, "Cannot Import Page", Sign::Information, &text, None);
    }
    let scrapbooks = open::scrapbooks(&open::folders(app));
    let import = Import::new(scrapbooks, &app.editor);
    page_dialogs::open(app, PageDialog::Import(Box::new(import)));
}

/// What was done in the window.
enum Answer {
    Ok,
    Cancel,
}

/// Show the window and do what is answered. Returns whether something was.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut import: Import, fresh: bool) -> bool {
    let answer = window(&app.editor, ctx, &mut import, !fresh);
    match answer {
        Some(Answer::Ok) => add_picked(app, import),
        Some(Answer::Cancel) => app.save.close(),
        None => {
            app.save.keep(Dialog::Page(PageDialog::Import(Box::new(import))));
            return false;
        }
    }
    true
}

/// The window as it stands, under a box that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, import: &Import) {
    window(&app.editor, ctx, &mut import.clone(), false);
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(editor: &Editor, ctx: &egui::Context, import: &mut Import, live: bool) -> Option<Answer> {
    let shift = ctx.input(|input| input.modifiers.shift);
    let pressed = |key| live && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let escape = pressed(Key::Escape);
    let steps = [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown].map(pressed);
    let enter = live && ctx.input(|input| input.key_pressed(Key::Enter));

    let (double, button) = artwork::window(
        ctx,
        "Import Page",
        "Select Page(s)",
        |ui| {
            let (left, right) = ui.max_rect().split_left_right_at_x(ui.max_rect().left() + LEFT);
            let line = Stroke::new(1.0, Color32::from_gray(150));
            ui.painter().vline(right.left(), right.y_range(), line);
            let right = Rect::from_min_max(right.min + egui::vec2(2.0, 0.0), right.max);
            let columns = match import.side {
                Side::Scrapbooks => 1,
                Side::Pages => columns(right.width()) as isize,
            };
            for (stepped, by) in steps.into_iter().zip([-1, 1, -columns, columns]) {
                if stepped {
                    import.step(by, shift, editor);
                }
            }
            let follow = std::mem::take(&mut import.follow).then_some(import.side);
            let at = follow.filter(|side| *side == Side::Scrapbooks).map(|_| import.at);
            let inside = UiBuilder::new().id_salt("scrapbooks").max_rect(left);
            ui.scope_builder(inside, |ui| scrapbook_list(ui, import, at, editor));
            let at = follow.filter(|side| *side == Side::Pages).map(|_| import.to);
            let inside = UiBuilder::new().id_salt("pages").max_rect(right);
            ui.scope_builder(inside, |ui| page_list(ui, import, at, editor)).inner
        },
        |ui| {
            let mut picked = None;
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if artwork::button(ui, "Cancel", 120.0, Lean::Right) {
                    picked = Some(Answer::Cancel);
                }
                if artwork::button(ui, "OK", 120.0, Lean::Left) {
                    picked = Some(Answer::Ok);
                }
            });
            picked
        },
    );
    if !live {
        return None;
    }
    // Enter on a focused Cancel is that button's.
    button
        .or(double.then_some(Answer::Ok))
        .or(escape.then_some(Answer::Cancel))
        .or(enter.then_some(Answer::Ok))
}

/// How many pages fit in a row this wide.
fn columns(width: f32) -> usize {
    (width / open::ACROSS).floor().max(1.0) as usize
}

/// Whether a thumbnail was clicked. Enter on a focused one is for OK, not a click on it.
fn clicked(ui: &Ui, response: &Response) -> bool {
    response.clicked() && !ui.input(|input| input.key_pressed(Key::Enter))
}

/// The scrapbooks, one under the other.
fn scrapbook_list(ui: &mut Ui, import: &mut Import, follow: Option<usize>, editor: &Editor) {
    let mut show = None;
    open::grid(ui, import.scrapbooks.len(), 1, follow, |ui, at, place| {
        let (one, picture) = &mut import.scrapbooks[at];
        if *picture == Picture::NotRead {
            let name = one.file.to_string_lossy();
            *picture = Picture::load(ui.ctx(), &name, thumbnails::read(&one.file));
        }
        let response = open::thumbnail(ui, place, &one.file, &one.name, picture, at == import.at);
        if clicked(ui, &response) {
            show = Some(at);
        }
        // Two scrapbooks can have the same name.
        response.on_hover_text(one.file.display().to_string());
    });
    if let Some(at) = show {
        import.side = Side::Scrapbooks;
        // A second click on it keeps the pages picked.
        if at != import.at {
            import.show_scrapbook(at, editor);
        }
    }
}

/// The pages of the picked scrapbook, in rows. Returns whether one was double-clicked.
fn page_list(ui: &mut Ui, import: &mut Import, follow: Option<usize>, editor: &Editor) -> bool {
    let source = match &import.source {
        Some(Ok(source)) if !import.pages.is_empty() => source.clone(),
        other => {
            let text = match other {
                None => "No saved scrapbooks yet.".to_string(),
                Some(Ok(_)) => "This scrapbook has no pages.".to_string(),
                Some(Err(why)) => format!("This scrapbook could not be opened.\n{why}"),
            };
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new(text).size(13.0).color(Color32::BLACK));
            });
            return false;
        }
    };
    let (mut pick, mut double) = (None, false);
    let started = Instant::now();
    let columns = columns(ui.available_width());
    open::grid(ui, import.pages.len(), columns, follow, |ui, at, place| {
        let (name, picture) = &mut import.pages[at];
        if *picture == Picture::NotRead {
            if started.elapsed() < DRAWING {
                let id = format!("{} page {at}", source.folder.display());
                *picture = Picture::load(ui.ctx(), &id, source.picture(at, editor));
            } else {
                // The others are drawn after this frame is shown.
                ui.ctx().request_repaint_after(Duration::from_millis(1));
            }
        }
        let picked = import.picked.contains(&at);
        let response = open::thumbnail(ui, place, ("page", at), name, picture, picked);
        if clicked(ui, &response) {
            pick = Some(at);
            double |= response.double_clicked();
        }
    });
    if let Some(at) = pick {
        import.side = Side::Pages;
        let modifiers = ui.input(|input| input.modifiers);
        // Two quick Ctrl-clicks pick a page and leave it again.
        double &= !modifiers.command && !modifiers.shift;
        import.pick(at, modifiers);
    }
    double
}

/// Add the picked pages, in the order the scrapbook has them.
fn add_picked(app: &mut App, import: Import) {
    let scrapbook = import.scrapbooks.get(import.at).map(|(one, _)| one.name.clone());
    let picked: Vec<usize> = import.picked.iter().copied().collect();
    let source = import.source.clone();
    let back = Some(PageDialog::Import(Box::new(import)));
    let (Some(scrapbook), Some(Ok(source)), false) = (scrapbook, source, picked.is_empty()) else {
        let text = "Please select one or more pages.";
        return page_dialogs::tell(app, "Select Page(s)", Sign::Warning, text, back);
    };
    let room = MAX_PAGES.saturating_sub(app.editor.page_count());
    let fit = &picked[..picked.len().min(room)];
    let (pages, pictures) = match copy_in(&source, fit, &app.editor, &mut app.theme_pictures) {
        Ok(copied) => copied,
        Err(why) => {
            let text = format!("The pages could not be imported.\n{why}");
            return page_dialogs::tell(app, "Notice", Sign::Warning, &text, back);
        }
    };
    if let Some(pictures) = pictures {
        app.editor.images.add_root(pictures);
    }
    let shown = app.editor.page_index();
    for mut page in pages {
        let name = free_name(&app.editor, &format!("{scrapbook} {}", page.name()));
        page.set_name(&name);
        page.forget_thumbnail();
        // Undo of any of them goes back to the page shown before the import, as in the original.
        app.editor.show_page(shown);
        app.editor.add_page(page);
    }
    app.save.close();
    let left = picked.len() - fit.len();
    if left > 0 {
        let were = if left == 1 { "page was" } else { "pages were" };
        let text =
            format!("{} is limited to {MAX_PAGES} pages. {left} {were} not imported.", crate::NAME);
        page_dialogs::tell(app, "Page Limit Reached", Sign::Information, &text, None);
    }
}

/// This name, or with a number after it when a page has it already.
fn free_name(editor: &Editor, name: &str) -> String {
    let numbered = (2..).map(|n| format!("{name} ({n})"));
    let mut names = std::iter::once(name.to_string()).chain(numbered);
    names.find(|name| editor.page_named(name).is_none()).unwrap_or_default()
}

/// These pages of the scrapbook, with their pictures copied to a folder of the app's own, where they
/// wait for the save. Gives back that folder too, if there was anything to copy.
///
/// The open scrapbook can have another picture under the same name: the copy is named `name_1`
/// then, as in the original.
fn copy_in(
    source: &Source,
    picked: &[usize],
    editor: &Editor,
    kept: &mut Option<ThemePictures>,
) -> Result<(Vec<LoadedPage>, Option<PathBuf>), String> {
    let mut document = (*source.document).clone();
    document.pages =
        picked.iter().filter_map(|at| source.document.pages.get(*at)).cloned().collect();
    // Its own folder first, then the install.
    let from = source.images.lock().map_err(|e| e.to_string())?;
    let mut folder = None;
    let mut renamed: HashMap<String, String> = HashMap::new();
    for name in document.pages.iter_mut().flat_map(picture_names) {
        if let Some(new) = renamed.get(name.as_str()) {
            *name = new.clone();
            continue;
        }
        // One that is missing there stays missing here: it gets no other picture's name.
        let file = from.resolve(name);
        let mut parts: Vec<&str> = name.split(['\\', '/']).filter(|s| !s.is_empty()).collect();
        if Path::new(name.as_str()).is_absolute() || parts.contains(&"..") {
            let last = parts.last().copied().unwrap_or_default();
            parts = vec!["AutoPlay", "Images", last];
        }
        let wanted = parts.join("\\");
        let mut taken = renamed.values().cloned().collect::<BTreeSet<String>>();
        let mut new = None;
        for candidate in numbered(&wanted) {
            // Another picture of this import has it.
            if taken.remove(&candidate) {
                continue;
            }
            match editor.images.resolve(&candidate) {
                Some(there) => {
                    // Another scrapbook's picture that waits for its save, or one of this one's.
                    if file.as_ref().is_some_and(|file| same(file, &there) == Ok(true)) {
                        new = Some((candidate, None));
                        break;
                    }
                }
                None => {
                    new = Some((candidate, file.as_ref()));
                    break;
                }
            }
        }
        let Some((new, copy)) = new else { continue };
        if let Some(file) = copy {
            let folder = match &folder {
                Some(folder) => folder,
                None => folder.insert(ThemePictures::imported(kept)?),
            };
            let to = new.split('\\').fold(folder.clone(), |to, part| to.join(part));
            let made = to.parent().map_or(Ok(()), fs::create_dir_all);
            let copied = made.and_then(|()| fs::copy(file, &to));
            copied.map_err(|e| format!("{}: {e}", file.display()))?;
        }
        renamed.insert(std::mem::replace(name, new.clone()), new);
    }
    Ok((ProjectPages::load(&document).pages, folder))
}

/// This picture's name, then with `_1`, `_2`... before its ending.
pub(super) fn numbered(name: &str) -> impl Iterator<Item = String> {
    let start = name.rfind('\\').map_or(0, |at| at + 1);
    let dot = name[start..].rfind('.').map_or(name.len(), |at| start + at);
    let (stem, ending) = (name[..dot].to_string(), name[dot..].to_string());
    let others = (1..).map(move |n| format!("{stem}_{n}{ending}"));
    std::iter::once(name.to_string()).chain(others)
}

/// Whether two files hold the same.
fn same(one: &Path, other: &Path) -> Result<bool, String> {
    let why = |path: &Path, e| format!("{}: {e}", path.display());
    let size = |path: &Path| fs::metadata(path).map(|file| file.len()).map_err(|e| why(path, e));
    if size(one)? != size(other)? {
        return Ok(false);
    }
    let read = |path: &Path| fs::read(path).map_err(|e| why(path, e));
    Ok(read(one)? == read(other)?)
}

/// Every place in the page that names a picture: its background, what its pictures show and are cut
/// by, and what its letters are filled with.
pub(super) fn picture_names(page: &mut Page) -> Vec<&mut String> {
    let mut names = vec![&mut page.background.image_file];
    page.objects.iter_mut().for_each(|object| names_in(object, &mut names));
    names.retain(|name| !name.is_empty());
    names
}

fn names_in<'a>(object: &'a mut Object, names: &mut Vec<&'a mut String>) {
    match &mut object.body {
        ObjectBody::Picture(picture) => {
            let image = &mut picture.image;
            names.extend([&mut image.file, &mut image.shape_file]);
            names.extend(image.eraser.as_mut().map(|eraser| &mut eraser.file));
        }
        ObjectBody::Caption(text) => names.push(&mut text.fill.pattern_image),
        ObjectBody::JournalText(text) => names.push(&mut text.fill.pattern_image),
        ObjectBody::RibbonText(text) => names.push(&mut text.fill.pattern_image),
        ObjectBody::Group(group) => {
            group.objects.iter_mut().for_each(|object| names_in(object, names));
        }
        ObjectBody::Other { .. } => {}
    }
}
