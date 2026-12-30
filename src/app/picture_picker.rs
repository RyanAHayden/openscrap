//! Object > Photo, Embellishment and Paper Scrap, Page Settings' Select, and the Change Picture and
//! Select of Properties: the window to choose the picture in, and what is done with it.
//!
//! Embellishments, paper scraps, backgrounds and shapes are chosen from the galleries: their sets at
//! the left, the pictures of the one picked at the right. Photos, and pictures from anywhere else
//! (Browse), are chosen from folders, with shortcuts to the usual ones at the left. Embellishments
//! can also be searched for on the internet, in a tab of their own ([`clipart_search`]), and so can
//! photos ([`stock_photo_search`]). What the original does, and where this differs, is in
//! `research/adding-pictures.md`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Button, Color32, ComboBox, CornerRadius, FontId, Key, Modifiers, Rect, Response,
    RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use super::adjust_to_fit::AdjustToFit;
use super::clipart_search::{self, Clipart};
use super::found_picture::{self, Contrast};
use super::open::{Picture, double_clicked};
use super::page_settings::{self, Settings};
use super::picture_loader::Loader;
use super::picture_properties::preview::Preview;
use super::picture_properties::{self, Properties};
use super::plain_window::{buttons, window as plain_window};
use super::save::{self, Dialog};
use super::stock_photo_search::{self, StockPhotos};
use super::text_properties::Properties as TextProperties;
use super::{App, colours, icons};
use crate::builtin_content::{Content, ContentRoot};
use crate::gallery::{self, ContentKind, GallerySet, PictureFormat};
use crate::model::ItemId;
use crate::project::PictureKind;

/// A small picture's side.
pub(super) const SIDE: f32 = 96.0;
/// How far apart the files are, and the gallery's sets.
pub(super) const FILE: f32 = 139.0;
const SET: f32 = 128.0;
/// How wide the list of sets is, and the bar of shortcuts.
const SETS_WIDE: f32 = 155.0;
const SHORTCUTS_WIDE: f32 = 113.0;
/// What is under the lists: the buttons, and the room over them.
const FOOT: f32 = 37.0;
/// The tabs, and the room under them.
const TABS: f32 = 34.0;

/// Where pictures to add are looked for.
#[derive(Debug, Clone)]
pub struct Pictures {
    /// The `Gallery/Images` folders of the built-in content and of the user's own, with the name
    /// each is shown by.
    galleries: Vec<(&'static str, PathBuf)>,
    /// The user's own pictures and documents folders.
    pub pictures: Option<PathBuf>,
    pub documents: Option<PathBuf>,
    /// The folder the last picture was taken from.
    last: Option<Place>,
    pub(super) loader: Loader,
    /// The search for clipart on the internet.
    pub clipart: Clipart,
    /// The search for photos on the internet.
    pub photos: StockPhotos,
}

impl Default for Pictures {
    fn default() -> Pictures {
        Pictures {
            galleries: Vec::new(),
            pictures: save::user_pictures(),
            documents: save::user_documents(),
            last: None,
            loader: Loader::default(),
            clipart: Clipart::default(),
            photos: StockPhotos::default(),
        }
    }
}

impl Pictures {
    pub(super) fn use_content(&mut self, content: &Content) {
        let named = |name, root: &Option<ContentRoot>| Some((name, root.as_ref()?.gallery()));
        let both =
            [named("Built-in Gallery", &content.builtin), named("My Gallery", &content.user)];
        self.galleries = both.into_iter().flatten().collect();
    }

    /// The galleries' sets with pictures for this, those inside others too.
    fn sets(&self, wanted: Wanted) -> Vec<GallerySet> {
        fn flat(sets: Vec<GallerySet>, into: &mut Vec<GallerySet>) {
            for mut set in sets {
                let inner = std::mem::take(&mut set.sets);
                if !set.pictures.is_empty() {
                    into.push(set);
                }
                flat(inner, into);
            }
        }
        use PictureKind::{Embellishment, PaperScrap};
        let content = match wanted {
            Wanted::New(Embellishment) | Wanted::Change(Embellishment) => {
                ContentKind::Embellishments
            }
            Wanted::New(PaperScrap) | Wanted::Change(PaperScrap) | Wanted::Fill => {
                ContentKind::PaperScraps
            }
            Wanted::Background => ContentKind::Backgrounds,
            Wanted::Shape => ContentKind::Shapes,
            _ => return Vec::new(),
        };
        let mut sets = Vec::new();
        let galleries = gallery::scan_galleries(self.galleries.iter().map(|(_, path)| path));
        for category in galleries.into_iter().filter(|one| one.kind == content) {
            flat(category.sets, &mut sets);
        }
        sets
    }

