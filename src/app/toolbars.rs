//! The Standard, Common and Align toolbars under the menu bar: rows of icon buttons that run
//! commands of the table, with the original's order, groups and tooltips. View > Toolbars and a
//! right-click on the toolbars show or hide each one. Add or Remove Buttons, at the end of each,
//! and the Customize window change what is on them ([`bars`]).

use egui::containers::Tooltip;
use egui::containers::menu::{MenuConfig, SubMenu};
use egui::{
    Color32, CornerRadius, CursorIcon, Id, Key, LayerId, Modifiers, Order, Popup,
    PopupCloseBehavior, Pos2, Rect, Response, Role, Sense, Shadow, Stroke, StrokeKind, Style, Ui,
    WidgetInfo, pos2, vec2,
};

use super::colours;
use super::commands::{Command, Entry};
use super::customize::{self, Dragged};
use super::extra_mark::{self, BADGE_ROOM};
use super::menus::layout::menu_of;
use super::{App, align, edit, effects, file, help, icons, menus, object, page, status_bar, view};

pub mod bars;

pub use bars::Toolbars;
use bars::{BUILT_IN, OWN_ROWS};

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
    Command::new("Customize...", "Customize the toolbars, menus and shortcuts")
        .on_app(customize::open, |_| true);

const fn publish_button() -> Tool {
    Tool::Menu(&PUBLISH, "Publish", file::PUBLISH_TO)
}

const fn menu(name: &'static str) -> Command {
    Command::new(name, "Open this menu")
}

static FILE_MENU: Command = menu("File");
static PUBLISH_MENU: Command = menu("Publish To");
static EDIT_MENU: Command = menu("Edit");
static SELECT_MENU: Command = menu("Select");
static ARRANGE_MENU: Command = menu("Arrange");
static ALIGN_MENU: Command = menu("Align");
static PAGE_MENU: Command = menu("Page");
static OBJECT_MENU: Command = menu("Object");
static EFFECTS_MENU: Command = menu("Effects");
static VIEW_MENU: Command = menu("View");
static ZOOM_MENU: Command = menu("Zoom Level");
static TOOLBARS_MENU: Command = menu("Toolbars");
static HELP_MENU: Command = menu("Help");

/// The menus as buttons, which the Customize window can put on a toolbar.
pub static MENU_BUTTONS: &[Tool] = &[
    Tool::Menu(&FILE_MENU, "File", file::MENU),
    Tool::Menu(&PUBLISH_MENU, "Publish To", file::PUBLISH_TO),
    Tool::Menu(&EDIT_MENU, "Edit", edit::MENU),
    Tool::Menu(&SELECT_MENU, "Select", edit::SELECT),
    Tool::Menu(&ARRANGE_MENU, "Arrange", edit::ARRANGE),
    Tool::Menu(&ALIGN_MENU, "Align", align::MENU),
    Tool::Menu(&PAGE_MENU, "Page", page::MENU),
    Tool::Menu(&OBJECT_MENU, "Object", object::MENU),
    Tool::Menu(&EFFECTS_MENU, "Effects", effects::MENU),
    Tool::Menu(&VIEW_MENU, "View", view::MENU),
    Tool::Menu(&ZOOM_MENU, "Zoom Level", view::ZOOM_LEVEL),
    Tool::Menu(&TOOLBARS_MENU, "Toolbars", view::TOOLBARS),
    Tool::Menu(&HELP_MENU, "Help", help::MENU),
];

/// The Standard toolbar, left to right.
pub static STANDARD: &[Tool] = &[
    Tool::Button(&file::NEW, "New"),
    Tool::Button(&file::OPEN, "Open"),
    Tool::Button(&file::SAVE, "Save"),
    Tool::Line,
    publish_button(),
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
    Entry::OwnToolbars(&OWN_ROWS),
    Entry::Line,
    Entry::Command(&CUSTOMIZE),
];

// Sizes and colours, measured on the original's window.

/// The sizes that Large icons changes.
#[derive(Debug, Clone, Copy)]
struct Sizes {
    /// A row of toolbars, the line under it included.
    row: f32,
    /// A button's side, and its icon's.
    button: f32,
    icon: f32,
}

const SMALL: Sizes = Sizes { row: 34.0, button: 30.0, icon: 24.0 };
const LARGE: Sizes = Sizes { row: 44.0, button: 40.0, icon: 32.0 };

impl Sizes {
    fn of(app: &App) -> Sizes {
        if app.toolbars.large_icons { LARGE } else { SMALL }
    }
}

