//! The menu bar while the Customize window is open: a click opens a menu and it stays open, menus
//! and commands are dragged in, out and along, and nothing in them runs.

use egui::{
    Area, Button, CornerRadius, CursorIcon, Frame, Id, LayerId, Order, Popup, Pos2, Rect, Response,
    Role, Sense, Stroke, StrokeKind, Style, Ui, WidgetInfo, pos2, vec2,
};

use super::layout::{BAR, Item};
use super::{FONT, LINE, ROW};
use crate::app::App;
use crate::app::colours;
use crate::app::commands::Entry;
use crate::app::customize::{Dragged, MenuAsk, ask_about_menus};

/// What the menu bar keeps while the Customize window is open.
#[derive(Debug, Clone, Default)]
pub struct Changing {
    /// The open menu's name, then that of the one open beside it, and so on.
    open: Vec<String>,
    /// What is being dragged, when it comes from a menu or is a new menu.
    pub(in crate::app) carried: Option<Carried>,
}

/// An item on its way. While a toolbar can have it too, it is also [`Dragged`].
#[derive(Debug, Clone)]
pub(in crate::app) struct Carried {
    /// `None` is a new menu.
    item: Option<Item>,
    /// The menu it was in.
    from: Option<String>,
}

impl Carried {
    pub(in crate::app) const NEW_MENU: Carried = Carried { item: None, from: None };
}

/// A list as it is drawn.
struct Drawn {
    name: String,
    layer: LayerId,
    rect: Rect,
    /// Its items' places in the list, and on screen.
    items: Vec<(usize, Rect)>,
}

/// What a click or the start of a drag does.
enum Change {
    /// Show this menu at this depth, or close it when it is open.
    Toggle(usize, String),
    Drag(String, Item),
    Ask(MenuAsk),
}

/// Where a drop goes.
enum To {
    /// In this list, before this place, with a mark there.
    Place(String, usize, [Pos2; 2]),
    /// Where it cannot be: nothing changes.
    Refused,
    /// Off the menus.
    Off,
}

pub(super) fn bar(app: &mut App, ui: &mut Ui) {
    let mut changes = Vec::new();
    let mut lists = vec![titles(app, ui, &mut changes)];
    if app.customize.is_asking() || app.save.is_open() {
        return;
    }
    // Each open menu under its title or beside its row.
    let mut depth = 0;
    while let Some(name) = app.customize.changing.open.get(depth) {
        let item = Item::Menu(name.clone());
        let above = &lists[depth];
        let list = app.customize.menus.list(&above.name);
        let row = above.items.iter().find(|(at, _)| {
            list.and_then(|list| list.items.get(*at)).is_some_and(|placed| placed.item == item)
        });
        let Some((_, row)) = row else {
            app.customize.changing.open.truncate(depth);
            break;
        };
        let corner = if depth == 0 { row.left_bottom() } else { row.right_top() };
        lists.push(menu(app, ui, name, depth, corner, &mut changes));
        depth += 1;
    }
    for change in changes {
        match change {
            Change::Toggle(depth, name) => {
                let open = &mut app.customize.changing.open;
                let was = open.get(depth) == Some(&name);
                open.truncate(depth);
                if !was {
                    open.push(name);
                }
            }
            Change::Drag(from, item) => {
                app.customize.dragged = item.tool().map(|tool| Dragged { tool, from: None });
                let carried = Carried { item: Some(item), from: Some(from) };
                app.customize.changing.carried = Some(carried);
            }
            Change::Ask(ask) => ask_about_menus(app, ask),
        }
        ui.ctx().request_repaint();
    }
    carry(app, ui, &lists);
}

