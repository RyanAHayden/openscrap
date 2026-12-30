//! The shown page's vello scene: what it was made from, and making it again when that changes.

use std::time::Duration;

use vello::Scene;
use vello::kurbo::Rect;

use super::PageView;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;

/// So many seconds after its last step a zoom, a scroll or a drag that is held still is over, and the
/// page gets sharp: longer than from one notch of a wheel that is turned to the next.
const ZOOM_OVER: f64 = 0.15;
/// How often a graphics card is filled anew for a page that stays as it is. One to three times do; were
/// it never enough, the page would keep the machine busy for ever.
const MOST_FILLS: u32 = 8;

/// A page being opened with fewer bytes of pictures than this takes them as they come: the graphics card
/// makes the room for these in a moment.
const FEW: usize = 8 << 20;

/// A whole page's scene, and what it was made from.
pub(super) struct PageScene {
    pub(super) scene: Scene,
    /// The window it is shown in.
    ctx: egui::Context,
    page: Page,
    pixels_per_inch: f64,
    /// The pictures' generation ([`page_render::Images::generation`]).
    generation: u64,
    sampling: page_render::Sampling,
    /// What was in view.
    seen: page_render::SeenPlaces,
    /// Whether it was made while the page was zoomed or an object changed.
    moving: Moving,
    unfinished: page_render::Unfinished,
    /// What it lacks that the graphics card has no room for, unless it starts anew.
    next: Option<page_render::ForNextCard>,
    /// All it has, while the page is being opened.
    opening: Option<page_render::ForNextCard>,
}

/// What goes on while a scene is made: what can wait is done after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Moving {
    /// The page is zoomed.
    zooming: bool,
    /// An object is resized, turned or bent.
    changing: bool,
}

impl Moving {
    fn any(self) -> bool {
        self.zooming || self.changing
    }
}

impl PageScene {
    /// Whether something in it is stretched, until it is there in the right size.
    pub(super) fn is_rough(&self) -> bool {
        self.unfinished.rough
    }
}

