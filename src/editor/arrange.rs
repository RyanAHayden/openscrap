//! Edit > Arrange and the arrow keys on the selected items, as the original does them
//! (`research/ui-inventory.md`, "Cut, Copy, Paste, Delete, Arrange and the arrow keys").

use egui::{Event, Key, Modifiers};

use super::Editor;
use crate::model::ItemId;

/// How far an arrow key moves the selected items, in page pixels, and how far with Shift held.
pub const ARROW_STEPS: (f64, f64) = (1.0, 10.0);

impl Editor {
    /// Bring the selected items above all the others. They keep their order.
    pub fn bring_to_front(&mut self) {
        let name = "bring object(s) to front";
        self.arrange(name, |order, selected| order.sort_by_key(|id| selected.contains(id)));
    }

    /// Put the selected items below all the others. They keep their order.
    pub fn send_to_back(&mut self) {
        let name = "send object(s) to back";
        self.arrange(name, |order, selected| order.sort_by_key(|id| !selected.contains(id)));
    }

    /// Bring each selected item above the one over it, unless that is selected too.
    pub fn bring_forward(&mut self) {
        self.arrange("bring object(s) forward", |order, selected| {
            for at in (1..order.len()).rev() {
                if selected.contains(&order[at - 1]) && !selected.contains(&order[at]) {
                    order.swap(at - 1, at);
                }
            }
        });
    }

    /// Put each selected item below the one under it, unless that is selected too.
    pub fn send_backward(&mut self) {
        self.arrange("send object(s) backward", |order, selected| {
            for at in 1..order.len() {
                if selected.contains(&order[at]) && !selected.contains(&order[at - 1]) {
                    order.swap(at - 1, at);
                }
            }
        });
    }

    /// Whether a selected item has one that is not selected above it.
    pub fn can_bring_forward(&self) -> bool {
        let (selected, ids) = (self.selected_bottom_first(), self.page.objects());
        !ids.ends_with(&selected)
    }

    /// Whether a selected item has one that is not selected below it.
    pub fn can_send_backward(&self) -> bool {
        let (selected, ids) = (self.selected_bottom_first(), self.page.objects());
        !ids.starts_with(&selected)
    }

    /// Do this to the order of the page's items and groups, given the selected ones, as one change
    /// to undo. A group moves as one.
    fn arrange(&mut self, name: &'static str, change: impl FnOnce(&mut Vec<ItemId>, &[ItemId])) {
        self.end_drag();
        let before = self.page.clone();
        let mut order = self.page.objects();
        change(&mut order, &self.selection());
        self.page.stack_objects(&order);
        self.remember_as(name, before);
    }

    /// Move the selected items for each press of an arrow key: a page pixel, or ten with Shift
    /// held. Pinned ones stay. Each press is a change to undo.
    pub(super) fn handle_arrow_keys(&mut self, ctx: &egui::Context) {
        if self.selection().is_empty() {
            return;
        }
        let mut steps = Vec::new();
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key { key, pressed: true, modifiers, .. } = event else { return true };
                let far = match *modifiers {
                    Modifiers::NONE => ARROW_STEPS.0,
                    Modifiers::SHIFT => ARROW_STEPS.1,
                    _ => return true,
                };
                steps.push(match key {
                    Key::ArrowLeft => (-far, 0.0),
                    Key::ArrowRight => (far, 0.0),
                    Key::ArrowUp => (0.0, -far),
                    Key::ArrowDown => (0.0, far),
                    _ => return true,
                });
                false
            });
        });
        let dpi = self.page.dpi();
        for (dx, dy) in steps {
            self.end_drag();
            let before = self.page.clone();
            for id in self.unpinned() {
                self.move_by(id, dx / dpi, dy / dpi);
            }
            self.remember_as("object move", before);
        }
    }
}