/// The titles in the menu bar.
fn titles(app: &App, ui: &mut Ui, changes: &mut Vec<Change>) -> Drawn {
    let layer = ui.layer_id();
    let colours = colours::of(ui.ctx());
    let mut items = Vec::new();
    let open = app.customize.changing.open.first();
    let titles: Vec<_> = app.customize.menus.in_bar().collect();
    let rect = super::bar_rows(ui, &titles, |ui, (at, name)| {
        let title = egui::RichText::new(name).font(FONT).color(colours.words);
        let title = ui.add(Button::new(title).sense(Sense::click_and_drag()));
        if open.is_some_and(|open| open == name) {
            let edge = Stroke::new(1.0, colours.bars.open_title);
            ui.painter().rect_stroke(title.rect, CornerRadius::ZERO, edge, StrokeKind::Inside);
        }
        touched(app, &title, BAR, 0, &Item::Menu(name.to_string()), changes);
        items.push((at, title.rect));
    });
    Drawn { name: BAR.to_string(), layer, rect, items }
}

/// What a click, a drag or a right-click on an item does.
fn touched(
    app: &App,
    on: &Response,
    list: &str,
    depth: usize,
    item: &Item,
    changes: &mut Vec<Change>,
) {
    if on.drag_started() {
        changes.push(Change::Drag(list.to_string(), item.clone()));
    }
    let Item::Menu(name) = item else { return };
    if on.clicked() {
        changes.push(Change::Toggle(depth, name.clone()));
    }
    if app.customize.menus.is_own(name) {
        Popup::context_menu(on).style(super::menu_look as fn(&mut Style)).show(|ui| {
            let rows = ["Rename...", "Delete"];
            ui.set_width(super::width_of(ui, &rows.map(|row| (row.to_string(), String::new()))));
            if super::plain_row(ui, rows[0]).clicked() {
                changes.push(Change::Ask(MenuAsk::Rename(name.clone(), name.clone())));
            }
            if super::plain_row(ui, rows[1]).clicked() {
                changes.push(Change::Ask(MenuAsk::Delete(name.clone())));
            }
        });
    }
}

/// An open menu, its top-left corner here.
fn menu(
    app: &App,
    ui: &Ui,
    name: &str,
    depth: usize,
    corner: Pos2,
    changes: &mut Vec<Change>,
) -> Drawn {
    let area = Area::new(Id::unique(("menu being changed", depth, name)))
        .order(Order::Foreground)
        .fixed_pos(corner);
    let mut items = Vec::new();
    let shown = area.show(ui.ctx(), |ui| {
        super::menu_look(ui.style_mut());
        Frame::menu(ui.style()).show(ui, |ui| {
            let Some(list) = app.customize.menus.list(name) else { return };
            let empty = "Drop commands here";
            // What an extra that is off adds is not seen, but keeps its place.
            let seen = |item: &Item| item.command().is_none_or(|command| app.shows(command));
            let shown: Vec<_> = list.shown().filter(|(_, item)| seen(item)).collect();
            let mut texts: Vec<_> =
                shown.iter().map(|(_, item)| (text(item).to_string(), keys(ui, item))).collect();
            texts.push((empty.to_string(), String::new()));
            let commands = shown.iter().filter_map(|(_, item)| item.command());
            ui.set_width(super::width_of(ui, &texts) + super::room_for_badge(app, commands));
            let mut line = false;
            for (at, item) in shown {
                if *item == Item::Entry(Entry::Line) {
                    line = !items.is_empty();
                    continue;
                }
                if std::mem::take(&mut line) {
                    super::line(ui);
                }
                let response = row(app, ui, item, app.customize.changing.open.get(depth + 1));
                touched(app, &response, name, depth + 1, item, changes);
                items.push((at, response.rect));
            }
            if items.is_empty() {
                super::row(ui, empty, "", None, false, false);
            }
        });
    });
    let shown = shown.response;
    Drawn { name: name.to_string(), layer: shown.layer_id, rect: shown.rect, items }
}

/// What an item's row says.
fn text(item: &Item) -> &str {
    match item {
        Item::Menu(name) => name,
        Item::Entry(Entry::Command(command)) => command.name,
        Item::Entry(Entry::Recent(_)) => "Recent projects",
        Item::Entry(Entry::OwnToolbars(_)) => "Your own toolbars",
        Item::Entry(Entry::Line | Entry::Menu(..)) => "",
    }
}