    /// The shortcuts at the left of the folders: name, icon and place.
    fn shortcuts(&self) -> [(&'static str, icons::Icon, Option<Place>); 4] {
        let folder = |path: Option<PathBuf>| path.filter(|path| path.is_dir()).map(Place::Folder);
        let documents = || folder(self.documents.clone());
        let mut there = self.galleries.clone();
        there.retain(|(_, path)| path.is_dir());
        let gallery = match there.as_slice() {
            [] => None,
            [(_, one)] => folder(Some(one.join("Photos"))).or(folder(Some(one.clone()))),
            _ => self.all_galleries(),
        };
        [
            ("My Pictures", icons::pictures_folder, folder(self.pictures.clone()).or(documents())),
            ("Gallery", icons::gallery, gallery),
            ("My Documents", icons::documents_folder, documents()),
            ("My Computer", icons::computer, Some(Place::Computer)),
        ]
    }

    /// The galleries there are, when there is more than one: what the Gallery shortcut shows then.
    fn all_galleries(&self) -> Option<Place> {
        let mut there = self.galleries.clone();
        there.retain(|(_, path)| path.is_dir());
        (there.len() > 1).then_some(Place::Galleries(there))
    }

    /// The name of the gallery whose own folder this is.
    fn gallery_name(&self, place: &Place) -> Option<&'static str> {
        let Place::Folder(folder) = place else { return None };
        self.galleries.iter().find(|(_, path)| path == folder).map(|(name, _)| *name)
    }

    /// What this place is called: a gallery has its own name, not its folder's.
    fn name(&self, place: &Place) -> String {
        self.gallery_name(place).map_or_else(|| place.name(), str::to_string)
    }

    /// One level up: from a gallery to all of them, when there are several.
    fn up(&self, place: &Place) -> Option<Place> {
        let galleries = self.gallery_name(place).and_then(|_| self.all_galleries());
        galleries.or_else(|| place.up())
    }

    /// The folder to start in: the last one used, else the user's pictures.
    fn start(&self) -> Place {
        let last = self.last.clone().filter(|last| match last {
            Place::Folder(path) => path.is_dir(),
            Place::Galleries(_) | Place::Computer => true,
        });
        let first = || self.shortcuts().into_iter().find_map(|(_, _, place)| place);
        last.or_else(first).unwrap_or(Place::Computer)
    }
}

/// What the folders window can show.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    Folder(PathBuf),
    /// Several galleries: a folder for each, and the photos of all.
    Galleries(Vec<(&'static str, PathBuf)>),
    /// The drives.
    Computer,
}

impl Place {
    fn name(&self) -> String {
        match self {
            Place::Folder(path) => {
                path.file_name().map_or(path.display().to_string(), |n| n.display().to_string())
            }
            Place::Galleries(_) => "Gallery".to_string(),
            Place::Computer => "My Computer".to_string(),
        }
    }

    fn up(&self) -> Option<Place> {
        match self {
            Place::Folder(path) => {
                Some(path.parent().map_or(Place::Computer, |up| Place::Folder(up.to_path_buf())))
            }
            Place::Galleries(_) | Place::Computer => None,
        }
    }

    /// The folders in it and then its picture files, each by name. Hidden ones are left out.
    fn entries(&self) -> Result<Vec<Entry>, String> {
        let path = match self {
            Place::Folder(path) => path,
            Place::Galleries(all) => return Ok(in_galleries(all)),
            Place::Computer => return Ok(drives()),
        };
        let read = std::fs::read_dir(path).map_err(|why| format!("{}: {why}", path.display()))?;
        let mut entries: Vec<Entry> = read
            .flatten()
            .filter_map(|entry| {
                let (path, name) = (entry.path(), entry.file_name().display().to_string());
                let folder = path.is_dir();
                let picture = PictureFormat::from_path(&path).is_some() && path.is_file();
                let shown = !name.starts_with('.') && (folder || picture);
                shown.then_some(Entry { name, path, folder })
            })
            .collect();
        entries.sort_by_cached_key(|one| (!one.folder, one.name.to_lowercase()));
        Ok(entries)
    }
}

/// A folder for each of these galleries, and then what is in their Photos folders, folders first.
fn in_galleries(all: &[(&'static str, PathBuf)]) -> Vec<Entry> {
    let folder = |(name, path): &(&str, PathBuf)| Entry {
        name: name.to_string(),
        path: path.clone(),
        folder: true,
    };
    let photos = all.iter().flat_map(|(_, path)| {
        // A gallery without photos has no such folder.
        Place::Folder(path.join("Photos")).entries().unwrap_or_default()
    });
    let mut entries: Vec<Entry> = all.iter().map(folder).chain(photos).collect();
    entries.sort_by_key(|one| !one.folder);
    entries
}

/// The drives of this computer. Off Windows: the user's home, the whole disk, and what is plugged
/// in (a camera's card).
fn drives() -> Vec<Entry> {
    let entry = |name: String, path: PathBuf| Entry { name, path, folder: true };
    if cfg!(windows) {
        let letters = (b'A'..=b'Z').map(|letter| format!("{}:\\", char::from(letter)));
        let there = letters.filter(|drive| Path::new(drive).is_dir());
        return there.map(|drive| entry(format!("({})", &drive[..2]), drive.into())).collect();
    }
    let mut found = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if let Some(home) = home.clone().filter(|home| home.is_dir()) {
        found.push(entry("Home".to_string(), home));
    }
    found.push(entry("File System".to_string(), "/".into()));
    let user = home.as_deref().and_then(Path::file_name).unwrap_or_default();
    for mounts in [Path::new("/run/media").join(user), Path::new("/media").join(user)]
        .into_iter()
        .chain(cfg!(target_os = "macos").then(|| PathBuf::from("/Volumes")))
    {
        let there = std::fs::read_dir(mounts).into_iter().flatten().flatten();
        let mut there: Vec<PathBuf> = there.map(|one| one.path()).collect();
        there.sort();
        found.extend(there.into_iter().filter(|path| path.is_dir()).map(|path| {
            let name = path.file_name().unwrap_or_default().display().to_string();
            entry(name, path)
        }));
    }
    found
}

/// A file or a folder in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    name: String,
    path: PathBuf,
    folder: bool,
}

/// What the picture is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wanted {
    /// A new item of this kind.
    New(PictureKind),
    /// This empty photo frame.
    Frame(ItemId),
    /// The page's background, for the Page Settings window.
    Background,
    /// Another picture for an item of this kind, for its Properties window.
    Change(PictureKind),
    /// The shape that cuts a picture, for the same.
    Shape,
    /// The picture or pattern a text is filled with, for its Properties window.
    Fill,
}

/// The window that is shown after this one: the one it was opened from, or what is asked next.
#[derive(Debug, Clone, PartialEq)]
enum Back {
    Settings(Box<Settings>),
    Properties(Box<Properties>),
    Text(Box<TextProperties>),
    Adjust(Box<AdjustToFit>),
}

impl Back {
    fn show(self, app: &mut App) {
        match self {
            Back::Settings(settings) => page_settings::back_to(app, settings),
            Back::Properties(properties) => app.save.show(Dialog::Properties(properties)),
            Back::Text(properties) => app.save.show(Dialog::Text(properties)),
            Back::Adjust(fit) => app.save.show(Dialog::AdjustToFit(fit)),
        }
    }
}

impl Wanted {
    fn title(self) -> &'static str {
        use PictureKind::{Embellishment, PaperScrap};
        match self {
            Wanted::New(Embellishment) | Wanted::Change(Embellishment) => "Select Embellishment",
            Wanted::New(PaperScrap) | Wanted::Change(PaperScrap) => "Select Paper Scrap",
            Wanted::Background => "Select Background",
            Wanted::Shape => "Select Shape",
            Wanted::Fill => "Select Image/Pattern",
            _ => "Select Photo",
        }
    }
}

impl Picker {
    /// The help's topic for this window: the one about what the picture is for.
    pub(super) fn help_topic(&self) -> &'static str {
        match self.wanted {
            Wanted::Background => "Page Settings",
            Wanted::Shape => "Picture Properties",
            Wanted::Fill => "Text Properties",
            Wanted::New(_) | Wanted::Frame(_) | Wanted::Change(_) => "Adding pictures",
        }
    }
}

