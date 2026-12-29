//! The page editor's zoom and scrolling: Fit All, the zoom list's levels, Ctrl and the mouse
//! wheel, and where the page then stands on the stage.
//!
//! 100% is one page pixel to one screen pixel, as in the original. Zooming from a menu keeps the
//! middle of the view in place; zooming with the wheel keeps the page point under the pointer
//! (`research/ui-inventory.md`, "Zoom, scrolling and rulers").

use egui::{Event, MouseWheelUnit, Pos2, Rect, Vec2};

use super::geometry::{StageLayout, bounds, fit_scale, lay_out_with_objects};
use super::{Editor, scroll};

/// The zoom list's levels, in percent.
pub const ZOOM_LEVELS: [f64; 10] =
    [10.0, 20.0, 25.0, 50.0, 75.0, 100.0, 150.0, 200.0, 300.0, 400.0];

/// How much one notch of the wheel zooms, with Ctrl held.
pub const WHEEL_STEP: f64 = 1.05;

/// The least and the most the wheel zooms to, in percent. The original has no bounds: it goes on
/// to 0% and past 2800%.
pub const ZOOM_BOUNDS: [f64; 2] = [1.0, 3200.0];

/// How many points of a smooth wheel or trackpad zoom as much as one notch.
const POINTS_PER_NOTCH: f32 = 50.0;

/// What sets a page's zoom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Zoom {
    /// Nothing yet: the page stands at [`Editor::points_per_inch`].
    #[default]
    Unset,
    /// The whole page is kept in view, whatever the window's size.
    FitAll,
    /// The person picked a level or turned the wheel.
    Picked,
}

/// How a page is looked at: kept for each page while another is shown, as the original does.
#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    zoom: Zoom,
    points_per_inch: f32,
    scroll: Vec2,
}

impl Editor {
    /// The shown page's pixels per inch.
    pub fn page_dpi(&self) -> f64 {
        self.page.dpi()
    }

    /// The zoom now, in percent.
    pub fn zoom_percent(&self) -> f64 {
        let pixels = self.pixels_per_point.unwrap_or(1.0);
        f64::from(self.points_per_inch * pixels) / self.page_dpi() * 100.0
    }

    /// Whether Fit All is on.
    pub fn fits_all(&self) -> bool {
        self.zoom == Zoom::FitAll
    }

    /// Whether this level of the zoom list was picked and still stands.
    pub fn is_zoomed_to(&self, percent: f64) -> bool {
        self.zoom == Zoom::Picked && (self.zoom_percent() - percent).abs() < 0.01
    }

    /// Fit All: show the whole page, and keep it whole when the window changes size.
    pub fn fit_all(&mut self) {
        self.zoom = Zoom::FitAll;
        self.scroll = Vec2::ZERO;
        self.zoomed_corner = None;
    }

    /// Fit All, unless a zoom was picked already.
    pub(crate) fn fit_all_at_first(&mut self) {
        if self.zoom == Zoom::Unset {
            self.fit_all();
        }
    }

    /// Zoom to this many percent, the middle of the view staying where it is.
    pub fn zoom_to(&mut self, percent: f64) {
        self.zoom_about(self.stage.center(), percent);
    }

    /// Zoom to this many percent, the page point under this screen point staying there.
    pub fn zoom_about(&mut self, at: Pos2, percent: f64) {
        let kept = self.to_page(at);
        let pixels = f64::from(self.pixels_per_point.unwrap_or(1.0));
        self.points_per_inch = (percent / 100.0 * self.page_dpi() / pixels) as f32;
        self.zoom = Zoom::Picked;
        self.origin += at - self.to_screen(kept);
        self.zoomed_corner = Some(self.origin);
    }

    /// Zoom In: to the next higher level of the zoom list, if there is one.
    pub fn zoom_in(&mut self) {
        let now = self.zoom_percent() + 0.01;
        if let Some(level) = ZOOM_LEVELS.iter().find(|level| **level > now) {
            self.zoom_to(*level);
        }
    }

    /// Zoom Out: to the next lower level of the zoom list, if there is one.
    pub fn zoom_out(&mut self) {
        let now = self.zoom_percent() - 0.01;
        if let Some(level) = ZOOM_LEVELS.iter().rev().find(|level| **level < now) {
            self.zoom_to(*level);
        }
    }

    /// Where the page is shown on the screen, scroll bars and rulers left out (as drawn last
    /// frame).
    pub fn stage(&self) -> Rect {
        self.stage
    }

    /// The page point (inches) the pointer was last over, on the page or on the stage round it.
    pub fn pointer_on_page(&self) -> Option<(f64, f64)> {
        self.pointer_on_page
    }

