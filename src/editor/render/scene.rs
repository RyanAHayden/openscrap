//! The shown page's vello scene: what it was made from, and making it again when that changes.

use std::time::Duration;

use vello::Scene;
use vello::kurbo::Rect;

use super::PageView;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;

/// So many seconds after its last step a zoom or a scroll is over, and the page gets sharp: longer
/// than from one notch of a wheel that is turned to the next.
const ZOOM_OVER: f64 = 0.15;
/// How often a graphics card is filled anew for a page that stays as it is. One to three times do; were
/// it never enough, the page would keep the machine busy for ever.
const MOST_FILLS: u32 = 8;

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
    /// Whether it was made while the page was zoomed.
    zooming: bool,
    unfinished: page_render::Unfinished,
    /// What it lacks that the graphics card has no room for, unless it starts anew.
    next: Option<page_render::ForNextCard>,
}

impl PageScene {
    /// Whether something in it is stretched, until it is there in the right size.
    pub(super) fn is_rough(&self) -> bool {
        self.unfinished.rough
    }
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
        if let Some(used) = view.next_card.take(&mut view.gpu) {
            if used {
                view.drawn_with = Some(view.gpu.renderers());
            }
            if let Some(scene) = &mut view.scene {
                scene.unfinished.again = true;
            }
        }
        let generation = self.images.generation();
        let sampling = self.sampling();
        let now = ctx.input(|input| input.time);
        let last = view.scene.as_ref();
        if last.is_some_and(|s| s.pixels_per_inch != pixels_per_inch && s.page == self.page) {
            view.zoomed_at = Some(now);
        }
        // How long until the zoom counts as over, unless it goes on.
        let still = view.zoomed_at.map(|at| at + ZOOM_OVER - now).filter(|still| *still > 0.0);
        let zooming = still.is_some();
        let fresh = last.is_some_and(|s| {
            s.page == self.page
                && s.pixels_per_inch == pixels_per_inch
                && s.generation == generation
                && s.sampling == sampling
                && s.seen.same_in(part)
                && !s.unfinished.again
                && (s.zooming == zooming || !s.unfinished.rough)
        });
        if last.is_none_or(|s| s.page != self.page) {
            view.fills = 0;
        }
        if !fresh {
            let mut made = self.make_scene(view, ctx, pixels_per_inch, part, zooming);
            if !view.gpu.has_room(&made.scene) && !view.next_card.failed() {
                // Drawn from what is there, until the next has the rest.
                made = self.make_scene(view, ctx, pixels_per_inch, part, zooming);
            }
            view.scene = Some(made);
            view.shown = None;
        }
        if zooming || view.part.replace(part) != Some(part) {
            view.moved_at = Some(now);
            view.fills = 0;
        }
        let Some(scene) = &mut view.scene else { return };
        // The next frame draws it sharper. While shadows are made, `wake` asks for that.
        if scene.unfinished.again {
            ctx.request_repaint();
        } else if let Some(still) = still.filter(|_| scene.unfinished.rough) {
            ctx.request_repaint_after(Duration::from_secs_f64(still));
        }
        // The window's frames are late while a graphics card is filled: not while the page moves.
        // Nor before all it is to have is made: `wake` tells when more is.
        if scene.next.is_some() && !self.images.makes_more() {
            let still = view.moved_at.map_or(0.0, |at| at + ZOOM_OVER - now);
            if still > 0.0 {
                ctx.request_repaint_after(Duration::from_secs_f64(still));
            } else if let Some(next) = scene.next.take().filter(|_| view.fills < MOST_FILLS) {
                view.fills += 1;
                let waker = ctx.clone();
                view.next_card.begin(&view.gpu, next, move || waker.request_repaint());
            }
        }
    }

    /// The page's scene as it can be drawn now.
    fn make_scene(
        &mut self,
        view: &mut PageView,
        ctx: &egui::Context,
        pixels_per_inch: f64,
        part: Rect,
        zooming: bool,
    ) -> PageScene {
        let (generation, sampling) = (self.images.generation(), self.sampling());
        // Only on the screen: thumbnails and other pictures of a page are drawn as always.
        self.images.sampling = sampling;
        self.images.look_at(Some(part));
        // After a thumbnail the graphics card may have none of the page's pictures.
        let same = view.drawn_with == Some(view.gpu.renderers());
        let card =
            view.gpu.on_card().filter(|card| same && !(card.full && view.next_card.failed()));
        let full = card.as_ref().is_some_and(|card| card.full);
        self.images.follow(zooming, card);
        let waker = ctx.clone();
        let wake = move || waker.request_repaint();
        // A large picture has its old colours until the new are worked out, then `wake` has the page
        // drawn again.
        let scene = page_render::screen_scene(&self.page, &mut self.images, pixels_per_inch, wake);
        self.images.sampling = page_render::Sampling::default();
        self.images.look_at(None);
        let seen = self.images.seen_places();
        let next = (full && !zooming).then(|| self.images.for_next_card());
        let unfinished = self.images.unfinished();
        let next = next.filter(|_| unfinished.rough);
        let page = self.page.clone();
        PageScene {
            scene,
            page,
            pixels_per_inch,
            generation,
            sampling,
            seen,
            zooming,
            unfinished,
            next,
        }
    }
}