/// The room a line between buttons takes, and where in it the line is.
const GROUP_GAP: f32 = 6.0;
const LINE_AT: f32 = 2.5;
/// From a toolbar's left edge to the line it starts with, and to its first button.
const START_LINE: f32 = 4.5;
const START: f32 = 10.0;
/// From the last button to the toolbar's right edge: Add or Remove Buttons is there.
const END: f32 = 13.0;
/// The room left and right of a button's name, when it has no icon.
const NAME_GAP: f32 = 7.0;

/// The tooltip of the arrow at a toolbar's end.
const ADD_OR_REMOVE: &str = "Add or Remove Buttons";

/// A toolbar as it is drawn: its buttons that are shown.
struct Drawn {
    /// Its place in [`Toolbars::bars`].
    bar: usize,
    /// Its buttons and lines, and how far from its left edge each starts.
    tools: Vec<(Tool, f32)>,
    /// The buttons there is no room for.
    left_out: Vec<Tool>,
    width: f32,
    /// Its top-left corner, from the top-left of all toolbars.
    at: Pos2,
}

/// What a click or a drop on the toolbars changes.
enum Change {
    Show(usize, Tool, bool),
    Reset(usize),
    Drag(Dragged),
    Drop(Option<(usize, usize)>),
}

/// Show the toolbars that are on. Returns the command picked from them, if any.
pub(super) fn show(app: &mut App, ui: &mut Ui) -> Option<&'static Command> {
    let mut picked = None;
    let mut changes = Vec::new();
    draw(app, ui, &mut picked, &mut changes);
    for change in changes {
        match change {
            Change::Show(bar, tool, shown) => {
                let mut tools = app.toolbars.bars[bar].tools.iter_mut();
                if let Some(placed) = tools.find(|placed| placed.tool == tool) {
                    placed.shown = shown;
                }
            }
            Change::Reset(bar) => app.toolbars.reset(bar),
            Change::Drag(dragged) => app.customize.dragged = Some(dragged),
            Change::Drop(to) => {
                let Some(Dragged { tool, from }) = app.customize.dragged.take() else { continue };
                if let Some((bar, at)) = to {
                    app.toolbars.place(bar, at, tool);
                }
                if let Some(from) = from.filter(|from| to.is_none_or(|(bar, _)| bar != *from)) {
                    app.toolbars.take_off(from, tool);
                }
            }
        }
    }
    picked
}

