//! Which items are selected, and every way to select them: a click, Shift or Ctrl and a click, a
//! rectangle dragged on the empty page, and Edit > Select (`research/ui-inventory.md`, section 6).
//!
//! One selected item is the dominant one, [`Editor::selected`]: the last one selected. The others
//! are kept beside it.

use egui::{Modifiers, Pos2};

use super::{
    Editor, Handle, bounds, contains, distance, handle_under, resizes_with_shift_only, touches,
};
use crate::model::{Item, ItemId, Placement};

/// The items selected beside the dominant one, in the order they were selected.
#[derive(Debug, Clone, Default)]
pub(super) struct Others {
    ids: Vec<ItemId>,
    /// The dominant item they were selected with. They count only while it is still the dominant
    /// one, so setting [`Editor::selected`] to another item selects just that one.
    beside: Option<ItemId>,
}

impl Editor {
    /// The selected items in the order they were selected: the dominant one is last.
    pub fn selection(&self) -> Vec<ItemId> {
        let others = if self.others.beside == self.selected { &self.others.ids[..] } else { &[] };
        let all = others.iter().copied().chain(self.selected);
        all.filter(|id| self.page.get(*id).is_some()).collect()
    }

    /// Select these items and no others. The last one is the dominant one.
    pub fn select(&mut self, mut items: Vec<ItemId>) {
        self.selected = items.pop();
        self.others = Others { ids: items, beside: self.selected };
    }

    /// Whether more than one item is selected.
    pub(super) fn several(&self) -> bool {
        self.selection().len() > 1
    }

    /// The selected items, in the order they were selected.
    pub(super) fn selected_items(&self) -> impl DoubleEndedIterator<Item = &Item> {
        self.selection().into_iter().filter_map(|id| self.page.get(id))
    }

    /// The upright box round all the selected items, when there are several.
    pub fn selection_box(&self) -> Option<Placement> {
        if !self.several() {
            return None;
        }
        let each = self.selected_items().map(|item| bounds(&item.placement));
        let [from, to] = each.reduce(|[a, b], [c, d]| {
            [(a.0.min(c.0), a.1.min(c.1)), (b.0.max(d.0), b.1.max(d.1))]
        })?;
        Some(Placement::new(from.0, from.1, to.0 - from.0, to.1 - from.1))
    }

    /// Click a page point (inches) with these keys held:
    /// - with none, the item there is selected alone. One that is selected already becomes the
    ///   dominant one and the others stay selected, also where another item covers it. The empty
    ///   page deselects.
    /// - with Shift, the item there is added.
    /// - with Ctrl, the item there is added, or taken out when it is selected.
    ///
    /// Returns whether a drag from there moves the selection.
    pub fn click_with(&mut self, point: (f64, f64), held: Modifiers) -> bool {
        let hit = self.hit_test(point);
        let mut selection = self.selection();
        let added = hit.filter(|id| !selection.contains(id));
        if held.command || held.shift {
            if let Some(id) = added {
                selection.push(id);
                self.select(selection);
                return false;
            }
            if held.command {
                selection.retain(|id| Some(*id) != hit);
                self.select(selection);
                return false;
            }
            return hit.is_some() || self.selection_box().is_some_and(|all| contains(&all, point));
        }
        let own = self.page.items().iter().rev();
        let own = own
            .filter(|item| selection.contains(&item.id))
            .find(|item| contains(&item.placement, point))
            .map(|item| item.id);
        if let Some(id) = own {
            selection.retain(|other| *other != id);
            selection.push(id);
            self.select(selection);
        } else {
            self.select(hit.into_iter().collect());
        }
        self.selected.is_some()
    }

    /// Select the items a rectangle dragged between these page points (inches) touches. The one
    /// nearest to where the drag ended is the dominant one.
    pub fn select_touching(&mut self, from: (f64, f64), to: (f64, f64)) {
        let items = self.page.items().iter();
        let mut touched: Vec<_> = items
            .filter(|item| touches(&item.placement, from, to))
            .map(|item| (item.id, distance(&item.placement, to)))
            .collect();
        touched.sort_by(|a, b| b.1.total_cmp(&a.1));
        self.select(touched.into_iter().map(|(id, _)| id).collect());
    }

    /// Select every item. The top one is the dominant one.
    pub fn select_all(&mut self) {
        self.select(self.page.ids());
    }

    /// Select nothing.
    pub fn deselect(&mut self) {
        self.select(Vec::new());
    }

    /// Select the items that are not selected, and only those. The bottom one is the dominant
    /// one.
    pub fn select_inverse(&mut self) {
        let selection = self.selection();
        let ids = self.page.ids().into_iter().rev();
        self.select(ids.filter(|id| !selection.contains(id)).collect());
    }

    /// Select only the item just below the dominant one. Below the bottom one comes the top one,
    /// which is also the first when nothing is selected.
    pub fn select_below(&mut self) {
        let ids = self.page.ids();
        let at = self.selected.and_then(|id| self.page.z_index(id)).filter(|at| *at > 0);
        let next = at.map_or(ids.last(), |at| ids.get(at - 1));
        self.select(next.copied().into_iter().collect());
    }

    /// Select only the item just above the dominant one. Above the top one comes the bottom one,
    /// which is also the first when nothing is selected.
    pub fn select_above(&mut self) {
        let ids = self.page.ids();
        let at = self.selected.and_then(|id| self.page.z_index(id));
        let next = at.and_then(|at| ids.get(at + 1)).or(ids.first());
        self.select(next.copied().into_iter().collect());
    }

    /// Whether the outline of several selected items is one box round them all: while Shift is
    /// held, and until a drag that began on the box ends.
    pub(super) fn boxed(&self) -> bool {
        self.several() && (self.shift || self.drags_box())
    }

    /// What the handles are on: the box round the selection, or the dominant item.
    pub(super) fn handle_frame(&self) -> Option<Placement> {
        if self.boxed() {
            return self.selection_box();
        }
        self.selected.and_then(|id| self.page.get(id)).map(|item| item.placement)
    }

    /// Whether the selection's handles do nothing now: only Shift resizes several items, ribbon
    /// text and bendable captions.
    fn idle_handles(&self) -> bool {
        if self.several() {
            return !self.boxed();
        }
        let dominant = self.selected.and_then(|id| self.page.get(id));
        !self.shift && dominant.is_some_and(|item| resizes_with_shift_only(&item.kind))
    }

    /// Whether this screen point is on the dominant item's outline or handles while those do not
    /// resize. A drag there moves the selection.
    pub(super) fn on_idle_handle(&self, screen: Pos2) -> bool {
        self.idle_handles()
            && self
                .handle_frame()
                .and_then(|frame| handle_under(self.screen_corners(&frame), screen))
                .is_some_and(|handle| handle != Handle::Rotate)
    }

    /// Whether a drag from this screen point moves the selection.
    pub(super) fn moves_from(&self, screen: Pos2) -> bool {
        let point = self.to_page(screen);
        let on_item = self.selected_items().any(|item| contains(&item.placement, point));
        if !self.shift {
            return on_item || self.on_idle_handle(screen);
        }
        // Shift adds an item that is not selected yet, and moves from anywhere else in the box.
        match self.hit_test(point) {
            Some(hit) => self.selection().contains(&hit),
            None => self.selection_box().is_some_and(|all| contains(&all, point)),
        }
    }
}
