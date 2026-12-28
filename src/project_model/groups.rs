//! The groups of a project page, and the objects the page model does not show: loaded with the
//! items, copied and pasted, and put back in their places on save.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    LoadedPage, Mapping, Names, Placed, SaveError, Saver, add_object, box_round, corners_placement,
    default_name, object_shadow, placement_corners, set_aspect, shadow_style, write_shadow_style,
};
use crate::model::{self, ItemId, Placement};
use crate::project::{
    Group as SavedGroup, InteractiveRectangle, Object, ObjectBody, Point, RectangleSettings,
    Segments,
};

/// A group of a project page: a box round some items, moved as one.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// The group's object name ("Group1").
    pub name: String,
    /// The group's box.
    pub placement: Placement,
    /// The items inside it (in groups inside it too), bottom first.
    pub items: Vec<ItemId>,
}

/// A group's object as read (without its members), and its placement and items at load.
#[derive(Debug, Clone)]
pub(super) struct GroupSource {
    pub shell: Object,
    pub placement: Placement,
    items: Vec<ItemId>,
}

/// An object the page model does not show, kept as read: one of a kind this reader does not know,
/// or a group with no items in it.
#[derive(Debug, Clone)]
pub(super) struct Kept {
    pub object: Object,
    /// The group it was in.
    pub parent: Option<ItemId>,
    /// The items and groups beside it when it was read, nearest first: those below and those above.
    below: Vec<ItemId>,
    above: Vec<ItemId>,
}

impl LoadedPage {
    /// The groups on the page, outer ones before the groups inside them.
    pub fn groups(&self) -> Vec<Group> {
        let groups = self.group_ids().into_iter().filter_map(|id| self.page.group(id));
        let groups = groups.map(|group| Group {
            name: group.name.clone(),
            placement: group.placement,
            items: self.page.items_of(group.id),
        });
        groups.collect()
    }

    fn group_ids(&self) -> Vec<ItemId> {
        let objects = self.page.objects().into_iter();
        let all = objects.flat_map(|object| self.page.with_contents(object));
        all.filter(|id| self.page.group(*id).is_some()).collect()
    }

    /// Moves, scales or turns a group's box (the `index`th of [`LoadedPage::groups`]).
    /// The items inside keep their own placements: move them through the page model.
    pub fn place_group(&mut self, index: usize, placement: Placement) {
        if let Some(id) = self.group_ids().get(index) {
            self.page.set_group_box(*id, placement);
        }
    }

    /// Add these objects on top of the page, those of a group into it.
    pub(super) fn add_objects(&mut self, objects: &[Object]) {
        let (_, kept) = self.add_level(objects);
        self.kept.extend(kept);
    }

    /// Add objects that are side by side, and give back the ids of those the page model shows and
    /// the others, which are not in a group yet.
    fn add_level(&mut self, objects: &[Object]) -> (Vec<ItemId>, Vec<Kept>) {
        let added: Vec<_> = objects.iter().map(|object| (self.add_tree(object), object)).collect();
        let ids: Vec<ItemId> = added.iter().filter_map(|(id, _)| *id).collect();
        let mut kept = Vec::new();
        let mut below = 0;
        for (id, object) in added {
            if id.is_some() {
                below += 1;
                continue;
            }
            kept.push(Kept {
                object: object.clone(),
                parent: None,
                below: ids[..below].iter().rev().copied().collect(),
                above: ids[below..].to_vec(),
            });
        }
        (ids, kept)
    }

    /// Add an object, with all in it when it is a group, on top of the page. `None`, with nothing
    /// added, when it has nothing the page model shows.
    pub(super) fn add_tree(&mut self, object: &Object) -> Option<ItemId> {
        let id = if let ObjectBody::Group(group) = &object.body {
            let (members, kept) = self.add_level(&group.objects);
            if members.is_empty() {
                return None;
            }
            // On the page by its own resolution, and as read by the one the page was read at.
            let points = &group.rectangle.points;
            let shown = corners_placement(points, self.dpi());
            let placement = corners_placement(points, self.dpi);
            let id = self.page.add_group(object.name.clone(), shown, members);
            self.kept.extend(kept.into_iter().map(|kept| Kept { parent: Some(id), ..kept }));
            let mut shell = object.clone();
            if let ObjectBody::Group(group) = &mut shell.body {
                group.objects.clear();
            }
            let items = self.page.items_of(id);
            self.group_sources.insert(id, GroupSource { shell, placement, items });
            id
        } else {
            let dpi = self.dpi();
            let (id, mut source) = add_object(&mut self.page, object, dpi)?;
            if let Some(scale) = self.to_read_scale() {
                source.placement = scale.placement(source.placement);
                scale.kind(&mut source.kind);
                scale.shadow(&mut source.look.shadow.style);
            }
            self.sources.insert(id, source);
            id
        };
        self.page.set_pinned(id, object.pinned);
        self.page.set_locked(id, object.locked);
        Some(id)
    }

