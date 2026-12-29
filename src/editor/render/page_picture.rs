//! Pictures of a page as the editor draws it: whole pages, on any thread, and the page on screen.

use std::sync::{Arc, Mutex};

use super::PageView;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;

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

    /// The part of the page in view, as it was last drawn for the window; `None` without a GPU.
    pub fn page_on_screen(&self) -> Option<Result<image::RgbaImage, String>> {
        let view = self.view.as_ref()?.lock().ok()?;
        let (texture, _) = view.texture.as_ref()?;
        let whole = view.gpu.read_back(texture);
        let Some(part) = &view.shown else { return Some(whole) };
        // The texture has the stage round the page, too.
        let (x, y, width, height) =
            part.of_page(page_render::pixel_size(&self.page, part.pixels_per_inch));
        Some(whole.map(|whole| image::imageops::crop_imm(&whole, x, y, width, height).to_image()))
    }
}
