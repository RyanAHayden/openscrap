//! The editor's input: keys (the commands' shortcuts and the arrow keys) and the pointer (select, move, resize,
//! turn).

use egui::{FocusDirection, Key, Modifiers, Pos2};

use super::bend::Grab;
use super::geometry::{keeps_shift, shape_when_shift_let_go};
use super::snap::{ResizeSnapping, Snapping};
use super::{
    Editor, Handle, handle_point, keeps_aspect, resized, resized_together, resizes_with_shift_only,
    rotated, turned_together,
};
use crate::app::commands::run_editor_shortcuts;
use crate::model::{ItemId, ItemKind, Placement, TextKind};

/// The one direction a move with Shift held goes in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Line {
    /// Left and right.
    Sideways,
    /// Up and down.
    UpDown,
}

impl Line {
    /// The direction of a step: the larger of its two parts. `None` for no step at all.
    fn of(step: (f64, f64)) -> Option<Line> {
        if step == (0.0, 0.0) {
            None
        } else if step.0.abs() >= step.1.abs() {
            Some(Line::Sideways)
        } else {
            Some(Line::UpDown)
        }
    }
}

/// A drag in progress.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Gesture {
    /// Moving the selected items: the page point (inches) the pointer was at last frame, the one
    /// direction the move keeps to while Shift is held, and how they snap.
    Move { items: Vec<ItemId>, last: (f64, f64), line: Option<Line>, snapping: Snapping },
    /// Dragging a rectangle to select what it touches, between these page points.
    Rectangle { from: (f64, f64), to: (f64, f64) },
    /// Bending text by a control dot or a caption's line, grabbed at this page point.
    Bend { item: ItemId, grab: Grab, from: (f64, f64) },
    /// Resizing or turning several items by a handle: the frame it is on, and where the items
    /// were placed and the handle grabbed at the start.
    Together {
        items: Vec<ItemId>,
        starts: Vec<Placement>,
        handle: Handle,
        frame: Placement,
        from: (f64, f64),
        /// Whether the frame is the box round them all, not the dominant item.
        boxed: bool,
        snapping: ResizeSnapping,
    },
    /// Resizing or turning an item by a handle: where it was placed and grabbed at the start, or
    /// when Shift was let go since ([`shape_when_shift_let_go`]).
    Handle {
        item: ItemId,
        handle: Handle,
        start: Placement,
        from: (f64, f64),
        /// Whether Shift was held last frame.
        shifted: bool,
        snapping: ResizeSnapping,
    },
}

/// Keep Tab and Shift+Tab for Next Object Below and Above: egui would move the keyboard focus to a
/// button. Called before any widget is shown, as each takes the focus in its turn. A text field
/// and a dialog keep their Tab.
pub(crate) fn keep_tab(ctx: &egui::Context) {
    let theirs = ctx.text_edit_focused() || ctx.memory(|memory| memory.top_modal_layer().is_some());
    if !theirs && ctx.input(|input| input.key_pressed(Key::Tab)) {
        ctx.memory_mut(|memory| memory.move_focus(FocusDirection::None));
    }
}

impl Editor {
    /// Run the editor's commands whose shortcuts were pressed, as the command table has them
    /// ([`crate::app::commands`]).
    pub(super) fn handle_keys(&mut self, ctx: &egui::Context) {
        // A text field being typed in keeps its own keys (and its own undo).
        if !ctx.text_edit_focused() {
            self.handle_paste(ctx);
            run_editor_shortcuts(self, ctx);
            self.handle_arrow_keys(ctx);
        }
    }

