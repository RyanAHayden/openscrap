//! Painting the page in the window: the part in view, rendered into the page texture.

use eframe::egui_wgpu::wgpu;
use egui::{Color32, Rangef, Rect, pos2, vec2};
use vello::Scene;
use vello::kurbo::{Affine, Rect as KRect};

use super::PageView;
use crate::editor::Editor;
use crate::page_render;

impl Editor {
    /// Render the part of the page in view into the page texture when it changed, and paint it.
    /// Returns false when there is no GPU, or the render failed (then egui's painter draws the
    /// page instead). Only what is in view is rendered: a whole page at 400% is bigger than a
    /// texture can be.
    pub(in crate::editor) fn paint_page_texture(&mut self, painter: &egui::Painter) -> bool {
        let Some(view) = self.view.clone() else { return false };
        let Ok(mut view) = view.lock() else { return false };
        // One texture pixel per screen pixel.
        let ppp = painter.pixels_per_point();
        let pixels_per_inch = f64::from(self.points_per_inch * ppp);
        let page = page_render::pixel_size(&self.page, pixels_per_inch);
        let clip = painter.clip_rect();
        let across = seen(self.origin.x, page.0, clip.x_range(), ppp);
        let down = seen(self.origin.y, page.1, clip.y_range(), ppp);
        // Scrolled or squeezed out of view: nothing to draw.
        let (Some((x, width)), Some((y, height))) = (across, down) else { return true };
        let most = view.gpu.device.limits().max_texture_dimension_2d;
        let size = (width.min(most), height.min(most));
        let stale_size = view.texture.as_ref().is_none_or(|(t, _)| {
            let s = t.size();
            (s.width, s.height) != size
        });
        if stale_size {
            let texture = view.gpu.texture(size.0, size.1);
            let tex_view = texture.create_view(&Default::default());
            let device = view.gpu.device.clone();
            let filter = wgpu::FilterMode::Linear;
            let id = match view.texture.take() {
                Some((_, id)) => {
                    view.egui
                        .write()
                        .update_egui_texture_from_wgpu_texture(&device, &tex_view, filter, id);
                    id
                }
                None => view.egui.write().register_native_texture(&device, &tex_view, filter),
            };
            view.texture = Some((texture, id));
            view.shown = None;
        }
        let corner = (f64::from(x), f64::from(y));
        let part = KRect::from_origin_size(corner, (f64::from(size.0), f64::from(size.1)));
        self.refresh_scene(&mut view, painter.ctx(), pixels_per_inch, part);
        if view.shown != Some((x, y)) {
            let PageView { gpu, texture, scene, .. } = &mut *view;
            let (Some((texture, _)), Some(whole)) = (texture.as_ref(), scene.as_ref()) else {
                return false;
            };
            let mut part = Scene::new();
            let to_part = Affine::translate((-f64::from(x), -f64::from(y)));
            part.append(&whole.scene, Some(to_part));
            let drawn = gpu.render(&part, texture);
            self.images.start_loading();
            if let Err(e) = drawn {
                eprintln!("page render: {e}");
                return false;
            }
            view.drawn_with = Some(view.gpu.renderers());
            view.shown = Some((x, y));
        }
        let Some((_, id)) = view.texture.as_ref() else { return false };
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let corner = self.origin + vec2(x as f32, y as f32) / ppp;
        let rect = Rect::from_min_size(corner, vec2(size.0 as f32, size.1 as f32) / ppp);
        painter.image(*id, rect, uv, Color32::WHITE);
        true
    }
}

/// The part of the page in view along one axis: its first page pixel and how many there are, or
/// `None` when no pixel is. The page starts at `origin` (points) and is `page` pixels long.
fn seen(origin: f32, page: u32, clip: Rangef, pixels_per_point: f32) -> Option<(u32, u32)> {
    let origin = (origin * pixels_per_point).round();
    let from = ((clip.min * pixels_per_point).floor() - origin).max(0.0) as u32;
    let to = (((clip.max * pixels_per_point).ceil() - origin).max(0.0) as u32).min(page);
    (from < to).then(|| (from, to - from))
}