    /// How the shown page is looked at, to keep while another page is shown.
    pub(super) fn look(&self) -> Look {
        Look { zoom: self.zoom, points_per_inch: self.points_per_inch, scroll: self.scroll }
    }

    /// Look at the page just shown as it was left. One not shown before opens at Fit All.
    pub(super) fn look_as(&mut self, look: Option<Look>) {
        match look {
            Some(look) => {
                self.zoom = look.zoom;
                self.points_per_inch = look.points_per_inch;
                self.scroll = look.scroll;
                self.zoomed_corner = None;
            }
            None if self.zoom == Zoom::Unset => {}
            None => self.fit_all(),
        }
    }

    /// Zoom with Ctrl and the wheel (or a pinch) about the pointer, scroll with the wheel alone.
    pub(super) fn handle_wheel(&mut self, response: &egui::Response) {
        let Some(at) = response.hover_pos() else { return };
        let (factor, scrolled) = response.ctx.input(|input| {
            let factor: f64 = input.events.iter().map(zoom_factor).product();
            (factor, input.smooth_scroll_delta())
        });
        if factor != 1.0 {
            let [least, most] = ZOOM_BOUNDS;
            self.zoom_about(at, (self.zoom_percent() * factor).clamp(least, most));
        }
        self.scroll -= scrolled;
        if let Some(corner) = &mut self.zoomed_corner {
            *corner += scrolled;
        }
    }

    /// Put the page on this part of the window, with scroll bars when it is bigger.
    pub(super) fn lay_out(&mut self, ui: &mut egui::Ui, room: Rect) {
        let pixels = ui.ctx().pixels_per_point();
        if let Some(before) = self.pixels_per_point.replace(pixels) {
            // On a screen of another density the zoom stays the same.
            self.points_per_inch *= before / pixels;
        }
        let page = Vec2::new(self.page.size.width as f32, self.page.size.height as f32);
        if self.gesture.is_none() {
            self.objects_box = self.box_of_objects();
        }
        if self.zoom == Zoom::FitAll {
            self.points_per_inch = self.whole_page_scale(room, page);
        }
        let page = page * self.points_per_inch;
        let objects = self.objects_box * self.points_per_inch;
        let (scroll, corner) = (self.scroll, self.zoomed_corner.take());
        let mut laid = lay_out_with_objects(room, page, objects, |before| {
            corner.map_or(scroll, |corner| room.min + before - corner)
        });
        let scroll = scroll::bars(ui, room, &laid);
        if scroll != laid.scroll {
            laid = lay_out_with_objects(room, page, objects, |_| scroll);
        }
        let StageLayout { view, origin, scroll, .. } = laid;
        self.stage = view;
        self.scroll = scroll;
        // On whole pixels, so the page is not smeared.
        self.origin = (origin * pixels).round() / pixels;
    }
}

impl Editor {
    /// The screen points per inch at which a page of this size (inches) just fits, and no scroll bar
    /// for an object off it covers any of it.
    fn whole_page_scale(&self, room: Rect, page: Vec2) -> f32 {
        let scale = fit_scale(room.size(), page);
        let objects = self.objects_box * scale;
        let [across, down] = lay_out_with_objects(room, page * scale, objects, |_| Vec2::ZERO).bars;
        let bar = |there: bool| if there { scroll::BAR } else { 0.0 };
        // As much on the other side: the page stays in the middle.
        fit_scale(room.size() - 2.0 * Vec2::new(bar(down), bar(across)), page)
    }

    /// The upright box round all the page's objects, in inches from the page's corner.
    fn box_of_objects(&self) -> Rect {
        let boxes = self.page.items().iter().map(|item| {
            let [from, to] = bounds(&item.placement).map(|(x, y)| Pos2::new(x as f32, y as f32));
            Rect::from_min_max(from, to)
        });
        boxes.filter(|each| each.is_finite()).fold(Rect::NOTHING, Rect::union)
    }
}

/// How much one input event zooms.
fn zoom_factor(event: &Event) -> f64 {
    match event {
        Event::MouseWheel { unit, delta, modifiers, .. } if modifiers.command || modifiers.ctrl => {
            let notches = match unit {
                MouseWheelUnit::Point => delta.y / POINTS_PER_NOTCH,
                MouseWheelUnit::Line | MouseWheelUnit::Page => delta.y,
            };
            WHEEL_STEP.powf(f64::from(notches))
        }
        Event::Zoom(factor) => f64::from(*factor),
        _ => 1.0,
    }
}
