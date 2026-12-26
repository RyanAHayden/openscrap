//! Edit > Arrange and the arrow keys on the selected items, as the original does them
//! (`research/ui-inventory.md`, "Cut, Copy, Paste, Delete, Arrange and the arrow keys").

use egui::{Event, Key, Modifiers};

use super::Editor;
use crate::project_model::DEFAULT_DPI;

/// How far an arrow key moves the selected items, in page pixels, and how far with Shift held.
pub const ARROW_STEPS: (f64, f64) = (1.0, 10.0);

impl Editor {
    /// Bring the selected items above all the others. They keep their order.
    pub fn bring_to_front(&mut self) {
        self.arrange(|editor| {
            for id in editor.selected_bottom_first() {
                let _ = editor.page.bring_to_front(id);
            }
        });
    }

    /// Put the selected items below all the others. They keep their order.
    pub fn send_to_back(&mut self) {
        self.arrange(|editor| {
            for id in editor.selected_bottom_first().into_iter().rev() {
                let _ = editor.page.send_to_back(id);
            }
        });
    }

    /// Bring each selected item above the one over it, unless that is selected too.
    pub fn bring_forward(&mut self) {
        self.arrange(|editor| {
            let selected = editor.selected_bottom_first();
            for id in selected.iter().rev() {
                let above = editor.page.z_index(*id).and_then(|z| editor.page.items().get(z + 1));
                if above.is_some_and(|above| !selected.contains(&above.id)) {
                    let _ = editor.page.bring_forward(*id);
                }
            }
        });
    }

    /// Put each selected item below the one under it, unless that is selected too.
    pub fn send_backward(&mut self) {
        self.arrange(|editor| {
            let selected = editor.selected_bottom_first();
            for id in &selected {
                let z = editor.page.z_index(*id).and_then(|z| z.checked_sub(1));
                let below = z.and_then(|z| editor.page.items().get(z));
                if below.is_some_and(|below| !selected.contains(&below.id)) {
                    let _ = editor.page.send_backward(*id);
                }
            }
        });
    }

    /// Whether a selected item has one that is not selected above it.
    pub fn can_bring_forward(&self) -> bool {
        let (selected, ids) = (self.selected_bottom_first(), self.page.ids());
        !ids.ends_with(&selected)
    }

    /// Whether a selected item has one that is not selected below it.
    pub fn can_send_backward(&self) -> bool {
        let (selected, ids) = (self.selected_bottom_first(), self.page.ids());
        !ids.starts_with(&selected)
    }

    /// Do this to the page's layers, as one change to undo.
    fn arrange(&mut self, change: impl FnOnce(&mut Editor)) {
        self.end_drag();
        let before = self.page.clone();
        change(self);
        self.remember(before);
    }

    /// Move the selected items for each press of an arrow key: a page pixel, or ten with Shift
    /// held. Each press is a change to undo.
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
        let dpi = self.shown_page_dpi().unwrap_or(DEFAULT_DPI);
        for (dx, dy) in steps {
            self.end_drag();
            let before = self.page.clone();
            for id in self.selection() {
                self.move_by(id, dx / dpi, dy / dpi);
            }
            self.remember(before);
        }
    }
}
