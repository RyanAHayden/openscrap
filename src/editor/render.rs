//! The editor's page drawing on the GPU: vello renders the page into a texture egui shows.

use std::sync::{Arc, Mutex};

use eframe::egui_wgpu::{self, wgpu};
use egui::mutex::RwLock;
use egui::{Color32, Rect, pos2};

use super::Editor;
use crate::model::Page;
use crate::page_render;

/// The page renderer's state in the editor: vello on egui's GPU, rendering into a texture egui
/// shows.
pub(super) struct PageView {
    gpu: page_render::Gpu,
    /// egui's renderer, to show the page texture through.
    egui: Arc<RwLock<egui_wgpu::Renderer>>,
    /// The page texture and its id in egui.
    texture: Option<(wgpu::Texture, egui::TextureId)>,
    /// What the texture holds: the page, its size in pixels and the pictures' generation
    /// ([`Images::generation`]), to render again only on a change.
    rendered: Option<(Page, (u32, u32), u64)>,
}

impl std::fmt::Debug for PageView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageView").field("rendered", &self.rendered.is_some()).finish()
    }
}

impl Editor {
    /// Draw the page with its pictures through vello on egui's GPU, from then on (see
    /// [`page_render`]). Without it the editor draws plain stand-ins for pictures. An error when
    /// vello cannot start on that device.
    pub fn attach_gpu(&mut self, render_state: &egui_wgpu::RenderState) -> Result<(), String> {
        let gpu = page_render::Gpu::new(render_state.device.clone(), render_state.queue.clone())?;
        let view =
            PageView { gpu, egui: render_state.renderer.clone(), texture: None, rendered: None };
        self.view = Some(Arc::new(Mutex::new(view)));
        Ok(())
    }

    /// Whether the page is drawn through vello (a GPU was attached).
    pub fn on_gpu(&self) -> bool {
        self.view.is_some()
    }

    /// Render the page into the page texture when it changed, and paint the texture over
    /// `page_rect`. Returns false when there is no GPU, or the render failed (then egui's painter
    /// draws the page instead).
    pub(super) fn paint_page_texture(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        page_rect: Rect,
    ) -> bool {
        let Some(view) = self.view.clone() else { return false };
        let Ok(mut view) = view.lock() else { return false };
        // One texture pixel per screen pixel.
        let ppp = ctx.pixels_per_point();
        let pixels_per_inch = f64::from(self.points_per_inch * ppp);
        let size = page_render::pixel_size(&self.page, pixels_per_inch);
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
            view.rendered = None;
        }
        let generation = self.images.generation();
        let fresh = view
            .rendered
            .as_ref()
            .is_some_and(|(p, s, g)| *p == self.page && *s == size && *g == generation);
        if !fresh {
            let scene = page_render::scene(&self.page, &mut self.images, pixels_per_inch);
            let PageView { gpu, texture, .. } = &mut *view;
            let Some((texture, _)) = texture.as_ref() else { return false };
            if let Err(e) = gpu.render(&scene, texture) {
                eprintln!("page render: {e}");
                return false;
            }
            view.rendered = Some((self.page.clone(), size, generation));
        }
        let Some((_, id)) = view.texture.as_ref() else { return false };
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(*id, page_rect, uv, Color32::WHITE);
        true
    }
}
