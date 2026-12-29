//! What a right-click on the page does to the selection, and the commands only the right-click menus
//! have: Paste where the pointer was, Unlock, Clear image and Restore aspect. The rules, and which of them are
//! openscrap's own, are in `research/right-click-menus.md`.

use egui::Pos2;

use super::bend::holds;
use super::{Editor, Handle, MIN_SIDE, bounds, contains};
use crate::gallery;
use crate::model::{
    AdjustColour, Crop, Item, ItemId, ItemKind, Paper, PictureLook, Placement, Size,
};

impl Editor {
    /// Right-click this screen point: select the object there, or nothing on the bare page. A
    /// selected object becomes the dominant one and the others stay selected. Returns whether
    /// there is an object.
    pub fn right_click(&mut self, at: Pos2) -> bool {
        self.end_drag();
        let Some(id) = self.right_clicked(at) else {
            self.deselect();
            return false;
        };
        let mut selection = self.selection();
        if selection.contains(&id) {
            selection.retain(|other| *other != id);
        } else {
            selection.clear();
        }
        selection.push(id);
        self.select(selection);
        true
    }

    /// The object a right-click at this screen point is for: a selected one, also where another
    /// covers it, or else the topmost. A locked one counts, so it can be unlocked, unless it
    /// covers the whole page: that one is the page's backdrop.
    fn right_clicked(&self, at: Pos2) -> Option<ItemId> {
        let on_handle = self.on_idle_handle(at)
            || self.handle_at(at).is_some_and(|handle| handle != Handle::Rotate);
        if on_handle && !self.boxed() {
            return self.selected;
        }
        let point = self.to_page(at);
        let selection = self.selection();
        let own = |id: &ItemId| selection.contains(id) && self.holds(*id, point);
        if let Some(id) = self.page.objects().into_iter().rev().find(own) {
            return Some(id);
        }
        let hit = self.page.items().iter().rev().filter(|item| holds(item, point));
        hit.filter_map(|item| self.page.object_of(item.id)).find(|id| !self.is_backdrop(*id))
    }

    /// Whether this is a locked object that covers the whole page.
    fn is_backdrop(&self, id: ItemId) -> bool {
        let Size { width, height } = self.page.size;
        // A hair inside the page's corners, as saved corners are rounded.
        let (x, y) = (width / 1000.0, height / 1000.0);
        let corners = [(x, y), (width - x, y), (width - x, height - y), (x, height - y)];
        self.page.is_locked(id)
            && self.page.placement(id).is_some_and(|p| corners.iter().all(|c| contains(&p, *c)))
    }

    /// Paste as [`Editor::paste`] does, with the top-left corner of what is pasted at this page
    /// point (inches). One change to undo.
    pub fn paste_at(&mut self, point: (f64, f64)) {
        let (before, waiting) = (self.page.ids(), self.pastings.len());
        self.paste();
        if self.pastings.len() > waiting {
            // Its pictures are not here yet.
            self.pastings.back_mut().expect("it is the last").at = Some(point);
            return;
        }
        self.move_pasted_to(&before, point);
    }

