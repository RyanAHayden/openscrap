//! The editor's input: keys (Undo, Redo, page switching) and the pointer (select, move, resize,
//! turn).

use egui::Pos2;

use super::{Editor, Handle, handle_point, keeps_aspect, resized, rotated};
use crate::model::{ItemId, Placement};

/// A drag in progress.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Gesture {
    /// Moving an item: the page point (inches) it was at last frame.
    Move { item: ItemId, last: (f64, f64) },
    /// Resizing or turning an item by a handle: where it was placed and grabbed at the start.
    Handle { item: ItemId, handle: Handle, start: Placement, from: (f64, f64) },
}

impl Editor {
    /// Ctrl+Z undoes, Ctrl+Y (or Ctrl+Shift+Z) redoes, as in the original's Edit menu; Page Up
    /// and Page Down show the previous and next page, as in its Page menu.
    pub(super) fn handle_keys(&mut self, ctx: &egui::Context) {
        // A text field being typed in keeps its own keys (and its own undo).
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        self.add_keys(ctx);
        let (previous, next) = ctx.input_mut(|i| {
            let previous = i.consume_key(egui::Modifiers::NONE, egui::Key::PageUp);
            let next = i.consume_key(egui::Modifiers::NONE, egui::Key::PageDown);
            (previous, next)
        });
        if previous {
            self.previous_page();
        }
        if next {
            self.next_page();
        }
        let (undo, redo) = ctx.input_mut(|i| {
            let redo = i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)
                || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z);
            let undo = i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z);
            (undo, redo)
        });
        if undo {
            self.undo();
        }
        if redo {
            self.redo();
        }
    }

    /// Carry the drag in progress to this screen point.
    fn drag_to(&mut self, at: Pos2, shift: bool) {
        let point = self.to_page(at);
        match self.gesture.clone() {
            Some(Gesture::Move { item, last }) => {
                self.move_by(item, point.0 - last.0, point.1 - last.1);
                self.gesture = Some(Gesture::Move { item, last: point });
            }
            // Back where the drag started: the item is as it was.
            Some(Gesture::Handle { item, start, from, .. }) if point == from => {
                self.place(item, start);
            }
            Some(Gesture::Handle { item, handle: Handle::Rotate, start, from }) => {
                self.place(item, rotated(&start, from, point));
            }
            Some(Gesture::Handle { item, handle, start, from }) => {
                let Some(kind) = self.page.get(item).map(|it| it.kind.clone()) else { return };
                let keep = keeps_aspect(&kind, handle, shift);
                // The handle follows the pointer, wherever on the handle it was grabbed.
                let at = handle_point(&start, handle);
                let to = (at.0 + point.0 - from.0, at.1 + point.1 - from.1);
                self.place(item, resized(&start, handle, to, keep));
            }
            None => {}
        }
    }

    pub(super) fn handle_pointer(&mut self, response: &egui::Response) {
        let shift = response.ctx.input(|i| i.modifiers.shift);
        if response.drag_started() {
            // egui starts a drag only after the pointer has moved a little: grab the item (or
            // handle) where the button went down, so the change is not short by that distance.
            let pressed = response.ctx.input(|i| i.pointer.press_origin());
            if let Some(at) = pressed.or(response.interact_pointer_pos()) {
                let grabbed = self.to_page(at);
                let on_handle = self.handle_at(at).zip(self.selected);
                self.gesture = match on_handle {
                    Some((handle, item)) => {
                        let start = self.page.get(item).map(|it| it.placement);
                        start.map(|start| Gesture::Handle { item, handle, start, from: grabbed })
                    }
                    None => {
                        self.click(grabbed);
                        self.selected.map(|item| Gesture::Move { item, last: grabbed })
                    }
                };
                self.before_gesture = self.gesture.as_ref().map(|_| self.page.clone());
            }
            if let Some(at) = response.interact_pointer_pos() {
                self.drag_to(at, shift);
            }
        } else if response.dragged() {
            if let Some(at) = response.interact_pointer_pos() {
                self.drag_to(at, shift);
            }
        } else if response.drag_stopped() {
            self.gesture = None;
            if let Some(before) = self.before_gesture.take() {
                self.remember(before);
            }
        } else if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            let point = self.to_page(at);
            self.click(point);
        }
    }
}
