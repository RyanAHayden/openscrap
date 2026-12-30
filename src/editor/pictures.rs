//! Photos, embellishments and paper scraps put on the page from a picture file, and a photo put in
//! an empty photo frame. The sizes and places are the original's (`research/adding-pictures.md`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{Editor, compared};
use crate::app::open::double_pressed;
use crate::gallery;
use crate::model::{Crop, ItemId, ItemKind, Paper, Placement, Size};
use crate::page_render::{self, Picture};
use crate::project::PictureKind;

pub(super) mod copied;

/// The folder a project's pictures are in, as its project file writes it.
pub(super) const PICTURES: [&str; 2] = ["AutoPlay", "Images"];

/// The size a picture of this many pixels gets as a new item, on a page of this many page pixels.
///
/// A photo and an embellishment have a page pixel for each of their own, but are made smaller to
/// fit: a photo in half the page's width and height, an embellishment in the whole page. A paper
/// scrap is made as big as fits in half the page.
pub fn new_picture_size(kind: PictureKind, picture: (f64, f64), page: (f64, f64)) -> (f64, f64) {
    let share = if kind == PictureKind::Embellishment { 1.0 } else { 0.5 };
    let fits = (page.0 * share / picture.0).min(page.1 * share / picture.1);
    let scale = if kind == PictureKind::PaperScrap { fits } else { fits.min(1.0) };
    (picture.0 * scale, picture.1 * scale)
}

/// The size a dropped picture counts as having: the original takes one of more than 1024 pixels a
/// side as one of 1024.
fn dropped_size(picture: (f64, f64)) -> (f64, f64) {
    let scale = (1024.0 / picture.0.max(picture.1)).min(1.0);
    (picture.0 * scale, picture.1 * scale)
}

/// The middle part of a picture of this size that has the shape of a frame of that size.
pub fn fitting_crop(picture: (f64, f64), frame: Size) -> Crop {
    let wider = (picture.0 / picture.1) / (frame.width / frame.height);
    if !wider.is_finite() || wider <= 0.0 {
        return Crop::WHOLE;
    }
    let (width, height) = ((1.0 / wider).min(1.0), wider.min(1.0));
    Crop { x: (1.0 - width) / 2.0, y: (1.0 - height) / 2.0, width, height }
}

/// A picture file that was read.
pub(super) struct Read {
    pub picture: Picture,
    /// Its own width and height in pixels; `picture` may be smaller.
    size: (f64, f64),
}

impl From<Picture> for Read {
    fn from(picture: Picture) -> Read {
        let (width, height) = picture.own_size;
        Read { picture, size: (f64::from(width), f64::from(height)) }
    }
}

pub(super) fn read(file: &Path) -> Result<Read, String> {
    let (width, height) = gallery::picture_size(file).map_err(|e| e.to_string())?;
    let picture = page_render::read_picture(file)?;
    Ok(Read { picture, size: (f64::from(width), f64::from(height)) })
}

/// The mouse button from the second press of a double-click, which opens a window, until it is let
/// go. The page does nothing with it meanwhile: it would drag the object, or click it once more.
#[derive(Debug, Clone, Default)]
pub(super) struct SecondPress {
    held: bool,
    /// What takes the keyboard from a text field, as it was before the button was let go.
    focus_rule: Option<egui::SurrenderFocusOn>,
}

impl SecondPress {
    /// Whether the button is still held, or let go in this frame. To be asked in every frame,
    /// before the windows are drawn.
    pub(super) fn is_held(&mut self, ctx: &egui::Context) -> bool {
        if let Some(rule) = self.focus_rule.take() {
            ctx.options_mut(|options| options.input_options.surrender_focus_on = rule);
        }
        if !self.held {
            return false;
        }
        let (down, let_go) =
            ctx.input(|input| (input.pointer.primary_down(), input.pointer.primary_released()));
        if let_go {
            // egui takes it for a click beside the new window's text field, which would lose the
            // keyboard.
            self.focus_rule = Some(ctx.options_mut(|options| {
                let rule = &mut options.input_options.surrender_focus_on;
                std::mem::replace(rule, egui::SurrenderFocusOn::Never)
            }));
            ctx.request_repaint();
        }
        // egui can run a frame twice, so the hold ends in the frame after, unless the button is
        // pressed again already.
        self.held = down != let_go;
        down || let_go
    }
}

