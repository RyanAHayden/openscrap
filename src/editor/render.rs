//! The editor's page drawing on the GPU: vello renders the page into a texture egui shows.

use std::sync::{Arc, Mutex};

use eframe::egui_wgpu::{self, wgpu};
use egui::mutex::RwLock;
use egui::{Color32, Rangef, Rect, pos2, vec2};
use vello::Scene;
use vello::kurbo::Affine;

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
    /// The page's scene, made again only when the page, the zoom or a picture changes.
    scene: Option<PageScene>,
    /// The page pixel at the texture's top-left corner, once that scene is rendered into it.
    shown: Option<(u32, u32)>,
}

/// A whole page's scene, and what it was made from.
struct PageScene {
    scene: Scene,
    page: Page,
    pixels_per_inch: f64,
    /// The pictures' generation ([`page_render::Images::generation`]).
    generation: u64,
    sampling: page_render::Sampling,
}

impl std::fmt::Debug for PageView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageView").field("shown", &self.shown).finish()
    }
}

/// Draws pages as an editor does, on any thread.
#[derive(Clone)]
pub(crate) struct PageDrawer(Arc<Mutex<PageView>>);

impl PageDrawer {
    /// What [`Editor::picture_of`] gives.
    pub(crate) fn picture_of(
        &self,
        page: &Page,
        images: &mut page_render::Images,
        side: u32,
    ) -> Option<Result<image::RgbaImage, String>> {
        let pixels_per_inch = f64::from(side) / page.size.width.max(page.size.height);
        // Reading the pictures can take long, and the window draws its page with the same renderer.
        let scene = page_render::scene(page, images, pixels_per_inch);
        let (width, height) = page_render::pixel_size(page, pixels_per_inch);
        let mut view = self.0.lock().ok()?;
        // Neither must the window wait for a new renderer.
        let mut old = None;
        if !view.gpu.has_room(&scene) {
            let device = view.gpu.device.clone();
            drop(view);
            let new = match page_render::new_renderer(&device) {
                Ok(new) => new,
                Err(why) => return Some(Err(why)),
            };
            view = self.0.lock().ok()?;
            old = Some(view.gpu.start_over(new));
        }
        let texture = view.gpu.texture(width, height);
        let drawn = view.gpu.render(&scene, &texture);
        let made = drawn.and_then(|()| view.gpu.read_back(&texture));
        drop(view);
        drop(old);
        Some(made)
    }
}

impl Editor {
    /// Draw the page with its pictures through vello on egui's GPU, from then on (see
    /// [`page_render`]). Without it the editor draws plain stand-ins for pictures. An error when
    /// vello cannot start on that device.
    pub fn attach_gpu(&mut self, render_state: &egui_wgpu::RenderState) -> Result<(), String> {
        let gpu = page_render::Gpu::new(render_state.device.clone(), render_state.queue.clone())?;
        let egui = render_state.renderer.clone();
        let view = PageView { gpu, egui, texture: None, scene: None, shown: None };
        self.view = Some(Arc::new(Mutex::new(view)));
        Ok(())
    }

    /// Whether the page is drawn through vello (a GPU was attached).
    pub fn on_gpu(&self) -> bool {
        self.view.is_some()
    }

    /// The graphics device the page is drawn on, to draw on it elsewhere too; `None` without one.
    pub(crate) fn graphics_device(&self) -> Option<(wgpu::Device, wgpu::Queue)> {
        let view = self.view.as_ref()?.lock().ok()?;
        Some((view.gpu.device.clone(), view.gpu.queue.clone()))
    }

    /// A picture of this page of the project, its longer side this many pixels; `None` when there is
    /// no such page or no GPU to draw it.
    pub fn page_picture(
        &mut self,
        index: usize,
        side: u32,
    ) -> Option<Result<image::RgbaImage, String>> {
        let page = self.as_project().pages.get(index)?.page.clone();
        let mut images = std::mem::take(&mut self.images);
        let picture = self.picture_of(&page, &mut images, side);
        self.images = images;
        picture
    }

    /// A picture of a page of any scrapbook, with its pictures from `images`, its longer side this
    /// many pixels; `None` when there is no GPU to draw it.
    pub fn picture_of(
        &self,
        page: &Page,
        images: &mut page_render::Images,
        side: u32,
    ) -> Option<Result<image::RgbaImage, String>> {
        self.page_drawer()?.picture_of(page, images, side)
    }

    /// What draws this editor's pages, to draw one beside the window; `None` without a GPU.
    pub(crate) fn page_drawer(&self) -> Option<PageDrawer> {
        self.view.clone().map(PageDrawer)
    }

    /// Draw with another editor's page renderer, and look pictures up where it does, after this
    /// one's own places.
    pub(crate) fn draw_as(&mut self, other: &Editor) {
        self.view = other.view.clone();
        for root in other.images.roots() {
            self.images.add_root(root.clone());
        }
    }

    /// Whether the page shown still waits for a picture, or for something made from one.
    pub fn page_loads(&self) -> bool {
        self.images.page_loads()
    }

    /// The part of the page in view, as it was last drawn for the window; `None` without a GPU.
    pub fn page_on_screen(&self) -> Option<Result<image::RgbaImage, String>> {
        let view = self.view.as_ref()?.lock().ok()?;
        let (texture, _) = view.texture.as_ref()?;
        Some(view.gpu.read_back(texture))
    }

    /// Have the page drawn anew, whatever was drawn before.
    pub(super) fn forget_drawn_page(&mut self) {
        if let Some(Ok(mut view)) = self.view.as_ref().map(|view| view.lock()) {
            view.scene = None;
            view.shown = None;
        }
    }

    /// Render the part of the page in view into the page texture when it changed, and paint it.
    /// Returns false when there is no GPU, or the render failed (then egui's painter draws the
    /// page instead). Only what is in view is rendered: a whole page at 400% is bigger than a
    /// texture can be.
    pub(super) fn paint_page_texture(&mut self, painter: &egui::Painter) -> bool {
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
        self.images.take_recoloured();
        if self.images.take_loaded() {
            painter.ctx().request_repaint();
        }
        let generation = self.images.generation();
        let sampling = self.sampling();
        let fresh = view.scene.as_ref().is_some_and(|s| {
            s.page == self.page
                && s.pixels_per_inch == pixels_per_inch
                && s.generation == generation
                && s.sampling == sampling
        });
        if !fresh {
            // Only on the screen: thumbnails and other pictures of a page are drawn as always.
            self.images.sampling = sampling;
            // A large picture has its old colours until the new are worked out, then `wake` has the
            // page drawn again.
            let ctx = painter.ctx().clone();
            let wake = move || ctx.request_repaint();
            let scene =
                page_render::screen_scene(&self.page, &mut self.images, pixels_per_inch, wake);
            self.images.sampling = page_render::Sampling::default();
            let page = self.page.clone();
            view.scene = Some(PageScene { scene, page, pixels_per_inch, generation, sampling });
            view.shown = None;
        }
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
