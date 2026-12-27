//! The Align menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::icons;
use crate::editor::{Direction, Edge, Editor, Same};

const CTRL_ALT: Modifiers = Modifiers::COMMAND.plus(Modifiers::ALT);

pub static LEFT: Command =
    Command::new("Left", "Align the left edges of the selected objects with the dominant object")
        .key(CTRL_ALT, Key::Num1)
        .icon(icons::align_left)
        .on_editor(|editor| editor.align(Edge::Left), Editor::can_align);
pub static CENTER_HORIZONTAL: Command = Command::new(
    "Center Horizontal",
    "Align the horizontal centers of the selected objects with the dominant object",
)
.key(CTRL_ALT, Key::Num2)
.icon(icons::align_center_horizontal)
.on_editor(|editor| editor.align(Edge::CenterHorizontal), Editor::can_align);
pub static RIGHT: Command =
    Command::new("Right", "Align the right edges of the selected objects with the dominant object")
        .key(CTRL_ALT, Key::Num3)
        .icon(icons::align_right)
        .on_editor(|editor| editor.align(Edge::Right), Editor::can_align);
pub static TOP: Command =
    Command::new("Top", "Align the top edges of the selected objects with the dominant object")
        .key(CTRL_ALT, Key::Num4)
        .icon(icons::align_top)
        .on_editor(|editor| editor.align(Edge::Top), Editor::can_align);
pub static CENTER_VERTICAL: Command = Command::new(
    "Center Vertical",
    "Align the vertical centers of the selected objects with the dominant object",
)
.key(CTRL_ALT, Key::Num5)
.icon(icons::align_center_vertical)
.on_editor(|editor| editor.align(Edge::CenterVertical), Editor::can_align);
pub static BOTTOM: Command = Command::new(
    "Bottom",
    "Align the bottom edges of the selected objects with the dominant object",
)
.key(CTRL_ALT, Key::Num6)
.icon(icons::align_bottom)
.on_editor(|editor| editor.align(Edge::Bottom), Editor::can_align);
pub static DISTRIBUTE_VERTICAL: Command =
    Command::new("Distribute Vertical", "Space the selected objects evenly from top to bottom")
        .key(CTRL_ALT, Key::Num7)
        .icon(icons::distribute_vertical)
        .on_editor(|editor| editor.distribute(Direction::Vertical), Editor::can_align);
pub static DISTRIBUTE_HORIZONTAL: Command =
    Command::new("Distribute Horizontal", "Space the selected objects evenly from left to right")
        .key(CTRL_ALT, Key::Num8)
        .icon(icons::distribute_horizontal)
        .on_editor(|editor| editor.distribute(Direction::Horizontal), Editor::can_align);
pub static SAME_WIDTH: Command = Command::new(
    "Make Same Width",
    "Make all selected objects the same width as the dominant object",
)
.icon(icons::same_width)
.on_editor(|editor| editor.make_same(Same::Width), Editor::can_align);
pub static SAME_HEIGHT: Command = Command::new(
    "Make Same Height",
    "Make all selected objects the same height as the dominant object",
)
.icon(icons::same_height)
.on_editor(|editor| editor.make_same(Same::Height), Editor::can_align);
pub static SAME_SIZE: Command = Command::new(
    "Make Same Size",
    "Make all selected objects the same size as the dominant object",
)
.icon(icons::same_size)
.on_editor(|editor| editor.make_same(Same::Size), Editor::can_align);
pub static TO_PAGE: Command =
    Command::new("To Page", "Make all of the alignment options apply to the page area")
        .key(CTRL_ALT, Key::Num9)
        .icon(icons::to_page)
        .on_editor(|editor| editor.align_to_page ^= true, |_| true)
        .ticked(|app| app.editor.align_to_page);

/// The Align menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&LEFT),
    Entry::Command(&CENTER_HORIZONTAL),
    Entry::Command(&RIGHT),
    Entry::Line,
    Entry::Command(&TOP),
    Entry::Command(&CENTER_VERTICAL),
    Entry::Command(&BOTTOM),
    Entry::Line,
    Entry::Command(&DISTRIBUTE_VERTICAL),
    Entry::Command(&DISTRIBUTE_HORIZONTAL),
    Entry::Line,
    Entry::Command(&SAME_WIDTH),
    Entry::Command(&SAME_HEIGHT),
    Entry::Command(&SAME_SIZE),
    Entry::Line,
    Entry::Command(&TO_PAGE),
];
