//! The Edit menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::{icons, preferences};
use crate::editor::Editor;

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);

pub static UNDO: Command = Command::new("Undo", "Undo the last action")
    .key(CTRL, Key::Z)
    .icon(icons::undo)
    .on_editor(undo, Editor::can_undo)
    .step(Editor::undo_name);
pub static REDO: Command = Command::new("Redo", "Redo the previously undone action")
    .key(CTRL, Key::Y)
    .also(CTRL_SHIFT, Key::Z)
    .icon(icons::redo)
    .on_editor(redo, Editor::can_redo)
    .step(Editor::redo_name);
pub static CUT: Command = Command::new("Cut", "Cut the selection and put it on the Clipboard")
    .key(CTRL, Key::X)
    .icon(icons::cut)
    .on_editor(Editor::cut, any_selected);
pub static COPY: Command = Command::new("Copy", "Copy the selection and put it on the Clipboard")
    .key(CTRL, Key::C)
    .icon(icons::copy)
    .on_editor(Editor::copy, any_selected);
pub static PASTE: Command = Command::new("Paste", "Paste objects onto the page from the clipboard")
    .key(CTRL, Key::V)
    .icon(icons::paste)
    .on_editor(Editor::paste, Editor::can_paste);
pub static DELETE: Command = Command::new("Delete", "Delete selected object(s)")
    .key(Modifiers::NONE, Key::Delete)
    .icon(icons::delete)
    .on_editor(Editor::delete, any_selected);

pub static SELECT_ALL: Command = Command::new("All", "Select all objects on the page")
    .key(CTRL, Key::A)
    .icon(icons::select_all)
    .on_editor(Editor::select_all, any_items);
pub static DESELECT: Command = Command::new("Deselect", "Deselect all selected objects")
    .key(CTRL_SHIFT, Key::A)
    .on_editor(Editor::deselect, |editor| editor.selected.is_some());
pub static SELECT_INVERSE: Command =
    Command::new("Inverse", "Reverse the selection state of all objects on the page")
        .on_editor(Editor::select_inverse, any_items);
pub static NEXT_BELOW: Command = Command::new(
    "Next Object Below",
    "Select the next object below the current object in the Z-order",
)
.key(Modifiers::NONE, Key::Tab)
.icon(icons::next_below)
.on_editor(Editor::select_below, any_items);
pub static NEXT_ABOVE: Command = Command::new(
    "Next Object Above",
    "Select the next object above the current object in the Z-order",
)
.key(Modifiers::SHIFT, Key::Tab)
.icon(icons::next_above)
.on_editor(Editor::select_above, any_items);

pub static BRING_TO_FRONT: Command =
    Command::new("Bring to Front", "Bring the selected object to the front of the Z-order")
        .key(CTRL_SHIFT, Key::ArrowUp)
        .icon(icons::bring_to_front)
        .on_editor(Editor::bring_to_front, Editor::can_bring_forward);
pub static BRING_FORWARD: Command =
    Command::new("Bring Forward", "Bring the selected object forward one level in the Z-order")
        .key(CTRL, Key::ArrowUp)
        .icon(icons::bring_forward)
        .on_editor(Editor::bring_forward, Editor::can_bring_forward);
pub static SEND_BACKWARD: Command =
    Command::new("Send Backward", "Send the selected object back one level in the Z-order")
        .key(CTRL, Key::ArrowDown)
        .icon(icons::send_backward)
        .on_editor(Editor::send_backward, Editor::can_send_backward);
pub static SEND_TO_BACK: Command =
    Command::new("Send to Back", "Move the selected object to the bottom of the Z-order")
        .key(CTRL_SHIFT, Key::ArrowDown)
        .icon(icons::send_to_back)
        .on_editor(Editor::send_to_back, Editor::can_send_backward);

pub static GROUP: Command = Command::new("Group", "Group the selected objects")
    .key(CTRL, Key::G)
    .icon(icons::group)
    .on_editor(Editor::group, Editor::can_group);
pub static UNGROUP: Command = Command::new("Ungroup", "Ungroup the selected objects")
    .key(CTRL_SHIFT, Key::G)
    .on_editor(Editor::ungroup, Editor::can_ungroup);
pub static LOCK: Command = Command::new("Lock", "Lock the selected object(s)")
    .key(CTRL, Key::L)
    .icon(icons::lock)
    .on_editor(Editor::lock, any_selected);
pub static UNLOCK_ALL: Command = Command::new("Unlock All", "Unlock all objects on the page")
    .key(CTRL_SHIFT, Key::L)
    .on_editor(Editor::unlock_all, |_| true);
pub static PIN: Command = Command::new("Pin", "Pin all selected objects")
    .key(CTRL, Key::P)
    .icon(icons::pin)
    .on_editor(Editor::pin, Editor::can_pin);
pub static UNPIN: Command = Command::new("Unpin", "Unpin the selected object(s)")
    .key(CTRL_SHIFT, Key::P)
    .on_editor(Editor::unpin, Editor::can_unpin);
pub static PREFERENCES: Command =
    Command::new("Preferences...", "Customize the design environment")
        .on_app(preferences::open, |_| true);

/// Edit > Select.
pub static SELECT: &[Entry] = &[
    Entry::Command(&SELECT_ALL),
    Entry::Command(&DESELECT),
    Entry::Command(&SELECT_INVERSE),
    Entry::Line,
    Entry::Command(&NEXT_BELOW),
    Entry::Command(&NEXT_ABOVE),
];

/// Edit > Arrange.
pub static ARRANGE: &[Entry] = &[
    Entry::Command(&BRING_TO_FRONT),
    Entry::Command(&BRING_FORWARD),
    Entry::Command(&SEND_BACKWARD),
    Entry::Command(&SEND_TO_BACK),
];

/// The Edit menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&UNDO),
    Entry::Command(&REDO),
    Entry::Line,
    Entry::Command(&CUT),
    Entry::Command(&COPY),
    Entry::Command(&PASTE),
    Entry::Command(&DELETE),
    Entry::Line,
    Entry::Menu("Select", SELECT),
    Entry::Menu("Arrange", ARRANGE),
    Entry::Line,
    Entry::Command(&GROUP),
    Entry::Command(&UNGROUP),
    Entry::Line,
    Entry::Command(&LOCK),
    Entry::Command(&UNLOCK_ALL),
    Entry::Line,
    Entry::Command(&PIN),
    Entry::Command(&UNPIN),
    Entry::Line,
    Entry::Command(&PREFERENCES),
];

fn any_selected(editor: &Editor) -> bool {
    !editor.selection().is_empty()
}

fn any_items(editor: &Editor) -> bool {
    !editor.page.is_empty()
}

fn undo(editor: &mut Editor) {
    editor.undo();
}

fn redo(editor: &mut Editor) {
    editor.redo();
}
