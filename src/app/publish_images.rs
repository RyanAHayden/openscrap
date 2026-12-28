//! Page > Save As Image, File > Publish To > Images and an object's Save As PNG: their window, the
//! box that shows how far the work is, and the start of the work.
//!
//! The fields are in `research/ui-inventory.md`, section 5; what is decided here is in
//! `research/publishing-images.md`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use egui::{
    Checkbox, ComboBox, Id, Key, Modifiers, ProgressBar, Role, TextEdit, Ui, UiBuilder, WidgetInfo,
    vec2,
};

use super::open::Browsing;
use super::page_settings::{group, words};
use super::plain_window::{buttons, window as plain_window};
use super::save::{self, Dialog, Sign};
use super::{App, autosave, help, print, publish_pdf_html, templates};
use crate::model::ItemKind;
use crate::page_render::{Gpu, Images};
use crate::publish::images::{ImageType, Job, MOST_PIXELS, PageFile, full_size, size_within};
use crate::publish::{Progress, PublishError};
use crate::template::file_name;

const WINDOW: egui::Vec2 = vec2(470.0, 336.0);
/// The room the names of the fields have.
const NAMES: f32 = 112.0;
/// The JPEG qualities to pick from.
const QUALITIES: [u8; 10] = [100, 90, 80, 70, 60, 50, 40, 30, 20, 10];

