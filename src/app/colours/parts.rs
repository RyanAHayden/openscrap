//! The colours of parts that are in one window only: the colour button's ring, Organize Pages'
//! arrows, Print Preview's surroundings and the dial in Shadow Settings. The rest of those windows
//! is in [`windows`](super::windows).

use egui::{Color32, Context, Theme};

/// One set of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts {
    /// The ring in a colour that is picked or under the pointer, and a thin line inside it, so that
    /// it shows on a colour like its own.
    pub ring: Color32,
    pub ring_inside: Color32,
    /// The line between the scrapbooks and the pages in Import Page.
    pub divider: Color32,
    /// Move Up and Move Down: the arrow, and the arrow and the words when it cannot be pressed.
    pub arrow: Color32,
    pub arrow_off: Color32,
    pub move_off: Color32,
    /// Round the sheets of Print Preview, and their edge. The sheet is paper: white in both.
    pub around_sheets: Color32,
    pub sheet_edge: Color32,
    /// The edge of the dial under the pointer, and its dot.
    pub dial_edge_lit: Color32,
    pub dial_dot: Color32,
}

const fn grey(light: u8) -> Color32 {
    Color32::from_gray(light)
}

pub static LIGHT: Parts = Parts {
    ring: Color32::BLACK,
    ring_inside: Color32::TRANSPARENT,
    divider: grey(150),
    arrow: Color32::from_rgb(40, 120, 215),
    arrow_off: grey(165),
    move_off: grey(150),
    around_sheets: grey(150),
    sheet_edge: grey(90),
    dial_edge_lit: grey(60),
    dial_dot: Color32::from_rgb(44, 104, 190),
};

pub static DARK: Parts = Parts {
    ring: grey(230),
    ring_inside: Color32::BLACK,
    divider: grey(90),
    arrow: Color32::from_rgb(110, 175, 255),
    arrow_off: grey(120),
    move_off: grey(230),
    around_sheets: grey(24),
    sheet_edge: grey(90),
    dial_edge_lit: grey(200),
    dial_dot: Color32::from_rgb(100, 165, 245),
};

/// The set in use now.
pub fn of(ctx: &Context) -> &'static Parts {
    match ctx.theme() {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}