    /// Make a copied object ready to be put on this page, `shift` page pixels right and down of
    /// where it was: its name, and the global shadows in it.
    pub(super) fn fit_to_page(&self, object: &mut Object, shift: f64) {
        if shift != 0.0 {
            Mapping::shift(shift, shift).object(object);
        }
        object.name = self.free_name(object);
        self.take_global_shadow(object);
    }

    /// Give each global shadow that is on in this object the page's settings.
    fn take_global_shadow(&self, object: &mut Object) {
        if let ObjectBody::Group(group) = &mut object.body {
            group.objects.iter_mut().for_each(|member| self.take_global_shadow(member));
        }
        let global = self.page.global_shadow;
        if object.global_shadow_enabled
            && let Some(shadow) = object_shadow(&mut object.body)
            && shadow.enabled
            && shadow_style(shadow, self.dpi()) != global
        {
            write_shadow_style(shadow, &global, self.dpi());
        }
    }

    /// The object's own name, or when the page has an object of that name, its kind's default
    /// name with the lowest free number. Like the original, what is inside groups does not count.
    fn free_name(&self, object: &Object) -> String {
        let mut taken = BTreeSet::new();
        for id in self.page.objects() {
            let item = self.sources.get(&id).map(|source| &source.object.name);
            taken.extend(item.or(self.page.group(id).map(|group| &group.name)));
        }
        let kept = self.kept.iter().filter(|kept| kept.parent.is_none());
        taken.extend(kept.map(|kept| &kept.object.name));
        if !taken.contains(&object.name) {
            return object.name.clone();
        }
        let kind = default_name(&object.body);
        let free = (1..).map(|n| format!("{kind}{n}")).find(|name| !taken.contains(name));
        free.unwrap_or_else(|| object.name.clone())
    }

    /// The counters used in the names of all the page's objects, in groups and out of them.
    pub(super) fn names(&self) -> Names {
        let mut names = Names::default();
        self.sources.values().for_each(|source| names.note(&source.object.name));
        self.group_sources.values().for_each(|source| names.note(&source.shell.name));
        self.page.groups().iter().for_each(|group| names.note(&group.name));
        self.kept.iter().for_each(|kept| names.note(&kept.object.name));
        names
    }

    /// The layer of each item, 0 at the bottom.
    pub(super) fn layers(&self) -> BTreeMap<ItemId, usize> {
        self.page.items().iter().enumerate().map(|(z, item)| (item.id, z)).collect()
    }

    /// Where a kept object goes on save: the group it is in, and the item or group just below it
    /// there (`None`: it is the lowest). `None` when the group it was in went with all its items.
    fn home(&self, kept: &Kept) -> Option<(Option<ItemId>, Option<ItemId>)> {
        let on_page = |id: &&ItemId| self.page.placement(**id).is_some();
        let parent_is_there = kept.parent.is_none_or(|id| self.page.group(id).is_some());
        if !parent_is_there {
            // The group was taken apart: it goes where what was beside it went.
            let beside = kept.below.iter().chain(&kept.above).find(on_page)?;
            return Some((self.page.parent(*beside), Some(*beside)));
        }
        for id in kept.below.iter().filter(on_page) {
            // What was below it may be in a new group by now.
            let mut beside = Some(*id);
            while let Some(id) = beside {
                let parent = self.page.parent(id);
                if parent == kept.parent {
                    return Some((parent, Some(id)));
                }
                beside = parent;
            }
        }
        Some((kept.parent, None))
    }
}

