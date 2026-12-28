//! The Align menu's work: lining objects up, spacing them evenly and making them the same size, by
//! the dominant object or, with To Page on, by the page. The rules were measured in the original
//! (`research/align.md`).

use super::{Editor, MIN_SIDE, bounds, corners};
use crate::model::{Item, ItemId, ItemKind, Placement, Size, TextItem, TextKind};
use crate::page_render::text_ink;
use crate::project_model::{ribbon_box, ribbon_points};

/// The edges or centers Align lines up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    CenterHorizontal,
    Right,
    Top,
    CenterVertical,
    Bottom,
}

/// What Make Same makes the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Same {
    Width,
    Height,
    Size,
}

/// The direction Distribute spaces objects out in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

/// An upright box on the page: its top-left and bottom-right, in inches.
type Extent = [(f64, f64); 2];

fn width([from, to]: Extent) -> f64 {
    to.0 - from.0
}

fn height([from, to]: Extent) -> f64 {
    to.1 - from.1
}

impl Editor {
    /// Whether there is something to align: two selected objects, or one with To Page on.
    pub fn can_align(&self) -> bool {
        self.selection().len() >= if self.align_to_page { 1 } else { 2 }
    }

    /// Line the selected objects up with the dominant one, or with the page.
    pub fn align(&mut self, edge: Edge) {
        let Some(target) = self.align_target() else { return };
        self.change_aligned("align object(s)", |editor| {
            for id in editor.aligned() {
                let Some(own) = editor.extent(id) else { continue };
                let middle = |[from, to]: Extent| ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
                let (dx, dy) = match edge {
                    Edge::Left => (target[0].0 - own[0].0, 0.0),
                    Edge::CenterHorizontal => (middle(target).0 - middle(own).0, 0.0),
                    Edge::Right => (target[1].0 - own[1].0, 0.0),
                    Edge::Top => (0.0, target[0].1 - own[0].1),
                    Edge::CenterVertical => (0.0, middle(target).1 - middle(own).1),
                    Edge::Bottom => (0.0, target[1].1 - own[1].1),
                };
                editor.move_by(id, dx, dy);
            }
        });
    }

    /// Leave the same gap between the selected objects, in the order of their left (or top) edges.
    /// The first and the last stay where they are; with To Page on they go to the page's edges, and
    /// a single object to its middle. Pinned objects are passed over. Objects that do not fit side by side overlap evenly.
    pub fn distribute(&mut self, direction: Direction) {
        let along = |[from, to]: Extent| match direction {
            Direction::Horizontal => (from.0, to.0),
            Direction::Vertical => (from.1, to.1),
        };
        let mut row: Vec<(ItemId, (f64, f64))> = self
            .unpinned()
            .into_iter()
            .filter_map(|id| self.extent(id).map(|extent| (id, along(extent))))
            .collect();
        row.sort_by(|a, b| a.1.0.total_cmp(&b.1.0));
        let (Some(first), Some(last)) = (row.first(), row.last()) else { return };
        let (from, to) =
            if self.align_to_page { along(self.page_extent()) } else { (first.1.0, last.1.1) };
        let taken: f64 = row.iter().map(|(_, (from, to))| to - from).sum();
        let free = to - from - taken;
        let (mut at, gap) = match row.len() {
            1 if self.align_to_page => (from + free / 2.0, 0.0),
            1 => return,
            n => (from, free / (n - 1) as f64),
        };
        self.change_aligned("distribute object(s)", |editor| {
            for (id, (from, to)) in row {
                let by = at - from;
                match direction {
                    Direction::Horizontal => editor.move_by(id, by, 0.0),
                    Direction::Vertical => editor.move_by(id, 0.0, by),
                }
                at += to - from + gap;
            }
        });
    }

    /// Make the selected objects as wide or high as the dominant one (or the page), keeping their
    /// shape and their center, or give them its size, keeping their top-left corner.
    pub fn make_same(&mut self, same: Same) {
        let Some(target) = self.align_target() else { return };
        let size = self.target_size(target);
        let name = match same {
            Same::Width => "make same width",
            Same::Height => "make same height",
            Same::Size => "make same size",
        };
        self.change_aligned(name, |editor| {
            for id in editor.aligned() {
                let Some(own) = editor.extent(id) else { continue };
                match same {
                    Same::Width => editor.scale(id, own, width(target) / width(own)),
                    Same::Height => editor.scale(id, own, height(target) / height(own)),
                    Same::Size => editor.set_size(id, own, size),
                }
            }
        });
    }

    /// Make a change as one Undo step.
    fn change_aligned(&mut self, name: &'static str, change: impl FnOnce(&mut Editor)) {
        let before = self.page.clone();
        change(self);
        self.remember_as(name, before);
    }

