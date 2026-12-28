//! The View menu: its commands and what they do.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::menus::layout;
use super::{App, colours, customize, icons, toolbars};
use crate::editor::Editor;
use crate::features::Extra;

pub static ZOOM_IN: Command = Command::new("Zoom In", "Zoom to the next higher magnification")
    .on_editor(Editor::zoom_in, any_time);
pub static ZOOM_OUT: Command = Command::new("Zoom Out", "Zoom out to the next lower magnification")
    .on_editor(Editor::zoom_out, any_time);

pub static FIT_ALL: Command = Command::new("Fit All", "Show the whole page at once")
    .key(Modifiers::COMMAND, Key::Num0)
    .on_editor(Editor::fit_all, any_time)
    .ticked(|app| app.editor.fits_all());
pub static ZOOM_10: Command = Command::new("10%", "Set the magnification to 10%")
    .on_editor(|editor| editor.zoom_to(10.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(10.0));
pub static ZOOM_20: Command = Command::new("20%", "Set the magnification to 20%")
    .on_editor(|editor| editor.zoom_to(20.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(20.0));
pub static ZOOM_25: Command = Command::new("25%", "Set the magnification to 25%")
    .on_editor(|editor| editor.zoom_to(25.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(25.0));
pub static ZOOM_50: Command = Command::new("50%", "Set the magnification to 50%")
    .on_editor(|editor| editor.zoom_to(50.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(50.0));
pub static ZOOM_75: Command = Command::new("75%", "Set the magnification to 75%")
    .on_editor(|editor| editor.zoom_to(75.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(75.0));
pub static ZOOM_100: Command = Command::new("100%", "Set the magnification to 100%")
    .on_editor(|editor| editor.zoom_to(100.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(100.0));
pub static ZOOM_150: Command = Command::new("150%", "Set the magnification to 150%")
    .on_editor(|editor| editor.zoom_to(150.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(150.0));
pub static ZOOM_200: Command = Command::new("200%", "Set the magnification to 200%")
    .on_editor(|editor| editor.zoom_to(200.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(200.0));
pub static ZOOM_300: Command = Command::new("300%", "Set the magnification to 300%")
    .on_editor(|editor| editor.zoom_to(300.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(300.0));
pub static ZOOM_400: Command = Command::new("400%", "Set the magnification to 400%")
    .on_editor(|editor| editor.zoom_to(400.0), any_time)
    .ticked(|app| app.editor.is_zoomed_to(400.0));

pub static STANDARD_TOOLBAR: Command =
    Command::new("Standard", "Show or hide the Standard toolbar")
        .on_app(|app| app.toolbars.standard ^= true, always)
        .ticked(|app| app.toolbars.standard);
pub static COMMON_TOOLBAR: Command = Command::new("Common", "Show or hide the Common toolbar")
    .on_app(|app| app.toolbars.common ^= true, always)
    .ticked(|app| app.toolbars.common);
pub static ALIGN_TOOLBAR: Command = Command::new("Align", "Show or hide the Align toolbar")
    .on_app(|app| app.toolbars.align ^= true, always)
    .ticked(|app| app.toolbars.align);

pub static STATUS_BAR: Command = Command::new("Status Bar", "Show or hide the status bar")
    .on_app(|app| app.status_bar = !app.status_bar, |_| true)
    .ticked(|app| app.status_bar);
pub static RULER: Command = Command::new("Ruler", "Show or hide the ruler bars")
    .on_app(|app| app.rulers = !app.rulers, |_| true)
    .ticked(|app| app.rulers);
pub static DARK_MODE: Command =
    Command::new("Dark Mode", "Show the windows and menus in dark or light colours")
        .extra(Extra::DarkMode)
        .on_app(colours::switch, colours::can_use)
        .ticked(colours::is_dark);
pub static RESET_MENU: Command = Command::new("Reset Menu", "Put the menu bar back as it was")
    .key(Modifiers::COMMAND.plus(Modifiers::ALT), Key::R)
    .on_app(
        |app| customize::ask_about_menus(app, customize::MenuAsk::Reset),
        |app| app.customize.menus != *layout::first(),
    );
// Both page commands are lit on every page of a project with more than one, the first and last
// too, as in the original.
pub static PREVIOUS_PAGE: Command = Command::new("Previous Page", "View the previous page")
    .key(Modifiers::NONE, Key::PageUp)
    .icon(icons::previous_page)
    .on_editor(previous_page, several_pages);
pub static NEXT_PAGE: Command = Command::new("Next Page", "View the next page")
    .key(Modifiers::NONE, Key::PageDown)
    .icon(icons::next_page)
    .on_editor(next_page, several_pages);

/// View > Zoom Level, also the status bar's zoom list.
pub static ZOOM_LEVEL: &[Entry] = &[
    Entry::Command(&FIT_ALL),
    Entry::Command(&ZOOM_10),
    Entry::Command(&ZOOM_20),
    Entry::Command(&ZOOM_25),
    Entry::Command(&ZOOM_50),
    Entry::Command(&ZOOM_75),
    Entry::Command(&ZOOM_100),
    Entry::Command(&ZOOM_150),
    Entry::Command(&ZOOM_200),
    Entry::Command(&ZOOM_300),
    Entry::Command(&ZOOM_400),
];

/// View > Toolbars.
pub static TOOLBARS: &[Entry] = &[
    Entry::Command(&STANDARD_TOOLBAR),
    Entry::Command(&COMMON_TOOLBAR),
    Entry::Command(&ALIGN_TOOLBAR),
    Entry::OwnToolbars(&toolbars::bars::OWN_ROWS),
];

/// The View menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&ZOOM_IN),
    Entry::Command(&ZOOM_OUT),
    Entry::Menu("Zoom Level", ZOOM_LEVEL),
    Entry::Line,
    Entry::Menu("Toolbars", TOOLBARS),
    Entry::Command(&STATUS_BAR),
    Entry::Command(&RULER),
    Entry::Command(&DARK_MODE),
    Entry::Command(&RESET_MENU),
    Entry::Line,
    Entry::Command(&PREVIOUS_PAGE),
    Entry::Command(&NEXT_PAGE),
];

fn always(_: &App) -> bool {
    true
}

fn any_time(_: &Editor) -> bool {
    true
}

fn several_pages(editor: &Editor) -> bool {
    editor.page_count() > 1
}

fn previous_page(editor: &mut Editor) {
    editor.previous_page();
}

fn next_page(editor: &mut Editor) {
    editor.next_page();
}
