//! What the person sets for the page editor in Edit > Preferences.

use super::{
    Editor, GROUPED_OUTLINE, HANDLE_EDGE, PINNED_OUTLINE, SELECTED_OUTLINE, STAGE, UNDO_LEVELS,
};
use crate::page_render::Sampling;

/// The page editor's preferences. The defaults are the original's, or the nearest the page renderer
/// has: bicubic for its lanczos, bilinear for its area average.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorPreferences {
    /// How many changes Undo can take back.
    pub undo_levels: usize,
    /// The outline of a selected object, RGBA.
    pub selected: [u8; 4],
    /// The outline of a selected group, RGBA.
    pub grouped: [u8; 4],
    /// The outline of a selected object that is pinned, RGBA.
    pub pinned: [u8; 4],
    /// The area around the page, RGBA.
    pub stage: [u8; 4],
    /// How pictures are drawn below 100%.
    pub zoomed_out: Sampling,
    /// How they are drawn at 100% and above.
    pub zoomed_in: Sampling,
    /// How they are drawn while something is dragged.
    pub temporary: Sampling,
}

impl Default for EditorPreferences {
    fn default() -> EditorPreferences {
        EditorPreferences {
            undo_levels: UNDO_LEVELS,
            selected: SELECTED_OUTLINE,
            grouped: GROUPED_OUTLINE,
            pinned: PINNED_OUTLINE,
            stage: STAGE,
            zoomed_out: Sampling::Bilinear,
            zoomed_in: Sampling::Bicubic,
            temporary: Sampling::Bilinear,
        }
    }
}

impl Editor {
    /// The preferences the editor goes by.
    pub fn preferences(&self) -> &EditorPreferences {
        &self.preferences
    }

    /// Go by these preferences from now on. With fewer Undo levels the oldest changes are let go.
    pub fn set_preferences(&mut self, preferences: EditorPreferences) {
        self.preferences = preferences;
        self.drop_oldest_changes();
    }

    /// Keep no more changes to take back than there are Undo levels.
    pub(super) fn drop_oldest_changes(&mut self) {
        let over = self.undo.len().saturating_sub(self.preferences.undo_levels);
        self.undo.drain(..over);
    }

    /// Whether something is dragged on the page now.
    pub(crate) fn is_dragging(&self) -> bool {
        self.gesture.is_some()
    }

    /// How the page's pictures are drawn now.
    pub fn sampling(&self) -> Sampling {
        if self.is_dragging() {
            self.preferences.temporary
        } else if self.zoom_percent() < 99.99 {
            self.preferences.zoomed_out
        } else {
            self.preferences.zoomed_in
        }
    }
}

/// The edge of the handles on an outline of this colour: the same, lighter.
pub(super) fn handle_edge(outline: [u8; 4]) -> [u8; 4] {
    if outline == SELECTED_OUTLINE {
        return HANDLE_EDGE;
    }
    let [r, g, b, a] = outline;
    let lighter = |v: u8| (f32::from(v) + 0.4 * (255.0 - f32::from(v))).round() as u8;
    [lighter(r), lighter(g), lighter(b), a]
}
