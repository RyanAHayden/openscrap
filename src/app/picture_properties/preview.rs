//! The preview of the Properties windows and Adjust to Fit: the picture or the text as the page will
//! show it, drawn by the page renderer, a picture from a smaller copy, so that it follows a slider.
//! What takes long is done beside the window: reading a photo that was just picked, shrinking a
//! picture, reading a shape, an eraser or a fill, and the first drawing with it. A text is always
//! drawn there. Until then the last preview stays, or only the checkers show.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use egui::{Color32, ColorImage, Mesh, Rect, Shape, TextureHandle, TextureOptions, Ui, pos2, vec2};
use vello::peniko::ImageData;

use crate::app::drop::checkers;
use crate::app::open;
use crate::app::picture_loader::Loader;
use crate::editor::{Editor, PageDrawer};
use crate::gallery;
use crate::model::{ItemKind, Page, Paper, PictureLook, Placement, Resolution, Size};
use crate::page_render::{self, Images, Picture, picture_from_rgba};
use crate::project::PictureKind;

#[cfg(test)]
mod beside;
mod compare;
mod fill;
mod shape;

use compare::Copies;
use shape::ShapeFile;

/// The longest side of the copy that is drawn, in pixels.
const SIDE: u32 = 900;
/// The room round the picture, for its shadow, in points.
const ROOM: f32 = 16.0;
/// The names the preview's own page has for what it shows.
const PICTURE: &str = "picture";
pub(super) const SHAPE: &str = "shape";
pub(super) const ERASER: &str = "eraser";
const CHECKERS: &str = "checkers";
/// How many smaller copies are kept from one window to the next, of at most 3 MB each.
const KEPT: usize = 16;
/// A picture of at most this many pixels is read at once: that is quicker than a frame.
const AT_ONCE: u64 = 640 * 480;

/// The smaller copies made last, each by the id of the pixels it was made from.
static SMALLER: Mutex<VecDeque<(u64, Picture)>> = Mutex::new(VecDeque::new());

/// What is drawn: a page of its own, how many pixels long, and with which pictures.
type Drawn = (Page, u32, u64);

/// A change to the pictures that are drawn with.
type Change = Box<dyn FnOnce(&mut Images) + Send>;

#[derive(Default)]
struct State {
    /// Empty while `busy`: the thread that draws has them.
    images: Images,
    /// What to change in them before the next drawing.
    changes: Vec<Change>,
    /// One of the changes takes long: that drawing is done beside the window.
    slow: bool,
    /// It is being done.
    busy: bool,
    /// Nothing new is drawn: what was drawn last stays.
    held: bool,
    /// The picture's file is being read, beside the window.
    reading: bool,
    /// A file that is about to go to the page is being compared with the scrapbook's, or copied
    /// there, beside the window.
    taking_in: bool,
    /// The copies that were made. Those the page did not get are gone with the preview.
    copies: Copies,
    /// Why it could not be read.
    broken: Option<String>,
    /// The whole picture as it was read from its file, for the page to get at OK, and how the file
    /// was then. With its halves, so that the page's first drawing does not have to make them.
    whole: Option<(Picture, Vec<ImageData>, Stamp)>,
    /// The name a text's style has for the picture, when its letters are filled with it.
    fill: Option<String>,
    /// The shape that was just picked.
    shape: ShapeFile,
    /// The picture's file, for a stand-in without a GPU.
    file: Option<PathBuf>,
    /// The size in pixels of the checkers that were made.
    checkers: (u32, u32),
    /// What was drawn last; no texture when it could not be.
    shown: Option<(Drawn, Option<TextureHandle>)>,
}

/// A file's length and when it was last changed: others when something else was written to it.
type Stamp = (u64, Option<SystemTime>);

fn stamp(file: &Path) -> Result<Stamp, String> {
    let about = std::fs::metadata(file).map_err(|why| format!("{}: {why}", file.display()))?;
    Ok((about.len(), about.modified().ok()))
}

