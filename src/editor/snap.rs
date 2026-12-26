//! Snapping: items being moved stop with their edge on the page's edge when they come close to it.
//! What snaps, how close and the key that stops it were measured in the original
//! (`research/snapping.md`).

use super::{Editor, bounds};
use crate::model::{ItemId, ItemKind, Size};
use crate::page_render::text_ink;

/// How close to the page's edge a moved item's edge snaps to it, in screen points: the same at
/// every zoom.
pub const SNAP_REACH: f32 = 4.0;

/// How far to move a box along one axis so that its near edge is on the page's: the box is
/// between `from` and `to`, the page between 0 and `page`, and only a gap smaller than `reach`
/// counts. The nearer edge wins. 0 when neither is that close.
pub fn snap_offset(from: f64, to: f64, page: f64, reach: f64) -> f64 {
    let (start, end) = (-from, page - to);
    let nearer = if start.abs() <= end.abs() { start } else { end };
    if nearer.abs() < reach { nearer } else { 0.0 }
}

/// The snapping of a move in progress.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Snapping {
    /// The upright box round what is moved, where the pointer alone would have it (inches).
    free: [(f64, f64); 2],
    /// How far from there it is snapped.
    by: (f64, f64),
}

impl Snapping {
    /// The snapping of a move of what is in this box.
    pub(super) fn new(free: [(f64, f64); 2]) -> Snapping {
        Snapping { free, by: (0.0, 0.0) }
    }

    /// The step (inches) to move by when the pointer moved by `step`, on a page of this size.
    /// `reach` says how close snaps across and down the page: `None` leaves that way as it is.
    pub(super) fn step(
        &mut self,
        step: (f64, f64),
        page: Size,
        reach: (Option<f64>, Option<f64>),
    ) -> (f64, f64) {
        for corner in &mut self.free {
            *corner = (corner.0 + step.0, corner.1 + step.1);
        }
        let [from, to] = self.free;
        let was = self.by;
        if let Some(reach) = reach.0 {
            self.by.0 = snap_offset(from.0, to.0, page.width, reach);
        }
        if let Some(reach) = reach.1 {
            self.by.1 = snap_offset(from.1, to.1, page.height, reach);
        }
        (step.0 + self.by.0 - was.0, step.1 + self.by.1 - was.1)
    }
}

impl Editor {
    /// The snapping of a move of these items: one box round them all, a turned picture by its
    /// corners and a text by its letters, not its frame.
    pub(super) fn snapping(&self, items: &[ItemId]) -> Snapping {
        let boxes = items.iter().filter_map(|id| self.page.get(*id)).map(|item| {
            let letters = match &item.kind {
                ItemKind::Text(text) => text_ink(&item.placement, text, &self.images),
                _ => None,
            };
            letters.unwrap_or_else(|| bounds(&item.placement))
        });
        let all = boxes
            .reduce(|[a, b], [c, d]| [(a.0.min(c.0), a.1.min(c.1)), (b.0.max(d.0), b.1.max(d.1))]);
        Snapping::new(all.unwrap_or_default())
    }
}