/// Where the files shown come from.
#[derive(Debug, Clone, PartialEq)]
enum View {
    /// The gallery's sets, and which is picked.
    Gallery { sets: Arc<Vec<GallerySet>>, set: usize },
    /// A folder, and those shown before it.
    Folders { place: Place, before: Vec<Place> },
    /// The search for clipart on the internet.
    Clipart,
    /// The search for photos there.
    StockPhotos,
}

impl View {
    /// The name of the tab this is, when it is a search on the internet.
    fn online(&self) -> Option<&'static str> {
        match self {
            View::Gallery { .. } | View::Folders { .. } => None,
            View::Clipart => Some(clipart_search::TAB),
            View::StockPhotos => Some(stock_photo_search::TAB),
        }
    }
}

/// The window: what is shown and picked in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Picker {
    wanted: Wanted,
    /// The Page Settings or Properties window it was opened from.
    back: Option<Back>,
    view: View,
    /// What the other tab shows, when there are tabs.
    other: Option<View>,
    files: Arc<Vec<Entry>>,
    /// Why the folder cannot be shown.
    unread: Option<String>,
    picked: Option<usize>,
    /// Whether to scroll to the picked one.
    follow: bool,
    /// A number of this list's own: each starts at its top.
    list: u64,
    /// The same for the list of sets, which stays the same one while the window is open.
    sets_list: u64,
}

impl Picker {
    fn new(wanted: Wanted, view: View, loader: &Loader) -> Picker {
        let mut picker = Picker {
            wanted,
            back: None,
            view,
            other: None,
            files: Arc::default(),
            unread: None,
            picked: None,
            follow: false,
            list: 0,
            sets_list: 0,
        };
        picker.list_files(loader);
        picker.sets_list = picker.list;
        picker
    }

    /// Find the files of what is shown now.
    fn list_files(&mut self, loader: &Loader) {
        static LISTS: AtomicU64 = AtomicU64::new(0);
        self.list = LISTS.fetch_add(1, Ordering::Relaxed);
        self.picked = None;
        loader.start_over();
        let files = match &self.view {
            View::Gallery { sets, set } => {
                let pictures = sets.get(*set).map(|set| set.pictures.as_slice());
                let pictures = pictures.unwrap_or_default().iter();
                Ok(pictures
                    .map(|one| Entry {
                        name: one.name.clone(),
                        path: one.path.clone(),
                        folder: false,
                    })
                    .collect())
            }
            View::Folders { place, .. } => place.entries(),
            View::Clipart | View::StockPhotos => Ok(Vec::new()),
        };
        self.unread = files.as_ref().err().cloned();
        self.files = Arc::new(files.unwrap_or_default());
    }

    /// Show this place; Back returns to the one shown now.
    fn go(&mut self, to: Place, loader: &Loader) {
        if let View::Folders { place, before } = &mut self.view {
            if *place != to {
                before.push(std::mem::replace(place, to));
            }
            self.list_files(loader);
        }
    }

