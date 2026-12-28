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
    pub inks: Inks,
}

/// What the icons are drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inks {
    pub white: Color32,
    /// Outlines and lines on the bar itself.
    pub outline: Color32,
    /// Lines on a white sheet.
    pub writing: Color32,
    pub grey: Color32,
    /// A sheet's edge and folded corner.
    pub fold: Color32,
    pub pale: Color32,
    pub blue: Color32,
    pub sky: Color32,
    pub green: Color32,
    pub red: Color32,
    pub orange: Color32,
    pub yellow: Color32,
    pub brown: Color32,
    pub skin: Color32,
    /// The grey that a greyed icon has for black, and how many percent of an ink's lightness is
    /// added to it.
    pub greyed_black: u8,
    pub greyed_percent: u8,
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
    inks: Inks {
        white: Color32::WHITE,
        outline: rgb(70, 78, 92),
        writing: rgb(70, 78, 92),
        grey: rgb(150, 156, 166),
        fold: rgb(104, 128, 170),
        pale: rgb(222, 228, 238),
        blue: rgb(44, 104, 190),
        sky: rgb(150, 196, 240),
        green: rgb(52, 160, 60),
        red: rgb(212, 52, 40),
        orange: rgb(236, 132, 40),
        yellow: rgb(250, 208, 70),
        brown: rgb(150, 100, 60),
        skin: rgb(244, 200, 160),
        greyed_black: 110,
        greyed_percent: 53,
    },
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
    inks: Inks {
        white: rgb(240, 242, 246),
        outline: rgb(186, 196, 212),
        pale: rgb(66, 74, 88),
        blue: rgb(84, 144, 230),
        red: rgb(240, 102, 88),
        brown: rgb(170, 116, 72),
        greyed_black: 60,
        greyed_percent: 40,
        ..LIGHT.inks
    },
};