fn keys(ui: &Ui, item: &Item) -> String {
    match item {
        Item::Entry(Entry::Command(command)) => command.shortcut_text_in(ui.ctx()),
        _ => String::new(),
    }
}

/// An item's row. The lists the app fills itself stay where they are.
fn row(app: &App, ui: &mut Ui, item: &Item, open: Option<&String>) -> Response {
    let (icon, moves) = match item {
        Item::Menu(_) => (None, true),
        Item::Entry(Entry::Command(command)) => (command.icon, true),
        Item::Entry(_) => (None, false),
    };
    let sense = if moves { Sense::click_and_drag() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, moves, text(item)));
    let opens = matches!(item, Item::Menu(_));
    let still = app.customize.dragged.is_none() && app.customize.changing.carried.is_none();
    let lit = open.is_some_and(|open| *item == Item::Menu(open.clone()))
        || (moves && still && (response.hovered() || response.has_focus()));
    super::paint_row(ui, rect, text(item), &keys(ui, item), icon, moves, opens, lit);
    if let Some(command) = item.command() {
        super::mark_extra(app, ui, &response, command, text(item));
    }
    response
}

/// What is being dragged: the menus it passes open, a mark is where it would go, and it is dropped.
fn carry(app: &mut App, ui: &Ui, lists: &[Drawn]) {
    let carried = app.customize.changing.carried.clone();
    let tool = app.customize.dragged.map(|dragged| dragged.tool);
    if carried.is_none() && tool.is_none() {
        return;
    }
    let item = match &carried {
        Some(carried) => carried.item.clone(),
        None => tool.map(Item::from),
    };
    let colours = colours::of(ui.ctx());
    let released = ui.input(|input| input.pointer.any_released());
    let pointer = ui.input(|input| input.pointer.latest_pos());
    let to = pointer.map_or(To::Refused, |at| {
        pass(app, ui, lists, item.as_ref(), at);
        place(app, ui, lists, item.as_ref(), at)
    });
    if let (Some(pointer), None) = (pointer, tool) {
        // The toolbars draw what they can have too.
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        let layer = LayerId::new(Order::Tooltip, Id::unique("dragged menu"));
        let name = item.as_ref().map_or("New Menu", text);
        let at = pointer + vec2(8.0, 8.0);
        let painter = ui.ctx().layer_painter(layer);
        let name = painter.layout_no_wrap(name.to_string(), FONT, colours.words);
        let back = Rect::from_min_size(at, name.size()).expand(3.0);
        let edge = Stroke::new(1.0, colours.bars.line);
        painter.rect(back, CornerRadius::ZERO, colours.window, edge, StrokeKind::Outside);
        painter.galley(at, name, colours.words);
    }
    if let To::Place(_, _, mark) = &to {
        let layer = LayerId::new(Order::Tooltip, Id::unique("mark in the menus"));
        let ink = Stroke::new(2.0, colours.words);
        ui.ctx().layer_painter(layer).line_segment(*mark, ink);
    }
    if !released {
        return;
    }
    app.customize.changing.carried = None;
    let from = carried.and_then(|carried| carried.from);
    match to {
        To::Refused => app.customize.dragged = None,
        To::Off => {
            // The toolbars see to the rest of it.
            if let (Some(item), Some(from)) = (item, from) {
                match item {
                    Item::Menu(name) if app.customize.menus.is_own(&name) => {
                        ask_about_menus(app, MenuAsk::Delete(name));
                    }
                    item => app.customize.menus.take_off(&from, &item),
                }
            }
        }
        To::Place(list, at, _) => {
            let dragged = app.customize.dragged.take();
            let Some(item) = item else {
                let name = app.customize.menus.free_name();
                ask_about_menus(app, MenuAsk::New(list, at, name));
                return;
            };
            app.customize.menus.place(&list, at, item.clone());
            if let Some(from) = from.filter(|from| *from != list) {
                app.customize.menus.take_off(&from, &item);
            }
            if let Some(Dragged { tool, from: Some(bar) }) = dragged {
                app.toolbars.take_off(bar, tool);
            }
        }
    }
    ui.ctx().request_repaint();
}

