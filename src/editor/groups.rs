//! Edit > Group, Ungroup, Lock, Unlock All, Pin and Unpin, as the original does them
//! (`research/ui-inventory.md`, "Groups, locks and pins"), and what groups and pins mean for the
//! editor's other changes.

use super::Editor;
use crate::model::{ItemId, Placement};

impl Editor {
    /// Whether the selected objects can be grouped: there are two or more.
    pub fn can_group(&self) -> bool {
        self.several()
    }

    /// Make one group of the selected objects and select it.
    pub fn group(&mut self) {
        self.end_drag();
        let (before, selection) = (self.page.clone(), self.selection());
        if let Some(group) = self.page.group_objects(&selection) {
            self.select(vec![group]);
            self.remember_change_to("group objects", before, selection);
        }
    }

    /// Whether a group is selected.
    pub fn can_ungroup(&self) -> bool {
        self.selection().iter().any(|id| self.is_group(*id))
    }

    /// Take the selected groups apart and select what was in them, beside what else is selected.
    /// Groups inside them stay groups. When the dominant object was a group, its lowest member is
    /// dominant.
    pub fn ungroup(&mut self) {
        self.end_drag();
        let (before, selection) = (self.page.clone(), self.selection());
        let mut now = Vec::new();
        for id in &selection {
            if self.is_group(*id) {
                now.extend(self.page.ungroup(*id).into_iter().rev());
            } else {
                now.push(*id);
            }
        }
        self.select(now);
        self.remember_change_to("ungroup objects", before, selection);
    }

    /// Lock the selected objects. Nothing is selected then.
    pub fn lock(&mut self) {
        self.end_drag();
        let (before, selection) = (self.page.clone(), self.selection());
        for id in &selection {
            self.page.set_locked(*id, true);
        }
        self.deselect();
        self.remember_change_to("lock object(s)", before, selection);
    }

    /// Unlock every object of the page. The selection stays.
    pub fn unlock_all(&mut self) {
        self.end_drag();
        let before = self.page.clone();
        for id in self.page.objects() {
            self.page.set_locked(id, false);
        }
        self.remember_as("unlock object(s)", before);
    }

    /// Whether a selected object is not pinned.
    pub fn can_pin(&self) -> bool {
        self.selection().iter().any(|id| !self.page.is_pinned(*id))
    }

    /// Pin the selected objects.
    pub fn pin(&mut self) {
        self.set_pinned(true);
    }

    /// Whether a selected object is pinned.
    pub fn can_unpin(&self) -> bool {
        self.selection().iter().any(|id| self.page.is_pinned(*id))
    }

    /// Unpin the selected objects.
    pub fn unpin(&mut self) {
        self.set_pinned(false);
    }

    fn set_pinned(&mut self, pinned: bool) {
        self.end_drag();
        let before = self.page.clone();
        for id in self.selection() {
            self.page.set_pinned(id, pinned);
        }
        self.remember_as(if pinned { "pin object(s)" } else { "unpin object(s)" }, before);
    }

    pub(super) fn is_group(&self, id: ItemId) -> bool {
        self.page.group(id).is_some()
    }

    /// The selected objects that are not pinned, in the order they were selected: those that a
    /// move, resize, turn or Align changes.
    pub(super) fn unpinned(&self) -> Vec<ItemId> {
        self.selection().into_iter().filter(|id| !self.page.is_pinned(*id)).collect()
    }

    /// Give an object the placement a drag brings it to. What a group holds goes with it, from
    /// where it was when the drag began.
    pub(super) fn drag_place(&mut self, id: ItemId, to: Placement, alone: bool) {
        if !self.is_group(id) {
            self.place(id, to);
            self.fit_letters(id, alone);
        } else if let Some(start) = &self.before_gesture {
            self.page.place_group(start, id, to);
        }
    }
}
