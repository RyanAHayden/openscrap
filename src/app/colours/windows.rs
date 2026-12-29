//! The colours of what is in the windows: lists, fields, tabs and small pictures. Colour swatches,
//! pictures and previews of the page have their own, and are the same in both looks. So are the
//! checkers behind a preview, which show how much of it is see-through.

use egui::{Color32, Context, Theme};

/// One set of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Windows {
    /// Words in lists and fields, and the line round what has the keyboard.
    pub words: Color32,
    /// Words that say what to do, in an empty field.
    pub hint: Color32,
    /// The name of a place that is not there.
    pub missing: Color32,
    /// The window itself, behind a title that lies on a line.
    pub face: Color32,
    /// A list or a field, one that cannot be used now, and the edge of both.
    pub field: Color32,
    pub field_off: Color32,
    pub edge: Color32,
    /// The edge of a field under the pointer, and the arrow in it.
    pub edge_lit: Color32,
    pub arrow: Color32,
    /// The edge of a preview.
    pub preview_edge: Color32,
    /// The row that is picked, and its words.
    pub picked: Color32,
    pub picked_words: Color32,
    /// The edge of what can be dragged or is listening for keys.
    pub active_edge: Color32,
    /// A row under the pointer, and the name of a set that is picked.
    pub hovered: Color32,
    /// The tab or place that is shown, a tab that is not, and a place under the pointer.
    pub front: Color32,
    pub back: Color32,
    pub place_hovered: Color32,
    /// The thin frame round a small picture.
    pub picture_edge: Color32,
    /// The lines in the corner that is dragged, and the same under the pointer.
    pub grip: Color32,
    pub grip_lit: Color32,
    /// The bar with a page's title goes from the first to the second. The title is on it.
    pub title_bar: [Color32; 2],
    pub title: Color32,
}

const fn grey(light: u8) -> Color32 {
    Color32::from_gray(light)
}

pub static LIGHT: Windows = Windows {
    words: Color32::BLACK,
    hint: grey(110),
    missing: grey(130),
    face: grey(245),
    field: Color32::WHITE,
    field_off: grey(235),
    edge: grey(160),
    edge_lit: grey(90),
    arrow: grey(60),
    preview_edge: grey(120),
    picked: Color32::from_rgb(48, 150, 250),
    picked_words: Color32::WHITE,
    active_edge: Color32::from_rgb(48, 150, 250),
    hovered: grey(225),
    front: Color32::WHITE,
    back: grey(232),
    place_hovered: grey(235),
    picture_edge: grey(235),
    grip: grey(140),
    grip_lit: grey(60),
    title_bar: [Color32::BLACK, grey(160)],
    title: Color32::WHITE,
};

pub static DARK: Windows = Windows {
    words: grey(230),
    hint: grey(165),
    missing: grey(155),
    face: grey(45),
    field: grey(28),
    field_off: grey(38),
    edge: grey(120),
    edge_lit: grey(180),
    arrow: grey(200),
    preview_edge: grey(120),
    picked: Color32::from_rgb(20, 66, 122),
    picked_words: Color32::WHITE,
    active_edge: Color32::from_rgb(48, 150, 250),
    hovered: grey(62),
    front: grey(72),
    back: grey(36),
    place_hovered: grey(58),
    picture_edge: grey(62),
    grip: grey(140),
    grip_lit: grey(220),
    title_bar: [grey(12), grey(90)],
    title: Color32::WHITE,
};

/// The set in use now.
pub fn of(ctx: &Context) -> &'static Windows {
    match ctx.theme() {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}
