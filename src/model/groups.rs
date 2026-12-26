//! Groups, pins and locks on a page. An object is what the person selects: an item of its own, or
//! an outermost group with everything inside it. The page keeps its items in one flat stack; a
//! group names its members and has a box of its own, which is moved, sized and turned with them.

use std::collections::BTreeSet;

use super::{ItemId, ItemKind, ModelError, Page, Placement, Size, TextKind};

/// A group: a box round some items and groups that act as one object.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// Its id, from the same numbers as the items' ids.
    pub id: ItemId,
    /// Its object name ("Group1").
    pub name: String,
    /// Its box, turned with it.
    pub placement: Placement,
    /// The items and groups directly inside it, bottom first.
    pub members: Vec<ItemId>,
    /// Whether it was resized or turned since it was made or read.
    pub reshaped: bool,
}

impl Page {
    /// Every group on the page, each after the groups inside it.
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The group with this id.
    pub fn group(&self, id: ItemId) -> Option<&Group> {
        self.groups.iter().find(|group| group.id == id)
    }

    /// The group an item or group is directly inside.
    pub fn parent(&self, id: ItemId) -> Option<ItemId> {
        self.groups.iter().find(|group| group.members.contains(&id)).map(|group| group.id)
    }

    /// The object an item or group belongs to: its outermost group, or itself when it is in none.
    pub fn object_of(&self, id: ItemId) -> Option<ItemId> {
        self.placement(id)?;
        let mut object = id;
        while let Some(parent) = self.parent(object) {
            object = parent;
        }
        Some(object)
    }

    /// The page's objects, bottom first.
    pub fn objects(&self) -> Vec<ItemId> {
        let mut objects = Vec::new();
        for item in &self.items {
            if let Some(object) = self.object_of(item.id)
                && !objects.contains(&object)
            {
                objects.push(object);
            }
        }
        objects
    }

    /// The items an object is made of, bottom first: a group's, or the item itself.
    pub fn items_of(&self, id: ItemId) -> Vec<ItemId> {
        let inside = self.with_contents(id);
        self.items.iter().map(|item| item.id).filter(|item| inside.contains(item)).collect()
    }

    /// The item or group and all that is inside it.
    pub(crate) fn with_contents(&self, id: ItemId) -> Vec<ItemId> {
        let mut all = vec![id];
        let mut at = 0;
        while let Some(id) = all.get(at) {
            if let Some(group) = self.group(*id) {
                all.extend(&group.members);
            }
            at += 1;
        }
        all
    }

    /// Where an item or a group's box is.
    pub fn placement(&self, id: ItemId) -> Option<Placement> {
        let item = self.get(id).map(|item| item.placement);
        item.or_else(|| self.group(id).map(|group| group.placement))
    }

    /// Whether an object is pinned: it can be selected, but not moved, sized or turned.
    pub fn is_pinned(&self, id: ItemId) -> bool {
        self.pinned.contains(&id)
    }

    /// Pin or unpin an object.
    pub fn set_pinned(&mut self, id: ItemId, pinned: bool) {
        mark(&mut self.pinned, id, pinned);
    }

    /// Whether an object is locked: a click goes through it.
    pub fn is_locked(&self, id: ItemId) -> bool {
        self.locked.contains(&id)
    }

    /// Lock or unlock an object.
    pub fn set_locked(&mut self, id: ItemId, locked: bool) {
        mark(&mut self.locked, id, locked);
    }

    /// Make one group of these objects, at the layer of the lowest one, in a box upright round
    /// theirs. As in the original, their own pins and locks go. `None`, with nothing changed, for
    /// fewer than two objects.
    pub fn group_objects(&mut self, objects: &[ItemId]) -> Option<ItemId> {
        let order = self.objects();
        let members: Vec<ItemId> =
            order.iter().copied().filter(|id| objects.contains(id)).collect();
        if members.len() < 2 {
            return None;
        }
        let corners = members.iter().filter_map(|id| self.placement(*id));
        let corners: Vec<_> = corners.flat_map(|p| p.corners()).collect();
        let (mut from, mut to) = (corners[0], corners[0]);
        for (x, y) in corners {
            from = (from.0.min(x), from.1.min(y));
            to = (to.0.max(x), to.1.max(y));
        }
        let placement = Placement::new(from.0, from.1, to.0 - from.0, to.1 - from.1);

        let mut stacked = Vec::new();
        for id in order {
            if id == members[0] {
                stacked.extend(&members);
            } else if !members.contains(&id) {
                stacked.push(id);
            }
        }
        let name = self.free_group_name("Group1");
        self.stack_objects(&stacked);
        for id in &members {
            self.set_pinned(*id, false);
            self.set_locked(*id, false);
        }
        Some(self.add_group(name, placement, members))
    }

    /// Add a group of these members as it is.
    pub(crate) fn add_group(
        &mut self,
        name: String,
        placement: Placement,
        members: Vec<ItemId>,
    ) -> ItemId {
        let id = ItemId(self.next_id);
        self.next_id += 1;
        self.groups.push(Group { id, name, placement, members, reshaped: false });
        id
    }