/// What the system's file window is asked for.
#[derive(Debug, Clone, Copy)]
pub enum Wanted<'a> {
    /// A picture file to write: this one is offered.
    File(&'a Path),
    /// The same for a PNG file, and no other kind.
    Png(&'a Path),
    /// A folder to write in: it starts in this one.
    Folder(&'a Path),
    /// A PDF file to write: this one is offered.
    Pdf(&'a Path),
    /// A folder to write web pages in: it starts in this one.
    HtmlFolder(&'a Path),
    /// A PDF file to print to: this one is offered.
    PrintFile(&'a Path),
}

impl Wanted<'_> {
    /// The file or folder that is offered.
    pub fn offered(&self) -> &Path {
        match self {
            Wanted::File(at) | Wanted::Png(at) | Wanted::Pdf(at) | Wanted::PrintFile(at) => at,
            Wanted::Folder(at) | Wanted::HtmlFolder(at) => at,
        }
    }
}

/// What making picture files works with.
#[derive(Debug, Clone)]
pub struct Publishing {
    /// Asks for a file or folder with this file window.
    pub browse: fn(rfd::AsyncFileDialog, Wanted) -> Browsing,
    /// The folder Save As Image and Save As PNG offer; `None` when the user has no home.
    pub pictures: Option<PathBuf>,
    /// The file window's answer, while it is open.
    browsing: Option<Browsing>,
    /// The work going on.
    working: Option<Working>,
    /// Whether the folder is shown once the scrapbook is published.
    open_folder: bool,
    /// Whether the PDF file is opened once it is made.
    open_pdf: bool,
}

impl Default for Publishing {
    fn default() -> Publishing {
        Publishing {
            browse: ask_system,
            pictures: save::user_pictures(),
            browsing: None,
            working: None,
            open_folder: true,
            open_pdf: false,
        }
    }
}

/// Files being made on a thread of their own.
#[derive(Debug, Clone)]
struct Working {
    progress: Progress,
    count: usize,
    /// Where they go: the file, or the folder of several.
    place: PathBuf,
    /// How many files were made, and why no more, once it is over.
    answer: Arc<Mutex<Receiver<Outcome>>>,
}

pub(super) type Outcome = (usize, Result<(), PublishError>);

/// The kinds of picture in the file window's list, each with its endings, when this file is offered.
/// `told`: whether openscrap gets a name that ends as the kind picked there. On Linux it does not,
/// so all kinds are one entry: a list of three would promise a choice that is lost.
pub fn picture_kinds(file: &Path, only_png: bool, told: bool) -> Vec<(String, Vec<&'static str>)> {
    let entry = |name: &str, kinds: &[ImageType]| {
        let endings: Vec<_> = kinds.iter().map(|kind| kind.ending()).collect();
        let shown: Vec<_> = endings.iter().map(|end| format!("*.{end}")).collect();
        (format!("{name} ({})", shown.join(", ")), endings)
    };
    if only_png {
        return vec![entry("PNG pictures", &[ImageType::Png])];
    }
    if !told {
        return vec![entry("Pictures", &ImageType::ALL.map(|(kind, _)| kind))];
    }
    let now = ImageType::of(file);
    let mut kinds = ImageType::ALL.to_vec();
    // The kind that is set comes first: some systems end the name as that one.
    kinds.sort_by_key(|(kind, _)| Some(*kind) != now);
    kinds.iter().map(|(kind, name)| entry(&format!("{name} pictures"), &[*kind])).collect()
}

fn ask_system(dialog: rfd::AsyncFileDialog, wanted: Wanted) -> Browsing {
    let there = |dialog: rfd::AsyncFileDialog, folder: Option<&Path>| {
        // The folder may not be made yet: the nearest one that is.
        let made = folder.and_then(|folder| folder.ancestors().find(|one| one.is_dir()));
        made.map_or(dialog.clone(), |folder| dialog.set_directory(folder))
    };
    match wanted {
        Wanted::File(file) | Wanted::Png(file) => {
            let only_png = matches!(wanted, Wanted::Png(_));
            let title = if only_png { "Save As PNG" } else { "Save As Image" };
            let mut dialog = there(dialog.set_title(title), file.parent());
            if let Some(name) = file.file_name() {
                dialog = dialog.set_file_name(name.to_string_lossy());
            }
            for (name, endings) in picture_kinds(file, only_png, !cfg!(target_os = "linux")) {
                dialog = dialog.add_filter(name, &endings);
            }
            Browsing::wait_for(dialog.save_file())
        }
        Wanted::Pdf(file) | Wanted::PrintFile(file) => {
            let print = matches!(wanted, Wanted::PrintFile(_));
            let title = if print { "Print to File" } else { "Publish to PDF" };
            let dialog = there(dialog.set_title(title), file.parent());
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            let dialog = dialog.set_file_name(name).add_filter("PDF files (*.pdf)", &["pdf"]);
            Browsing::wait_for(dialog.save_file())
        }
        Wanted::Folder(folder) | Wanted::HtmlFolder(folder) => {
            let html = matches!(wanted, Wanted::HtmlFolder(_));
            let title = if html { "Publish to HTML" } else { "Publish to Images" };
            let dialog = there(dialog.set_title(title), Some(folder));
            Browsing::wait_for(dialog.pick_folder())
        }
    }
}

/// The sizes to pick from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Preset {
    Full,
    Standard,
    Web,
    Custom,
}

pub(super) const PRESETS: [(Preset, &str); 4] = [
    (Preset::Full, "Full Size"),
    (Preset::Standard, "Standard"),
    (Preset::Web, "Web/Email"),
    (Preset::Custom, "Custom"),
];

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Form {
    /// All pages, in a folder; else the page shown, in a file.
    all: bool,
    /// The file or folder, as typed.
    pub(super) place: String,
    pub(super) preset: Preset,
    kind: ImageType,
    pub(super) quality: u8,
    width: String,
    height: String,
    transparent: bool,
    /// The pages' own sizes in pixels.
    pages: Vec<(u32, u32)>,
    /// The file the system's file window gave: it asked already whether that may be replaced.
    agreed: Option<PathBuf>,
}

/// What File > Publish To made of the scrapbook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PublishedAs {
    /// Pictures, in a folder.
    Images,
    /// One file.
    Pdf,
    /// Web pages, in a folder.
    Html,
}

/// One of the boxes of the three commands.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum PublishDialog {
    /// Save As Image or Publish to Images.
    Images(Box<Form>),
    /// The system's file window is open over it.
    Browsing(Box<Form>),
    /// Whether the files that are there may be replaced: how many there are.
    Replace(Box<Form>, usize),
    /// The system's file window is open, for Save As PNG.
    PickPng,
    /// Whether that file may be replaced.
    ReplacePng(PathBuf),
    /// Files are being made. The window they were asked in is back when that fails.
    Working(Option<Box<Form>>),
    /// They are made: what to say.
    Done(String),
    /// The same, once the pages are printed.
    Printed(String),
    /// The scrapbook is published there: what to say, and what to open then.
    Published(PublishedAs, PathBuf, String),
    /// One of the boxes of Publish to PDF and Publish to HTML.
    PdfHtml(Box<publish_pdf_html::Settings>, publish_pdf_html::Step),
    /// One of the boxes of Print, Print Setup and Print Preview.
    Print(print::Step),
}

pub(super) fn open(app: &mut App, dialog: PublishDialog) {
    app.save.show(Dialog::Publish(dialog));
}

/// The scrapbook is published in this file or folder: note that in the scrapbook, and say it.
pub(super) fn published(app: &mut App, made: PublishedAs, place: &Path, text: String) {
    // Whole, and with no slash at its end, as the original writes it.
    let place = std::path::absolute(place).unwrap_or_else(|_| place.to_path_buf());
    let place: PathBuf = place.components().collect();
    let kept = place.to_string_lossy().into_owned();
    app.editor.published(|places| match made {
        PublishedAs::Images => places.images_folder = kept,
        PublishedAs::Pdf => places.pdf_filename = kept,
        PublishedAs::Html => places.html_output_folder = kept,
    });
    open(app, PublishDialog::Published(made, place, text));
}

/// Say that the scrapbook is published, and open what is ticked. Returns whether OK was picked.
fn show_published(
    app: &mut App,
    ctx: &egui::Context,
    (made, place, text): (PublishedAs, PathBuf, String),
    fresh: bool,
) -> bool {
    let Publishing { open_folder, open_pdf, .. } = &mut app.publishing;
    let mut ticks = vec![("Open output folder", open_folder)];
    let pdf = made == PublishedAs::Pdf;
    if pdf {
        ticks.push(("Open PDF file", open_pdf));
    }
    if !templates::complete(ctx, "Publish Complete", &text, &mut ticks, fresh) {
        return false;
    }
    app.save.close();
    if app.publishing.open_folder {
        let folder = place.parent().filter(|_| pdf).unwrap_or(&place);
        templates::open_outside(app, folder.to_path_buf());
    }
    if pdf && app.publishing.open_pdf {
        templates::open_outside(app, place);
    }
    true
}

/// The scrapbook's name, as a file can have it.
pub(super) fn scrapbook(app: &App) -> String {
    let kept = app.editor.file().is_some_and(|file| app.autosave.holds(file));
    let name = save::name(&app.editor).unwrap_or(save::FIRST_NAME.to_string());
    // An auto-save's own name has the time in it.
    let own = if kept { autosave::scrapbook_name(&name) } else { None };
    file_name(own.unwrap_or(&name))
}

/// The page's name, as a file can have it.
fn page_file_name(name: &str, index: usize) -> String {
    let fit = file_name(name);
    if fit.is_empty() { format!("Page {}", index + 1) } else { fit }
}

/// Whether pages can be drawn here. Says so when they cannot.
pub(super) fn can_draw(app: &mut App) -> bool {
    app.editor.end_drag();
    let can = app.editor.on_gpu();
    if !can {
        let text = "Pictures cannot be made: this computer's graphics cannot draw the pages.";
        app.save.notice(text, None);
    }
    can
}

fn pictures_folder(app: &App) -> PathBuf {
    app.publishing.pictures.clone().unwrap_or_default()
}

/// The folder what is published of this scrapbook goes in.
pub(super) fn published_folder(app: &App) -> PathBuf {
    let own = app.save.folder.as_ref().and_then(|folder| folder.parent());
    own.unwrap_or(Path::new("")).join("Published Files").join(scrapbook(app))
}

/// Open the system's file window. [`wait_for_file`] has its answer.
pub(super) fn browse(app: &mut App, wanted: Wanted) {
    let window = app.file_window.clone();
    app.publishing.browsing = Some((app.publishing.browse)(window, wanted));
}

/// Whether files are being made now.
pub(super) fn is_working(app: &App) -> bool {
    app.publishing.working.is_some()
}

/// Page > Save As Image.
pub(super) fn save_page(app: &mut App) {
    if !can_draw(app) {
        return;
    }
    let index = app.editor.page_index();
    let page = page_file_name(&app.editor.page_name(index).unwrap_or_default(), index);
    let file = pictures_folder(app).join(format!("{} - {page}.jpg", scrapbook(app)));
    let form = Form::new(false, file, vec![full_size(&app.editor.page)]);
    open(app, PublishDialog::Images(Box::new(form)));
}

/// File > Publish To > Images.
pub(super) fn publish(app: &mut App) {
    if !can_draw(app) {
        return;
    }
    let folder = published_folder(app).join("Images");
    let pages = app.editor.as_project().pages.iter().map(|one| full_size(&one.page)).collect();
    let form = Form::new(true, folder, pages);
    open(app, PublishDialog::Images(Box::new(form)));
}

/// Whether something is selected to save as a PNG.
pub(super) fn can_save_png(app: &App) -> bool {
    !app.editor.selection().is_empty()
}

/// An object's Save As PNG: ask for the file, then save what is selected.
pub(super) fn save_png(app: &mut App) {
    if !can_draw(app) {
        return;
    }
    let item = app.editor.selected.and_then(|id| app.editor.page.get(id));
    let name = match item.map(|item| &item.kind) {
        Some(ItemKind::Photo { .. }) => "Photo",
        Some(ItemKind::Embellishment { .. }) => "Embellishment",
        Some(ItemKind::Paper { .. }) => "Paper Scrap",
        Some(ItemKind::Text(_)) => "Text",
        None => "Group",
    };
    let file = pictures_folder(app).join(format!("{} - {name}.png", scrapbook(app)));
    browse(app, Wanted::Png(&file));
    open(app, PublishDialog::PickPng);
}

impl Form {
    pub(super) fn new(all: bool, place: PathBuf, pages: Vec<(u32, u32)>) -> Form {
        Form {
            all,
            place: place.to_string_lossy().into_owned(),
            preset: Preset::Full,
            kind: ImageType::Jpg,
            quality: 90,
            width: "0".to_string(),
            height: "0".to_string(),
            transparent: false,
            pages,
            agreed: None,
        }
    }

    fn title(&self) -> &'static str {
        if self.all { "Publish to Images" } else { "Save As Image" }
    }

    pub(super) fn use_preset(&mut self, preset: Preset) {
        let was = std::mem::replace(&mut self.preset, preset);
        let (side, quality) = match preset {
            Preset::Full => (0, 90),
            Preset::Standard => (1024, 80),
            Preset::Web => (650, 70),
            Preset::Custom => {
                // Something to start from.
                if let Some((width, height)) = self.pages.first().filter(|_| was == Preset::Full) {
                    self.width = width.to_string();
                    self.height = height.to_string();
                }
                return;
            }
        };
        (self.width, self.height, self.quality) = (side.to_string(), side.to_string(), quality);
    }

    /// Make files of this kind; the file's name ends that way.
    fn use_kind(&mut self, kind: ImageType) {
        self.kind = kind;
        if !self.all && ImageType::of(Path::new(self.place.trim())).is_some() {
            let file = Path::new(self.place.trim()).with_extension(kind.ending());
            self.place = file.to_string_lossy().into_owned();
        }
    }

    /// Use this file or folder. A file that ends as one of the kinds is of that kind.
    pub(super) fn use_place(&mut self, place: &Path) {
        self.place = place.to_string_lossy().into_owned();
        self.follow_ending();
    }

    fn follow_ending(&mut self) {
        let kind = ImageType::of(Path::new(self.place.trim()));
        self.kind = kind.filter(|_| !self.all).unwrap_or(self.kind);
    }

    /// The width and height to fit the pages in; what is wrong with them when they are none.
    pub(super) fn room(&self) -> Result<(u32, u32), String> {
        if self.preset == Preset::Full {
            return Ok((0, 0));
        }
        let side = |text: &str| match text.trim() {
            "" => Some(0),
            text => text.parse().ok().filter(|side| *side <= MOST_PIXELS),
        };
        match side(&self.width).zip(side(&self.height)) {
            Some(room) if room != (0, 0) => Ok(room),
            _ => Err(format!("Enter a width and a height of 1 to {MOST_PIXELS} pixels.")),
        }
    }

    /// The size the pictures get, in words.
    fn size_text(&self) -> String {
        let Ok(room) = self.room() else { return String::new() };
        let mut sizes = self.pages.iter().map(|page| size_within(*page, room));
        let first = sizes.next().unwrap_or((0, 0));
        if sizes.all(|size| size == first) {
            format!("Picture size: {} x {} pixels", first.0, first.1)
        } else {
            "Picture size: each page keeps its own shape".to_string()
        }
    }

    /// The file or folder; `None` when nothing is typed. One with no folder goes in `beside`.
    pub(super) fn target(&self, beside: &Path) -> Option<PathBuf> {
        let typed = self.place.trim();
        if typed.is_empty() {
            return None;
        }
        let place = beside.join(typed);
        if self.all || ImageType::of(&place) == Some(self.kind) {
            return Some(place);
        }
        with_ending(place, self.kind)
    }
}