fn draw(app: &App, ui: &mut Ui, picked: &mut Option<&'static Command>, changes: &mut Vec<Change>) {
    let sizes = Sizes::of(app);
    let customizing = app.customize.is_open();
    let bars = arrange(app, ui, sizes);
    let publish = publish_button();
    if !customizing && !bars.iter().any(|b| b.tools.iter().any(|(tool, _)| *tool == publish)) {
        // The Publish button is hidden, its key is not: its list opens where the toolbars start.
        let corner = Rect::from_min_size(ui.cursor().min, vec2(0.0, 0.0));
        let start = ui.interact(corner, Id::unique("hidden toolbar menu"), Sense::hover());
        let menu = Id::unique("hidden toolbar menu's list");
        tool_menu(app, ui, &start, menu, &publish, picked);
    }
    let Some(last) = bars.last() else {
        if app.customize.dragged.is_some() && ui.input(|input| input.pointer.any_released()) {
            changes.push(Change::Drop(None));
        }
        return;
    };
    let look = &colours::of(ui.ctx()).bars;
    let line = Stroke::new(1.0, look.line);
    let edge = Stroke::new(1.0, look.toolbar_edge);
    let rows = last.at.y / sizes.row + 1.0;
    let size = vec2(ui.available_width(), rows * sizes.row);
    let (all, mut area) = ui.allocate_exact_size(size, Sense::click());
    for row in 1..=rows as usize {
        let y = all.top() + row as f32 * sizes.row - 0.5;
        ui.painter().hline(all.x_range(), y, edge);
    }

    for (index, drawn) in bars.iter().enumerate() {
        let corner = all.min + drawn.at.to_vec2();
        let bar = &app.toolbars.bars[drawn.bar];
        let inside = (corner.y + 2.0)..=(corner.y + sizes.row - 2.0);
        ui.painter().vline(corner.x + START_LINE, inside, line);
        for (tool, x) in &drawn.tools {
            let wide = tool_width(ui, tool, sizes);
            let from = pos2(corner.x + x, corner.y + 1.5);
            let place = Rect::from_min_size(from, vec2(wide, sizes.button));
            let id = Id::unique(("toolbar button", &bar.name, tool.path()));
            let look = |enabled, open| Look { app, sizes, id, enabled, open, customizing };
            let (command, tip, opens) = match *tool {
                Tool::Line => {
                    let long = (place.top() + 2.0)..=(place.bottom() - 2.0);
                    ui.painter().vline(place.left() + LINE_AT, long, line);
                    continue;
                }
                Tool::Button(command, tip) => (command, tip, false),
                Tool::Menu(command, tip, _) => (command, tip, true),
            };
            let response = if customizing {
                let response = button(ui, place, command, tip, look(true, false));
                if response.drag_started() {
                    let from = Some(drawn.bar);
                    changes.push(Change::Drag(Dragged { tool: *tool, from }));
                }
                response
            } else if opens {
                let menu = id.with("menu");
                let open = Popup::is_id_open(ui.ctx(), menu);
                let response = button(ui, place, command, tip, look(true, open));
                tool_menu(app, ui, &response, menu, tool, picked);
                response
            } else {
                let response = button(ui, place, command, tip, look(command.enabled(app), false));
                if response.clicked() {
                    *picked = Some(command);
                }
                response
            };
            if let Some(on) = command.ticked {
                stay_boxed(ui, &response, on(app));
            }
            if let Some(highlight) = app.highlight_of(command) {
                extra_mark::mark(ui.painter(), place, place.right() - BADGE_ROOM, highlight);
            }
            area |= response;
        }
        let right = corner.x + drawn.width;
        let end = Rect::from_min_max(
            pos2(right - END + 1.0, corner.y + 1.5),
            pos2(right - 1.0, corner.y + 1.5 + sizes.button),
        );
        // Standard and Common are in each other's menu in a narrow window too.
        let pair = |bar: usize| bar < 2;
        let beside: Vec<usize> = bars
            .iter()
            .filter(|other| other.at.y == drawn.at.y || (pair(other.bar) && pair(drawn.bar)))
            .map(|other| other.bar)
            .collect();
        area |= add_or_remove(app, ui, end, &bars[index], &beside, picked, changes);
        ui.painter().vline(right - 0.5, corner.y..=corner.y + sizes.row, edge);
    }

    if let Some(dragged) = app.customize.dragged {
        carry(app, ui, all, &bars, dragged, changes);
    }

    Popup::context_menu(&area)
        .style(menus::menu_look as fn(&mut Style))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| menus::rows(RIGHT_CLICK, app, ui, picked));
}

/// The button being dragged: its icon at the pointer, a mark where it would go, and its drop.
fn carry(
    app: &App,
    ui: &Ui,
    all: Rect,
    bars: &[Drawn],
    dragged: Dragged,
    changes: &mut Vec<Change>,
) {
    let sizes = Sizes::of(app);
    let ink = colours::of(ui.ctx()).words;
    let released = ui.input(|input| input.pointer.any_released());
    let Some(pointer) = ui.input(|input| input.pointer.latest_pos()) else {
        if released {
            changes.push(Change::Drop(None));
        }
        return;
    };
    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    // Not through a window that is over the toolbars.
    let over = all.contains(pointer) && ui.ctx().layer_id_at(pointer) == Some(ui.layer_id());
    // The room right of a row's last toolbar is that toolbar's too.
    let on = bars.iter().rev().find(|bar| {
        let corner = all.min + bar.at.to_vec2();
        over && pointer.x >= corner.x && (corner.y..corner.y + sizes.row).contains(&pointer.y)
    });
    let to = on.map(|drawn| {
        let left = all.left() + drawn.at.x;
        let mut tools = drawn.tools.iter().filter(|(tool, _)| *tool != Tool::Line);
        let next = tools.find(|(tool, x)| pointer.x < left + x + tool_width(ui, tool, sizes) / 2.0);
        (drawn, next)
    });
    if let Some((drawn, next)) = to {
        let end = drawn.width - END;
        let x = all.left() + drawn.at.x + next.map_or(end, |(_, x)| *x);
        let top = all.top() + drawn.at.y;
        let long = (top + 2.0)..=(top + sizes.row - 3.0);
        ui.painter().vline(x, long, Stroke::new(2.0, ink));
    }
    let layer = LayerId::new(Order::Tooltip, Id::unique("dragged toolbar button"));
    let painter = ui.ctx().layer_painter(layer);
    let at = Rect::from_min_size(pointer + vec2(8.0, 8.0), vec2(sizes.icon, sizes.icon));
    match dragged.tool.command() {
        Some(Command { icon: Some(icon), .. }) => icons::draw(&painter, at, *icon, true),
        Some(command) => {
            let (font, name) = (menus::FONT, customize::shortcuts::plain_name(command));
            painter.text(at.min, egui::Align2::LEFT_TOP, name, font, ink);
        }
        None => {}
    }
    if released {
        changes.push(Change::Drop(to.map(|(drawn, next)| {
            let tools = &app.toolbars.bars[drawn.bar].tools;
            let next = next.map(|(tool, _)| tool).or(drawn.left_out.first());
            let at = next.and_then(|next| tools.iter().position(|placed| placed.tool == *next));
            (drawn.bar, at.unwrap_or(tools.len()))
        })));
    }
}

