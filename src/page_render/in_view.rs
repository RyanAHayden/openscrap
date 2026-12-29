//! What of the page is in view. A picture out of view is left out of the scene for the screen, so
//! that it takes no room on the graphics card from those in view. The scene stays right while the
//! page is scrolled until a picture comes into view or leaves it. Exports and prints have no view:
//! all of the page is drawn.

use vello::kurbo::Rect;

use super::pictures::Images;

/// The part of the page in view, and what was asked about it for the scene being made.
#[derive(Debug, Clone, Default)]
pub(super) struct View {
    /// In page pixels; `None`: all of it.
    part: Option<Rect>,
    asked: Vec<(Rect, bool)>,
}

/// Which places of a page were in view when its scene was made, and which were not.
#[derive(Debug, Clone, Default)]
pub struct SeenPlaces(Vec<(Rect, bool)>);

impl SeenPlaces {
    /// Whether a scene made with this part of the page in view would have the same pictures.
    pub fn same_in(&self, part: Rect) -> bool {
        self.0.iter().all(|(place, seen)| overlap(*place, part) == *seen)
    }
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}

impl Images {
    /// Only this part of the page, in page pixels, is in view for the scenes made from now on;
    /// `None`: all of it.
    pub fn look_at(&mut self, part: Option<Rect>) {
        self.view.part = part;
    }

    /// What was in view for the last scene made.
    pub fn seen_places(&mut self) -> SeenPlaces {
        SeenPlaces(std::mem::take(&mut self.view.asked))
    }

    /// A scene is begun.
    pub(super) fn start_view(&mut self) {
        self.view.asked.clear();
    }

    /// Whether anything of this place, in page pixels, is in view.
    pub(super) fn in_view(&mut self, place: Rect) -> bool {
        let Some(part) = self.view.part else { return true };
        // A pixel more: edges are drawn soft.
        let place = place.inflate(1.0, 1.0);
        let seen = overlap(place, part);
        self.view.asked.push((place, seen));
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_is_right_until_something_comes_into_view_or_leaves_it() {
        let mut images = Images::new();
        let (near, far) = (Rect::new(10.0, 10.0, 50.0, 50.0), Rect::new(200.0, 0.0, 300.0, 90.0));
        assert!(images.in_view(near) && images.in_view(far));
        images.look_at(Some(Rect::new(0.0, 0.0, 100.0, 100.0)));
        images.start_view();
        assert!(images.in_view(near) && !images.in_view(far));
        let seen = images.seen_places();
        assert!(seen.same_in(Rect::new(20.0, 0.0, 120.0, 100.0)));
        assert!(!seen.same_in(Rect::new(110.0, 0.0, 210.0, 100.0)));
        assert!(!seen.same_in(Rect::new(60.0, 0.0, 160.0, 100.0)));
    }
}