/// The file with this kind's ending after its name; `None` when it has no name.
fn with_ending(file: PathBuf, kind: ImageType) -> Option<PathBuf> {
    let mut name = file.file_name()?.to_os_string();
    name.push(".");
    name.push(kind.ending());
    Some(file.with_file_name(name))
}

/// The files the form asks for; what is wrong with it when it cannot be done.
fn files(app: &App, form: &Form) -> Result<Vec<PageFile>, String> {
    let room = form.room()?;
    let missing =
        if form.all { "You must enter an output folder." } else { "You must enter a file name." };
    let place = form.target(&pictures_folder(app)).ok_or(missing)?;
    if !form.all {
        if place.is_dir() {
            return Err(format!("There is a folder with that name:\n{}", place.display()));
        }
        let page = app.editor.page.clone();
        let size = size_within(full_size(&page), room);
        return Ok(vec![PageFile { page, file: place, size }]);
    }
    let name = scrapbook(app);
    let mut taken = HashSet::new();
    let pages = app.editor.as_project().pages.into_iter().enumerate().map(|(at, one)| {
        let own = format!("{name} - {}", page_file_name(one.name(), at));
        // Two pages can have one name, and some systems do not tell capitals apart.
        let mut free = own.clone();
        let mut count = 1;
        while !taken.insert(free.to_lowercase()) {
            count += 1;
            free = format!("{own} ({count})");
        }
        let file = place.join(format!("{free}.{}", form.kind.ending()));
        let size = size_within(full_size(&one.page), room);
        PageFile { page: one.page, file, size }
    });
    Ok(pages.collect())
}