/// The preview. Its copies share what they draw.
#[derive(Clone, Default)]
pub(in crate::app) struct Preview(Arc<Mutex<State>>);

impl PartialEq for Preview {
    fn eq(&self, other: &Preview) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for Preview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Preview")
    }
}

/// An object to show.
pub(in crate::app) struct Object<'a> {
    pub kind: ItemKind,
    pub look: PictureLook,
    /// Its frame's size, in inches.
    pub size: Size,
    /// The top-left and bottom-right of what is to be in view, in inches from the frame's corner.
    pub view: [(f64, f64); 2],
    pub resolution: Resolution,
    pub editor: &'a Editor,
}

/// The picture to show.
pub(in crate::app) struct Shown<'a> {
    pub kind: PictureKind,
    /// An empty photo frame has no picture.
    pub empty: bool,
    /// Its shape and eraser named [`SHAPE`] and [`ERASER`].
    pub look: PictureLook,
    /// The frame's size, in inches.
    pub size: Size,
    pub resolution: Resolution,
    pub editor: &'a Editor,
    pub loader: &'a Loader,
}

impl Preview {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, slow: bool, change: impl FnOnce(&mut Images) + Send + 'static) {
        let mut state = self.state();
        state.changes.push(Box::new(change));
        state.slow |= slow;
    }

    /// A preview of the picture in this file, and the picture's own size in pixels. A large one is
    /// read beside the window: [`Preview::read`] tells how that went. An error when the file is
    /// seen to be no picture before that.
    pub(in crate::app) fn of_file(
        ctx: &egui::Context,
        file: &Path,
    ) -> Result<(Preview, (u32, u32)), String> {
        let own = gallery::picture_size(file).map_err(|why| why.to_string())?;
        let preview = Preview::default();
        if u64::from(own.0) * u64::from(own.1) <= AT_ONCE {
            preview.read_file(file)?;
        } else {
            preview.read_beside(ctx, file);
        }
        Ok((preview, own))
    }

    /// Read this file, and show what is in it from now on.
    fn read_file(&self, file: &Path) -> Result<(), String> {
        // Before the reading: a change during it is seen, too.
        let stamp = stamp(file)?;
        let picture = page_render::read_picture(file)?;
        let fill = self.state().fill.clone();
        match fill {
            // Its own pixels say how large it is in the letters: a smaller copy would not do.
            Some(name) => {
                let picture = picture.clone();
                self.change(true, move |images| images.picture_added(&name, None, picture));
            }
            None => self.use_picture(&picture, Some(file.to_path_buf())),
        }
        let halves = page_render::all_halves(&picture.data);
        self.state().whole = Some((picture, halves, stamp));
        Ok(())
    }

    /// [`Preview::read_file`] on a thread of its own, then have the window drawn again.
    fn read_beside(&self, ctx: &egui::Context, file: &Path) {
        let (reader, ctx, file) = (self.clone(), ctx.clone(), file.to_path_buf());
        {
            let mut state = self.state();
            (state.reading, state.broken) = (true, None);
            (state.whole, state.file) = (None, Some(file.clone()));
        }
        std::thread::spawn(move || {
            // A broken file must not leave the window waiting.
            let read = catch_unwind(AssertUnwindSafe(|| reader.read_file(&file)));
            let read = read.unwrap_or_else(|_| Err("the file is broken".to_string()));
            let mut state = reader.state();
            (state.reading, state.broken) = (false, read.err());
            drop(state);
            ctx.request_repaint();
        });
    }

    /// The whole picture of this file, for the page, without holding the window up: `None` while it
    /// is being read, compared with the one the scrapbook has, or copied there. Reading starts again when the file
    /// is another one than was read. An error when it is gone, or was found broken or could not
    /// be copied since `asked` for before; asked for anew, that is tried again. The editor's images get its halves.
    pub(in crate::app) fn whole(
        &self,
        ctx: &egui::Context,
        file: &Path,
        asked: bool,
        editor: &mut Editor,
    ) -> Option<Result<Picture, String>> {
        let state = self.state();
        if state.reading || state.taking_in {
            return None;
        }
        if let Some(why) = state.broken.clone().filter(|_| asked) {
            return Some(Err(why));
        }
        let now = match stamp(file) {
            Ok(now) => now,
            Err(why) => return Some(Err(why)),
        };
        if let Some((picture, halves, _)) = state.whole.as_ref().filter(|(.., then)| *then == now) {
            let (picture, halves) = (picture.clone(), halves.clone());
            drop(state);
            if let Err(why) = self.can_take_in(ctx, editor, file, asked)? {
                return Some(Err(why));
            }
            editor.images.halves_made(&picture.data, halves);
            return Some(Ok(picture));
        }
        drop(state);
        self.read_beside(ctx, file);
        None
    }

    /// Whether the picture could be read, or why not. `None` while it is still being read.
    pub(in crate::app) fn read(&self) -> Option<Result<(), String>> {
        let state = self.state();
        (!state.reading).then(|| state.broken.clone().map_or(Ok(()), Err))
    }

    /// Show this picture from now on, which is in that file.
    pub(in crate::app) fn use_picture(&self, picture: &Picture, file: Option<PathBuf>) {
        let picture = picture.clone();
        self.change(kept(&picture).is_none(), move |images| {
            images.picture_added(PICTURE, None, smaller(&picture));
        });
        self.state().file = file;
    }

    /// Cut it by the mask in this file, which the page has already, as its [`SHAPE`] or its [`ERASER`].
    pub(super) fn use_mask(&self, name: &str, file: &Path) {
        let (name, file) = (name.to_string(), file.to_path_buf());
        self.change(true, move |images| images.file_added(&name, Some(file)));
    }

    /// Look text's fonts up where this editor does.
    pub(in crate::app) fn use_fonts_of(&self, editor: &Editor) {
        let roots = editor.images.roots().to_vec();
        self.change(false, move |images| {
            for root in roots {
                images.add_root(root);
            }
        });
    }

    /// Fill a text with the picture in this file, which its style calls by that name.
    pub(in crate::app) fn use_fill(&self, name: &str, file: Option<PathBuf>) {
        let name = name.to_string();
        self.change(file.is_some(), move |images| images.file_added(&name, file));
    }

    /// Whether to keep showing what was drawn last.
    pub(in crate::app) fn hold(&self, held: bool) {
        self.state().held = held;
    }

    /// Draw it here. Gives back where its frame is.
    pub(in crate::app) fn draw(&self, ui: &Ui, at: Rect, shown: Shown<'_>) -> Rect {
        let source = if shown.empty { String::new() } else { PICTURE.to_string() };
        let kind = match shown.kind {
            PictureKind::PaperScrap => ItemKind::Paper { paper: Paper::Image(source) },
            PictureKind::Embellishment => ItemKind::Embellishment { source },
            _ => ItemKind::Photo { source },
        };
        let Size { width, height } = shown.size;
        let (frame, drawn) = self.draw_object(
            ui,
            at,
            Object {
                kind,
                look: shown.look.clone(),
                size: shown.size,
                view: [(0.0, 0.0), (width, height)],
                resolution: shown.resolution,
                editor: shown.editor,
            },
        );
        if !drawn {
            let state = self.state();
            stand_in(ui, at, frame, &shown.look, state.file.as_deref(), shown.loader);
        }
        frame
    }

    /// Draw an object here, over checkers. Gives back where its frame is, and whether it was drawn
    /// or soon will be: nothing is without a GPU.
    pub(in crate::app) fn draw_object(
        &self,
        ui: &Ui,
        at: Rect,
        object: Object<'_>,
    ) -> (Rect, bool) {
        let Object { kind, look, size, view: [from, to], resolution, editor } = object;
        let room = at.shrink(ROOM);
        // What is in view, never of no size.
        let seen = ((to.0 - from.0).max(1e-3), (to.1 - from.1).max(1e-3));
        // Points per inch.
        let scale = (f64::from(room.width()) / seen.0).min(f64::from(room.height()) / seen.1);
        let (across, down) = (f64::from(at.width()) / scale, f64::from(at.height()) / scale);
        let corner = ((across - seen.0) / 2.0 - from.0, (down - seen.1) / 2.0 - from.1);
        let place = Placement::new(corner.0, corner.1, size.width, size.height);
        let frame = Rect::from_min_size(
            at.min + vec2((corner.0 * scale) as f32, (corner.1 * scale) as f32),
            vec2((size.width * scale) as f32, (size.height * scale) as f32),
        );
        let mut page = Page::new(Size::new(across, down));
        page.background = Paper::Image(CHECKERS.to_string());
        page.resolution = resolution;
        // It takes no picture to have the window wait for the graphics card.
        let text = matches!(kind, ItemKind::Text(_));
        let id = page.add(kind, place);
        // It is there.
        let _ = page.set_look(id, look);

        let pixels = (at.size() * ui.pixels_per_point()).round();
        let pixels = (pixels.x.max(1.0) as u32, pixels.y.max(1.0) as u32);
        let Some(drawer) = editor.page_drawer() else { return (frame, false) };
        let drawing = Drawing { page, pixels, sharp: ui.pixels_per_point(), drawer };
        let mut state = self.state();
        let reading = state.reading || state.shape.reading;
        if !state.busy && !reading && !state.held {
            if state.slow || text {
                if !state.shows(&drawing) {
                    self.draw_beside(&mut state, ui.ctx(), drawing);
                }
            } else {
                state.draw(ui.ctx(), drawing);
            }
        }
        match &state.shown {
            Some((_, Some(texture))) => {
                let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                ui.painter().image(texture.id(), at, whole, Color32::WHITE);
                (frame, true)
            }
            _ if state.busy || reading || state.held => {
                checkers(ui.painter(), at);
                (frame, true)
            }
            _ => (frame, false),
        }
    }

    /// Draw on a thread of its own, then have the window drawn again.
    fn draw_beside(&self, state: &mut State, ctx: &egui::Context, drawing: Drawing) {
        let mut apart = State {
            images: std::mem::take(&mut state.images),
            changes: std::mem::take(&mut state.changes),
            checkers: state.checkers,
            ..State::default()
        };
        (state.slow, state.busy) = (false, true);
        let (preview, ctx) = (self.clone(), ctx.clone());
        let (page, side) = (drawing.page.clone(), drawing.side());
        std::thread::spawn(move || {
            // A broken file must not leave the window waiting.
            let done = catch_unwind(AssertUnwindSafe(|| apart.draw(&ctx, drawing)));
            if done.is_err() {
                apart = State::default();
                // It is not tried again and again.
                apart.shown = Some(((page, side, apart.images.generation()), None));
            }
            let mut state = preview.state();
            (state.images, state.checkers) = (apart.images, apart.checkers);
            (state.shown, state.busy) = (apart.shown, false);
            drop(state);
            ctx.request_repaint();
        });
    }
}

