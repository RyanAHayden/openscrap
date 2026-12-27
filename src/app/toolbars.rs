//! The Standard, Common and Align toolbars under the menu bar: rows of icon buttons that run
//! commands of the table, with the original's order, groups and tooltips. View > Toolbars and a
//! right-click on the toolbars show or hide each one.

use egui::containers::Tooltip;
use egui::{
    Color32, CornerRadius, Id, Key, Modifiers, Popup, PopupCloseBehavior, Pos2, Rect, Response,
    Role, Sense, Shadow, Stroke, StrokeKind, Style, Ui, WidgetInfo, pos2, vec2,
};

use super::commands::{Command, Entry};
use super::{App, align, edit, effects, file, help, icons, menus, object, page, status_bar, view};

/// Which toolbars are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Toolbars {
    pub standard: bool,
    pub common: bool,
    pub align: bool,
}

impl Default for Toolbars {
    /// As in the original: Standard and Common shown, Align not.
    fn default() -> Toolbars {
        Toolbars { standard: true, common: true, align: false }
    }
}

/// One thing on a toolbar.
#[derive(Debug, Clone, Copy)]
pub enum Tool {
    /// A button that runs a command, with its tooltip.
    Button(&'static Command, &'static str),
    /// A button that opens a menu, with its tooltip. The command is its icon and its shortcut.
    Menu(&'static Command, &'static str, &'static [Entry]),
    /// A line between groups of buttons.
    Line,
}

/// The Publish button: it opens the list of File > Publish To, and so does its key.
pub static PUBLISH: Command = Command::new("Publish", "Publish your scrapbook")
    .key(Modifiers::NONE, Key::F7)
    .icon(icons::print);
pub static CUSTOMIZE: Command =
    Command::new("Customize...", "Customize the toolbars, menus and shortcuts");

/// The Standard toolbar, left to right.
pub static STANDARD: &[Tool] = &[
    Tool::Button(&file::NEW, "New"),
    Tool::Button(&file::OPEN, "Open"),
    Tool::Button(&file::SAVE, "Save"),
    Tool::Line,
    Tool::Menu(&PUBLISH, "Publish", file::PUBLISH_TO),
    Tool::Line,
    Tool::Button(&edit::UNDO, "Undo"),
    Tool::Button(&edit::REDO, "Redo"),
    Tool::Line,
    Tool::Button(&edit::BRING_TO_FRONT, "Bring To Front"),
    Tool::Button(&edit::BRING_FORWARD, "Bring Forward"),
    Tool::Button(&edit::SEND_BACKWARD, "Send Backward"),
    Tool::Button(&edit::SEND_TO_BACK, "Send To Back"),
];

/// The Common toolbar, left to right.
pub static COMMON: &[Tool] = &[
    Tool::Button(&object::PHOTO, "Add a Photo to the page"),
    Tool::Button(&object::EMBELLISHMENT, "Add an Embellishment to the page"),
    Tool::Button(&object::PAPER_SCRAP, "Add a Paper Scrap to the page"),
    Tool::Line,
    Tool::Button(&object::CAPTION, "Add a Caption to the page"),
    Tool::Button(&object::RIBBON_TEXT, "Add Ribbon Text to the page"),
    Tool::Button(&object::JOURNAL_TEXT, "Add Journal Text to the page"),
    Tool::Line,
    Tool::Button(&object::PROPERTIES, "View the selected object's properties"),
    Tool::Button(&effects::ERASER, "Erase portions of the selected object's image"),
    Tool::Line,
    Tool::Button(&page::ADD, "Add Page"),
    Tool::Button(&page::REMOVE, "Remove Page"),
    Tool::Button(&page::SETTINGS, "Page Settings"),
    Tool::Line,
    Tool::Button(&help::HELP, "Help"),
];

/// The Align toolbar, left to right.
pub static ALIGN: &[Tool] = &[
    Tool::Button(&align::LEFT, "Align Left"),
    Tool::Button(&align::CENTER_HORIZONTAL, "Align Center Horizontal"),
    Tool::Button(&align::RIGHT, "Align Right"),
    Tool::Line,
    Tool::Button(&align::TOP, "Align Top"),
    Tool::Button(&align::CENTER_VERTICAL, "Align Center Vertical"),
    Tool::Button(&align::BOTTOM, "Align Bottom"),
    Tool::Line,
    Tool::Button(&align::DISTRIBUTE_VERTICAL, "Distribute Vertical"),
    Tool::Button(&align::DISTRIBUTE_HORIZONTAL, "Distribute Horizontal"),
    Tool::Line,
    Tool::Button(&align::SAME_WIDTH, "Make Same Width"),
    Tool::Button(&align::SAME_HEIGHT, "Make Same Height"),
    Tool::Button(&align::SAME_SIZE, "Make Same Size"),
    Tool::Line,
    Tool::Button(&align::TO_PAGE, "To Page"),
];

/// The menu a right-click on the toolbars opens.
pub static RIGHT_CLICK: &[Entry] = &[
    Entry::Command(&view::STANDARD_TOOLBAR),
    Entry::Command(&view::COMMON_TOOLBAR),
    Entry::Command(&view::ALIGN_TOOLBAR),
    Entry::Line,
    Entry::Command(&CUSTOMIZE),
];

// Sizes and colours, measured on the original's window.

/// A row of toolbars, the line under it included.
const ROW: f32 = 34.0;
/// A button's side, and its icon's.
const BUTTON: f32 = 30.0;
const ICON: f32 = 24.0;
/// The room a line between buttons takes, and where in it the line is.
const GROUP_GAP: f32 = 6.0;
const LINE_AT: f32 = 2.5;
/// From a toolbar's left edge to the line it starts with, and to its first button.
const START_LINE: f32 = 4.5;
const START: f32 = 10.0;
/// From the last button to the toolbar's right edge.
const END: f32 = 5.0;
const LINE: Color32 = Color32::from_gray(174);
const EDGE: Color32 = Color32::from_gray(189);
/// The box round the button under the pointer, and its face while it is held down.
const PICKED: Color32 = Color32::from_rgb(48, 150, 250);
const PRESSED: Color32 = Color32::from_rgb(222, 238, 254);

/// Show the toolbars that are on. Returns the command picked from them, if any.
pub(super) fn show(app: &App, ui: &mut Ui) -> Option<&'static Command> {
    let mut picked = None;
    if !app.toolbars.standard {
        // The Publish button is hidden, its key is not: its list opens where the toolbars start.
        let corner = Rect::from_min_size(ui.cursor().min, vec2(0.0, 0.0));
        let start = ui.interact(corner, Id::unique("hidden toolbar menu"), Sense::hover());
        tool_menu(app, ui, &start, &PUBLISH, "Publish", file::PUBLISH_TO, &mut picked);
    }
    let bars = places(&app.toolbars, ui.available_width());
    let Some((_, last)) = bars.last() else { return picked };
    let rows = last.y / ROW + 1.0;
    let size = vec2(ui.available_width(), rows * ROW);
    let (all, mut area) = ui.allocate_exact_size(size, Sense::click());
    for row in 1..=rows as usize {
        let y = all.top() + row as f32 * ROW - 0.5;
        ui.painter().hline(all.x_range(), y, Stroke::new(1.0, EDGE));
    }