/// Make the form's files. `overwrite`: those that are there may be replaced.
fn run(app: &mut App, form: Box<Form>, overwrite: bool) {
    let pages = match files(app, &form) {
        Ok(pages) => pages,
        Err(wrong) => {
            let back = Dialog::Publish(PublishDialog::Images(form));
            return app.save.notice(&wrong, Some(back));
        }
    };
    let there = |one: &&PageFile| one.file.exists() && form.agreed.as_ref() != Some(&one.file);
    let there = pages.iter().filter(there).count();
    if there > 0 && !overwrite {
        return open(app, PublishDialog::Replace(form, there));
    }
    let first = pages.first().map(|one| one.file.clone()).unwrap_or_default();
    let place = if form.all { first.parent().unwrap_or(&first).to_path_buf() } else { first };
    let Form { kind, quality, transparent, .. } = *form;
    start(app, Job::Pages { pages, kind, quality, transparent }, place, Some(form));
}

/// Save what is selected in this file.
fn run_png(app: &mut App, file: PathBuf) {
    let (page, objects) = (Box::new(app.editor.page.clone()), app.editor.selection());
    start(app, Job::Objects { page, objects, file: file.clone() }, file, None);
}

/// Start the work on a thread of its own, so that the window goes on.
fn start(app: &mut App, job: Job, place: PathBuf, form: Option<Box<Form>>) {
    let count = job.count();
    if start_work(app, count, place, move |gpu, images, progress| job.run(gpu, images, progress)) {
        open(app, PublishDialog::Working(form));
    }
}