impl Editor {
    /// Put this picture file on the page as a new item, on top of the others, and select it. Its
    /// top-left corner is `at` (inches) when it was dropped there, or the page's own. The file is
    /// copied into the project.
    pub fn add_picture(
        &mut self,
        kind: PictureKind,
        file: &Path,
        at: Option<(f64, f64)>,
    ) -> Result<ItemId, String> {
        self.add_read_picture(kind, file, read(file)?, at)
    }

    /// [`Editor::add_picture`] with the picture that was read from the file.
    pub fn add_picture_at(
        &mut self,
        kind: PictureKind,
        file: &Path,
        picture: Picture,
        at: Option<(f64, f64)>,
    ) -> Result<ItemId, String> {
        self.add_read_picture(kind, file, picture.into(), at)
    }

    /// [`Editor::add_picture`] with what was read from the file.
    pub(super) fn add_read_picture(
        &mut self,
        kind: PictureKind,
        file: &Path,
        Read { picture, size }: Read,
        at: Option<(f64, f64)>,
    ) -> Result<ItemId, String> {
        let source = self.take_in(file, picture)?;
        let dpi = self.page.dpi();
        let page = (self.page.size.width * dpi, self.page.size.height * dpi);
        let size = if at.is_some() { dropped_size(size) } else { size };
        let (width, height) = new_picture_size(kind, size, page);
        let (x, y) = at.unwrap_or((0.0, 0.0));
        let kind = match kind {
            PictureKind::Embellishment => ItemKind::Embellishment { source },
            PictureKind::PaperScrap => ItemKind::Paper { paper: Paper::Image(source) },
            _ => ItemKind::Photo { source },
        };
        Ok(self.add_item(kind, Placement::new(x, y, width / dpi, height / dpi)))
    }

    /// Put this picture file in a photo frame. The frame stays as it is, and shows this part of the
    /// picture ([`fitting_crop`] gives the middle one of its shape).
    pub fn fill_frame(&mut self, frame: ItemId, file: &Path, crop: Crop) -> Result<(), String> {
        self.fill_frame_with(frame, file, page_render::read_picture(file)?, crop)
    }

    /// [`Editor::fill_frame`] with the picture that was read from the file.
    pub fn fill_frame_with(
        &mut self,
        frame: ItemId,
        file: &Path,
        picture: Picture,
        crop: Crop,
    ) -> Result<(), String> {
        let Some(item) = self.page.get(frame) else {
            return Err("the frame is no longer on the page".to_string());
        };
        let mut look = item.look.clone();
        let source = self.take_in(file, picture)?;
        let before = self.page.clone();
        look.crop = crop;
        if let Some(kind) = self.page.kind_mut(frame) {
            *kind = ItemKind::Photo { source };
        }
        self.page.set_look(frame, look).map_err(|e| e.to_string())?;
        self.select(vec![frame]);
        self.remember_as("fill photo frame", before);
        Ok(())
    }

    /// Make this picture file the page's background: stretched over it, or repeated at its own
    /// size.
    pub fn set_background_picture(&mut self, file: &Path, tiled: bool) -> Result<(), String> {
        self.set_background_picture_with(file, read(file)?.picture, tiled)
    }

    /// [`Editor::set_background_picture`] with the picture that was read from the file.
    pub fn set_background_picture_with(
        &mut self,
        file: &Path,
        picture: Picture,
        tiled: bool,
    ) -> Result<(), String> {
        let source = self.take_in(file, picture)?;
        let before = self.page.clone();
        self.page.set_background(self.page.colour(), Some(source), true);
        self.page.background_look.opacity = 1.0;
        self.page.background_tiled = tiled;
        self.remember_as("change page background", before);
        Ok(())
    }