    fn back(&mut self, loader: &Loader) {
        if let View::Folders { place, before } = &mut self.view
            && let Some(last) = before.pop()
        {
            *place = last;
            self.list_files(loader);
        }
    }

    /// Move the pick by this many, if there is one there.
    fn step(&mut self, by: isize) {
        let to = self.picked.map_or(Some(0), |at| at.checked_add_signed(by));
        if let Some(to) = to.filter(|to| *to < self.files.len()) {
            self.picked = Some(to);
            self.follow = true;
        }
    }
}

/// Ask for the picture of a new item of this kind.
pub(super) fn add(app: &mut App, kind: PictureKind) {
    app.editor.end_drag();
    let mut picker = from_gallery(app, Wanted::New(kind));
    picker.other = online(kind);
    app.save.show(Dialog::Pictures(picker));
}

/// The search on the internet for pictures of this kind.
fn online(kind: PictureKind) -> Option<View> {
    match kind {
        PictureKind::Embellishment => Some(View::Clipart),
        PictureKind::Photo => Some(View::StockPhotos),
        _ => None,
    }
}

/// Ask for another picture for these properties of an item of this kind, and then show them again.
pub(super) fn change(app: &mut App, kind: PictureKind, properties: Box<Properties>) {
    let mut picker = from_gallery(app, Wanted::Change(kind));
    picker.other = online(kind);
    picker.back = Some(Back::Properties(properties));
    app.save.show(Dialog::Pictures(picker));
}

/// Ask for the shape of these properties, and then show them again.
pub(super) fn shape(app: &mut App, properties: Box<Properties>) {
    let mut picker = from_gallery(app, Wanted::Shape);
    picker.back = Some(Back::Properties(properties));
    app.save.show(Dialog::Pictures(picker));
}

/// Ask for the picture or pattern to fill this text with, and then show its properties again.
pub(super) fn fill_text(app: &mut App, properties: Box<TextProperties>) {
    let mut picker = from_gallery(app, Wanted::Fill);
    picker.back = Some(Back::Text(properties));
    app.save.show(Dialog::Pictures(picker));
}

/// Ask for the background picture of these page settings, and then show them again.
pub(super) fn background(app: &mut App, settings: Box<Settings>) {
    let picker = from_gallery(app, Wanted::Background);
    app.save.show(Dialog::Pictures(Picker { back: Some(Back::Settings(settings)), ..picker }));
}

/// The window on the gallery's sets for this, or on a folder when there are none.
fn from_gallery(app: &App, wanted: Wanted) -> Picker {
    let sets = app.pictures.sets(wanted);
    let view = if sets.is_empty() {
        View::Folders { place: app.pictures.start(), before: Vec::new() }
    } else {
        View::Gallery { sets: Arc::new(sets), set: 0 }
    };
    Picker::new(wanted, view, &app.pictures.loader)
}

/// Ask for the photo of this empty photo frame.
pub(super) fn fill(app: &mut App, frame: ItemId) {
    app.editor.end_drag();
    let view = View::Folders { place: app.pictures.start(), before: Vec::new() };
    let mut picker = Picker::new(Wanted::Frame(frame), view, &app.pictures.loader);
    picker.other = Some(View::StockPhotos);
    app.save.show(Dialog::Pictures(picker));
}

/// What was done in the window.
enum Answer {
    Ok,
    Cancel,
    Browse,
    Set(usize),
    /// The other tab.
    Tab,
    /// More of what the search found.
    More,
    Go(Place),
    Back,
}

/// Show the window and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut picker: Picker, fresh: bool) {
    let answer = window(&app.pictures, ctx, &mut picker, true, fresh);
    if answer.is_some() {
        // What it leads to is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
    let downloaded = app.pictures.clipart.take_file();
    if let Some(file) = downloaded.or_else(|| app.pictures.photos.take_file()) {
        ctx.request_repaint();
        return use_file(app, ctx, picker, &file);
    }
    let loader = &app.pictures.loader;
    match answer {
        None => {}
        Some(Answer::Cancel) => {
            app.pictures.clipart.leave();
            app.pictures.photos.leave();
            return match picker.back {
                Some(back) => back.show(app),
                None => app.save.leave(),
            };
        }
        Some(Answer::Ok) => match picker.picked.and_then(|at| picker.files.get(at)).cloned() {
            None => {
                return app.save.notice("Please select a file.", Some(Dialog::Pictures(picker)));
            }
            Some(Entry { path, folder: true, .. }) => picker.go(Place::Folder(path), loader),
            Some(Entry { path, .. }) => return use_file(app, ctx, picker, &path),
        },
        Some(Answer::Browse) => {
            let view = View::Folders { place: app.pictures.start(), before: Vec::new() };
            let (back, other) = (picker.back, picker.other);
            picker = Picker { back, other, ..Picker::new(picker.wanted, view, loader) };
        }
        Some(Answer::Set(picked)) => {
            if let View::Gallery { set, .. } = &mut picker.view
                && *set != picked
            {
                *set = picked;
                picker.list_files(loader);
            }
        }
        Some(Answer::Tab) => {
            if let Some(other) = &mut picker.other {
                std::mem::swap(&mut picker.view, other);
                match (&picker.view, &*other) {
                    (View::Clipart, _) => app.pictures.clipart.open(),
                    (View::StockPhotos, _) => app.pictures.photos.open(),
                    (_, View::StockPhotos) => app.pictures.photos.leave(),
                    _ => app.pictures.clipart.leave(),
                }
                picker.list_files(loader);
            }
        }
        Some(Answer::More) if picker.view == View::StockPhotos => {
            app.pictures.photos.load_more(ctx);
        }
        Some(Answer::More) => app.pictures.clipart.load_more(ctx),
        Some(Answer::Go(place)) => picker.go(place, loader),
        Some(Answer::Back) => picker.back(loader),
    }
    app.save.keep(Dialog::Pictures(picker));
}