/// Start this work of `count` pages on a thread of its own. Returns whether it is started.
pub(super) fn start_work(
    app: &mut App,
    count: usize,
    place: PathBuf,
    work: impl FnOnce(&mut Gpu, &Images, &Progress) -> Outcome + Send + 'static,
) -> bool {
    let Some((device, queue)) = app.editor.graphics_device() else { return false };
    let (tell, answer) = channel();
    let (progress, images) = (Progress::default(), app.editor.images.clone());
    let answer = Arc::new(Mutex::new(answer));
    let working = Working { progress: progress.clone(), count, place, answer };
    app.publishing.working = Some(working);
    std::thread::spawn(move || {
        // A renderer of its own: the page on the screen is drawn meanwhile.
        let outcome = match Gpu::new(device, queue) {
            Ok(mut gpu) => work(&mut gpu, &images, &progress),
            Err(why) => (0, Err(PublishError::Failed(why))),
        };
        // The app may have been closed.
        let _ = tell.send(outcome);
    });
    true
}

/// Show the box and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, dialog: PublishDialog, fresh: bool) {
    let answered = match dialog {
        PublishDialog::Images(form) => show_form(app, ctx, form, fresh),
        PublishDialog::Browsing(mut form) => {
            let text = if form.all {
                "Pick a folder in the file window."
            } else {
                "Pick a place and a name in the file window."
            };
            let picked = wait_for_file(app, ctx, "Browse", text, fresh);
            if let Some(picked) = &picked {
                if let Some(place) = picked {
                    form.use_place(place);
                    form.agreed = Some(place.clone());
                }
                open(app, PublishDialog::Images(form));
            }
            picked.is_some()
        }
        PublishDialog::Replace(form, count) => {
            let place = form.target(&pictures_folder(app)).unwrap_or_default();
            let text = if form.all {
                format!(
                    "{count} of the pictures are already in this folder:\n{}\n\nDo you want to \
                     overwrite them?",
                    place.display()
                )
            } else {
                replace_question(&place)
            };
            let picked = ask(ctx, &text, fresh);
            match picked {
                Some(true) => run(app, form, true),
                Some(false) => open(app, PublishDialog::Images(form)),
                None => {}
            }
            picked.is_some()
        }
        PublishDialog::PickPng => {
            let text = "Pick a place and a name in the file window.";
            let picked = wait_for_file(app, ctx, "Save As PNG", text, fresh);
            if let Some(picked) = &picked {
                app.save.close();
                // Another ending stays in the name: what is saved is a PNG.
                let is_png = |file: &PathBuf| ImageType::of(file) == Some(ImageType::Png);
                match picked.clone() {
                    Some(file) if is_png(&file) => run_png(app, file),
                    Some(file) => match with_ending(file, ImageType::Png) {
                        Some(file) if file.exists() => {
                            open(app, PublishDialog::ReplacePng(file));
                        }
                        Some(file) => run_png(app, file),
                        None => {}
                    },
                    None => {}
                }
            }
            picked.is_some()
        }
        PublishDialog::ReplacePng(file) => {
            let picked = ask(ctx, &replace_question(&file), fresh);
            match picked {
                Some(true) => run_png(app, file),
                Some(false) => app.save.close(),
                None => {}
            }
            picked.is_some()
        }
        PublishDialog::Working(form) => show_working(app, ctx, form, fresh),
        PublishDialog::Done(text) | PublishDialog::Printed(text) => {
            let sign = Sign::Information;
            let done = save::message(ctx, crate::NAME, sign, &text, &["OK"], fresh).is_some();
            if done {
                app.save.close();
            }
            done
        }
        PublishDialog::Published(made, place, text) => {
            show_published(app, ctx, (made, place, text), fresh)
        }
        PublishDialog::PdfHtml(settings, step) => {
            publish_pdf_html::show(app, ctx, settings, step, fresh)
        }
        PublishDialog::Print(step) => print::show(app, ctx, step, fresh),
    };
    if answered {
        // What it leads to is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
}

