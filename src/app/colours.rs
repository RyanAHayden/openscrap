//! The interface's colours, a light set and a dark one, and View > Dark Mode, an extra that picks
//! between them. Only what is round the page has its colours from here: the page itself, saved
//! files, exports and prints have their own and never change with it.
//!
//! What was decided is in `research/ui-colours.md`, "Dark mode".

pub mod first_screens;
pub mod page_editor;
pub mod parts;
pub mod text;

use egui::{Color32, Context, Stroke, Theme, Ui, Visuals};

use super::{App, preferences};
use crate::features::Extra;

pub mod bars;

use bars::Bars;

/// One set of colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colours {
    /// The window's background, behind everything.
    pub window: Color32,
    /// Words on it.
    pub words: Color32,
    /// The menus, toolbars, status bar, rulers and window frames.
    pub bars: Bars,
}

/// The original's look, the one there is unless Dark Mode is ticked.
pub static LIGHT: Colours =
    Colours { window: Color32::WHITE, words: Color32::BLACK, bars: bars::LIGHT };

pub static DARK: Colours =
    Colours { window: Color32::from_gray(32), words: Color32::from_gray(230), bars: bars::DARK };

/// The set in use now.
pub fn of(ctx: &Context) -> &'static Colours {
    match ctx.theme() {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}

/// The set that goes with this look of egui's, where there is no more than a style.
pub(super) fn of_look(visuals: &Visuals) -> &'static Colours {
    if visuals.dark_mode { &DARK } else { &LIGHT }
}

/// Whether the app is to be drawn dark: Dark Mode is ticked, and its extra is on.
pub(super) fn is_dark(app: &App) -> bool {
    can_use(app) && app.preferences().dark_mode
}

pub(super) fn can_use(app: &App) -> bool {
    app.editor.extras.is_on(Extra::DarkMode)
}

/// View > Dark Mode.
pub(super) fn switch(app: &mut App) {
    let dark = !app.preferences().dark_mode;
    if let Err(why) = preferences::set_dark_mode(app, dark) {
        app.save.notice(&preferences::not_kept(&why), None);
    }
}

/// Draw this frame, and egui's own parts in it, with the set that is to be used.
pub(super) fn use_in(ui: &mut Ui, dark: bool) {
    let theme = if dark { Theme::Dark } else { Theme::Light };
    let ctx = ui.ctx().clone();
    // egui may be on its dark look from the start, without these colours in it.
    let coloured = !dark || ctx.global_style().visuals.panel_fill == DARK.window;
    if ctx.options(|options| options.theme_preference) == theme.into() && coloured {
        return;
    }
    if dark {
        ctx.style_mut_of(Theme::Dark, |style| darken(&mut style.visuals));
    }
    ctx.set_theme(theme);
    // This one was made before, with the other look.
    ui.set_style(ctx.global_style());
}

/// Put egui's own dark look on this window's background and with words that are easier to read.
fn darken(visuals: &mut Visuals) {
    visuals.panel_fill = DARK.window;
    visuals.window_fill = DARK.window;
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = DARK.window;
    widgets.noninteractive.weak_bg_fill = DARK.window;
    for look in [&mut widgets.noninteractive, &mut widgets.inactive, &mut widgets.active] {
        look.fg_stroke = Stroke::new(look.fg_stroke.width, DARK.words);
    }
}

pub mod windows;
