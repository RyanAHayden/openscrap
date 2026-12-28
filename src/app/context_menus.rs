//! The right-click menus. None yet: this is their place, already drawn after the page editor.

use super::App;

/// What the right-click menus keep from one frame to the next.
#[derive(Debug, Clone, Default)]
pub struct ContextMenus {}

/// Show the right-click menu that is open, and run what is picked in it.
pub(super) fn show(_app: &mut App, _ctx: &egui::Context) {}
