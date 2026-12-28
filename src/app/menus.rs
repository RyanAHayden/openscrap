//! The menu bar and its menus, drawn from the command table with the original's look: a white bar,
//! light grey menus with a square grey edge, an icon column, shortcuts flush right, greyed
//! commands, and a blue row under the pointer. What is in them is in [`layout`]; while the
//! Customize window is open they are drawn by [`changing`].

use egui::containers::menu::{MenuBar, MenuButton, MenuConfig, MenuState, SubMenu};
use egui::{
    Align2, Color32, CornerRadius, FontId, Margin, PopupCloseBehavior, Response, Role, Sense,
    Shadow, Stroke, StrokeKind, Style, Ui, WidgetInfo, pos2, vec2,
};

use super::App;
use super::commands::{Command, Entry};
use super::extra_mark::{self, BADGE_ROOM};
use super::icons::{self, Icon};
use super::status_bar;

pub mod changing;
pub mod layout;

use layout::Item;

/// A menu's face.
const FACE: Color32 = Color32::from_gray(245);
/// A menu's edge, the lines in it and the line under the menu bar.
const EDGE: Color32 = Color32::from_gray(174);
/// The row under the pointer.
const PICKED: Color32 = Color32::from_rgb(48, 150, 250);
/// The box round the open menu's title.
const OPEN_TITLE: Color32 = Color32::from_rgb(41, 121, 255);
/// The text of a command that can be done, and of one that cannot.
const TEXT: Color32 = Color32::BLACK;
const GREYED: Color32 = Color32::from_gray(120);
/// A row's height, and a line's.
const ROW: f32 = 20.0;
const LINE: f32 = 8.0;
/// The box a tick is in, as wide as this, at the row's left end.
const TICK: f32 = 20.0;
/// Where the names start, left of which are the icons.
const NAME_AT: f32 = 26.0;
/// The least space between the names and the shortcuts, and right of the shortcuts.
const GAP: f32 = 14.0;
const AFTER: f32 = 20.0;
pub(super) const FONT: FontId = FontId::proportional(12.0);

/// Left of the first title, and left and right of each title's text.
const BAR_START: f32 = 6.0;
const TITLE_GAP: f32 = 8.0;

/// Show the menu bar. Returns the command picked from it, if any.
pub(super) fn bar(app: &mut App, ui: &mut Ui) -> Option<&'static Command> {
    if app.customize.is_open() {
        changing::bar(app, ui);
        return None;
    }
    let app = &*app;
    let mut picked = None;
    let titles: Vec<_> = app.customize.menus.in_bar().collect();
    bar_rows(ui, &titles, |ui, (_, name)| {
        let title = egui::RichText::new(name).font(FONT).color(TEXT);
        let (title, open) = MenuButton::new(title).ui(ui, |ui| list(name, app, ui, &mut picked));
        if open.is_some() {
            let edge = Stroke::new(1.0, OPEN_TITLE);
            ui.painter().rect_stroke(title.rect, CornerRadius::ZERO, edge, StrokeKind::Inside);
        }
    });
    picked
}

/// The menu bar with these titles, each its place in the bar and its name, in as many rows as they
/// need, and the line under it. Returns where it is.
fn bar_rows(
    ui: &mut Ui,
    titles: &[(usize, &str)],
    mut title: impl FnMut(&mut Ui, (usize, &str)),
) -> egui::Rect {
    let mut rows = vec![Vec::new()];
    let mut x = BAR_START;
    for one in titles {
        let text = ui.painter().layout_no_wrap(one.1.to_string(), FONT, TEXT);
        let wide = text.size().x + 2.0 * TITLE_GAP;
        if x + wide > ui.available_width() && x > BAR_START {
            rows.push(Vec::new());
            x = BAR_START;
        }
        x += wide;
        rows.last_mut().expect("there is a first row").push(*one);
    }
    let mut all = egui::Rect::NOTHING;
    for row in rows {
        let config = MenuConfig::new()
            // A click on a greyed row leaves the menu open; picking a command closes it.
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .style(menu_look as fn(&mut Style))
            .submenu_gap(0.0);
        let bar = MenuBar::new().config(config).style(bar_look as fn(&mut Style)).ui(ui, |ui| {
            ui.add_space(BAR_START);
            for one in row {
                title(ui, one);
            }
        });
        all = all.union(bar.response.rect);
    }
    ui.painter().hline(all.x_range(), all.bottom() - 0.5, Stroke::new(1.0, EDGE));
    all
}