    /// Move what was just pasted, on a page that had these items `before`, to this page point.
    pub(super) fn move_pasted_to(&mut self, before: &[ItemId], point: (f64, f64)) {
        let pasted = self.selected_placements();
        let is_new = |id: ItemId| self.page.items_of(id).iter().all(|item| !before.contains(item));
        if !pasted.iter().all(|(id, _)| is_new(*id)) {
            // Nothing was pasted.
            return;
        }
        let corners = pasted.iter().map(|(_, placement)| bounds(placement)[0]);
        let Some(corner) = corners.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1))) else { return };
        for (id, _) in pasted {
            self.move_by(id, point.0 - corner.0, point.1 - corner.1);
        }
    }

    /// Whether a selected object is locked.
    pub fn can_unlock(&self) -> bool {
        self.selection().iter().any(|id| self.page.is_locked(*id))
    }

    /// Unlock the selected objects. They stay selected.
    pub fn unlock(&mut self) {
        self.end_drag();
        let before = self.page.clone();
        for id in self.selection() {
            self.page.set_locked(id, false);
        }
        self.remember_as("unlock object(s)", before);
    }

    /// The selected photos and embellishments that have a picture and are not locked.
    fn clearable(&self) -> Vec<ItemId> {
        let mut selection = self.selection();
        selection.retain(|id| {
            let kind = self.page.get(*id).map(|item| &item.kind);
            let filled = matches!(
                kind,
                Some(ItemKind::Photo { source } | ItemKind::Embellishment { source })
                    if !source.is_empty()
            );
            filled && !self.page.is_locked(*id)
        });
        selection
    }

    /// Whether a selected photo or embellishment has a picture to take out.
    pub fn can_clear_image(&self) -> bool {
        !self.clearable().is_empty()
    }

    /// Take the picture out of the selected photos and embellishments. Each becomes an empty photo
    /// frame in the same place, with its transparency, shadow and (a photo's) shape. What was done
    /// to the picture itself goes with it.
    pub fn clear_image(&mut self) {
        self.end_drag();
        let before = self.page.clone();
        for id in self.clearable() {
            let Some(item) = self.page.get(id) else { continue };
            // An embellishment's shape is never shown, so it must not show now.
            let was_photo = matches!(item.kind, ItemKind::Photo { .. });
            let look = PictureLook {
                crop: Crop::WHOLE,
                adjust: AdjustColour::default(),
                flip_x: false,
                flip_y: false,
                shape: item.look.shape.clone().filter(|_| was_photo),
                eraser: None,
                ..item.look.clone()
            };
            if let Some(kind) = self.page.kind_mut(id) {
                *kind = ItemKind::Photo { source: String::new() };
            }
            let _ = self.page.set_look(id, look);
        }
        self.remember_as("clear image", before);
    }

    /// Whether a selected object that is not pinned shows a picture that is found.
    pub fn can_restore_aspect(&self) -> bool {
        let picture = |id: &ItemId| self.images.resolve(picture_of(self.page.get(*id)?)?);
        self.unpinned().iter().any(|id| picture(id).is_some())
    }

    /// Give the selected photos, embellishments and paper scraps the shape of the part of their
    /// picture they show. The width, the turn and the top-left corner stay.
    pub fn restore_aspect(&mut self) {
        self.end_drag();
        let before = self.page.clone();
        for id in self.unpinned() {
            if let Some(restored) = self.page.get(id).and_then(|item| self.undistorted(item)) {
                self.place(id, restored);
            }
        }
        self.remember_as("restore aspect", before);
    }

    /// Where an item is once its picture is no longer stretched. `None` when it shows no picture
    /// that can be read, or is not stretched.
    fn undistorted(&self, item: &Item) -> Option<Placement> {
        let file = self.images.resolve(picture_of(item)?)?;
        let (width, height) = gallery::picture_size(&file).ok()?;
        let crop = item.look.crop;
        let shape = (f64::from(height) * crop.height) / (f64::from(width) * crop.width);
        let now = item.placement;
        let tall = now.size.width * shape;
        // Less than a hundredth of a page pixel is rounding.
        let same = (tall - now.size.height).abs() * self.page.dpi() < 0.01;
        if !tall.is_finite() || same {
            return None;
        }
        let tall = tall.max(MIN_SIDE);
        // The centre goes down the item's own side by half of what it grew.
        let (sin, cos) = now.rotation.to_radians().sin_cos();
        let grown = (tall - now.size.height) / 2.0;
        let (x, y) = now.centre();
        let (x, y) = (x - grown * sin, y + grown * cos);
        let wide = now.size.width;
        Some(Placement::new(x - wide / 2.0, y - tall / 2.0, wide, tall).rotated(now.rotation))
    }
}

/// The picture an item shows, as the page names it.
fn picture_of(item: &Item) -> Option<&str> {
    match &item.kind {
        ItemKind::Photo { source }
        | ItemKind::Embellishment { source }
        | ItemKind::Paper { paper: Paper::Image(source) } => Some(source),
        ItemKind::Paper { paper: Paper::Solid(_) } | ItemKind::Text(_) => None,
    }
}