    /// Carry the drag in progress to this screen point.
    fn drag_to(&mut self, at: Pos2, held: Modifiers) {
        let shift = held.shift;
        let point = self.to_page(at);
        self.note_shift(shift);
        match self.gesture.clone() {
            // The pointer is where it was: nothing snaps before it moves.
            Some(Gesture::Move { last, .. }) if point == last => {}
            Some(Gesture::Move { items, last, line, mut snapping }) => {
                let mut step = (point.0 - last.0, point.1 - last.1);
                // As in the original, the first step with Shift held picks the direction, and it
                // stays until Shift is let go. The original lets that first step through whole.
                let line = if shift { line.or(Line::of(step)) } else { None };
                match line {
                    Some(Line::Sideways) => step.1 = 0.0,
                    Some(Line::UpDown) => step.0 = 0.0,
                    None => {}
                }
                // Ctrl stops all snapping, as the switch does. Else a direction the move does not go
                // in stays as it is.
                let free = held.command || !self.snap;
                let reach = self.snap_reach(held);
                let snaps = |other: Line| (free || line != Some(other)).then_some(reach);
                let reach = (snaps(Line::UpDown), snaps(Line::Sideways));
                let step = snapping.step(step, reach);
                for item in &items {
                    self.move_by(*item, step.0, step.1);
                }
                self.gesture = Some(Gesture::Move { items, last: point, line, snapping });
            }
            Some(Gesture::Rectangle { from, .. }) => {
                self.gesture = Some(Gesture::Rectangle { from, to: point });
            }
            Some(Gesture::Bend { item, grab, from }) => {
                self.bend_by(item, grab, (point.0 - from.0, point.1 - from.1));
            }
            Some(Gesture::Together { items, starts, handle, frame, from, .. }) => {
                let placed = if point == from {
                    self.clear_resize_guides();
                    starts
                } else if handle == Handle::Rotate {
                    turned_together(&frame, &starts, from, point)
                } else {
                    let at = handle_point(&frame, handle);
                    let to = (at.0 + point.0 - from.0, at.1 + point.1 - from.1);
                    // The frame goes along as one more, to tell where its edges come.
                    let all: Vec<_> = starts.iter().copied().chain([frame]).collect();
                    let shape = |to| resized_together(&frame, &all, handle, to)[starts.len()];
                    let to = self.snap_resize((&frame, handle), to, true, held, shape);
                    resized_together(&frame, &starts, handle, to)
                };
                for (item, placement) in items.into_iter().zip(placed) {
                    self.drag_place(item, placement, false);
                }
            }
            // Back where the drag started: the item is as it was.
            Some(Gesture::Handle { item, start, from, .. }) if point == from => {
                self.clear_resize_guides();
                self.drag_place(item, start, true);
            }
            Some(Gesture::Handle { item, handle: Handle::Rotate, start, from, .. }) => {
                self.drag_place(item, rotated(&start, from, point), true);
            }
            Some(Gesture::Handle { item, handle, start, from, .. }) => {
                // A group keeps its shape by any handle.
                let kind = self.page.get(item).map(|item| &item.kind);
                let keep = kind.is_none_or(|kind| {
                    let started = self.pressed_with.shift && keeps_shift(kind);
                    keeps_aspect(kind, handle, shift || started)
                });
                // The handle follows the pointer, wherever on the handle it was grabbed.
                let at = handle_point(&start, handle);
                let to = (at.0 + point.0 - from.0, at.1 + point.1 - from.1);
                let shape = |to| resized(&start, handle, to, keep);
                let to = self.snap_resize((&start, handle), to, keep, held, shape);
                self.drag_place(item, shape(to), true);
            }
            None => {}
        }
    }

    /// Tell a resize whether Shift is held now. When it was just let go, the resize goes on from
    /// the shape the item has at this moment, for the kinds [`shape_when_shift_let_go`] names.
    fn note_shift(&mut self, shift: bool) {
        let Some(Gesture::Handle { item, handle, start, from, shifted, .. }) = &mut self.gesture
        else {
            return;
        };
        let let_go = std::mem::replace(shifted, shift) && !shift;
        let Some(now) = self.page.get(*item) else { return };
        if let_go && *handle != Handle::Rotate && shape_when_shift_let_go(&now.kind) {
            // The pointer stays as far from the handle's place as it was.
            let (was, is) = (handle_point(start, *handle), handle_point(&now.placement, *handle));
            *from = (from.0 + is.0 - was.0, from.1 + is.1 - was.1);
            *start = now.placement;
        }
    }

    /// Give a text's letters the size that goes with its box in a resize: they grow and shrink
    /// with ribbon text, and when resized with others (not `alone`) with journal text too. A
    /// caption's letters fill its box anyway.
    pub(super) fn fit_letters(&mut self, item: ItemId, alone: bool) {
        let before = self.before_gesture.as_ref().and_then(|page| page.get(item));
        let Some((before, now)) = before.zip(self.page.get(item)) else { return };
        let ItemKind::Text(text) = &before.kind else { return };
        if text.kind == TextKind::Caption || (alone && !resizes_with_shift_only(&before.kind)) {
            return;
        }
        // Both sides grew by the same scale; the longer one tells it best.
        let (was, is) = (before.placement.size, now.placement.size);
        let scale =
            if was.width >= was.height { is.width / was.width } else { is.height / was.height };
        let size = text.point_size * if scale.is_finite() { scale } else { 1.0 };
        if let Some(ItemKind::Text(text)) = self.page.kind_mut(item) {
            text.point_size = size;
        }
    }