/// The menu bar's titles: plain text, light grey under the pointer.
fn bar_look(style: &mut Style) {
    style.spacing.button_padding = vec2(TITLE_GAP, 3.0);
    style.spacing.item_spacing.x = 0.0;
    let widgets = &mut style.visuals.widgets;
    for look in
        [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active, &mut widgets.open]
    {
        look.weak_bg_fill = FACE;
        look.bg_stroke = Stroke::NONE;
        look.corner_radius = CornerRadius::ZERO;
        look.expansion = 0.0;
    }
    widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
}

/// A menu's own look.
pub(super) fn menu_look(style: &mut Style) {
    style.spacing.menu_margin = Margin::same(2);
    style.spacing.item_spacing = vec2(0.0, 0.0);
    style.visuals.menu_corner_radius = CornerRadius::ZERO;
    style.visuals.popup_shadow = Shadow::NONE;
    style.visuals.window_fill = FACE;
    style.visuals.window_stroke = Stroke::new(1.0, EDGE);
}

/// What is in the menu with this name, as it is now, with the menus in it opening beside their
/// rows. A line is drawn only between two rows.
pub(super) fn list(name: &str, app: &App, ui: &mut Ui, picked: &mut Option<&'static Command>) {
    let Some(menu) = app.customize.menus.list(name) else { return };
    let empty = "Empty";
    let mut texts: Vec<_> = menu.shown().flat_map(|(_, item)| texts(item, app, ui)).collect();
    if texts.is_empty() {
        texts.push((empty.to_string(), String::new()));
        ui.set_width(width_of(ui, &texts));
        row(ui, empty, "", None, false, false);
        return;
    }
    let badge = room_for_badge(app, menu.shown().filter_map(|(_, item)| item.command()));
    ui.set_width(width_of(ui, &texts) + badge);
    let (mut any, mut line_due) = (false, false);
    for (_, item) in menu.shown() {
        if let Item::Entry(Entry::Line) = item {
            line_due = any;
            continue;
        }
        if self::texts(item, app, ui).is_empty() {
            continue;
        }
        if line_due {
            line(ui);
        }
        any = true;
        // The recent projects have a line under them.
        line_due = matches!(item, Item::Entry(Entry::Recent(_)));
        match item {
            Item::Entry(entry) => fill(std::slice::from_ref(entry), app, ui, picked),
            Item::Menu(name) => {
                let response = opening_row(ui, name);
                SubMenu::new().show(ui, &response, |ui| list(name, app, ui, picked));
            }
        }
    }
}

/// The names and shortcuts of an item's rows.
fn texts(item: &Item, app: &App, ui: &Ui) -> Vec<(String, String)> {
    let plain = |name: &str| (name.to_string(), String::new());
    match item {
        Item::Menu(name) => vec![plain(name)],
        Item::Entry(Entry::Command(command)) if !app.shows(command) => Vec::new(),
        Item::Entry(Entry::Command(command)) => {
            vec![(command.row_name(&app.editor), command.shortcut_text_in(ui.ctx()))]
        }
        Item::Entry(Entry::Recent(_)) => app.recent.names().iter().map(|n| plain(n)).collect(),
        Item::Entry(Entry::OwnToolbars(_)) => app.toolbars.own_names().map(plain).collect(),
        Item::Entry(Entry::Line | Entry::Menu(..)) => Vec::new(),
    }
}

/// A menu's rows, submenus opening beside theirs.
pub(super) fn rows(
    entries: &[Entry],
    app: &App,
    ui: &mut Ui,
    picked: &mut Option<&'static Command>,
) {
    ui.set_width(width(entries, app, ui));
    fill(entries, app, ui, picked);
}

