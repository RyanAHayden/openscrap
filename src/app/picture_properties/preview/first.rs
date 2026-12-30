//! What the preview shows of a picture before its first drawing is done: a coarse copy, made at once,
//! or the grey the page has for a picture that is not read yet. Never an empty box.

use egui::{Color32, ColorImage, CornerRadius, Mesh, Pos2, Rect, Shape, TextureHandle, Ui, pos2};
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
    /// What cuts it.
    masks: Masks,
    /// What was made of it when masks cut it: the whole frame, for this look and these corners.
    cut: Option<(PictureLook, [Pos2; 4], TextureHandle)>,
}

/// The shape and the eraser as the page has them, and whether each is inverted.
#[derive(Clone, Default)]
pub(in crate::app::picture_properties) struct Masks {
    pub shape: Option<(Picture, bool)>,
    pub eraser: Option<(Picture, bool)>,
}

/// A picture's pixel at this place, when the picture counts as 1 by 1 and repeats.
fn pixel(picture: &Picture, at: Pos2) -> [u8; 4] {
    let along = |at: f32, size: u32| ((at.rem_euclid(1.0) * size as f32) as u32).min(size - 1);
    let (x, y) = (along(at.x, picture.width), along(at.y, picture.height));
    picture.data.data.data().as_chunks::<4>().0[(y * picture.width + x) as usize]
}

/// How much a mask keeps there, when it is to be inverted or not.
fn keeps(mask: Option<&(Picture, bool)>, invert: bool, at: Pos2) -> f32 {
    mask.map_or(1.0, |(mask, inverted)| {
        let kept = f32::from(pixel(mask, at)[0]) / 255.0;
        if *inverted == invert { kept } else { 1.0 - kept }
    })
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
        First { picture, texture: None, masks: Masks::default(), cut: None }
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

    /// The frame as the look's shape and eraser cut it, of this many points, when these corners of the
    /// picture are its own. `None` when nothing cuts it.
    fn cut(
        &mut self,
        ctx: &egui::Context,
        look: &PictureLook,
        frame: egui::Vec2,
        parts: [Pos2; 4],
    ) -> Option<TextureHandle> {
        let shape = self.masks.shape.as_ref().zip(look.shape.as_ref());
        let eraser = self.masks.eraser.as_ref().zip(look.eraser.as_ref());
        if shape.is_none() && eraser.is_none() {
            return None;
        }
        if let Some((.., cut)) = self.cut.as_ref().filter(|(of, at, _)| of == look && *at == parts)
        {
            return Some(cut.clone());
        }
        let adjust = look.adjust;
        let adjusted = adjust.enabled.then(|| page_render::adjust_picture(&self.picture, &adjust));
        let picture = adjusted.as_ref().unwrap_or(&self.picture);
        let side = |points: f32| (points.ceil() as u32).clamp(1, 2 * SIDE);
        let (width, height) = (side(frame.x), side(frame.y));
        let [corner, right, _, below] = parts;
        let made = image::RgbaImage::from_fn(width, height, |x, y| {
            let share = |at: u32, size: u32| (at as f32 + 0.5) / size as f32;
            let in_frame = pos2(share(x, width), share(y, height));
            let at = corner + (right - corner) * in_frame.x + (below - corner) * in_frame.y;
            let mut out = pixel(picture, at);
            // The eraser is of the picture, and the shape of the frame.
            let kept = keeps(eraser.map(|e| e.0), eraser.is_some_and(|e| e.1.invert), at)
                * keeps(shape.map(|s| s.0), shape.is_some_and(|s| s.1.invert), in_frame);
            out[3] = (f32::from(out[3]) * kept).round() as u8;
            image::Rgba(out)
        });
        let size = [width as usize, height as usize];
        let image = ColorImage::from_rgba_unmultiplied(size, made.as_raw());
        let texture = ctx.load_texture("first preview, cut", image, TextureOptions::LINEAR);
        self.cut = Some((look.clone(), parts, texture.clone()));
        Some(texture)
    }
}

impl Preview {
    /// Whether nothing of it was drawn yet.
    pub(in crate::app) fn is_first(&self) -> bool {
        self.state().shown.is_none()
    }

    /// Cut the coarse copy by these.
    pub(in crate::app::picture_properties) fn cut_first_by(&self, masks: Masks) {
        if let Some(first) = &mut self.state().first {
            first.masks = masks;
        }
    }

    /// Fill the frame with the coarse copy, without its shadow, or with grey when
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
        let tint = Color32::WHITE.gamma_multiply(opacity);
        if let Some(cut) = first.cut(ui.ctx(), look, frame.size(), parts) {
            let whole = corners(Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)));
            return paint(ui, frame, cut.id(), whole, tint);
        }
        let texture = first.texture(ui.ctx(), &look.adjust);
        paint(ui, frame, texture.id(), parts, tint);
    }
}

/// The corners of this, clockwise from the top-left.
fn corners(of: Rect) -> [Pos2; 4] {
    [of.left_top(), of.right_top(), of.right_bottom(), of.left_bottom()]
}

/// Paint the part of a texture between these four corners in this frame.
pub(in crate::app::picture_properties) fn paint(
    ui: &Ui,
    frame: Rect,
    texture: egui::TextureId,
    parts: [Pos2; 4],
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
fn tiled(look: &PictureLook, (width, height): (f64, f64), own: (u32, u32), dpi: f64) -> [Pos2; 4] {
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