    /// Whether the drag in progress is on the box round the selected items.
    pub(super) fn drags_box(&self) -> bool {
        matches!(self.gesture, Some(Gesture::Together { boxed: true, .. }))
    }

    /// What the drag in progress does, as the Edit menu names it.
    pub(super) fn drag_name(&self) -> &'static str {
        match self.gesture {
            Some(
                Gesture::Handle { handle: Handle::Rotate, .. }
                | Gesture::Together { handle: Handle::Rotate, .. },
            ) => "object rotate",
            Some(Gesture::Handle { .. } | Gesture::Together { .. }) => "object resize",
            Some(Gesture::Bend { .. }) => "bend text",
            Some(Gesture::Move { .. } | Gesture::Rectangle { .. }) | None => "object move",
        }
    }

    /// Start the drag of a button pressed at this screen point with these keys held.
    fn press(&mut self, at: Pos2, held: Modifiers) -> Option<Gesture> {
        let from = self.to_page(at);
        if let Some((grab, item)) = self.bend_grab(at).zip(self.selected) {
            return Some(Gesture::Bend { item, grab, from });
        }
        if let Some((handle, item)) = self.handle_at(at).zip(self.selected) {
            if !self.several() {
                let start = self.page.placement(item)?;
                let snapping = self.resize_snapping(&[item]);
                let shifted = held.shift;
                return Some(Gesture::Handle { item, handle, start, from, shifted, snapping });
            }
            let items = self.unpinned();
            let starts = items.iter().filter_map(|id| self.page.placement(*id)).collect();
            let snapping = self.resize_snapping(&items);
            return Some(Gesture::Together {
                items,
                starts,
                handle,
                frame: self.handle_frame()?,
                from,
                boxed: self.boxed(),
                snapping,
            });
        }
        if self.click_at(at, held) {
            let items = self.unpinned();
            let snapping = self.snapping(&items);
            return Some(Gesture::Move { items, last: from, line: None, snapping });
        }
        // With Shift or Ctrl held a selection stays as it is, and there is no rectangle.
        (self.selected.is_none() && self.hit_test(from).is_none())
            .then_some(Gesture::Rectangle { from, to: from })
    }

    /// Click this screen point with these keys held. Returns whether a drag from there moves the
    /// selection.
    fn click_at(&mut self, at: Pos2, held: Modifiers) -> bool {
        // On the dominant item's outline, a little outside it, the selection stays too.
        let on_outline = !held.command && !held.shift && self.on_idle_handle(at);
        on_outline || self.click_with(self.to_page(at), held)
    }

    pub(super) fn handle_pointer(&mut self, response: &egui::Response) {
        let (held, pressed) = response.ctx.input(|i| (i.modifiers, i.pointer.primary_pressed()));
        if pressed {
            self.pressed_with = held;
        }
        if response.drag_started() {
            // egui starts a drag only after the pointer has moved a little: grab the item (or
            // handle) where the button went down, so the change is not short by that distance.
            let pressed = response.ctx.input(|i| i.pointer.press_origin());
            if let Some(at) = pressed.or(response.interact_pointer_pos()) {
                // With the keys held then, too: Ctrl pressed since only stops the snapping, and
                // Shift since does not change what the handles do.
                let shift = std::mem::replace(&mut self.shift, self.pressed_with.shift);
                self.gesture = self.press(at, self.pressed_with);
                self.shift = shift;
                let changes =
                    self.gesture.as_ref().is_some_and(|g| !matches!(g, Gesture::Rectangle { .. }));
                self.before_gesture = changes.then(|| self.page.clone());
            }
            if let Some(at) = response.interact_pointer_pos() {
                self.drag_to(at, held);
            }
        } else if response.dragged() {
            if let Some(at) = response.interact_pointer_pos() {
                self.drag_to(at, held);
            }
        } else if response.drag_stopped() {
            let name = self.drag_name();
            if let Some(Gesture::Rectangle { from, to }) = self.gesture.take() {
                self.select_touching(from, to);
            }
            if let Some(before) = self.before_gesture.take() {
                self.remember_as(name, before);
            }
        } else if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            self.click_at(at, held);
        }
    }
}