/// Put the picked file where it is wanted. A new item's properties are shown first, and which part of
/// it an empty photo frame gets is asked.
fn use_file(app: &mut App, ctx: &egui::Context, mut picker: Picker, file: &Path) {
    // As it is now, to come back to when the file turns out to be broken.
    let now = Box::new(picker.clone());
    let done = match (picker.wanted, &mut picker.back) {
        (Wanted::New(kind), back) => picture_properties::of_new(app, ctx, kind, file, now)
            .map(|properties| *back = Some(Back::Properties(properties))),
        (Wanted::Frame(frame), back) => AdjustToFit::new(app, ctx, frame, file, now)
            .map(|fit| *back = Some(Back::Adjust(Box::new(fit)))),
        (Wanted::Change(_), Some(Back::Properties(one))) => {
            one.change_picture(&app.editor, ctx, file, now)
        }
        (Wanted::Shape, Some(Back::Properties(one))) => one.use_shape(ctx, file),
        (_, Some(Back::Settings(one))) => one.use_file(ctx, file),
        (_, Some(Back::Text(one))) => one.use_image(&app.editor, ctx, file),
        // These are only asked for by those windows.
        (Wanted::Background | Wanted::Change(_) | Wanted::Shape | Wanted::Fill, _) => Ok(()),
    };
    if let Err(why) = done {
        return not_added(app, ctx, picker, &why);
    }
    if let View::Folders { place, .. } = picker.view {
        app.pictures.last = Some(place);
    }
    match picker.back {
        Some(back) => back.show(app),
        None => app.save.close(),
    }
}

/// Say why the picked file is not used, over the window it was picked in.
pub(super) fn not_added(app: &mut App, ctx: &egui::Context, picker: Picker, why: &str) {
    let text = format!("The picture could not be added.\n{why}");
    app.save.notice(&text, Some(Dialog::Pictures(picker)));
    ctx.request_repaint();
}

/// The window this preview's picture was picked in, and why the picture could not be read, once that
/// is known. Once it is read, that window is let go.
pub(super) fn unreadable(
    preview: &Preview,
    picked_in: &mut Option<Box<Picker>>,
) -> Option<(Picker, String)> {
    let read = preview.read()?;
    let picker = picked_in.take()?;
    read.err().map(|why| (*picker, why))
}

/// The window as it stands, under a box that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, picker: &Picker) {
    window(&app.pictures, ctx, &mut picker.clone(), false, false);
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(
    pictures: &Pictures,
    ctx: &egui::Context,
    picker: &mut Picker,
    live: bool,
    fresh: bool,
) -> Option<Answer> {
    // Read before the list sees them. An open Look in list has its keys to itself.
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    let consume = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let escape = keys && consume(Key::Escape);
    // A search types its words with the other keys.
    let keys = keys && picker.view.online().is_none();
    let pressed = |key| keys && consume(key);
    let steps = [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown].map(pressed);
    let up = pressed(Key::Backspace);
    let enter = keys && ctx.input(|input| input.key_pressed(Key::Enter));

    let folders = matches!(picker.view, View::Folders { .. });
    let size = if folders { vec2(718.0, 519.0) } else { vec2(774.0, 508.0) };
    let size = size + vec2(0.0, if picker.other.is_some() { TABS } else { 0.0 });
    let (picked, button) = plain_window(ctx, picker.wanted.title(), size, |ui| {
        let mut all = ui.max_rect();
        let mut button = None;
        if let Some(other) = &picker.other {
            let row = all.with_max_y(all.top() + TABS);
            button = tabs(ui, row, &picker.view, other).then_some(Answer::Tab);
            all.min.y = row.bottom();
        }
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - FOOT);
        let foot = foot.with_min_y(foot.bottom() - 26.0);
        let picked =
            ui.scope_builder(UiBuilder::new().max_rect(above), |ui| match picker.view.clone() {
                View::Gallery { sets, set } => {
                    gallery_view(ui, pictures, picker, &sets, set, steps)
                }
                View::Folders { place, before } => {
                    folders_view(ui, pictures, picker, &place, !before.is_empty(), steps)
                }
                View::Clipart => {
                    clipart_search::view(ui, &pictures.clipart);
                    None
                }
                View::StockPhotos => {
                    let frame = matches!(picker.wanted, Wanted::Frame(_));
                    stock_photo_search::view(ui, &pictures.photos, frame);
                    None
                }
            });
        let online = picker.view.online().is_some();
        let place = Rect::from_min_size(foot.min, vec2(84.0, 26.0));
        if online {
            let there = match picker.view {
                View::StockPhotos => pictures.photos.more(),
                _ => pictures.clipart.more(),
            };
            let more = Button::new("Load More");
            ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
                let more = more.min_size(place.size());
                if ui.add_enabled(there, more).clicked() {
                    button = Some(Answer::More);
                }
            });
        } else if !folders && ui.put(place, Button::new("Browse...")).clicked() {
            button = Some(Answer::Browse);
        }
        // A click on what was found adds it: there is nothing to say OK to.
        let names: &[&str] = if online { &["Cancel"] } else { &["OK", "Cancel"] };
        match buttons(ui, foot, names) {
            Some(0) if !online => button = Some(Answer::Ok),
            Some(_) => button = Some(Answer::Cancel),
            None => {}
        }
        (picked.inner, button)
    });
    if !live {
        return None;
    }
    let up = match &picker.view {
        View::Folders { place, .. } if up => pictures.up(place).map(Answer::Go),
        _ => None,
    };
    // Enter on a focused button or place is that one's, and opens a focused Look in list.
    let enter = enter && !egui::Popup::is_any_open(ctx);
    button.or(picked).or(escape.then_some(Answer::Cancel)).or(up).or(enter.then_some(Answer::Ok))
}