impl Saver<'_> {
    /// The objects of a group, or with `None` those of the page, in the order they are saved in.
    pub(super) fn objects(
        &self,
        parent: Option<ItemId>,
        names: &mut Names,
    ) -> Result<Vec<Object>, SaveError> {
        let ids = match parent {
            Some(id) => self.page.page.group(id).map(|g| g.members.clone()).unwrap_or_default(),
            None => self.page.page.objects(),
        };
        let mut placed: Vec<Placed> = Vec::new();
        for id in ids {
            // Members moved apart in the stack come back together at the lowest one's layer.
            let items = self.page.page.items_of(id);
            let Some(z) = items.iter().filter_map(|item| self.z.get(item)).min() else { continue };
            placed.push((*z, id, self.object(id, names)?));
        }
        placed.sort_by_key(|(z, ..)| *z);

        let kept = |beside: Option<ItemId>| {
            let kept = self.page.kept.iter();
            let here = kept.filter(move |kept| self.page.home(kept) == Some((parent, beside)));
            here.map(|kept| kept.object.clone())
        };
        let mut objects: Vec<Object> = kept(None).collect();
        for (_, id, object) in placed {
            objects.push(object);
            objects.extend(kept(Some(id)));
        }
        Ok(objects)
    }

    /// The object of an item, or of a group with all in it.
    pub(super) fn object(&self, id: ItemId, names: &mut Names) -> Result<Object, SaveError> {
        let page = &self.page.page;
        let mut object = match (page.get(id), page.group(id)) {
            (Some(item), _) => self.item_object(item, names)?,
            (None, Some(group)) => self.group_object(group, names)?,
            (None, None) => unreachable!("only what is on the page is saved"),
        };
        object.pinned = page.is_pinned(id);
        object.locked = page.is_locked(id);
        Ok(object)
    }

    fn group_object(&self, group: &model::Group, names: &mut Names) -> Result<Object, SaveError> {
        let objects = self.objects(Some(group.id), names)?;
        let Some(source) = self.page.group_sources.get(&group.id) else {
            return Ok(self.new_group(group, objects));
        };
        let mut object = source.shell.clone();
        if let ObjectBody::Group(saved) = &mut object.body {
            let points = &mut saved.rectangle.points;
            let mut changed = true;
            if group.placement != source.placement {
                Mapping::new(source.placement, group.placement, self.dpi).points(points);
            } else if self.items_changed(source, group.id) {
                *points = box_round(&self.item_corners(group.id), group.placement.rotation);
            } else {
                changed = false;
            }
            if changed {
                set_aspect(&mut saved.rectangle.settings, points);
            }
            saved.objects = objects;
        }
        Ok(object)
    }

    /// The object of a group made here, as the original writes one: its `AspectRatio` is 1 until
    /// the group is resized or turned.
    fn new_group(&self, group: &model::Group, objects: Vec<Object>) -> Object {
        let points = placement_corners(group.placement, self.dpi);
        let mut settings =
            RectangleSettings { aspect_ratio: 1.0, maintain_aspect_ratio: Some(true) };
        if group.reshaped {
            set_aspect(&mut settings, &points);
        }
        let mut shadow = self.page.source.shadow.clone();
        write_shadow_style(&mut shadow, &self.page.page.global_shadow, self.dpi);
        shadow.enabled = false;
        let segments = Segments { closed: Some(true), children: Vec::new() };
        let rectangle = InteractiveRectangle { points, handles: Vec::new(), segments, settings };
        Object {
            name: self.new_group_name(group),
            locked: false,
            pinned: false,
            global_shadow_enabled: true,
            body: ObjectBody::Group(SavedGroup { shadow, rectangle, objects }),
            extra: Vec::new(),
        }
    }

    /// A new group's name, or the next free one when an object the page model does not show has it.
    fn new_group_name(&self, group: &model::Group) -> String {
        let page = &self.page.page;
        let shown = |name: &str| {
            page.groups().iter().any(|g| g.name == name && page.parent(g.id).is_none())
        };
        let kept = |name: &str| {
            self.page.kept.iter().any(|kept| kept.parent.is_none() && kept.object.name == name)
        };
        if page.parent(group.id).is_some() || !kept(&group.name) {
            return group.name.clone();
        }
        let mut names = (1..).map(|n| format!("Group{n}"));
        names.find(|name| !shown(name) && !kept(name)).unwrap_or_else(|| group.name.clone())
    }

    /// Whether any item in the group (or a group inside it) was moved, removed or changed its
    /// layer order since the group was read.
    fn items_changed(&self, source: &GroupSource, group: ItemId) -> bool {
        let page = &self.page.page;
        let moved = |id: &ItemId| {
            page.placement(*id) != self.page.sources.get(id).map(|source| source.placement)
        };
        page.items_of(group) != source.items || source.items.iter().any(moved)
    }

    /// The corners, in page pixels, of the items in a group.
    fn item_corners(&self, group: ItemId) -> Vec<Point> {
        let items = self.page.page.items_of(group).into_iter();
        let placements = items.filter_map(|id| self.page.page.placement(id));
        placements.flat_map(|placement| placement_corners(placement, self.dpi)).collect()
    }
}