/// What to draw, and with what.
struct Drawing {
    page: Page,
    /// The preview's size in pixels, and how many of them are in a point.
    pixels: (u32, u32),
    sharp: f32,
    drawer: PageDrawer,
}

impl Drawing {
    /// Its longer side, in pixels.
    fn side(&self) -> u32 {
        self.pixels.0.max(self.pixels.1)
    }
}

impl State {
    /// Whether this is what was drawn last, with nothing changed since.
    fn shows(&self, drawing: &Drawing) -> bool {
        self.changes.is_empty()
            && self.shown.as_ref().is_some_and(|((page, side, generation), _)| {
                (*side, *generation) == (drawing.side(), self.images.generation())
                    && *page == drawing.page
            })
    }

    /// Make the changes, then draw this unless it is what was drawn last.
    fn draw(&mut self, ctx: &egui::Context, drawing: Drawing) {
        let Drawing { page, pixels, sharp, drawer } = drawing;
        for change in self.changes.drain(..) {
            change(&mut self.images);
        }
        if self.checkers != pixels {
            self.images.picture_added(CHECKERS, None, checkered(pixels, sharp));
            self.checkers = pixels;
        }
        let wanted = (page, pixels.0.max(pixels.1), self.images.generation());
        if self.shown.as_ref().is_some_and(|(drawn, _)| *drawn == wanted) {
            return;
        }
        let made = drawer.preview_of(&wanted.0, &mut self.images, wanted.1);
        let made = made.and_then(|made| {
            made.inspect_err(|why| eprintln!("the preview could not be drawn: {why}")).ok()
        });
        let texture = made.map(|made| {
            let size = [made.width() as usize, made.height() as usize];
            let made = ColorImage::from_rgba_unmultiplied(size, made.as_raw());
            ctx.load_texture("properties preview", made, TextureOptions::LINEAR)
        });
        self.shown = Some((wanted, texture));
    }
}