    /// This name when no group has it, else "Group" with the lowest free number. Like the original,
    /// groups inside other groups do not count.
    pub(crate) fn free_group_name(&self, wanted: &str) -> String {
        let taken = |name: &str| {
            self.groups.iter().any(|group| group.name == name && self.parent(group.id).is_none())
        };
        let mut name = wanted.to_string();
        let mut n = 0;
        while taken(&name) {
            n += 1;
            name = format!("Group{n}");
        }
        name
    }

    /// Take a group apart and give back its members, bottom first. Groups inside it stay groups.
    /// Only an outermost group can be; any other id gives nothing.
    pub fn ungroup(&mut self, id: ItemId) -> Vec<ItemId> {
        if self.parent(id).is_some() {
            return Vec::new();
        }
        let Some(at) = self.groups.iter().position(|group| group.id == id) else {
            return Vec::new();
        };
        self.set_pinned(id, false);
        self.set_locked(id, false);
        let members = self.groups.remove(at).members;
        self.objects().into_iter().filter(|object| members.contains(object)).collect()
    }

    /// Put the objects in this order, bottom first. Each keeps the order inside it; objects left
    /// out come below the others.
    pub fn stack_objects(&mut self, order: &[ItemId]) {
        let items: Vec<ItemId> = order.iter().flat_map(|id| self.items_of(*id)).collect();
        self.items.sort_by_key(|item| items.iter().position(|id| *id == item.id));
    }

    /// Take an object off the page, with all that is inside it.
    pub fn remove_object(&mut self, id: ItemId) {
        for item in self.items_of(id) {
            // It is on the page, as items_of found it there.
            let _ = self.remove(item);
        }
    }

    /// Forget an item that is no longer on the page. A group left with nothing in it goes too.
    pub(super) fn forget(&mut self, id: ItemId) {
        self.set_pinned(id, false);
        self.set_locked(id, false);
        let Some(parent) = self.parent(id) else { return };
        if let Some(group) = self.groups.iter_mut().find(|group| group.id == parent) {
            group.members.retain(|member| *member != id);
            if group.members.is_empty() {
                self.forget(parent);
                self.groups.retain(|group| group.id != parent);
            }
        }
    }

    /// Change a group's box alone; what is inside it stays where it is.
    pub(crate) fn set_group_box(&mut self, id: ItemId, placement: Placement) {
        if let Some(group) = self.groups.iter_mut().find(|group| group.id == id) {
            group.placement = placement.rotated(placement.rotation);
        }
    }

    /// Move a group and all in it by (dx, dy).
    pub(super) fn move_group_by(&mut self, id: ItemId, dx: f64, dy: f64) -> Result<(), ModelError> {
        self.group(id).ok_or(ModelError::NoSuchItem(id))?;
        for part in self.with_contents(id) {
            if let Some(p) = self.placement(part) {
                self.put(part, Placement { x: p.x + dx, y: p.y + dy, ..p });
            }
        }
        Ok(())
    }

    /// Put a group's box here, with all that is inside it moved, scaled and turned from where it
    /// was on `start` (this page before a drag, or as it is now). A group keeps its shape, so one
    /// scale goes for all; the letters of journal and ribbon text grow with it.
    pub fn place_group(&mut self, start: &Page, id: ItemId, to: Placement) {
        let Some(from) = start.group(id).map(|group| group.placement) else { return };
        let (was, is) = (from.size, to.size);
        let scale =
            if was.width >= was.height { is.width / was.width } else { is.height / was.height };
        let scale = if scale.is_finite() { scale } else { 1.0 };
        let only_moved = was == is && from.rotation == to.rotation;
        let turned = to.rotation - from.rotation;
        let (sin, cos) = turned.to_radians().sin_cos();
        let (old, new) = (from.centre(), to.centre());
        for part in start.with_contents(id).into_iter().skip(1) {
            let Some(p) = start.placement(part) else { continue };
            if only_moved {
                self.put(part, Placement { x: p.x + to.x - from.x, y: p.y + to.y - from.y, ..p });
                continue;
            }
            let size = Size::new(p.size.width * scale, p.size.height * scale);
            let (dx, dy) = (p.centre().0 - old.0, p.centre().1 - old.1);
            let x = new.0 + (dx * cos - dy * sin) * scale - size.width / 2.0;
            let y = new.1 + (dx * sin + dy * cos) * scale - size.height / 2.0;
            self.put(part, Placement { x, y, size, ..p }.rotated(p.rotation + turned));
            let text = start.get(part).map(|item| &item.kind);
            if let Some(ItemKind::Text(text)) = text
                && text.kind != TextKind::Caption
                && let Some(ItemKind::Text(now)) = self.kind_mut(part)
            {
                now.point_size = text.point_size * scale;
            }
        }
        self.set_group_box(id, to);
        // Back where a drag began, it is as it was.
        let reshaped = !only_moved || start.group(id).is_some_and(|group| group.reshaped);
        if let Some(group) = self.groups.iter_mut().find(|group| group.id == id) {
            group.reshaped = reshaped;
        }
    }

    /// Put an item or a group's box alone here.
    fn put(&mut self, id: ItemId, placement: Placement) {
        match self.get_mut(id) {
            Some(item) => item.placement = placement,
            None => self.set_group_box(id, placement),
        }
    }
}

fn mark(marked: &mut BTreeSet<ItemId>, id: ItemId, on: bool) {
    if on {
        marked.insert(id);
    } else {
        marked.remove(&id);
    }
}
