//! The colours of the menus, the toolbars and their icons, the status bar, the rulers and the
//! frame of the plain windows. The words in them are [`Colours::words`](super::Colours::words).

use egui::Color32;

/// One set of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bars {
    /// A menu, the status bar and a plain window.
    pub face: Color32,
    /// A menu's edge, the lines in it and those between buttons.
    pub line: Color32,
    /// The edges of a toolbar.
    pub toolbar_edge: Color32,
    /// The words of a command that cannot be done.
    pub greyed: Color32,
    /// The menu row under the pointer, and the box a tick is in.
    pub picked: Color32,
    /// The box round the button under the pointer.
    pub ring: Color32,
    /// A button's face while it is held down or its menu is open.
    pub pressed: Color32,
    /// The box round the open menu's title.
    pub open_title: Color32,
    /// The arrow at a toolbar's end, and the one beside the zoom.
    pub toolbar_arrow: Color32,
    pub zoom_arrow: Color32,
    /// How far a selected object reaches, on the rulers.
    pub reach: Color32,
    /// A plain window's edge, its title bar, and the edge of the fields and buttons in it.
    pub window_edge: Color32,
    pub title_bar: Color32,
    pub field_edge: Color32,
    /// What a greyed icon is drawn in.
    pub greys: Greys,
}

/// How the colours of a greyed icon become greys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Greys {
    /// The grey for black.
    pub black: u8,
    /// How many percent of a colour's lightness is added to it.
    pub percent: u8,
}

impl Greys {
    /// The grey for this red, green and blue.
    pub fn of(self, [r, g, b]: [u8; 3]) -> u8 {
        let light = 0.3 * f32::from(r) + 0.59 * f32::from(g) + 0.11 * f32::from(b);
        (f32::from(self.black) + light * f32::from(self.percent) / 100.0) as u8
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const LIGHT: Bars = Bars {
    face: Color32::from_gray(245),
    line: Color32::from_gray(174),
    toolbar_edge: Color32::from_gray(189),
    greyed: Color32::from_gray(120),
    picked: rgb(48, 150, 250),
    ring: rgb(48, 150, 250),
    pressed: rgb(222, 238, 254),
    open_title: rgb(41, 121, 255),
    toolbar_arrow: Color32::from_gray(90),
    zoom_arrow: Color32::from_gray(100),
    reach: rgb(239, 213, 226),
    window_edge: Color32::from_gray(120),
    title_bar: Color32::from_gray(225),
    field_edge: Color32::from_gray(160),
    greys: Greys { black: 110, percent: 53 },
};

pub const DARK: Bars = Bars {
    face: Color32::from_gray(45),
    line: Color32::from_gray(90),
    toolbar_edge: Color32::from_gray(75),
    greyed: Color32::from_gray(155),
    picked: rgb(20, 66, 122),
    ring: rgb(48, 150, 250),
    pressed: rgb(36, 62, 92),
    open_title: rgb(90, 160, 255),
    toolbar_arrow: Color32::from_gray(190),
    zoom_arrow: Color32::from_gray(190),
    reach: rgb(110, 54, 82),
    window_edge: Color32::from_gray(120),
    title_bar: Color32::from_gray(62),
    field_edge: Color32::from_gray(120),
    greys: Greys { black: 60, percent: 40 },
};
