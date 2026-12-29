//! The colours of the first screens: the Welcome screen, the lilac windows (Create a New Scrapbook,
//! Select A Scrapbook) with their thumbnails, and the small boxes, such as Save Scrapbook As.
//! Pictures in the thumbnails, and the sheet that stands for one, are the same in both looks.

use egui::{Color32, Context, Theme};

/// One set of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstScreens {
    /// A window's title bar, its words, and the window's edge.
    pub title_bar: Color32,
    pub title: Color32,
    pub window_edge: Color32,
    /// The close button under the pointer.
    pub close_lit: Color32,

    /// A small box, and the edge of the fields and buttons in all these windows.
    pub face: Color32,
    pub field_edge: Color32,
    /// Words in a small box and on a panel.
    pub words: Color32,
    /// The round sign beside a message: a question or information, and a warning.
    pub sign: Color32,
    pub warning: Color32,
    /// The mark on it.
    pub mark: Color32,

    /// The lilac at the top and bottom, and in the middle.
    pub lilac: Color32,
    pub lilac_middle: Color32,
    /// The panel on it with its caption, and the line round them.
    pub panel: Color32,
    pub panel_edge: Color32,
    /// The caption's and the slanted buttons' words.
    pub lilac_words: Color32,
    /// A slanted button, under the pointer too, and its edge.
    pub button: Color32,
    pub button_lit: Color32,
    pub button_edge: Color32,

    /// The Welcome screen's sheet, its edge, and its photo corners.
    pub sheet: Color32,
    pub sheet_edge: Color32,
    pub corners: Color32,
    /// The two notes, their words, and the edge of the one that has the keyboard.
    pub create_note: Color32,
    pub open_note: Color32,
    pub note_words: Color32,
    pub note_focus: Color32,

    /// The thin frame round a thumbnail, and the line round the one that has the keyboard.
    pub thumbnail_edge: Color32,
    pub thumbnail_focus: Color32,
    /// Over the picture of the picked thumbnail.
    pub picked_tint: Color32,
    /// Behind the name of the picked thumbnail, and the name on it.
    pub picked: Color32,
    pub picked_words: Color32,
}

const fn grey(light: u8) -> Color32 {
    Color32::from_gray(light)
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// It lies on a picture, which is the same in both looks.
const PICKED_TINT: Color32 = Color32::from_rgba_unmultiplied_const(48, 150, 250, 130);

pub static LIGHT: FirstScreens = FirstScreens {
    title_bar: grey(225),
    title: Color32::BLACK,
    window_edge: grey(120),
    close_lit: grey(195),
    face: grey(245),
    field_edge: grey(160),
    words: Color32::BLACK,
    sign: rgb(52, 101, 164),
    warning: rgb(214, 110, 20),
    mark: Color32::WHITE,
    lilac: rgb(235, 215, 247),
    lilac_middle: rgb(186, 157, 214),
    panel: Color32::WHITE,
    panel_edge: Color32::BLACK,
    lilac_words: rgb(134, 66, 184),
    button: rgb(248, 243, 252),
    button_lit: rgb(230, 212, 244),
    button_edge: rgb(158, 96, 206),
    sheet: Color32::WHITE,
    sheet_edge: rgb(90, 50, 150),
    corners: grey(25),
    create_note: rgb(246, 176, 66),
    open_note: rgb(255, 225, 77),
    note_words: Color32::BLACK,
    note_focus: rgb(134, 66, 184),
    thumbnail_edge: grey(225),
    thumbnail_focus: Color32::BLACK,
    picked_tint: PICKED_TINT,
    picked: rgb(48, 150, 250),
    picked_words: Color32::WHITE,
};

pub static DARK: FirstScreens = FirstScreens {
    title_bar: grey(62),
    title: grey(230),
    window_edge: grey(120),
    close_lit: grey(96),
    face: grey(45),
    field_edge: grey(120),
    words: grey(230),
    sign: rgb(52, 101, 164),
    warning: rgb(176, 84, 10),
    mark: Color32::WHITE,
    lilac: rgb(70, 54, 84),
    lilac_middle: rgb(48, 34, 62),
    panel: grey(32),
    panel_edge: grey(130),
    lilac_words: rgb(210, 170, 240),
    button: rgb(54, 42, 64),
    button_lit: rgb(80, 60, 98),
    button_edge: rgb(158, 96, 206),
    sheet: grey(32),
    sheet_edge: rgb(150, 110, 200),
    corners: grey(120),
    create_note: rgb(214, 146, 48),
    open_note: rgb(222, 192, 62),
    note_words: Color32::BLACK,
    note_focus: rgb(210, 170, 240),
    thumbnail_edge: grey(70),
    thumbnail_focus: grey(230),
    picked_tint: PICKED_TINT,
    picked: rgb(20, 66, 122),
    picked_words: Color32::WHITE,
};

/// The set in use now.
pub fn of(ctx: &Context) -> &'static FirstScreens {
    match ctx.theme() {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}