    /// The objects that follow the dominant one, or with To Page on all the selected ones. Pinned
    /// objects follow nothing.
    fn aligned(&self) -> Vec<ItemId> {
        let mut ids = self.unpinned();
        ids.retain(|id| self.align_to_page || Some(*id) != self.selected);
        ids
    }

    /// The box the others are aligned with: the page's or the dominant object's.
    fn align_target(&self) -> Option<Extent> {
        if !self.can_align() {
            return None;
        }
        if self.align_to_page { Some(self.page_extent()) } else { self.extent(self.selected?) }
    }

    /// The size Make Same Size gives: the page's or the dominant object's own, before its turn.
    /// Ribbon text has no box, so its letters count.
    fn target_size(&self, target: Extent) -> Size {
        let letters = |id| self.page.get(id).is_some_and(|item| ribbon(item).is_some());
        let dominant = self.selected.filter(|id| !self.align_to_page && !letters(*id));
        let size = dominant.and_then(|id| self.page.placement(id)).map(|p| p.size);
        size.unwrap_or(Size::new(width(target), height(target)))
    }

    fn page_extent(&self) -> Extent {
        [(0.0, 0.0), (self.page.size.width, self.page.size.height)]
    }

    /// The upright box round what an object shows: a picture's or a group's turned frame, a text's
    /// letters.
    pub(super) fn extent(&self, id: ItemId) -> Option<Extent> {
        let placement = self.page.placement(id)?;
        let ink = match self.page.get(id).map(|item| &item.kind) {
            Some(ItemKind::Text(text)) => text_ink(&placement, text, &self.images),
            _ => None,
        };
        Some(ink.unwrap_or_else(|| bounds(&placement)))
    }

    /// Scale an object about the middle of its extent. The letters of journal and ribbon text grow
    /// with it; a caption's fill its box anyway.
    fn scale(&mut self, id: ItemId, own: Extent, by: f64) {
        let Some(p) = self.page.placement(id) else { return };
        if !by.is_finite() {
            return; // It has no width or no height to scale.
        }
        let least = MIN_SIDE / p.size.width.min(p.size.height);
        let by = by.max(least.min(1.0));
        let (x, y) = ((own[0].0 + own[1].0) / 2.0, (own[0].1 + own[1].1) / 2.0);
        let size = Size::new(p.size.width * by, p.size.height * by);
        let place = Placement { x: x + (p.x - x) * by, y: y + (p.y - y) * by, size, ..p };
        self.place(id, place);
        self.scale_letters(id, by);
    }

    fn scale_letters(&mut self, id: ItemId, by: f64) {
        if let Some(ItemKind::Text(text)) = self.page.kind_mut(id)
            && text.kind != TextKind::Caption
        {
            text.point_size *= by;
        }
    }

    /// Give an object this size before its turn, its top-left corner kept. A group keeps its shape
    /// and gets as big as fits in this size.
    fn set_size(&mut self, id: ItemId, own: Extent, mut size: Size) {
        let Some(p) = self.page.placement(id) else { return };
        if self.is_group(id) {
            let by = (size.width / p.size.width).min(size.height / p.size.height);
            size = Size::new(p.size.width * by, p.size.height * by);
        }
        if let Some(text) = self.page.get(id).and_then(ribbon) {
            let by = (size.width / width(own), size.height / height(own));
            let points = ribbon_points(&p, &text.curve);
            self.stretch_ribbon(id, points, by);
            return;
        }
        let new = Placement { size, ..p };
        let (kept, moved) = (corners(&p)[0], corners(&new)[0]);
        self.place(id, Placement { x: p.x + kept.0 - moved.0, y: p.y + kept.1 - moved.1, ..new });
    }

    /// Stretch ribbon text's curve across and down the page about the middle between its two ends.
    /// Its letters grow by the root mean square of the two.
    fn stretch_ribbon(&mut self, id: ItemId, mut points: Vec<(f64, f64)>, by: (f64, f64)) {
        let (Some(&start), Some(&end)) = (points.first(), points.last()) else { return };
        if !by.0.is_finite() || !by.1.is_finite() {
            return;
        }
        let (x, y) = ((start.0 + end.0) / 2.0, (start.1 + end.1) / 2.0);
        for point in &mut points {
            *point = (x + (point.0 - x) * by.0, y + (point.1 - y) * by.1);
        }
        let (placement, curve) = ribbon_box(&points);
        self.place(id, placement);
        if let Some(ItemKind::Text(text)) = self.page.kind_mut(id) {
            text.curve = curve;
        }
        self.scale_letters(id, ((by.0 * by.0 + by.1 * by.1) / 2.0).sqrt());
    }
}

/// The text of an item that is ribbon text.
fn ribbon(item: &Item) -> Option<&TextItem> {
    match &item.kind {
        ItemKind::Text(text) if text.kind == TextKind::Ribbon => Some(text),
        _ => None,
    }
}