pub(super) fn replace_question(file: &Path) -> String {
    format!("This file already exists:\n{}\n\nDo you want to overwrite it?", file.display())
}

pub(super) fn ask(ctx: &egui::Context, text: &str, fresh: bool) -> Option<bool> {
    let buttons = ["Yes", "No"];
    let picked = save::message(ctx, "Confirm", Sign::Question, text, &buttons, fresh);
    picked.map(|picked| picked == 0)
}

/// Wait for the system's file window: what was picked, `Some(None)` for nothing.
pub(super) fn wait_for_file(
    app: &mut App,
    ctx: &egui::Context,
    title: &str,
    text: &str,
    fresh: bool,
) -> Option<Option<PathBuf>> {
    let mut answer = app.publishing.browsing.as_ref().map_or(Some(None), Browsing::answer);
    if answer.is_none() {
        ctx.request_repaint_after(Duration::from_millis(100));
        if box_with_cancel(ctx, title, fresh, |ui| drop(ui.label(words(text)))) {
            answer = Some(None);
        }
    }
    if answer.is_some() {
        app.publishing.browsing = None;
    }
    answer
}

/// A box with a Cancel button. Returns whether it was picked, by Escape too.
pub(super) fn box_with_cancel(
    ctx: &egui::Context,
    title: &str,
    fresh: bool,
    contents: impl FnOnce(&mut Ui),
) -> bool {
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let clicked = save::boxed(ctx, title, |ui| {
        contents(ui);
        save::button_row(ui, &["Cancel"], fresh).is_some()
    });
    clicked || escape
}