/// The two tabs: the pictures of this computer, and the search on the internet. Whether the one that is
/// not shown was clicked.
fn tabs(ui: &mut Ui, row: Rect, shown: &View, other: &View) -> bool {
    let (own, online) = if shown.online().is_some() { (other, shown) } else { (shown, other) };
    let own = if matches!(own, View::Folders { .. }) { "Folders" } else { "Gallery" };
    let mut clicked = false;
    let line = row.bottom() - 9.0;
    let colours = colours::windows::of(ui.ctx());
    let edge = Stroke::new(1.0, colours.edge);
    ui.painter().hline(row.x_range(), line, edge);
    for (at, name) in [own, online.online().unwrap_or_default()].into_iter().enumerate() {
        let here = (at == 1) == shown.online().is_some();
        let left = row.left() + 114.0 * at as f32;
        let place = Rect::from_min_max(pos2(left, row.top()), pos2(left + 110.0, line));
        let response = ui.interact(place, ui.scope_id().with(name), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Tab, true, here, name));
        let face = if here || response.hovered() { colours.front } else { colours.back };
        ui.painter().rect(place, CornerRadius::ZERO, face, edge, StrokeKind::Inside);
        if here {
            // Open to what is under it.
            let foot = place.shrink2(vec2(1.0, 0.0)).x_range();
            ui.painter().hline(foot, line - 0.5, Stroke::new(1.5, face));
        }
        label(ui, place.center(), Align2::CENTER_CENTER, name);
        focus_line(ui, &response, place.shrink(2.0));
        clicked |= response.clicked() && !here;
    }
    clicked
}

fn label(ui: &Ui, at: egui::Pos2, align: Align2, text: &str) {
    let ink = colours::windows::of(ui.ctx()).words;
    ui.painter().text(at, align, text, FontId::proportional(12.0), ink);
}

/// A white box with an edge, a dark one in Dark Mode; what is put in it is a little inside.
pub(super) fn white(ui: &Ui, at: Rect) -> Rect {
    let colours = colours::windows::of(ui.ctx());
    let edge = Stroke::new(1.0, colours.edge);
    ui.painter().rect(at, CornerRadius::ZERO, colours.field, edge, StrokeKind::Inside);
    at.shrink(2.0)
}

/// The gallery: its sets at the left, the files of the one picked at the right.
fn gallery_view(
    ui: &mut Ui,
    pictures: &Pictures,
    picker: &mut Picker,
    sets: &[GallerySet],
    picked: usize,
    steps: [bool; 4],
) -> Option<Answer> {
    let all = ui.max_rect();
    let (left, right) = all.split_left_right_at_x(all.left() + SETS_WIDE);
    let right = right.with_min_x(right.left() + 10.0);
    label(ui, left.min, Align2::LEFT_TOP, "Category");
    label(ui, right.min, Align2::LEFT_TOP, "Files");
    let top = all.top() + 18.0;
    let inside = white(ui, left.with_min_y(top));
    let mut answer = None;
    ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| {
        ui.set_clip_rect(inside.intersect(ui.clip_rect()));
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let area = ScrollArea::vertical().id_salt(("sets", picker.sets_list)).auto_shrink(false);
        area.show_rows(ui, SET, sets.len(), |ui, shown| {
            for at in shown {
                let size = vec2(ui.available_width(), SET);
                let (place, _) = ui.allocate_exact_size(size, Sense::hover());
                let set = &sets[at];
                let icon = set.icon.as_ref().or(set.pictures.first().map(|one| &one.path));
                let picture = icon.map(|icon| pictures.loader.get(ui.ctx(), icon, SIDE as u32));
                let face = Face::Picture(picture.unwrap_or(Picture::Missing));
                if tile(ui, place, ("set", at), &set.name, &face, picked == at, true).clicked() {
                    answer = Some(Answer::Set(at));
                }
            }
        });
    });
    files(ui, right.with_min_y(top), pictures, picker, steps).or(answer)
}