    for (tools, at) in bars {
        let corner = all.min + at.to_vec2();
        let inside = (corner.y + 2.0)..=(corner.y + ROW - 2.0);
        ui.painter().vline(corner.x + START_LINE, inside, Stroke::new(1.0, LINE));
        let mut x = corner.x + START;
        for tool in tools {
            let place = Rect::from_min_size(pos2(x, corner.y + 1.5), vec2(BUTTON, BUTTON));
            match *tool {
                Tool::Line => {
                    let long = (place.top() + 2.0)..=(place.bottom() - 2.0);
                    ui.painter().vline(x + LINE_AT, long, Stroke::new(1.0, LINE));
                    x += GROUP_GAP;
                    continue;
                }
                Tool::Button(command, tip) => {
                    let response = button(ui, place, command, tip, command.enabled(app), false);
                    if let Some(on) = command.ticked {
                        stay_boxed(ui, &response, on(app));
                    }
                    if response.clicked() {
                        picked = Some(command);
                    }
                    area |= response;
                }
                Tool::Menu(command, tip, entries) => {
                    let open = Popup::is_id_open(ui.ctx(), menu_id(tip));
                    let response = button(ui, place, command, tip, true, open);
                    tool_menu(app, ui, &response, command, tip, entries, &mut picked);
                    area |= response;
                }
            }
            x += BUTTON;
        }
        let edge = corner.x + width(tools) - 0.5;
        ui.painter().vline(edge, corner.y..=corner.y + ROW, Stroke::new(1.0, EDGE));
    }

