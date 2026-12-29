//! The shown page's vello scene: what it was made from, and making it again when that changes.

use vello::Scene;
use vello::kurbo::Rect;

use super::PageView;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;

/// A whole page's scene, and what it was made from.
pub(super) struct PageScene {
    pub(super) scene: Scene,
    page: Page,
    pixels_per_inch: f64,
    /// The pictures' generation ([`page_render::Images::generation`]).
    generation: u64,
    sampling: page_render::Sampling,
    /// What was in view.
    seen: page_render::SeenPlaces,
}

impl Editor {
    /// Take in the pictures that arrived, and make the scene in `view` again when the page, the
    /// zoom, a picture or which pictures are in view changed since it was made. `part`: the part of
    /// the page in view, in its pixels.
    pub(super) fn refresh_scene(
        &mut self,
        view: &mut PageView,
        ctx: &egui::Context,
        pixels_per_inch: f64,
        part: Rect,
    ) {
        self.images.take_recoloured();
        if self.images.take_loaded() {
            ctx.request_repaint();
        }
        let generation = self.images.generation();
        let sampling = self.sampling();
        let fresh = view.scene.as_ref().is_some_and(|s| {
            s.page == self.page
                && s.pixels_per_inch == pixels_per_inch
                && s.generation == generation
                && s.sampling == sampling
                && s.seen.same_in(part)
        });
        if !fresh {
            // Only on the screen: thumbnails and other pictures of a page are drawn as always.
            self.images.sampling = sampling;
            self.images.look_at(Some(part));
            // A large picture has its old colours until the new are worked out, then `wake` has the
            // page drawn again.
            let ctx = ctx.clone();
            let wake = move || ctx.request_repaint();
            let scene =
                page_render::screen_scene(&self.page, &mut self.images, pixels_per_inch, wake);
            self.images.sampling = page_render::Sampling::default();
            self.images.look_at(None);
            let seen = self.images.seen_places();
            let page = self.page.clone();
            view.scene =
                Some(PageScene { scene, page, pixels_per_inch, generation, sampling, seen });
            view.shown = None;
        }
    }
}