/// The list under the pointer, and how deep it is.
fn under<'a>(ui: &Ui, lists: &'a [Drawn], pointer: Pos2) -> Option<(usize, &'a Drawn)> {
    let layer = ui.ctx().layer_id_at(pointer);
    let mut over = lists.iter().enumerate().rev();
    over.find(|(_, list)| Some(list.layer) == layer && list.rect.contains(pointer))
}

/// Open the menu that something is dragged over.
fn pass(app: &mut App, ui: &Ui, lists: &[Drawn], item: Option<&Item>, pointer: Pos2) {
    let Some((depth, list)) = under(ui, lists, pointer) else { return };
    let Some((at, _)) = list.items.iter().find(|(_, rect)| rect.contains(pointer)) else { return };
    let placed = app.customize.menus.list(&list.name).and_then(|list| list.items.get(*at));
    let Some(over @ Item::Menu(name)) = placed.map(|placed| &placed.item) else { return };
    let open = &mut app.customize.changing.open;
    if item != Some(over) && open.get(depth) != Some(name) {
        open.truncate(depth);
        open.push(name.clone());
        ui.ctx().request_repaint();
    }
}

/// Where this would go.
fn place(app: &App, ui: &Ui, lists: &[Drawn], item: Option<&Item>, pointer: Pos2) -> To {
    let Some((depth, list)) = under(ui, lists, pointer) else { return To::Off };
    let menus = &app.customize.menus;
    let can = |list: &str| item.is_none_or(|item| menus.can_hold(list, item));
    let end = |list: &str| menus.list(list).map_or(0, |list| list.items.len());
    if depth > 0 {
        if !can(&list.name) {
            return To::Refused;
        }
        let next = list.items.iter().position(|(_, rect)| pointer.y < rect.center().y);
        let before = next.and_then(|next| list.items.get(next.checked_sub(1)?));
        let next = next.map(|next| &list.items[next]);
        if let (Some((at, last)), Some((_, first))) = (before, next)
            && first.top() - last.bottom() > 1.0
            && pointer.y < (last.bottom() + first.top()) / 2.0
        {
            // Over the line between two groups: at the end of the first.
            let y = last.bottom();
            let mark = [pos2(list.rect.left() + 2.0, y), pos2(list.rect.right() - 2.0, y)];
            return To::Place(list.name.clone(), at + 1, mark);
        }
        let y = match (next, list.items.last()) {
            (Some((_, rect)), _) => rect.top(),
            (None, Some((_, last))) => last.bottom(),
            (None, None) => list.rect.top() + LINE / 2.0,
        };
        let mark = [pos2(list.rect.left() + 2.0, y), pos2(list.rect.right() - 2.0, y)];
        return To::Place(list.name.clone(), next.map_or(end(&list.name), |(at, _)| *at), mark);
    }
    if !can(BAR) {
        // A command dropped on a title goes at the end of its menu.
        let title = list.items.iter().find(|(_, rect)| rect.contains(pointer));
        let named = menus.in_bar().find(|(at, _)| title.is_some_and(|(title, _)| title == at));
        return match (title, named) {
            (Some((_, rect)), Some((_, name))) if can(name) => {
                let y = rect.bottom() - 1.0;
                To::Place(
                    name.to_string(),
                    end(name),
                    [pos2(rect.left(), y), pos2(rect.right(), y)],
                )
            }
            _ => To::Refused,
        };
    }
    let row = || list.items.iter().filter(|(_, rect)| rect.y_range().contains(pointer.y));
    let next = row().find(|(_, rect)| pointer.x < rect.center().x);
    let (at, x) = match (next, row().next_back()) {
        (Some((at, rect)), _) => (*at, rect.left()),
        (None, Some((at, rect))) => (at + 1, rect.right()),
        (None, None) => (end(BAR), list.rect.left() + 6.0),
    };
    let tall = row().next().map_or(list.rect.y_range(), |(_, rect)| rect.y_range());
    To::Place(BAR.to_string(), at, [pos2(x, tall.min + 1.0), pos2(x, tall.max - 1.0)])
}
