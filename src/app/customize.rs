//! The Customize window. Not built yet: this is its place, already drawn over the app's window.

use super::App;

/// What the Customize window keeps while the app runs.
#[derive(Debug, Clone, Default)]
pub struct Customize {}

/// Show the Customize window, if it is open.
pub(super) fn show(_app: &mut App, _ctx: &egui::Context) {}
