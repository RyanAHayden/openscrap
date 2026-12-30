//! What the preview shows of a picture before its first drawing is done: a coarse copy, made at once,
//! or the grey the page has for a picture that is not read yet. Never an empty box.

use egui::{Color32, ColorImage, CornerRadius, Mesh, Rect, Shape, TextureHandle, Ui, pos2};
use egui::{TextureOptions, epaint::Vertex};
use vello::kurbo::{Affine, Point};

use super::{Preview, Shown, kept_part};
use crate::model::{AdjustColour, PictureLook};
use crate::page_render::{self, Picture, picture_from_rgba};
use crate::project::PictureKind;

/// The longest side of the coarse copy, in pixels: about as large as the preview.
const SIDE: u32 = 384;

/// The coarse copy, and the texture made of it for these colours.
pub(super) struct First {
    picture: Picture,
    texture: Option<(AdjustColour, TextureHandle)>,
}

impl First {
    /// Of this picture. It takes single pixels of it, which is quick, however large it is.
    pub(super) fn of(picture: &Picture) -> First {
        let (width, height) = (picture.width, picture.height);
        let long = width.max(height);
        let pixels = picture.data.data.data().as_chunks::<4>().0;
        let picture = if long <= SIDE {
            picture.clone()
        } else {
            let side = |own: u32| (own * SIDE / long).max(1);
            let (across, down) = (side(width), side(height));
            let coarse = image::RgbaImage::from_fn(across, down, |x, y| {
                let (x, y) = (x * width / across, y * height / down);
                image::Rgba(pixels[y as usize * width as usize + x as usize])
            });
            Picture { own_size: picture.own_size, ..picture_from_rgba(coarse) }
        };
        First { picture, texture: None }
    }

    fn texture(&mut self, ctx: &egui::Context, adjust: &AdjustColour) -> TextureHandle {
        if let Some((_, texture)) = self.texture.as_ref().filter(|(of, _)| of == adjust) {
            return texture.clone();
        }
        let adjusted = adjust.enabled.then(|| page_render::adjust_picture(&self.picture, adjust));
        let picture = adjusted.as_ref().unwrap_or(&self.picture);
        let size = [picture.width as usize, picture.height as usize];
        let image = ColorImage::from_rgba_unmultiplied(size, picture.data.data.data());
        // A paper scrap repeats it.
        let texture = ctx.load_texture("first preview", image, TextureOptions::LINEAR_REPEAT);
        self.texture = Some((*adjust, texture.clone()));
        texture
    }
}

impl Preview {
    /// Whether nothing of it was drawn yet.
    pub(in crate::app) fn is_first(&self) -> bool {
        self.state().shown.is_none()
    }

    /// Fill the frame with the coarse copy, without its shadow, shape and eraser, or with grey when
    /// there is no picture yet.
    pub(super) fn draw_first(&self, ui: &Ui, frame: Rect, shown: &Shown<'_>) {
        let look = &shown.look;
        let opacity = look.opacity as f32;
        let mut state = self.state();
        // While a file is being read the window says so, until all of it is ready for the page.
        let there = !shown.empty && !state.reading;
        let Some(first) = state.first.as_mut().filter(|_| there) else {
            let grey = page_render::NOT_READ;
            let [r, g, b, _] = page_render::EMPTY_FRAME;
            let [r, g, b] = if shown.empty { [r, g, b] } else { [grey; 3] };
            let colour = Color32::from_rgb(r, g, b).gamma_multiply(opacity);
            ui.painter().rect_filled(frame, CornerRadius::ZERO, colour);
            return;
        };
        let parts = if shown.kind == PictureKind::PaperScrap {
            let size = (shown.size.width, shown.size.height);
            tiled(look, size, first.picture.own_size, shown.editor.page.dpi())
        } else {
            corners(kept_part(look))
        };
        let texture = first.texture(ui.ctx(), &look.adjust);
        paint(ui, frame, texture.id(), parts, Color32::WHITE.gamma_multiply(opacity));
    }
}

/// The corners of this, clockwise from the top-left.
fn corners(of: Rect) -> [egui::Pos2; 4] {
    [of.left_top(), of.right_top(), of.right_bottom(), of.left_bottom()]
}

/// Paint the part of a texture between these four corners in this frame.
pub(in crate::app::picture_properties) fn paint(
    ui: &Ui,
    frame: Rect,
    texture: egui::TextureId,
    parts: [egui::Pos2; 4],
    color: Color32,
) {
    let mut mesh = Mesh::with_texture(texture);
    mesh.vertices =
        corners(frame).into_iter().zip(parts).map(|(pos, uv)| Vertex { pos, uv, color }).collect();
    mesh.indices = vec![0, 1, 2, 0, 2, 3];
    ui.painter().add(Shape::mesh(mesh));
}

/// Where a paper scrap's corners are in its picture, which counts as 1 by 1 and repeats, placed as the
/// page renderer places it.
fn tiled(
    look: &PictureLook,
    (width, height): (f64, f64),
    own: (u32, u32),
    dpi: f64,
) -> [egui::Pos2; 4] {
    let mirrored = |flip: bool| if flip { (-1.0, 1.0) } else { (1.0, 0.0) };
    let ((sx, tx), (sy, ty)) = (mirrored(look.flip_x), mirrored(look.flip_y));
    let to_frame = Affine::translate((look.crop.x * width, look.crop.y * height))
        * Affine::scale(1.0 / dpi)
        * Affine::new(look.pattern)
        * Affine::scale_non_uniform(f64::from(own.0), f64::from(own.1))
        * Affine::new([sx, 0.0, 0.0, sy, tx, ty]);
    let to_picture = to_frame.inverse();
    [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)].map(|(x, y)| {
        let at = to_picture * Point::new(x, y);
        pos2(at.x as f32, at.y as f32)
    })
}
