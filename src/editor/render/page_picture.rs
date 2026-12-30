//! Pictures of a page as the editor draws it: whole pages, on any thread, and the page on screen.

use std::sync::{Arc, Mutex};

use vello::Scene;

use super::PageView;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;

/// Draws pages as an editor does, on any thread.
#[derive(Clone)]
pub(crate) struct PageDrawer(Arc<Mutex<PageView>>);

impl PageDrawer {
    /// Draw previews apart, with a graphics card too.
    #[cfg(test)]
    pub(super) fn draw_apart(&self, card: &eframe::egui_wgpu::RenderState) {
        self.0.lock().unwrap().apart = Some(super::apart::Apart::new(card));
    }

    /// The page renderer for previews.
    #[cfg(test)]
    pub(super) fn apart(&self) -> Option<super::apart::Apart> {
        self.0.lock().unwrap().apart.clone()
    }

    /// How many page renderers the window had before this one.
    #[cfg(test)]
    pub(super) fn renderers(&self) -> u64 {
        self.0.lock().unwrap().gpu.renderers()
    }

    /// Do this while another thread has the page renderer, as one that draws a preview does. Also
    /// whether it was done by itself: one that waits for the page renderer gets it after a while.
    #[cfg(test)]
    pub(crate) fn while_busy<T>(&self, act: impl FnOnce() -> T) -> (T, bool) {
        let view = self.0.clone();
        let (tell, held) = std::sync::mpsc::channel();
        let (end, ended) = std::sync::mpsc::channel();
        let other = std::thread::spawn(move || {
            let _held = view.lock().unwrap();
            tell.send(()).unwrap();
            ended.recv_timeout(std::time::Duration::from_secs(20)).is_ok()
        });
        held.recv().unwrap();
        let done = act();
        // It may have given up.
        let _ = end.send(());
        (done, other.join().unwrap())
    }

    /// Whether the window's page renderer has the pictures of the page on screen.
    #[cfg(test)]
    pub(super) fn holds_page(&self) -> bool {
        let view = self.0.lock().unwrap();
        view.scene.as_ref().is_some_and(|shown| view.gpu.holds(&shown.scene))
    }

    /// Whether the window's page renderer has room for the pictures of this scene.
    #[cfg(test)]
    pub(super) fn has_room(&self, scene: &Scene) -> bool {
        self.0.lock().unwrap().gpu.has_room(scene)
    }

    /// What [`Editor::picture_of`] gives, for a preview that is drawn while the window goes on. Where the
    /// processor draws, one without room for its pictures in the window's page renderer is drawn apart
    /// from that.
    pub(crate) fn preview_of(
        &self,
        page: &Page,
        images: &mut page_render::Images,
        side: u32,
    ) -> Option<Result<image::RgbaImage, String>> {
        let Some(apart) = self.0.lock().ok()?.apart.clone() else {
            return self.picture_of(page, images, side);
        };
        let pixels_per_inch = f64::from(side) / page.size.width.max(page.size.height);
        // Before the window's renderer is taken, as below.
        let scene = page_render::scene(page, images, pixels_per_inch);
        let (width, height) = page_render::pixel_size(page, pixels_per_inch);
        let mut view = self.0.lock().ok()?;
        if view.gpu.has_place_for(&scene) && view.gpu.has_room(&scene) {
            return Some(picture_with(&mut view.gpu, &scene, width, height));
        }
        drop(view);
        Some(apart.draw(|gpu| picture_with(gpu, &scene, width, height)))
    }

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
        if view.gpu.has_room(&scene) {
            return Some(picture_with(&mut view.gpu, &scene, width, height));
        }
        // Neither must the window wait for a new renderer, nor for the first drawing with it, which
        // is slow. Nor must it get one that lacks the page's pictures: the next drawing of the page, as
        // the first step of a drag, would have to send them all. One that has them is made beside the
        // window; only when that cannot be done it gets this one, once this picture is made.
        let (device, queue) = (view.gpu.device.clone(), view.gpu.queue.clone());
        let before = view.gpu.renderers();
        let spare = view.spare.take();
        drop(view);
        let mut new = match spare.map_or_else(|| page_render::Gpu::new(device, queue), Ok) {
            Ok(new) => new,
            Err(why) => return Some(Err(why)),
        };
        let made = picture_with(&mut new, &scene, width, height);
        if made.is_ok()
            && let Ok(mut view) = self.0.lock()
            // One that came meanwhile has the pictures of the window's page: it stays.
            && view.gpu.renderers() == before
        {
            if view.begin_next_with_page() {
                let old = view.spare.replace(new);
                drop(view);
                drop(old);
            } else {
                let old = view.gpu.go_on_as(new);
                drop(view);
                // Giving back its room takes a while, too.
                drop(old);
            }
        }
        Some(made)
    }
}

