//! Which items are selected, and every way to select them: a click, Shift or Ctrl and a click, a
//! rectangle dragged on the empty page, and Edit > Select (`research/ui-inventory.md`, section 6).
//!
//! One selected item is the dominant one, [`Editor::selected`]: the last one selected. The others
//! are kept beside it.

use egui::{Modifiers, Pos2};

use super::bend::holds;
use super::{
    Editor, Handle, bounds, contains, distance, handle_under, resizes_with_shift_only, touches,
};
use crate::model::{ItemId, Placement};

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
        all.filter(|id| self.page.object_of(*id) == Some(*id)).collect()
    }

    /// Select these items and no others, each with the group it is in. The last one is the dominant
    /// one.
    pub fn select(&mut self, items: Vec<ItemId>) {
        let objects: Vec<_> = items.iter().filter_map(|id| self.page.object_of(*id)).collect();
        let mut items = Vec::new();
        for (at, id) in objects.iter().enumerate() {
            if !objects[at + 1..].contains(id) {
                items.push(*id);
            }
        }
        self.selected = items.pop();
        self.others = Others { ids: items, beside: self.selected };
    }

    /// Whether more than one item is selected.
    pub(super) fn several(&self) -> bool {
        self.selection().len() > 1
    }

    /// The selected items and where they are, in the order they were selected.
    pub fn selected_placements(&self) -> Vec<(ItemId, Placement)> {
        let selection = self.selection().into_iter();
        selection.filter_map(|id| Some((id, self.page.placement(id)?))).collect()
    }

    /// The upright box round all the selected items that are not pinned, when there are several.
    pub fn selection_box(&self) -> Option<Placement> {
        let unpinned = self.unpinned();
        if unpinned.len() < 2 {
            return None;
        }
        let each = unpinned.iter().filter_map(|id| self.page.placement(*id));
        let [from, to] = each.map(|p| bounds(&p)).reduce(|[a, b], [c, d]| {
            [(a.0.min(c.0), a.1.min(c.1)), (b.0.max(d.0), b.1.max(d.1))]
        })?;
        Some(Placement::new(from.0, from.1, to.0 - from.0, to.1 - from.1))
    }

    /// Whether this page point (inches) is on an object: a group's box, or an item ([`holds`]).
    pub(super) fn holds(&self, id: ItemId, point: (f64, f64)) -> bool {
        match self.page.get(id) {
            Some(item) => holds(item, point),
            None => self.page.placement(id).is_some_and(|p| contains(&p, point)),
        }
    }

    /// The topmost selected item whose turned frame holds this page point (inches), a group by its
    /// box. A click there acts on it, also where another item covers it; not on a locked one.
    fn own_at(&self, point: (f64, f64)) -> Option<ItemId> {
        let selection = self.selection();
        let own = |id: &ItemId| {
            selection.contains(id) && !self.page.is_locked(*id) && self.holds(*id, point)
        };
        self.page.objects().into_iter().rev().find(own)
    }

    /// Click a page point (inches) with these keys held:
    /// - with none, the item there is selected alone. One that is selected already becomes the
    ///   dominant one and the others stay selected, also where another item covers it. The empty
    ///   page deselects, and a locked item is no more than the page.
    /// - with Shift, the item there is added.
    /// - with Ctrl, the item there is added, or taken out when it is selected.
    ///
    /// Returns whether a drag from there moves the selection: not from a pinned item.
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
            return self.moves_with_shift_from(point);
        }
        let own = self.own_at(point);
        if let Some(id) = own {
            selection.retain(|other| *other != id);
            selection.push(id);
            self.select(selection);
        } else {
            self.select(hit.into_iter().collect());
        }
        self.selected.is_some_and(|id| !self.page.is_pinned(id))
    }

    /// Select the items a rectangle dragged between these page points (inches) touches, and the
    /// groups it touches an item of, but no locked ones. The one nearest to where the drag ended is the dominant one.
    pub fn select_touching(&mut self, from: (f64, f64), to: (f64, f64)) {
        let touched = |id: &ItemId| {
            let mut items = self.page.items_of(*id).into_iter();
            let touched = items
                .any(|id| self.page.get(id).is_some_and(|item| touches(&item.placement, from, to)));
            touched && !self.page.is_locked(*id)
        };
        let far = |id: ItemId| Some((id, distance(&self.page.placement(id)?, to)));
        let mut touched: Vec<_> =
            self.page.objects().into_iter().filter(touched).filter_map(far).collect();
        touched.sort_by(|a, b| b.1.total_cmp(&a.1));
        self.select(touched.into_iter().map(|(id, _)| id).collect());
    }

    /// Select every item that is not locked. The top one is the dominant one.
    pub fn select_all(&mut self) {
        self.select(self.unlocked());
    }

    /// The items and groups that are not locked, bottom first.
    fn unlocked(&self) -> Vec<ItemId> {
        self.page.objects().into_iter().filter(|id| !self.page.is_locked(*id)).collect()
    }

    /// Select nothing.
    pub fn deselect(&mut self) {
        self.select(Vec::new());
    }

    /// Select the items that are not selected, and only those. The bottom one is the dominant
    /// one. This is the one way to select locked items, as in the original.
    pub fn select_inverse(&mut self) {
        let selection = self.selection();
        let ids = self.page.objects().into_iter().rev();
        self.select(ids.filter(|id| !selection.contains(id)).collect());
    }

    /// Select only the item just below the dominant one, past locked ones. Below the bottom one
    /// comes the top one, which is also the first when nothing is selected.
    pub fn select_below(&mut self) {
        let mut ids = self.page.objects();
        ids.reverse();
        self.select_after(ids);
    }

    /// Select only the item just above the dominant one, past locked ones. Above the top one comes
    /// the bottom one, which is also the first when nothing is selected.
    pub fn select_above(&mut self) {
        self.select_after(self.page.objects());
    }

    /// Select only the first item after the dominant one in this order, or from its start.
    fn select_after(&mut self, ids: Vec<ItemId>) {
        let next = ids.iter().position(|id| Some(*id) == self.selected).map_or(0, |at| at + 1);
        let round = ids[next..].iter().chain(&ids[..next]);
        let next = round.copied().find(|id| !self.page.is_locked(*id));
        self.select(next.into_iter().collect());
    }

    /// Whether the outline of several selected items is one box round them all: while Shift is
    /// held, and until a drag that began on the box ends.
    pub(super) fn boxed(&self) -> bool {
        (self.shift || self.drags_box()) && self.selection_box().is_some()
    }

    /// What the handles are on: the box round the selection, or the dominant item unless it is
    /// pinned.
    pub(super) fn handle_frame(&self) -> Option<Placement> {
        if self.boxed() {
            return self.selection_box();
        }
        let dominant = self.selected.filter(|id| !self.page.is_pinned(*id));
        dominant.and_then(|id| self.page.placement(id))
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
    /// resize, or on the lines and control dots shown in their place. A drag there moves the
    /// selection, unless it bends it ([`Editor::bend_grab`]).
    pub(super) fn on_idle_handle(&self, screen: Pos2) -> bool {
        let on_frame = || {
            self.handle_frame()
                .and_then(|frame| handle_under(self.screen_corners(&frame), screen))
                .is_some_and(|handle| handle != Handle::Rotate)
        };
        self.idle_handles() && (self.on_bend(screen) || on_frame())
    }

    /// Whether a drag from this screen point moves the selection.
    pub(super) fn moves_from(&self, screen: Pos2) -> bool {
        let point = self.to_page(screen);
        if self.shift {
            return self.moves_with_shift_from(point);
        }
        let own = self.own_at(point);
        own.is_some_and(|id| !self.page.is_pinned(id)) || self.on_idle_handle(screen)
    }

    /// Whether a drag from this page point with Shift held moves the selection: Shift adds an item
    /// that is not selected yet, and moves from anywhere else in the box.
    fn moves_with_shift_from(&self, point: (f64, f64)) -> bool {
        match self.hit_test(point) {
            Some(hit) => self.selection().contains(&hit) && !self.page.is_pinned(hit),
            None => self.selection_box().is_some_and(|all| contains(&all, point)),
        }
    }
}