/// Without a GPU: the part of the picture that is kept, as see-through as it is.
fn stand_in(
    ui: &Ui,
    at: Rect,
    frame: Rect,
    look: &PictureLook,
    file: Option<&Path>,
    loader: &Loader,
) {
    checkers(ui.painter(), at);
    let tint = Color32::WHITE.gamma_multiply(look.opacity as f32);
    if let Some(open::Picture::Shown(texture)) = file.map(|file| loader.get(ui.ctx(), file, 280)) {
        let crop = look.crop;
        let from = pos2(crop.x as f32, crop.y as f32);
        let mut part = Rect::from_min_size(from, vec2(crop.width as f32, crop.height as f32));
        // The crop is of the mirrored picture.
        if look.flip_x {
            (part.min.x, part.max.x) = (1.0 - part.min.x, 1.0 - part.max.x);
        }
        if look.flip_y {
            (part.min.y, part.max.y) = (1.0 - part.min.y, 1.0 - part.max.y);
        }
        let mut mesh = Mesh::with_texture(texture.id());
        mesh.add_rect_with_uv(frame, part, tint);
        ui.painter().add(Shape::mesh(mesh));
    } else {
        let [r, g, b, _] = page_render::EMPTY_FRAME;
        let grey = Color32::from_rgb(r, g, b).gamma_multiply(look.opacity as f32);
        ui.painter().rect_filled(frame, egui::CornerRadius::ZERO, grey);
    }
}