impl PageView {
    /// Have the next renderer made with the pictures of the page on screen, after this one had no
    /// room for a preview's: the window goes on with this one until then. False when there is no such
    /// page, or it cannot be done.
    pub(super) fn begin_next_with_page(&mut self) -> bool {
        let Some(shown) = self.scene.as_ref().filter(|_| !self.next_card.failed()) else {
            return false;
        };
        let Some(next) = page_render::ForNextCard::of_scene(&shown.scene) else { return false };
        let waker = shown.ctx.clone();
        self.next_card.begin(&self.gpu, next, move || waker.request_repaint());
        self.next_card.is_coming(&self.gpu)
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
        if let Some(used) = view.next_card.take(&mut view.gpu) {
            if used {
                view.drawn_with = Some(view.gpu.renderers());
            }
            if let Some(spare) = view.spare.take() {
                // Giving back its room takes a while.
                std::thread::spawn(move || drop(spare));
            }
            if let Some(scene) = &mut view.scene {
                scene.unfinished.again = true;
            }
        }
        self.see_to_room(view, ctx, pixels_per_inch, part);
        if !view.waits_for_room && self.images.take_loaded() {
            ctx.request_repaint();
        }
        let generation = self.images.generation();
        let sampling = self.sampling();
        let now = ctx.input(|input| input.time);
        let last = view.scene.as_ref();
        if last.is_some_and(|s| s.pixels_per_inch != pixels_per_inch && s.page == self.page) {
            view.zoomed_at = Some(now);
        }
        if last.is_some_and(|s| s.page != self.page) {
            view.changed_at = Some(now);
        }
        // How long until the zoom counts as over, unless it goes on; and a change of an object, which
        // is over when it is let go, too.
        let left = |at: Option<f64>| at.map(|at| at + ZOOM_OVER - now).filter(|left| *left > 0.0);
        let zoom_left = left(view.zoomed_at);
        let change_left = left(view.changed_at).filter(|_| self.gesture.is_some());
        let moving = Moving { zooming: zoom_left.is_some(), changing: change_left.is_some() };
        let still = zoom_left.into_iter().chain(change_left).reduce(f64::max);
        // Another page can look the same, as a duplicate does.
        let fresh = !self.images.is_new_page()
            && last.is_some_and(|s| {
                s.page == self.page
                    && s.pixels_per_inch == pixels_per_inch
                    && s.generation == generation
                    && s.sampling == sampling
                    && s.seen.same_in(part)
                    && !s.unfinished.again
                    && (s.moving == moving || !s.unfinished.rough)
            });
        if last.is_none_or(|s| s.page != self.page) {
            view.fills = 0;
        }
        if !fresh {
            let mut made = self.make_scene(view, ctx, pixels_per_inch, part, moving);
            if !view.gpu.has_room(&made.scene) && !view.next_card.failed() {
                if let Some(next) = made.opening.take().filter(|_| view.fills < MOST_FILLS) {
                    // What is new waits for the next, as on a page just shown.
                    view.fills += 1;
                    self.images.undo_loading_scene();
                    self.begin_next_card(view, ctx, next);
                }
                // Drawn from what is there, until the next has the rest.
                made = self.make_scene(view, ctx, pixels_per_inch, part, moving);
            }
            view.scene = Some(made);
            view.shown = None;
        }
        if moving.any() || view.part.replace(part) != Some(part) {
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

    /// Have the room for the pictures of a page that was just opened made beside the window, when the
    /// graphics card has too little: made while the page is drawn it holds the window up, and all
    /// pictures that are there already are sent again. The page's own pictures wait for it.
    fn see_to_room(
        &mut self,
        view: &mut PageView,
        ctx: &egui::Context,
        pixels_per_inch: f64,
        part: Rect,
    ) {
        if self.images.is_new_page() {
            view.next_card.another_page();
            view.waits_for_room = false;
            let bytes = page_render::picture_bytes(&self.page, pixels_per_inch, part);
            if bytes > FEW && !view.gpu.has_room_for(bytes) && !view.next_card.failed() {
                self.begin_next_card(view, ctx, page_render::ForNextCard::only_room());
            }
        } else if view.waits_for_room && !view.next_card.is_coming(&view.gpu) {
            // It is there, or another one came between, or none will.
            view.waits_for_room = false;
            if let Some(scene) = &mut view.scene {
                scene.unfinished.again = true;
            }
        }
        self.images.hold_loaded(view.waits_for_room);
    }

    /// Have the next renderer made for the page being opened, which waits for it.
    fn begin_next_card(
        &mut self,
        view: &mut PageView,
        ctx: &egui::Context,
        next: page_render::ForNextCard,
    ) {
        let waker = ctx.clone();
        view.next_card.begin(&view.gpu, next, move || waker.request_repaint());
        view.waits_for_room = view.next_card.is_coming(&view.gpu);
        self.images.hold_loaded(view.waits_for_room);
    }

    /// The page's scene as it can be drawn now.
    fn make_scene(
        &mut self,
        view: &mut PageView,
        ctx: &egui::Context,
        pixels_per_inch: f64,
        part: Rect,
        moving: Moving,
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
        self.images.follow(moving.zooming, card);
        self.images.follow_change(moving.changing);
        // Asked before the scene is made: its last picture may be new in this one.
        let opening = self.images.is_new_page() || self.images.page_loads();
        let opening = opening && !view.waits_for_room;
        let waker = ctx.clone();
        let wake = move || waker.request_repaint();
        // A large picture has its old colours until the new are worked out, then `wake` has the page
        // drawn again.
        let scene = page_render::screen_scene(&self.page, &mut self.images, pixels_per_inch, wake);
        self.images.sampling = page_render::Sampling::default();
        self.images.look_at(None);
        let seen = self.images.seen_places();
        let opening = opening.then(|| self.images.for_next_card());
        let next = (full && !moving.any()).then(|| self.images.for_next_card());
        let unfinished = self.images.unfinished();
        let next = next.filter(|_| unfinished.rough);
        let page = self.page.clone();
        PageScene {
            scene,
            ctx: ctx.clone(),
            page,
            pixels_per_inch,
            generation,
            sampling,
            seen,
            moving,
            unfinished,
            next,
            opening,
        }
    }
}