    /// The item that was double-clicked since this was last asked. One whose picture is still being
    /// read is told of when it is there, if it is still selected then: the window must not wait.
    pub(crate) fn take_double_clicked(&mut self) -> Option<ItemId> {
        let id = self.double_clicked.filter(|id| self.selected == Some(*id));
        let item = id.and_then(|id| self.page.get(id));
        if item.is_some_and(|item| self.images.is_read_beside(item)) {
            return None;
        }
        self.double_clicked = None;
        id
    }

    /// Keep the item a double click was on, for the app to ask which photo goes in an empty frame, or
    /// to show its properties. The second press counts, before the button is let go.
    pub(super) fn note_double_click(&mut self, response: &egui::Response) {
        let (keys, down) =
            response.ctx.input(|input| (input.modifiers, input.pointer.primary_down()));
        if !double_pressed(response) || keys.command || keys.shift {
            return;
        }
        // The first click selected it.
        let clicked = response.interact_pointer_pos().map(|at| self.to_page(at));
        self.double_clicked = self.selected.filter(|id| {
            let item = self.page.get(*id).zip(clicked);
            item.is_some_and(|(item, at)| super::contains(&item.placement, at))
        });
        // The second press can still drag an object that has no window.
        self.second_press.held = down && self.double_clicked.is_some_and(|id| self.has_window(id));
    }

    /// Whether a double click on this selected item opens a window.
    fn has_window(&self, id: ItemId) -> bool {
        let kind = self.page.get(id).map(|item| &item.kind);
        matches!(kind, Some(ItemKind::Photo { source }) if source.is_empty())
            || self.picture_selected() == Some(id)
            || self.text_selected() == Some(id)
    }

    /// Copy a picture file into the project's `Resources` and give back the name its pages use for
    /// it. A file that is there already is used again; another one of the same name is left, and
    /// the new one gets a number. A project with no folder yet takes the file when it is saved.
    pub(super) fn take_in(&mut self, file: &Path, picture: Picture) -> Result<String, String> {
        let (source, outside) = self.copy_in(file)?;
        self.images.picture_added(&source, outside, picture);
        Ok(source)
    }

    /// The copying part of [`Editor::take_in`]. Gives back the name, and the file it is in until
    /// the project has a folder; [`Editor::images`] is not told yet.
    pub(super) fn copy_in(&self, file: &Path) -> Result<(String, Option<PathBuf>), String> {
        self.copy_in_by(file, copied::copy_or_name)
    }

    /// [`Editor::copy_in`] with this to copy a file to a name nothing has yet.
    pub(super) fn copy_in_by(
        &self,
        file: &Path,
        copy: impl Fn(&Path, &Path) -> io::Result<()>,
    ) -> Result<(String, Option<PathBuf>), String> {
        let file = &std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        let folder = self.pictures_folder();
        for (name, taken) in self.names_for(file) {
            if let Some(other) = taken {
                if !same_contents(file, &other) {
                    continue;
                }
                return Ok((source_of(&name), folder.is_none().then_some(other)));
            }
            if let Some(folder) = &folder {
                copy(file, &folder.join(&name)).map_err(|why| not_copied(folder, &why))?;
            }
            return Ok((source_of(&name), folder.is_none().then(|| file.clone())));
        }
        unreachable!("the numbers do not end")
    }

    /// The long files this one has to be compared with before it can be taken in, and was not yet:
    /// [`Editor::compare_files`] does that, on any thread. Taking it in is quick then.
    pub(crate) fn not_compared(&self, file: &Path) -> Vec<PathBuf> {
        self.not_compared_after(file, None)
    }

    /// [`Editor::not_compared`] for a file that is taken in right after this other one, which may
    /// have got the first free name by then.
    pub(crate) fn not_compared_after(&self, file: &Path, before: Option<&Path>) -> Vec<PathBuf> {
        let absolute =
            |file: &Path| std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        let (file, mut before) = (absolute(file), before.map(absolute));
        let mut others = Vec::new();
        for other in self.names_for(&file).map_while(|(_, taken)| taken.or_else(|| before.take())) {
            match compared::known(&file, &other) {
                Some(true) => break,
                Some(false) => {}
                None => others.push(other),
            }
        }
        others
    }