/// The folders: shortcuts at the left, the folder shown over its files at the right.
fn folders_view(
    ui: &mut Ui,
    pictures: &Pictures,
    picker: &mut Picker,
    place: &Place,
    can_go_back: bool,
    steps: [bool; 4],
) -> Option<Answer> {
    let all = ui.max_rect();
    let left = all.left() + SHORTCUTS_WIDE + 7.0;
    let mut answer = None;
    let shortcuts = pictures.shortcuts();

    let row = Rect::from_min_max(pos2(left, all.top()), pos2(all.right(), all.top() + 24.0));
    label(ui, row.left_center() - vec2(6.0, 0.0), Align2::RIGHT_CENTER, "Look in:");
    let list = row.with_max_x(row.right() - 76.0);
    ui.scope_builder(UiBuilder::new().max_rect(list), |ui| {
        let above = std::iter::successors(Some(place.clone()), |one| pictures.up(one));
        let mut above: Vec<Place> = above.collect();
        above.reverse();
        let shown = ComboBox::from_id_salt("look in")
            .selected_text(pictures.name(place))
            .width(list.width() - 8.0)
            .truncate()
            .show_ui(ui, |ui| {
                for (depth, one) in above.iter().enumerate() {
                    let name = format!("{}{}", "    ".repeat(depth), pictures.name(one));
                    if ui.selectable_label(one == place, name).clicked() {
                        answer = Some(Answer::Go(one.clone()));
                    }
                }
                ui.separator();
                for (name, _, to) in shortcuts.iter().take(3) {
                    if let Some(to) = to
                        && ui.selectable_label(to == place, *name).clicked()
                    {
                        answer = Some(Answer::Go(to.clone()));
                    }
                }
            });
        let name = pictures.name(place);
        let info = || WidgetInfo::labeled(Role::ComboBox, true, format!("Look in: {name}"));
        shown.response.widget_info(info);
    });
    let small = |from_right: f32| {
        Rect::from_min_size(pos2(row.right() - from_right, row.top()), vec2(30.0, 24.0))
    };
    if arrow(ui, small(66.0), icons::back, "Back", can_go_back).clicked() {
        answer = Some(Answer::Back);
    }
    let up = pictures.up(place);
    if arrow(ui, small(30.0), icons::folder_up, "Up One Level", up.is_some()).clicked() {
        answer = up.map(Answer::Go);
    }

    let lists = all.with_min_y(row.bottom() + 9.0);
    let bar = lists.with_max_x(lists.left() + SHORTCUTS_WIDE);
    let edge = Stroke::new(1.0, colours::windows::of(ui.ctx()).edge);
    ui.painter().rect_stroke(bar, CornerRadius::ZERO, edge, StrokeKind::Inside);
    for (at, (name, icon, to)) in shortcuts.iter().enumerate() {
        let size = vec2(bar.width() - 4.0, 60.0);
        let button = Rect::from_min_size(bar.min + vec2(2.0, 2.0 + 60.0 * at as f32), size);
        if shortcut(ui, button, name, *icon, to.is_some(), to.as_ref() == Some(place)).clicked() {
            answer = to.clone().map(Answer::Go);
        }
    }
    files(ui, lists.with_min_x(left), pictures, picker, steps).or(answer)
}

fn arrow(ui: &mut Ui, at: Rect, icon: icons::Icon, name: &str, enabled: bool) -> Response {
    let response = ui
        .scope_builder(UiBuilder::new().max_rect(at), |ui| {
            ui.add_enabled(enabled, Button::new("").min_size(at.size()))
        })
        .inner;
    let place = Rect::from_center_size(at.center(), vec2(icons::SIZE, icons::SIZE));
    icons::draw(ui.painter(), place, icon, enabled);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    response.on_hover_text(name)
}

/// A place in the bar at the left.
fn shortcut(
    ui: &mut Ui,
    at: Rect,
    name: &str,
    icon: icons::Icon,
    there: bool,
    shown: bool,
) -> Response {
    let sense = if there { Sense::click() } else { Sense::hover() };
    let response = ui.interact(at, ui.scope_id().with(name), sense);
    response.widget_info(|| WidgetInfo::selected(Role::Button, there, shown, name));
    let colours = colours::windows::of(ui.ctx());
    if shown || response.hovered() && there {
        let face = if shown { colours.front } else { colours.place_hovered };
        let edge = Stroke::new(1.0, colours.edge);
        ui.painter().rect(at, CornerRadius::ZERO, face, edge, StrokeKind::Inside);
    }
    focus_line(ui, &response, at);
    let place = Rect::from_center_size(at.center_top() + vec2(0.0, 22.0), vec2(32.0, 32.0));
    icons::draw(ui.painter(), place, icon, there);
    let ink = if there { colours.words } else { colours.missing };
    let font = FontId::proportional(12.0);
    ui.painter().text(at.center_bottom() - vec2(0.0, 11.0), Align2::CENTER_CENTER, name, font, ink);
    response
}

fn focus_line(ui: &Ui, response: &Response, at: Rect) {
    if response.has_focus() {
        let line = Stroke::new(1.0, colours::windows::of(ui.ctx()).words);
        ui.painter().rect_stroke(at.shrink(1.0), CornerRadius::ZERO, line, StrokeKind::Inside);
    }
}

