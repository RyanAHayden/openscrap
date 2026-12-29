//! The colours round the page in the page editor: the stage, its scroll bars and the page tabs.
//! The page itself has none from here.

use egui::{Color32, Context, Theme};

use crate::editor::STAGE;

/// One set of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageEditor {
    /// The area round the page, unless the person picked a colour for it.
    pub stage: Color32,
    /// A scroll bar, the thumb and arrow buttons on it, their edge, and the arrows.
    pub track: Color32,
    pub thumb: Color32,
    pub thumb_edge: Color32,
    pub arrow: Color32,
    /// The strip behind the page tabs.
    pub strip: Color32,
    /// The shown tab's face.
    pub shown_tab: Color32,
    /// The shown tab's left and top edges.
    pub tab_edge: Color32,
    /// The shown tab's outer right edge, and the line that closes each other tab.
    pub separator: Color32,
    /// The line under the tabs that are not shown, and the shown tab's inner right edge.
    pub baseline: Color32,
    /// The line under that one.
    pub under_baseline: Color32,
    pub tab_words: Color32,
}

const fn grey(light: u8) -> Color32 {
    Color32::from_gray(light)
}

pub static LIGHT: PageEditor = PageEditor {
    stage: Color32::from_rgb(STAGE[0], STAGE[1], STAGE[2]),
    track: grey(240),
    thumb: Color32::WHITE,
    thumb_edge: grey(174),
    arrow: grey(80),
    strip: grey(245),
    shown_tab: Color32::WHITE,
    tab_edge: grey(177),
    separator: grey(166),
    baseline: Color32::BLACK,
    under_baseline: Color32::WHITE,
    tab_words: Color32::BLACK,
};

pub static DARK: PageEditor = PageEditor {
    // Darker than the window, so that the outlines of objects stand out on it.
    stage: grey(24),
    track: grey(45),
    thumb: grey(84),
    thumb_edge: grey(112),
    arrow: grey(210),
    strip: grey(45),
    shown_tab: grey(72),
    tab_edge: grey(112),
    separator: grey(100),
    baseline: grey(130),
    under_baseline: grey(45),
    tab_words: grey(230),
};

/// The set in use now.
pub fn of(ctx: &Context) -> &'static PageEditor {
    match ctx.theme() {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}