/// The rows, in a menu that has its width.
pub(super) fn fill(
    entries: &[Entry],
    app: &App,
    ui: &mut Ui,
    picked: &mut Option<&'static Command>,
) {
    for entry in entries {
        match entry {
            Entry::Line => line(ui),
            Entry::Recent(commands) => {
                let names = app.recent.names();
                for (command, name) in commands.iter().zip(&names) {
                    let response = row(ui, name, "", None, command.enabled(app), false);
                    if response.clicked() {
                        *picked = Some(command);
                        ui.close();
                    }
                    status_bar::explain(&response, command);
                }
            }
            Entry::OwnToolbars(commands) => {
                for (command, name) in commands.iter().zip(app.toolbars.own_names()) {
                    let ticked = command.ticked.is_some_and(|ticked| ticked(app));
                    let response = tick_row(ui, name, "", None, ticked);
                    if response.clicked() {
                        *picked = Some(command);
                        ui.close();
                    }
                    status_bar::explain(&response, command);
                }
            }
            Entry::Command(command) if !app.shows(command) => {}
            Entry::Command(command) => {
                let enabled = command.enabled(app);
                let shortcut = command.shortcut_text_in(ui.ctx());
                let name = command.row_name(&app.editor);
                let response = row(ui, &name, &shortcut, command.icon, enabled, false);
                if let Some(ticked) = command.ticked {
                    tick(ui, &response, ticked(app), command.icon);
                }
                mark_extra(app, ui, &response, command, &name);
                if response.clicked() {
                    *picked = Some(command);
                    ui.close();
                }
                status_bar::explain(&response, command);
            }
            Entry::Menu(name, entries) => {
                let response = opening_row(ui, name);
                SubMenu::new().show(ui, &response, |ui| rows(entries, app, ui, picked));
            }
        }
    }
}

/// How much wider a menu with these commands is for the badge of those that extras add.
pub(super) fn room_for_badge<'a>(
    app: &App,
    mut commands: impl Iterator<Item = &'a Command>,
) -> f32 {
    if commands.any(|command| app.highlight_of(command).is_some()) { BADGE_ROOM } else { 0.0 }
}

/// Mark this row, which says `name`, when an extra adds its command.
pub(super) fn mark_extra(app: &App, ui: &Ui, row: &Response, command: &Command, name: &str) {
    if let Some(highlight) = app.highlight_of(command) {
        let wide = ui.painter().layout_no_wrap(name.to_string(), FONT, TEXT).size().x;
        extra_mark::mark(ui.painter(), row.rect, row.rect.left() + NAME_AT + wide, highlight);
    }
}

/// The line between groups of rows.
pub(super) fn line(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), LINE), Sense::hover());
    let across = (rect.left() + NAME_AT)..=(rect.right() - 2.0);
    ui.painter().hline(across, rect.center().y.floor() + 0.5, Stroke::new(1.0, EDGE));
}

/// A row that is no command of the table, for a right-click menu of its own.
pub(super) fn plain_row(ui: &mut Ui, name: &str) -> Response {
    row(ui, name, "", None, true, false)
}

/// A greyed row, which cannot be picked.
pub(super) fn greyed_row(ui: &mut Ui, name: &str) -> Response {
    row(ui, name, "", None, false, false)
}

/// A row that opens a menu beside this one.
pub(super) fn opening_row(ui: &mut Ui, name: &str) -> Response {
    row(ui, name, "", None, true, true)
}

/// A row that is ticked or not.
pub(super) fn tick_row(
    ui: &mut Ui,
    name: &str,
    shortcut: &str,
    icon: Option<Icon>,
    ticked: bool,
) -> Response {
    let response = row(ui, name, shortcut, icon, true, false);
    tick(ui, &response, ticked, icon);
    response
}

/// Say whether a row is ticked, and draw its tick: a dark check mark in a blue box, or its icon in
/// that box when it has one.
fn tick(ui: &Ui, row: &Response, ticked: bool, icon: Option<Icon>) {
    ui.ctx().accesskit_node_builder(row.id, |node| node.set_toggled(ticked.into()));
    if !ticked {
        return;
    }
    let at = egui::Rect::from_min_size(row.rect.min, vec2(TICK, row.rect.height()));
    ui.painter().rect_filled(at, CornerRadius::ZERO, PICKED);
    if let Some(icon) = icon {
        icons::draw(ui.painter(), icon_place(row.rect), icon, true);
        return;
    }
    let middle = at.center();
    let mark = vec![middle + vec2(-3.5, 0.0), middle + vec2(-1.0, 3.0), middle + vec2(4.0, -3.5)];
    ui.painter().add(egui::Shape::line(mark, Stroke::new(1.5, TEXT)));
}