/// The arrow at a toolbar's end. Its menu has the buttons there is no room for, and the buttons of
/// each toolbar in this row with a tick for those shown.
fn add_or_remove(
    app: &App,
    ui: &Ui,
    place: Rect,
    drawn: &Drawn,
    beside: &[usize],
    picked: &mut Option<&'static Command>,
    changes: &mut Vec<Change>,
) -> Response {
    let name = &app.toolbars.bars[drawn.bar].name;
    let response = ui.interact(place, Id::unique(("toolbar end", name)), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, ADD_OR_REMOVE));
    let look = &colours::of(ui.ctx()).bars;
    let menu = response.id.with("menu");
    let open = Popup::is_id_open(ui.ctx(), menu);
    if open || response.hovered() || response.has_focus() {
        let edge = Stroke::new(1.0, look.ring);
        ui.painter().rect(place, CornerRadius::same(2), look.pressed, edge, StrokeKind::Inside);
    }
    let middle = pos2(place.center().x, place.bottom() - 7.0);
    let arrow = vec![middle + vec2(-3.0, -2.0), middle + vec2(3.0, -2.0), middle + vec2(0.0, 2.0)];
    ui.painter().add(egui::Shape::convex_polygon(arrow, look.toolbar_arrow, Stroke::NONE));
    if !drawn.left_out.is_empty() {
        // Two small arrows more: there are buttons in the menu.
        for x in [-3.0, 1.0] {
            let tip = pos2(place.center().x + x + 2.5, place.top() + 8.0);
            let mark = vec![tip + vec2(-2.5, -2.5), tip, tip + vec2(-2.5, 2.5)];
            let ink = Stroke::new(1.0, look.toolbar_arrow);
            ui.painter().add(egui::Shape::line(mark, ink));
        }
    }
    if !open && app.toolbars.tips {
        tooltip(&response, ADD_OR_REMOVE);
    }

    let left_out: Vec<Entry> = drawn
        .left_out
        .iter()
        .filter_map(|tool| match *tool {
            Tool::Button(command, _) => Some(Entry::Command(command)),
            Tool::Menu(_, tip, entries) => Some(Entry::Menu(tip, entries)),
            Tool::Line => None,
        })
        .collect();
    let last = [Entry::Command(&CUSTOMIZE)];
    let look = || menus::menu_look as fn(&mut Style);
    let stays = PopupCloseBehavior::CloseOnClickOutside;
    Popup::menu(&response).id(menu).style(look()).close_behavior(stays).show(|ui| {
        let names: Vec<_> = beside
            .iter()
            .map(|bar| (app.toolbars.bars[*bar].name.clone(), String::new()))
            .collect();
        let width = menus::width_of(ui, &names);
        let width = width.max(menus::width(&left_out, app, ui)).max(menus::width(&last, app, ui));
        ui.set_width(width);
        for (tool, entry) in drawn.left_out.iter().zip(&left_out) {
            if let Tool::Menu(_, tip, _) = tool {
                let row = menus::opening_row(ui, tip);
                let menu = menu_of(tool);
                SubMenu::new().show(ui, &row, |ui| menus::list(menu, app, ui, picked));
            } else {
                menus::fill(std::slice::from_ref(entry), app, ui, picked);
            }
        }
        if !left_out.is_empty() {
            menus::line(ui);
        }
        for bar in beside {
            let row = menus::opening_row(ui, &app.toolbars.bars[*bar].name);
            let config = MenuConfig::new().style(look()).close_behavior(stays).submenu_gap(0.0);
            SubMenu::new().config(config).show(ui, &row, |ui| button_list(app, ui, *bar, changes));
        }
        menus::fill(&last, app, ui, picked);
    });
    response
}

