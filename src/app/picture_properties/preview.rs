//! The preview of the Properties windows and Adjust to Fit: the picture or the text as the page will
//! show it, drawn by the page renderer, a picture from a smaller copy, so that it follows a slider.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use egui::{Color32, ColorImage, Mesh, Rect, Shape, TextureHandle, TextureOptions, Ui, pos2, vec2};

use crate::app::drop::checkers;
use crate::app::open;
use crate::app::picture_loader::Loader;
use crate::editor::Editor;
use crate::model::{ItemKind, Page, Paper, PictureLook, Placement, Resolution, Size};
use crate::page_render::{self, Images, Picture, picture_from_rgba};
use crate::project::PictureKind;

/// The longest side of the copy that is drawn, in pixels.
const SIDE: u32 = 900;
/// The room round the picture, for its shadow, in points.
const ROOM: f32 = 16.0;
/// The names the preview's own page has for what it shows.
const PICTURE: &str = "picture";
pub(super) const SHAPE: &str = "shape";
pub(super) const ERASER: &str = "eraser";
const CHECKERS: &str = "checkers";

/// What is drawn: a page of its own, how many pixels long, and with which pictures.
type Drawn = (Page, u32, u64);

#[derive(Default)]
struct State {
    images: Images,
    /// The picture's file, for a stand-in without a GPU.
    file: Option<PathBuf>,
    /// The size in pixels of the checkers that were made.
    checkers: (u32, u32),
    /// What was drawn last; no texture when it could not be.
    shown: Option<(Drawn, Option<TextureHandle>)>,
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
    /// Show this picture from now on, which is in that file.
    pub(in crate::app) fn use_picture(&self, picture: &Picture, file: Option<PathBuf>) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.images.picture_added(PICTURE, None, smaller(picture));
        state.file = file;
    }

    /// Cut it by the mask in this file, as its [`SHAPE`] or its [`ERASER`].
    pub(super) fn use_mask(&self, name: &str, file: &Path) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.images.file_added(name, Some(file.to_path_buf()));
    }

    /// Look text's fonts up where this editor does.
    pub(in crate::app) fn use_fonts_of(&self, editor: &Editor) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for root in editor.images.roots() {
            state.images.add_root(root.clone());
        }
    }

    /// Fill a text with the picture in this file, which its style calls by that name.
    pub(in crate::app) fn use_fill(&self, name: &str, file: Option<PathBuf>) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.images.file_added(name, file);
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
            let state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            stand_in(ui, at, frame, &shown.look, state.file.as_deref(), shown.loader);
        }
        frame
    }

    /// Draw an object here, over checkers. Gives back where its frame is, and whether it was drawn:
    /// nothing is without a GPU.
    pub(in crate::app) fn draw_object(
        &self,
        ui: &Ui,
        at: Rect,
        object: Object<'_>,
    ) -> (Rect, bool) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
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
        let id = page.add(kind, place);
        // It is there.
        let _ = page.set_look(id, look);

        let pixels = (at.size() * ui.pixels_per_point()).round();
        let pixels = (pixels.x.max(1.0) as u32, pixels.y.max(1.0) as u32);
        if editor.on_gpu() && state.checkers != pixels {
            state.images.picture_added(CHECKERS, None, checkered(pixels, ui.pixels_per_point()));
            state.checkers = pixels;
        }
        let wanted = (page, pixels.0.max(pixels.1), state.images.generation());
        if state.shown.as_ref().is_none_or(|(drawn, _)| *drawn != wanted) {
            let made = editor.picture_of(&wanted.0, &mut state.images, wanted.1);
            let made = made.and_then(|made| {
                made.inspect_err(|why| eprintln!("the preview could not be drawn: {why}")).ok()
            });
            let texture = made.map(|made| {
                let size = [made.width() as usize, made.height() as usize];
                let made = ColorImage::from_rgba_unmultiplied(size, made.as_raw());
                ui.ctx().load_texture("properties preview", made, TextureOptions::LINEAR)
            });
            state.shown = Some((wanted, texture));
        }
        let texture = state.shown.as_ref().and_then(|(_, texture)| texture.as_ref());
        if let Some(texture) = texture {
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(texture.id(), at, whole, Color32::WHITE);
        }
        (frame, texture.is_some())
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

/// A copy with no side longer than [`SIDE`]. It counts as being as large as the picture.
fn smaller(picture: &Picture) -> Picture {
    let long = picture.width.max(picture.height);
    let pixels = picture.data.data.data().to_vec();
    let whole = image::RgbaImage::from_raw(picture.width, picture.height, pixels);
    let Some(whole) = whole.filter(|_| long > SIDE) else { return picture.clone() };
    let side = |own: u32| (own * SIDE / long).max(1);
    let small = image::imageops::thumbnail(&whole, side(picture.width), side(picture.height));
    Picture { own_size: picture.own_size, ..picture_from_rgba(small) }
}

/// The checkers behind what is see-through, as [`checkers`] draws them.
fn checkered((width, height): (u32, u32), pixels_per_point: f32) -> Picture {
    let square = |at: u32| (at as f32 / (20.0 * pixels_per_point)) as u32;
    picture_from_rgba(image::RgbaImage::from_fn(width, height, |x, y| {
        let grey = if (square(x) + square(y)).is_multiple_of(2) { 218 } else { 255 };
        image::Rgba([grey, grey, grey, 255])
    }))
}