/// The copy [`smaller`] gives, when there is nothing left to make.
fn kept(picture: &Picture) -> Option<Picture> {
    if picture.width.max(picture.height) <= SIDE {
        return Some(picture.clone());
    }
    let made = SMALLER.lock().unwrap_or_else(PoisonError::into_inner);
    let id = picture.data.data.id();
    made.iter().find(|(of, _)| *of == id).map(|(_, small)| small.clone())
}

/// A copy with no side longer than [`SIDE`]. It counts as being as large as the picture.
fn smaller(picture: &Picture) -> Picture {
    if let Some(kept) = kept(picture) {
        return kept;
    }
    let long = picture.width.max(picture.height);
    let pixels = picture.data.data.data();
    let whole =
        image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(picture.width, picture.height, pixels);
    let Some(whole) = whole else { return picture.clone() };
    let side = |own: u32| (own * SIDE / long).max(1);
    let small = image::imageops::thumbnail(&whole, side(picture.width), side(picture.height));
    let small = Picture { own_size: picture.own_size, ..picture_from_rgba(small) };
    let mut made = SMALLER.lock().unwrap_or_else(PoisonError::into_inner);
    made.truncate(KEPT - 1);
    made.push_front((picture.data.data.id(), small.clone()));
    small
}

/// The checkers behind what is see-through, as [`checkers`] draws them.
fn checkered((width, height): (u32, u32), pixels_per_point: f32) -> Picture {
    let square = |at: u32| (at as f32 / (20.0 * pixels_per_point)) as u32;
    picture_from_rgba(image::RgbaImage::from_fn(width, height, |x, y| {
        let grey = if (square(x) + square(y)).is_multiple_of(2) { 218 } else { 255 };
        image::Rgba([grey, grey, grey, 255])
    }))
}