/// A toolbar's buttons, ticked when they are shown. A click on one shows or hides it, and the menu
/// stays open for the next.
fn button_list(app: &App, ui: &mut Ui, index: usize, changes: &mut Vec<Change>) {
    let bar = &app.toolbars.bars[index];
    let rows: Vec<_> = bar
        .tools
        .iter()
        .filter_map(|placed| {
            let command = placed.tool.command().filter(|command| app.shows(command))?;
            let name = customize::shortcuts::plain_name(command).to_string();
            Some((placed, command, (name, command.shortcut_text_in(ui.ctx()))))
        })
        .collect();
    let reset = "Reset Toolbar";
    let mut texts: Vec<_> = rows.iter().map(|(.., texts)| texts.clone()).collect();
    texts.push((reset.to_string(), String::new()));
    let badge = menus::room_for_badge(app, rows.iter().map(|(_, command, _)| *command));
    ui.set_width(menus::width_of(ui, &texts) + badge);
    for (placed, command, (name, shortcut)) in rows {
        let row = menus::tick_row(ui, &name, &shortcut, command.icon, placed.shown);
        menus::mark_extra(app, ui, &row, command, &name);
        if row.clicked() {
            changes.push(Change::Show(index, placed.tool, !placed.shown));
        }
        status_bar::explain(&row, command);
    }
    if index < BUILT_IN.len() {
        menus::line(ui);
        if menus::plain_row(ui, reset).clicked() {
            changes.push(Change::Reset(index));
        }
    } else if texts.len() == 1 {
        ui.label(egui::RichText::new("No buttons yet").font(menus::FONT));
    }
}

/// The menu under a [`Tool::Menu`], opened and closed by a click on it and by its command's key.
fn tool_menu(
    app: &App,
    ui: &Ui,
    under: &Response,
    id: Id,
    tool: &Tool,
    picked: &mut Option<&'static Command>,
) {
    let pressed = |command: &Command| !ui.ctx().text_edit_focused() && command.pressed(ui.ctx());
    if tool.command().is_some_and(pressed) {
        Popup::toggle_id(ui.ctx(), id);
    }
    Popup::menu(under)
        .id(id)
        .style(menus::menu_look as fn(&mut Style))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| menus::list(menu_of(tool), app, ui, picked));
}

/// The room a button or line takes. A button with no icon shows its name.
fn tool_width(ui: &Ui, tool: &Tool, sizes: Sizes) -> f32 {
    match tool.command() {
        None => GROUP_GAP,
        Some(Command { icon: Some(_), .. }) => sizes.button,
        Some(command) => {
            let name = customize::shortcuts::plain_name(command).to_string();
            let name = ui.painter().layout_no_wrap(name, menus::FONT, Color32::PLACEHOLDER);
            // It is only shown with its badge.
            let badge = command.extra.map_or(0.0, |_| BADGE_ROOM);
            (name.size().x + 2.0 * NAME_GAP + badge).ceil()
        }
    }
}

impl Drawn {
    /// The toolbar's buttons that are shown, as many as there is room for. A line is drawn only
    /// between two of them.
    fn new(app: &App, ui: &Ui, bar: usize, sizes: Sizes, room: f32) -> Drawn {
        let tools = app.toolbars.bars[bar].tools.iter().filter(|placed| {
            placed.shown && placed.tool.command().is_none_or(|command| app.shows(command))
        });
        let mut drawn =
            Drawn { bar, tools: Vec::new(), left_out: Vec::new(), width: START, at: Pos2::ZERO };
        let mut line = false;
        for tool in tools.map(|placed| placed.tool) {
            if tool == Tool::Line {
                line = !drawn.tools.is_empty();
                continue;
            }
            let gap = if line { GROUP_GAP } else { 0.0 };
            let wide = tool_width(ui, &tool, sizes);
            if !drawn.left_out.is_empty() || drawn.width + gap + wide + END > room {
                drawn.left_out.push(tool);
                continue;
            }
            if line {
                drawn.tools.push((Tool::Line, drawn.width));
                line = false;
            }
            drawn.tools.push((tool, drawn.width + gap));
            drawn.width += gap + wide;
        }
        if drawn.tools.is_empty() {
            // Room to drop the first one.
            drawn.width += sizes.button;
        }
        drawn.width += END;
        drawn
    }
}