/// A picture of this scene, drawn with this renderer.
fn picture_with(
    gpu: &mut page_render::Gpu,
    scene: &Scene,
    width: u32,
    height: u32,
) -> Result<image::RgbaImage, String> {
    let texture = gpu.texture(width, height);
    gpu.render(scene, &texture)?;
    gpu.read_back(&texture)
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use vello::kurbo::Affine;
    use vello::peniko::{Blob, ImageAlphaType, ImageData, ImageFormat};

    use super::*;
    use crate::features::Extras;
    use crate::model::{ItemKind, Paper, Placement, Rgba, Size};

    /// Other programs can hold a drawing up, not in each of a few tries.
    const TRIES: usize = 5;

    /// What draws pages on a graphics card; `None` on a machine without one.
    fn drawer() -> Option<PageDrawer> {
        let made = std::panic::catch_unwind(|| {
            egui_kittest::wgpu::create_render_state(
                egui_kittest::wgpu::default_wgpu_setup(),
                eframe::egui_wgpu::RendererOptions::PREDICTABLE,
            )
        });
        if made.is_err() {
            assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
            eprintln!("skipped: no wgpu adapter on this machine");
        }
        let mut editor = Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none());
        editor.attach_gpu(&made.ok()?).unwrap();
        editor.page_drawer()
    }

    /// A red picture on a white page, and where it is looked up: another one each time.
    fn page() -> (Page, page_render::Images) {
        let mut page = Page::new(Size::new(6.0, 6.0));
        page.background = Paper::Solid(Rgba { r: 255, g: 255, b: 255, a: 255 });
        page.add(ItemKind::Photo { source: "red.png".into() }, Placement::new(1.0, 1.0, 4.0, 4.0));
        let red = image::RgbaImage::from_pixel(300, 300, image::Rgba([200, 30, 30, 255]));
        let mut images = page_render::Images::new();
        images.picture_added("red.png", None, page_render::picture_from_rgba(red));
        (page, images)
    }

    /// Leave no room for other pictures in the page renderer.
    fn fill(drawer: &PageDrawer) {
        let mut scene = Scene::new();
        for _ in 0..2 {
            // Only their sizes count here, so they have no pixels.
            let picture = ImageData {
                data: Blob::from(Vec::new()),
                format: ImageFormat::Rgba8,
                alpha_type: ImageAlphaType::Alpha,
                width: 8000,
                height: 8000,
            };
            scene.draw_image(&picture, Affine::IDENTITY);
        }
        assert!(!drawer.0.lock().unwrap().gpu.has_room(&scene));
    }

    /// Draw a page on another thread: the longest this one waits for the page renderer meanwhile,
    /// as the window would.
    fn longest_wait(drawer: &PageDrawer) -> Duration {
        let (page, mut images) = page();
        let other = drawer.clone();
        let drawing = std::thread::spawn(move || other.picture_of(&page, &mut images, 600));
        let mut longest = Duration::ZERO;
        while !drawing.is_finished() {
            let began = Instant::now();
            drop(drawer.0.lock().unwrap());
            longest = longest.max(began.elapsed());
            std::thread::sleep(Duration::from_micros(50));
        }
        let picture = drawing.join().unwrap().unwrap().unwrap();
        assert_eq!(picture.get_pixel(300, 300).0, [200, 30, 30, 255]);
        assert_eq!(picture.get_pixel(20, 20).0, [255, 255, 255, 255]);
        longest
    }

    /// The first drawing with a new renderer is slow, most of all where the processor draws: the
    /// window does not wait for it.
    #[test]
    fn the_first_drawing_with_a_new_renderer_does_not_hold_the_window_up() {
        let Some(drawer) = drawer() else { return };
        longest_wait(&drawer);
        let mut usual: Vec<_> = (0..TRIES).map(|_| longest_wait(&drawer)).collect();
        let renderers = || drawer.0.lock().unwrap().gpu.renderers();
        let new = |_| {
            fill(&drawer);
            let before = renderers();
            let wait = longest_wait(&drawer);
            assert_eq!(renderers(), before + 1, "no new renderer was needed");
            wait
        };
        let mut new: Vec<_> = (0..TRIES).map(new).collect();
        println!("longest waits: usual drawings {usual:?}, first ones of a new renderer {new:?}");
        usual.sort();
        new.sort();
        // The middle ones.
        assert!(new[TRIES / 2] <= usual[TRIES / 2], "{new:?}, usually {usual:?}");
    }
}