    Popup::context_menu(&area)
        .style(menus::menu_look as fn(&mut Style))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| menus::rows(RIGHT_CLICK, app, ui, &mut picked));
    picked
}

/// The menu under a [`Tool::Menu`], opened and closed by a click on it and by its command's key.
fn tool_menu(
    app: &App,
    ui: &Ui,
    under: &Response,
    command: &Command,
    tip: &str,
    entries: &[Entry],
    picked: &mut Option<&'static Command>,
) {
    if !ui.ctx().text_edit_focused() && command.pressed(ui.ctx()) {
        Popup::toggle_id(ui.ctx(), menu_id(tip));
    }
    Popup::menu(under)
        .id(menu_id(tip))
        .style(menus::menu_look as fn(&mut Style))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| menus::rows(entries, app, ui, picked));
}

/// The menu a button opens is known by the button's tooltip.
fn menu_id(tip: &str) -> Id {
    Id::unique(("toolbar menu", tip))
}

/// A toolbar's width.
fn width(tools: &[Tool]) -> f32 {
    let inside: f32 =
        tools.iter().map(|t| if matches!(t, Tool::Line) { GROUP_GAP } else { BUTTON }).sum();
    START + inside + END
}

/// The toolbars that are on and where each starts: Common beside Standard when the window is
/// wide enough for both, else under it, and Align on a row of its own under them.
fn places(on: &Toolbars, room: f32) -> Vec<(&'static [Tool], Pos2)> {
    let mut placed: Vec<(&'static [Tool], Pos2)> = Vec::new();
    for (shown, tools, beside) in
        [(on.standard, STANDARD, true), (on.common, COMMON, true), (on.align, ALIGN, false)]
    {
        if !shown {
            continue;
        }
        let at = match placed.last() {
            None => Pos2::ZERO,
            Some((last, at)) => {
                let next = at.x + width(last);
                if beside && next + width(tools) <= room {
                    pos2(next, at.y)
                } else {
                    pos2(0.0, at.y + ROW)
                }
            }
        };
        placed.push((tools, at));
    }
    placed
}

/// One button: its icon, a blue box round it under the pointer, its tooltip and its help in the
/// status bar, greyed or not.
fn button(
    ui: &Ui,
    place: Rect,
    command: &'static Command,
    tip: &'static str,
    enabled: bool,
    open: bool,
) -> Response {
    // A greyed button takes no click, but still shows its tooltip.
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let response = ui.interact(place, Id::unique(("toolbar button", tip)), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, tip));
    status_bar::explain(&response, command);
    if enabled && (open || response.hovered() || response.has_focus()) {
        let face =
            if open || response.is_pointer_button_down_on() { PRESSED } else { Color32::WHITE };
        let edge = Stroke::new(1.0, PICKED);
        ui.painter().rect(place, CornerRadius::same(2), face, edge, StrokeKind::Inside);
    }
    if let Some(icon) = command.icon {
        // On whole points, so the drawing's lines stay sharp.
        let corner = (place.center() - vec2(ICON, ICON) / 2.0).round();
        let at = Rect::from_min_size(corner, vec2(ICON, ICON));
        icons::draw(ui.painter(), at, icon, enabled);
    }
    if !open {
        let mut tooltip = Tooltip::for_enabled(&response);
        tooltip.popup = tooltip.popup.style(tip_look as fn(&mut Style));
        tooltip.show(|ui| ui.label(egui::RichText::new(tip).font(menus::FONT)));
    }
    response
}

/// Say whether a button that turns something on or off is on, and keep the blue box round it while
/// it is.
fn stay_boxed(ui: &Ui, button: &Response, on: bool) {
    ui.ctx().accesskit_node_builder(button.id, |node| node.set_toggled(on.into()));
    if on {
        let edge = Stroke::new(1.0, PICKED);
        ui.painter().rect_stroke(button.rect, CornerRadius::same(2), edge, StrokeKind::Inside);
    }
}

/// A tooltip's look: a small white box with a thin grey edge.
fn tip_look(style: &mut Style) {
    style.spacing.menu_margin = egui::Margin::symmetric(3, 2);
    style.visuals.menu_corner_radius = CornerRadius::ZERO;
    style.visuals.popup_shadow = Shadow::NONE;
    style.visuals.window_fill = Color32::WHITE;
    style.visuals.window_stroke = Stroke::new(1.0, LINE);
    style.visuals.override_text_color = Some(Color32::BLACK);
}
