//! The editor's page drawing on the GPU: vello renders the page into a texture egui shows.
//! This file holds the renderer's state; its children draw with it.

mod apart;
mod on_page;
mod page_picture;
#[cfg(test)]
mod preview_frames;
mod scene;
mod screen;

use std::sync::{Arc, Mutex};

use eframe::egui_wgpu::{self, wgpu};
use egui::mutex::RwLock;

use super::Editor;
use crate::page_render;
pub(crate) use page_picture::PageDrawer;
use scene::PageScene;
pub(super) use screen::Painted;

/// The page renderer's state in the editor: vello on egui's GPU, rendering into a texture egui
/// shows.
pub(super) struct PageView {
    gpu: page_render::Gpu,
    /// Another one, for previews, where that helps.
    apart: Option<apart::Apart>,
    /// egui's renderer, to show the page texture through.
    egui: Arc<RwLock<egui_wgpu::Renderer>>,
    /// The page texture and its id in egui.
    texture: Option<(wgpu::Texture, egui::TextureId)>,
    /// The page's scene, made again only when the page, the zoom or a picture changes.
    scene: Option<PageScene>,
    /// The part of the stage that scene is rendered into the texture for, once it is.
    shown: Option<screen::Part>,
    /// Which of its renderers the graphics card drew the page with last
    /// ([`page_render::Gpu::renderers`]).
    drawn_with: Option<u64>,
    /// The renderer that follows this one when its room for pictures is full.
    next_card: page_render::NextCard,
    /// Draws previews and thumbnails the page renderer has no room for, until that one is there.
    spare: Option<page_render::Gpu>,
    /// Whether the page being opened waits for that one with its pictures.
    waits_for_room: bool,
    /// When the page was last zoomed (egui's time).
    zoomed_at: Option<f64>,
    /// When the page last changed.
    changed_at: Option<f64>,
    /// The part of the page in view, in its pixels, and when it last changed.
    part: Option<vello::kurbo::Rect>,
    moved_at: Option<f64>,
    /// How often a renderer was filled since then, or since the page changed.
    fills: u32,
}

impl std::fmt::Debug for PageView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageView").field("shown", &self.shown).finish()
    }
}

impl Editor {
    /// Draw the page with its pictures through vello on egui's GPU, from then on (see
    /// [`page_render`]). Without it the editor draws plain stand-ins for pictures. An error when
    /// vello cannot start on that device.
    pub fn attach_gpu(&mut self, render_state: &egui_wgpu::RenderState) -> Result<(), String> {
        let gpu = page_render::Gpu::new(render_state.device.clone(), render_state.queue.clone())?;
        // Before the window is seen: no frame after it waits for the driver then.
        if let Err(e) = page_render::copy_once(&gpu.device, &gpu.queue) {
            eprintln!("page render: {e}");
        }
        let egui = render_state.renderer.clone();
        let view = PageView {
            gpu,
            apart: apart::Apart::where_it_helps(render_state),
            egui,
            texture: None,
            scene: None,
            shown: None,
            drawn_with: None,
            next_card: page_render::NextCard::default(),
            spare: None,
            waits_for_room: false,
            zoomed_at: None,
            changed_at: None,
            part: None,
            moved_at: None,
            fills: 0,
        };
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

    /// Draw with another editor's page renderer, and look pictures up where it does, after this
    /// one's own places.
    pub(crate) fn draw_as(&mut self, other: &Editor) {
        self.view = other.view.clone();
        for root in other.images.roots() {
            self.images.add_root(root.clone());
        }
    }

    /// Whether the page shown still waits for a picture, or for something made from one: a shadow
    /// or a picture stretched by a zoom gets sharp a moment later.
    pub fn page_loads(&self) -> bool {
        let view = self.view.as_ref().and_then(|view| view.lock().ok());
        let rough = view.and_then(|view| view.scene.as_ref().map(PageScene::is_rough));
        self.images.page_loads() || rough == Some(true)
    }

    /// Have the page drawn anew, whatever was drawn before.
    pub(super) fn forget_drawn_page(&mut self) {
        self.painted = None;
        if let Some(Ok(mut view)) = self.view.as_ref().map(|view| view.lock()) {
            view.scene = None;
            view.shown = None;
        }
    }
}