/// Show how far the work is, and go on when it is over. Returns whether it is.
fn show_working(app: &mut App, ctx: &egui::Context, form: Option<Box<Form>>, fresh: bool) -> bool {
    let count = app.publishing.working.as_ref().map_or(0, |working| working.count);
    // A title no other box has: one of the same title would have the other's size.
    let polled = poll(app, ctx, "Saving Pictures", ("Saving", "the picture"), fresh);
    let Some((place, saved, result)) = polled else { return false };
    let folder = place.clone();
    let place = place.display();
    let several = form.as_ref().is_some_and(|form| form.all);
    match result {
        Ok(()) if several => {
            let text = match count {
                1 => format!("1 picture was saved in\n{place}"),
                _ => format!("{count} pictures were saved in\n{place}"),
            };
            published(app, PublishedAs::Images, &folder, text);
        }
        Ok(()) => open(app, PublishDialog::Done(format!("The picture was saved as\n{place}"))),
        // With nothing saved there is nothing to tell.
        Err(PublishError::Stopped) if saved == 0 => {}
        Err(PublishError::Stopped) => {
            let text = format!("Stopped. {saved} of {count} pictures were saved in\n{place}");
            open(app, PublishDialog::Done(text));
        }
        Err(PublishError::Failed(why)) => {
            let text = if several {
                format!("{saved} of {count} pictures were saved. Then it went wrong.\n{why}")
            } else {
                format!("The picture could not be saved.\n{why}")
            };
            let back = form.map(|form| Dialog::Publish(PublishDialog::Images(form)));
            app.save.notice(&text, back);
        }
    }
    true
}

/// Show how far the work is, in a box of this title. `doing`: what is done, and what to when it is one
/// page.
/// Once it is over the box is closed: the place, how many pages were saved, and how it ended.
pub(super) fn poll(
    app: &mut App,
    ctx: &egui::Context,
    title: &str,
    (doing, single): (&str, &str),
    fresh: bool,
) -> Option<(PathBuf, usize, Result<(), PublishError>)> {
    let Some(working) = app.publishing.working.clone() else {
        app.save.close();
        return Some((PathBuf::new(), 0, Err(PublishError::Stopped)));
    };
    let answer = working.answer.lock().unwrap_or_else(PoisonError::into_inner).try_recv();
    let outcome = match answer {
        Ok(outcome) => outcome,
        Err(TryRecvError::Disconnected) => {
            (0, Err(PublishError::Failed("The drawing broke off.".to_string())))
        }
        Err(TryRecvError::Empty) => {
            ctx.request_repaint_after(Duration::from_millis(50));
            let (done, count) = (working.progress.done(), working.count);
            let text = if working.progress.stopped() {
                "Stopping...".to_string()
            } else if count > 1 {
                let now = (done * count as f32) as usize + 1;
                format!("{doing} page {} of {count}", now.min(count))
            } else {
                format!("{doing} {single}")
            };
            let cancel = box_with_cancel(ctx, title, fresh, |ui| {
                ui.label(words(&text));
                ui.add_space(8.0);
                ui.add(ProgressBar::new(done).show_percentage());
            });
            if cancel {
                working.progress.stop();
            }
            return None;
        }
    };
    app.publishing.working = None;
    app.save.close();
    let (saved, result) = outcome;
    Some((working.place, saved, result))
}
/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ok,
    Cancel,
    Help,
    Browse,
}

/// Show the window and do what is answered. Returns whether something was.
fn show_form(app: &mut App, ctx: &egui::Context, mut form: Box<Form>, fresh: bool) -> bool {
    let answer = window(ctx, &mut form, true, fresh);
    match answer {
        Some(Answer::Ok) => run(app, form, false),
        Some(Answer::Cancel) => app.save.close(),
        Some(Answer::Browse) => {
            let place = form.target(&pictures_folder(app)).unwrap_or(pictures_folder(app));
            let wanted = if form.all { Wanted::Folder(&place) } else { Wanted::File(&place) };
            browse(app, wanted);
            open(app, PublishDialog::Browsing(form));
        }
        Some(Answer::Help) | None => {
            app.save.keep(Dialog::Publish(PublishDialog::Images(form)));
            if answer.is_some() {
                help::open_topic(app, "Pictures of your pages");
            }
        }
    }
    answer.is_some()
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, dialog: &PublishDialog) {
    match dialog {
        PublishDialog::Images(form) => drop(window(ctx, &mut form.clone(), false, false)),
        PublishDialog::PdfHtml(settings, step) => publish_pdf_html::behind(ctx, settings, step),
        PublishDialog::Print(step) => print::behind(app, ctx, step),
        _ => {}
    }
}