    /// The folder this file is copied to when it is taken in, if it is a long one: with a
    /// [`copied::Copied`] of it there, taking it in is quick. Ask once nothing is
    /// [`Editor::not_compared`].
    pub(crate) fn folder_to_copy_to(&self, file: &Path) -> Option<PathBuf> {
        let file = &std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        let folder = self.pictures_folder().filter(|_| compared::is_long(file))?;
        let mut others = self.names_for(file).map_while(|(_, taken)| taken);
        let is_there = others.any(|other| compared::known(file, &other) == Some(true));
        (!is_there).then_some(folder)
    }

    /// Compare a picture file with one the project has, and remember whether they are the same.
    pub(crate) fn compare_files(file: &Path, other: &Path) {
        let file = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        compared::compare(&file, other);
    }

    /// The folder the project's pictures are in; `None` when it was never saved.
    pub(super) fn pictures_folder(&self) -> Option<PathBuf> {
        let resources = self.folder()?.join("Resources");
        Some(PICTURES.iter().fold(resources, |folder, part| folder.join(part)))
    }

    /// The names this file can get in the project, its own first and then with numbers, each with
    /// the file that has it already. They do not end.
    fn names_for(&self, file: &Path) -> impl Iterator<Item = (String, Option<PathBuf>)> {
        let folder = self.pictures_folder();
        // Every name in use, and the file that has it.
        let mut used: Vec<(String, PathBuf)> = Vec::new();
        match &folder {
            Some(folder) => {
                let there = fs::read_dir(folder).into_iter().flatten().flatten();
                used.extend(
                    there.map(|e| (e.file_name().to_string_lossy().into_owned(), e.path())),
                );
            }
            None => used.extend(self.images.outside().iter().map(|(source, file)| {
                let name = source.rsplit('\\').next().unwrap_or_default();
                (name.to_string(), file.clone())
            })),
        }
        let (stem, end) = safe_name(file);
        let names = std::iter::once(format!("{stem}{end}"))
            .chain((1..).map(move |number| format!("{stem}_{number}{end}")));
        names.map(move |name| {
            // Windows takes names in capitals or not for the same one.
            let taken = used.iter().find(|(other, _)| other.to_lowercase() == name.to_lowercase());
            if let Some((name, other)) = taken {
                return (name.clone(), Some(other.clone()));
            }
            // A page added from a theme or another scrapbook may show one that waits elsewhere.
            let waits = self.images.resolve(&source_of(&name));
            (name, waits)
        })
    }
}

/// How a project's pages name the picture of this file name.
fn source_of(name: &str) -> String {
    format!("{}\\{}\\{name}", PICTURES[0], PICTURES[1])
}

/// A file's name and its ending with the dot, without what a project file or Windows cannot have
/// in a file's name.
pub(super) fn safe_name(file: &Path) -> (String, String) {
    let safe = |part: Option<&std::ffi::OsStr>| -> String {
        let part = part.unwrap_or_default().to_string_lossy();
        let cannot = |c: char| "\\/:*?\"<>|".contains(c) || c.is_control() || c > '\u{ff}';
        part.chars().map(|c| if cannot(c) { '_' } else { c }).collect()
    };
    let end = file.extension().map(|end| format!(".{}", safe(Some(end)))).unwrap_or_default();
    (safe(file.file_stem()), end)
}

/// Whether two files hold the same bytes.
pub(super) fn same_contents(one: &Path, other: &Path) -> bool {
    compared::compare(one, other)
}

/// What is told when a picture could not be copied to this folder.
fn not_copied(folder: &Path, why: &io::Error) -> String {
    format!("The picture could not be copied to {}: {why}", folder.display())
}

/// Copy a file to a name nothing has yet. One that fails leaves nothing.
pub(super) fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut out = fs::File::create_new(to)?;
    let copied = fs::File::open(from).and_then(|mut from| io::copy(&mut from, &mut out));
    if let Err(why) = copied {
        let _ = fs::remove_file(to);
        return Err(why);
    }
    Ok(())
}
