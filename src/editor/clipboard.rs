//! Cut, Copy, Paste and Delete, as the original does them (`research/ui-inventory.md`, "Cut, Copy,
//! Paste, Delete, Arrange and the arrow keys").

use super::Editor;
use crate::features::Extra;
use crate::model::ItemId;
use crate::project_model::CopiedItem;

/// How far right and down of the copied item a paste on the same page lands, in page pixels.
pub const PASTE_SHIFT: f64 = 10.0;

/// What Cut or Copy took: the items, bottom first, and where they came from.
#[derive(Debug, Clone)]
pub(super) struct Clipboard {
    /// With each the extras its items use: those of a group's items bottom first.
    items: Vec<(CopiedItem, Vec<Vec<Extra>>)>,
    /// Which of them was the dominant one.
    dominant: usize,
    /// The name of the page they were on.
    page_name: Option<String>,
}

impl Editor {
    /// Copy the selected items. Nothing selected: what was copied before stays.
    pub fn copy(&mut self) {
        let ids = self.selected_bottom_first();
        let Some(dominant) = ids.iter().position(|id| Some(*id) == self.selected) else { return };
        let items = ids.iter().filter_map(|id| {
            let uses = self.page.items_of(*id).into_iter().map(|item| self.uses(item)).collect();
            Some((self.copy_item(*id)?, uses))
        });
        let items = items.collect();
        let page_name = self.page_name(self.page_index());
        self.clipboard = Some(Clipboard { items, dominant, page_name });
        self.just_copied = true;
    }

    /// Copy the selected items and take them off the page, as one change to undo.
    pub fn cut(&mut self) {
        self.copy();
        self.delete();
    }

    /// Whether there is something to paste.
    pub fn can_paste(&self) -> bool {
        self.clipboard.is_some()
    }

    /// Put copies of what was cut or copied on top of the page shown and select them: a little
    /// right and down on the page they came from, and in the same place on any other.
    pub fn paste(&mut self) {
        let Some(clipboard) = self.clipboard.clone() else { return };
        self.end_drag();
        let before = self.page.clone();
        let same_page = clipboard.page_name == self.page_name(self.page_index());
        let shift = if same_page { PASTE_SHIFT } else { 0.0 };
        let mut pasted = Vec::new();
        for (item, uses) in &clipboard.items {
            let id = self.paste_item(item, shift);
            for (item, extras) in self.page.items_of(id).into_iter().zip(uses) {
                extras.iter().for_each(|extra| self.mark_uses(item, *extra));
            }
            pasted.push(id);
        }
        let dominant = pasted.remove(clipboard.dominant);
        pasted.push(dominant);
        self.select(pasted);
        self.remember(before);
    }

    /// Take the selected items off the page. Nothing is selected then.
    pub fn delete(&mut self) {
        self.end_drag();
        let (before, selection) = (self.page.clone(), self.selection());
        for id in &selection {
            self.page.remove_object(*id);
        }
        self.deselect();
        self.remember_change_to(before, selection);
    }

    /// After a Cut or Copy, put a line of text on the system's clipboard: with nothing there, the
    /// system tells the app of no Ctrl+V.
    pub(super) fn tell_system_clipboard(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.just_copied)
            && let Some(clipboard) = &self.clipboard
        {
            ctx.copy_text(match clipboard.items.len() {
                1 => format!("1 object from {}", crate::NAME),
                n => format!("{n} objects from {}", crate::NAME),
            });
        }
    }

    /// End a drag in progress, with what it changed so far as a change to undo.
    pub(crate) fn end_drag(&mut self) {
        self.gesture = None;
        if let Some(before) = self.before_gesture.take() {
            self.remember(before);
        }
    }

    /// The ids of the selected items, bottom first.
    pub(super) fn selected_bottom_first(&self) -> Vec<ItemId> {
        let selection = self.selection();
        self.page.objects().into_iter().filter(|id| selection.contains(id)).collect()
    }
}