/// The ids of the fields to type in: the file or folder, the width and the height.
pub(super) fn field_ids() -> [Id; 3] {
    ["place", "width", "height"].map(|name| Id::unique(("publish images", name)))
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(ctx: &egui::Context, form: &mut Form, live: bool, fresh: bool) -> Option<Answer> {
    // An open list has its keys to itself.
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    // Enter on a focused button or checkbox is that one's.
    let free = ctx.memory(|memory| memory.focused()).is_none_or(|at| field_ids().contains(&at));
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    let answer = plain_window(ctx, form.title(), WINDOW, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 26.0);
        let mut answer = None;
        ui.scope_builder(UiBuilder::new().max_rect(above), |ui| {
            if group(ui, "Image", |ui| image_group(ui, form)) {
                answer = Some(Answer::Browse);
            }
            ui.add_space(6.0);
            group(ui, "Advanced", |ui| advanced_group(ui, form));
        });
        let button = buttons(ui, foot, &["OK", "Cancel", "Help"]);
        button.map(|at| [Answer::Ok, Answer::Cancel, Answer::Help][at]).or(answer)
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    answer.or(key).filter(|_| live)
}

/// Where the pictures go and how large they are. Returns whether Browse was clicked.
fn image_group(ui: &mut Ui, form: &mut Form) -> bool {
    let [place_id, ..] = field_ids();
    let name = if form.all { "Output folder:" } else { "Output filename:" };
    let clicked = row(ui, name, true, |ui, label| {
        let field = TextEdit::singleline(&mut form.place).id(place_id);
        let width = ui.available_width() - 84.0;
        if ui.add(field.desired_width(width)).labelled_by(label).changed() {
            form.follow_ending();
        }
        ui.button("Browse...").clicked()
    });
    if let Some(preset) = list(ui, "Preset:", true, form.preset, &PRESETS) {
        form.use_preset(preset);
    }
    clicked
}

fn advanced_group(ui: &mut Ui, form: &mut Form) {
    if let Some(kind) = list(ui, "Image type:", true, form.kind, &ImageType::ALL) {
        form.use_kind(kind);
    }
    size_rows(ui, form);
    if form.kind == ImageType::Png {
        let text = "Make background transparent (save as embellishment)";
        ui.add(Checkbox::new(&mut form.transparent, words(text)));
    }
}

/// The rows of the JPEG quality and of the size.
pub(super) fn size_rows(ui: &mut Ui, form: &mut Form) {
    let [_, width_id, height_id] = field_ids();
    let names = QUALITIES.map(|quality| (quality, quality.to_string()));
    let names = names.each_ref().map(|(quality, name)| (*quality, name.as_str()));
    let jpg = form.kind == ImageType::Jpg;
    if let Some(quality) = list(ui, "JPEG quality:", jpg, form.quality, &names) {
        form.quality = quality;
    }
    row(ui, "Width:", form.preset == Preset::Custom, |ui, label| {
        let width = TextEdit::singleline(&mut form.width).id(width_id).desired_width(60.0);
        ui.add(width).labelled_by(label);
        ui.label(words("x"));
        let label = ui.label(words("Height:")).id;
        let height = TextEdit::singleline(&mut form.height).id(height_id).desired_width(60.0);
        ui.add(height).labelled_by(label);
    });
    row(ui, "", true, |ui, _| ui.label(words(&form.size_text())));
}

/// A row with a name and what is set there; greyed when not `enabled`.
pub(super) fn row<T>(
    ui: &mut Ui,
    name: &str,
    enabled: bool,
    contents: impl FnOnce(&mut Ui, Id) -> T,
) -> T {
    let shown = ui.horizontal(|ui| {
        if !enabled {
            ui.disable();
        }
        let (place, _) = ui.allocate_exact_size(vec2(NAMES, 20.0), egui::Sense::hover());
        // A child of its own: the fields start in line, however long the names are.
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let mut child = ui.new_child(UiBuilder::new().max_rect(place).layout(layout));
        let label = child.label(words(name)).id;
        contents(ui, label)
    });
    shown.inner
}

/// A row with a list to pick one of these from. Returns the one picked.
pub(super) fn list<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    enabled: bool,
    now: T,
    all: &[(T, &str)],
) -> Option<T> {
    let shown = all.iter().find(|(one, _)| *one == now).map_or("", |(_, name)| name);
    row(ui, name, enabled, |ui, _| {
        let mut picked = None;
        let list = ComboBox::from_id_salt(name).selected_text(shown).width(140.0);
        let list = list.show_ui(ui, |ui| {
            for (one, name) in all {
                if ui.selectable_label(*one == now, *name).clicked() {
                    picked = Some(*one);
                }
            }
        });
        let label = format!("{name} {shown}");
        list.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, &label));
        picked
    })
}
