//! The colours of what is there to be read: openscrap Help, the About box, and the marks under
//! wrong words. The rest is in [`Colours`](super::Colours).

use egui::{Color32, Context, Theme};

/// One set of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text {
    /// openscrap's name in the About box.
    pub name: Color32,
    /// What is read: headings and lines of text.
    pub ink: Color32,
    /// Under the name in the About box.
    pub soft: Color32,
    /// What is said beside it: shortcuts and notes.
    pub quiet: Color32,
    /// The edge of the About box.
    pub box_edge: Color32,
    /// The wave under a wrong word.
    pub wrong_word: Color32,
}

pub static LIGHT: Text = Text {
    name: Color32::from_gray(20),
    ink: Color32::from_gray(30),
    soft: Color32::from_gray(60),
    quiet: Color32::from_gray(95),
    box_edge: Color32::from_gray(120),
    wrong_word: Color32::from_rgb(214, 30, 30),
};

pub static DARK: Text = Text {
    name: Color32::from_gray(245),
    ink: Color32::from_gray(230),
    soft: Color32::from_gray(205),
    quiet: Color32::from_gray(170),
    box_edge: Color32::from_gray(120),
    wrong_word: Color32::from_rgb(255, 105, 105),
};

/// The set in use now.
pub fn of(ctx: &Context) -> &'static Text {
    match ctx.theme() {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}