/// How wide a menu is: its longest name beside its longest shortcut.
pub(super) fn width(entries: &[Entry], app: &App, ui: &Ui) -> f32 {
    let measure =
        |text: String| ui.painter().layout_no_wrap(text, FONT, Color32::PLACEHOLDER).size().x;
    let (mut name, mut shortcut) = (0.0_f32, 0.0_f32);
    for entry in entries {
        match entry {
            Entry::Line => {}
            Entry::Recent(_) => {
                for recent in app.recent.names() {
                    name = name.max(measure(recent));
                }
            }
            Entry::Command(command) if !app.shows(command) => {}
            Entry::Command(command) => {
                let badge = command.extra.map_or(0.0, |_| BADGE_ROOM);
                name = name.max(measure(command.row_name(&app.editor)) + badge);
                shortcut = shortcut.max(measure(command.shortcut_text_in(ui.ctx())));
            }
            Entry::OwnToolbars(_) => {
                for own in app.toolbars.own_names() {
                    name = name.max(measure(own.to_string()));
                }
            }
            Entry::Menu(title, _) => name = name.max(measure(title.to_string())),
        }
    }
    (NAME_AT + name + GAP + shortcut + AFTER).ceil()
}

/// How wide a menu with these names and shortcuts is.
pub(super) fn width_of(ui: &Ui, rows: &[(String, String)]) -> f32 {
    let measure = |text: &String| {
        ui.painter().layout_no_wrap(text.clone(), FONT, Color32::PLACEHOLDER).size().x
    };
    let widest = |widths: &mut dyn Iterator<Item = f32>| widths.fold(0.0, f32::max);
    let name = widest(&mut rows.iter().map(|(name, _)| measure(name)));
    let shortcut = widest(&mut rows.iter().map(|(_, shortcut)| measure(shortcut)));
    (NAME_AT + name + GAP + shortcut + AFTER).ceil()
}

/// Where a row's icon goes.
fn icon_place(row: egui::Rect) -> egui::Rect {
    let corner = pos2(row.left() + 2.0, row.center().y - icons::SIZE / 2.0);
    egui::Rect::from_min_size(corner, vec2(icons::SIZE, icons::SIZE))
}

/// One row: icon, name, and its shortcut or the arrow of a menu that opens beside it.
fn row(
    ui: &mut Ui,
    name: &str,
    shortcut: &str,
    icon: Option<Icon>,
    enabled: bool,
    opens: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, name));
    if !shortcut.is_empty() {
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_keyboard_shortcut(shortcut));
    }

    let shown = opens
        && MenuState::from_ui(ui, |state, _| {
            state.open_item == Some(SubMenu::id_from_widget_id(response.id))
        });
    let lit = shown || (enabled && (response.hovered() || response.has_focus()));
    paint_row(ui, rect, name, shortcut, icon, enabled, opens, lit);
    response
}

/// Draw a row here, blue when it is `lit`.
#[allow(clippy::too_many_arguments)]
fn paint_row(
    ui: &Ui,
    rect: egui::Rect,
    name: &str,
    shortcut: &str,
    icon: Option<Icon>,
    enabled: bool,
    opens: bool,
    lit: bool,
) {
    let painter = ui.painter();
    if lit {
        painter.rect_filled(rect, CornerRadius::ZERO, PICKED);
    }
    let text = if enabled { TEXT } else { GREYED };
    let middle = rect.center().y;
    if let Some(icon) = icon {
        icons::draw(painter, icon_place(rect), icon, enabled);
    }
    painter.text(pos2(rect.left() + NAME_AT, middle), Align2::LEFT_CENTER, name, FONT, text);
    if opens {
        let tip = pos2(rect.right() - 5.0, middle);
        let arrow = vec![tip, tip + vec2(-4.0, -4.0), tip + vec2(-4.0, 4.0)];
        painter.add(egui::Shape::convex_polygon(arrow, text, Stroke::NONE));
    } else {
        let end = pos2(rect.right() - AFTER, middle);
        painter.text(end, Align2::RIGHT_CENTER, shortcut, FONT, text);
    }
}