/// The files, in rows. Double-clicking one is OK.
fn files(
    ui: &mut Ui,
    at: Rect,
    pictures: &Pictures,
    picker: &mut Picker,
    steps: [bool; 4],
) -> Option<Answer> {
    let inside = white(ui, at);
    let columns = ((inside.width() - 12.0) / FILE).floor().max(1.0) as usize;
    let across = columns as isize;
    for (stepped, by) in steps.into_iter().zip([-1, 1, -across, across]) {
        if stepped {
            picker.step(by);
        }
    }
    if picker.files.is_empty() {
        let none = "There are no pictures in this folder.".to_string();
        let text = picker.unread.as_ref().map(|why| format!("This folder cannot be shown.\n{why}"));
        ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| {
            ui.centered_and_justified(|ui| {
                let ink = colours::windows::of(ui.ctx()).words;
                ui.label(RichText::new(text.unwrap_or(none)).size(13.0).color(ink));
            });
        });
        return None;
    }
    let follow = picker.picked.filter(|_| std::mem::take(&mut picker.follow));
    let mut answer = None;
    ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| {
        ui.set_clip_rect(inside.intersect(ui.clip_rect()));
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let area = ScrollArea::vertical().id_salt(("files", picker.list)).auto_shrink(false);
        let list = picker.files.clone();
        area.show_rows(ui, FILE, list.len().div_ceil(columns), |ui, shown| {
            let size = vec2(ui.available_width(), FILE * shown.len() as f32);
            let (rows, _) = ui.allocate_exact_size(size, Sense::hover());
            let place = |at: usize| {
                let row = (at / columns) as f32 - shown.start as f32;
                let corner = rows.min + vec2((at % columns) as f32 * FILE, row * FILE);
                Rect::from_min_size(corner, vec2(FILE, FILE))
            };
            if let Some(at) = follow {
                ui.scroll_to_rect(place(at), None);
            }
            let drives = picker.view_is_computer();
            for at in shown.start * columns..(shown.end * columns).min(list.len()) {
                let one = &list[at];
                let face = match one.folder {
                    true => Face::Icon(if drives { icons::drive } else { icons::folder }),
                    false => Face::Picture(pictures.loader.get(ui.ctx(), &one.path, SIDE as u32)),
                };
                let picked = picker.picked == Some(at);
                let response =
                    tile(ui, place(at), (picker.list, at), &one.name, &face, picked, false);
                if response.clicked() {
                    picker.picked = Some(at);
                }
                if double_clicked(&response) {
                    answer = Some(Answer::Ok);
                }
                response.on_hover_text(one.path.display().to_string());
            }
        });
    });
    answer
}

impl Picker {
    fn view_is_computer(&self) -> bool {
        matches!(&self.view, View::Folders { place: Place::Computer, .. })
    }
}

/// What a tile shows over its name.
pub(super) enum Face {
    Picture(Picture),
    /// One from the internet.
    Found(Picture, Contrast),
    Icon(icons::Icon),
}

/// Draw a small picture with its name under it, here. A click shows as picked at once. `quiet`:
/// only the name shows that it is picked, as in the list of sets.
pub(super) fn tile(
    ui: &mut Ui,
    place: Rect,
    id: impl egui::AsIdSalt,
    name: &str,
    face: &Face,
    picked: bool,
    quiet: bool,
) -> Response {
    let top = pos2((place.center().x - SIDE / 2.0).floor(), place.top() + 5.0);
    let frame = Rect::from_min_size(top, vec2(SIDE, SIDE));
    let name_at = pos2(place.center().x, frame.bottom() + 10.0);
    let hot = Rect::from_min_max(frame.min, pos2(frame.right(), name_at.y + 8.0));
    let response = ui.interact(hot, ui.scope_id().with(id), Sense::click());
    let picked = picked || response.clicked();
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, enabled, picked, name));

    let painter = ui.painter();
    match face {
        Face::Picture(Picture::Shown(texture)) => {
            let shown = Rect::from_center_size(frame.center(), texture.resolution_vec2());
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id(), shown, whole, Color32::WHITE);
        }
        Face::Picture(Picture::NotRead) => {}
        Face::Picture(Picture::Missing) => {
            let icon = Rect::from_center_size(frame.center(), vec2(32.0, 32.0));
            icons::draw(painter, icon, icons::photo, false);
        }
        Face::Found(picture, contrast) => found_picture::draw(ui, frame, picture, *contrast),
        Face::Icon(icon) => {
            let at = Rect::from_center_size(frame.center(), vec2(32.0, 32.0));
            icons::draw(painter, at, *icon, true);
        }
    }
    let colours = colours::windows::of(ui.ctx());
    let edge = Stroke::new(1.0, colours.picture_edge);
    painter.rect_stroke(frame, CornerRadius::ZERO, edge, StrokeKind::Outside);
    let strong = picked && !quiet;
    if strong {
        let tint = Color32::from_rgba_unmultiplied(48, 150, 250, 130);
        painter.rect_filled(frame, CornerRadius::ZERO, tint);
    }
    let ink = if strong { colours.picked_words } else { colours.words };
    let mut words = LayoutJob::simple_singleline(name.to_string(), FontId::proportional(12.0), ink);
    words.wrap = TextWrapping::truncate_at_width(place.width() - 10.0);
    let words = painter.layout_job(words);
    let name = Align2::CENTER_CENTER.anchor_size(name_at, words.size());
    if picked {
        let face = if quiet { colours.hovered } else { colours.picked };
        painter.rect_filled(name.expand2(vec2(5.0, 1.0)), CornerRadius::ZERO, face);
    }
    focus_line(ui, &response, hot.expand(3.0));
    ui.painter().galley(name.min, words, ink);
    response
}