/// The toolbars that are on and where each starts: Common beside Standard when the window is
/// wide enough for both, else under it, Align on a row of its own under them, and then the
/// person's own, side by side while there is room.
fn arrange(app: &App, ui: &Ui, sizes: Sizes) -> Vec<Drawn> {
    let room = ui.available_width();
    let mut placed: Vec<Drawn> = Vec::new();
    for index in 0..app.toolbars.bars.len() {
        if !app.toolbars.is_shown(index) {
            continue;
        }
        let mut drawn = Drawn::new(app, ui, index, sizes, room);
        if let Some(last) = placed.last() {
            let next = last.at.x + last.width;
            let beside = BUILT_IN.get(index).is_none_or(|(name, _)| *name != "Align");
            drawn.at = if beside && next + drawn.width <= room {
                pos2(next, last.at.y)
            } else {
                pos2(0.0, last.at.y + sizes.row)
            };
        }
        placed.push(drawn);
    }
    placed
}

/// How a button is drawn.
#[derive(Clone, Copy)]
struct Look<'a> {
    app: &'a App,
    sizes: Sizes,
    id: Id,
    enabled: bool,
    /// Whether the menu under it is open.
    open: bool,
    /// Whether it can be dragged, and does nothing else.
    customizing: bool,
}

/// One button: its icon or name, a blue box round it under the pointer, its tooltip and its help in
/// the status bar, greyed or not.
fn button(
    ui: &Ui,
    place: Rect,
    command: &'static Command,
    tip: &'static str,
    look: Look<'_>,
) -> Response {
    let Look { app, sizes, id, enabled, open, customizing } = look;
    // A greyed button takes no click, but still shows its tooltip.
    let sense = match (customizing, enabled) {
        (true, _) => Sense::click_and_drag(),
        (false, true) => Sense::click(),
        (false, false) => Sense::hover(),
    };
    let response = ui.interact(place, id, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, tip));
    status_bar::explain(&response, command);
    let colours = colours::of(ui.ctx());
    if enabled && (open || response.hovered() || response.has_focus()) {
        let held = open || response.is_pointer_button_down_on();
        let face = if held { colours.bars.pressed } else { colours.window };
        let edge = Stroke::new(1.0, colours.bars.ring);
        ui.painter().rect(place, CornerRadius::same(2), face, edge, StrokeKind::Inside);
    }
    if let Some(icon) = command.icon {
        // On whole points, so the drawing's lines stay sharp.
        let side = vec2(sizes.icon, sizes.icon);
        let corner = (place.center() - side / 2.0).round();
        icons::draw(ui.painter(), Rect::from_min_size(corner, side), icon, enabled);
    } else {
        let ink = if enabled { colours.words } else { colours.bars.greyed };
        let name = customize::shortcuts::plain_name(command);
        let middle = egui::Align2::CENTER_CENTER;
        let badge = command.extra.map_or(0.0, |_| BADGE_ROOM);
        let at = place.center() - vec2(badge / 2.0, 0.0);
        ui.painter().text(at, middle, name, menus::FONT, ink);
    }
    if !open && !customizing && app.toolbars.tips {
        let keys = command.shortcut_text_in(ui.ctx());
        if app.toolbars.keys_in_tips && !keys.is_empty() {
            tooltip(&response, &format!("{tip} ({keys})"));
        } else {
            tooltip(&response, tip);
        }
    }
    response
}

fn tooltip(at: &Response, text: &str) {
    let mut tooltip = Tooltip::for_enabled(at);
    tooltip.popup = tooltip.popup.style(tip_look as fn(&mut Style));
    tooltip.show(|ui| ui.label(egui::RichText::new(text).font(menus::FONT)));
}

/// Say whether a button that turns something on or off is on, and keep the blue box round it while
/// it is.
fn stay_boxed(ui: &Ui, button: &Response, on: bool) {
    ui.ctx().accesskit_node_builder(button.id, |node| node.set_toggled(on.into()));
    if on {
        let edge = Stroke::new(1.0, colours::of(ui.ctx()).bars.ring);
        ui.painter().rect_stroke(button.rect, CornerRadius::same(2), edge, StrokeKind::Inside);
    }
}

/// A tooltip's look: a small box with a thin grey edge, as light as the toolbars.
fn tip_look(style: &mut Style) {
    style.spacing.menu_margin = egui::Margin::symmetric(3, 2);
    style.visuals.menu_corner_radius = CornerRadius::ZERO;
    style.visuals.popup_shadow = Shadow::NONE;
    let colours = colours::of_look(&style.visuals);
    style.visuals.window_fill = colours.window;
    style.visuals.window_stroke = Stroke::new(1.0, colours.bars.line);
    style.visuals.override_text_color = Some(colours.words);
}
