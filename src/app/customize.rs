//! The Customize window: which toolbars there are, what is on them and in the menus, and which keys
//! run which command. A change is in force at once, and kept in the settings file ([`kept`]).
//!
//! What the original does, and where this differs, is in `research/customize.md`.

use std::sync::Arc;

use egui::{
    Align2, Button, Checkbox, ComboBox, CornerRadius, CursorIcon, Event, EventFilter, FontId, Id,
    Key, KeyboardShortcut, Rect, Response, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, WidgetInfo, vec2,
};

use super::commands::{Command, MENUS, shortcut_text};
use super::extra_mark::{self, BADGE_ROOM};
use super::icons::{self, Icon};
use super::menus::changing::{Carried, Changing};
use super::menus::layout::Menus;
use super::page_settings::{group, words};
use super::save::{self, Sign};
use super::toolbars::bars::{BUILT_IN, Toolbars};
use super::toolbars::{MENU_BUTTONS, PUBLISH, Tool};
use super::{App, colours, preferences};

pub mod kept;
pub mod kept_menus;
mod menu_asks;
pub mod shortcuts;

pub(super) use menu_asks::{MenuAsk, ask as ask_about_menus};
use shortcuts::{Listed, Shortcuts, listed, plain_name, same};

const SIZE: egui::Vec2 = vec2(440.0, 370.0);
const ROW: f32 = 22.0;
const ALL: &str = "All Commands";
const MENUS_AS_BUTTONS: &str = "Built-in Menus";
const NEW_MENU: &str = "New Menu";

/// What the Customize window keeps while the app runs, and the shortcuts in force.
#[derive(Debug, Clone, Default)]
pub struct Customize {
    window: Option<Window>,
    /// The button being dragged to, from or along a toolbar.
    pub(super) dragged: Option<Dragged>,
    /// The menu bar and its menus as they are set.
    pub menus: Menus,
    /// The menus that are open while the window is, and what is dragged from them.
    pub(super) changing: Changing,
    /// What is asked about the menus, and whether it was not drawn yet.
    menu_ask: Option<(MenuAsk, bool)>,
    shortcuts: Arc<Shortcuts>,
    /// What the settings file has.
    kept: (Toolbars, Arc<Shortcuts>, Menus),
    /// The keys pressed this frame, kept from the rest of the app while the window is open.
    held: Vec<Event>,
}

/// A button on its way to a toolbar.
#[derive(Debug, Clone, Copy)]
pub(super) struct Dragged {
    pub tool: Tool,
    /// The toolbar it was on.
    pub from: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Toolbars,
    Commands,
    Keyboard,
    Options,
}

const TABS: [(Tab, &str); 4] = [
    (Tab::Toolbars, "Toolbars"),
    (Tab::Commands, "Commands"),
    (Tab::Keyboard, "Keyboard"),
    (Tab::Options, "Options"),
];

/// The window: what is picked in it.
#[derive(Debug, Clone, Default)]
struct Window {
    tab: Tab,
    /// The toolbar picked on the Toolbars tab; `None` is the menu bar.
    bar: Option<usize>,
    /// The category picked on the Commands tab, and on the Keyboard tab.
    category: usize,
    keys_category: usize,
    /// The command picked on the Keyboard tab, and one of its shortcuts.
    command: Option<&'static Command>,
    assigned: Option<KeyboardShortcut>,
    /// What was pressed in the shortcut box, or why it cannot be a shortcut.
    pressed: Option<Result<KeyboardShortcut, &'static str>>,
    /// Whether the shortcut box had the keyboard last frame.
    listening: bool,
    /// What is asked over the window, and whether it was not drawn yet.
    ask: Option<Ask>,
    fresh: bool,
}

#[derive(Debug, Clone)]
enum Ask {
    /// The name of a new toolbar, or of the one at this place.
    Name(Option<usize>, String),
    Delete(usize),
    ResetBar(usize),
    ResetKeys,
    /// Say what is wrong with the name, then ask again.
    Wrong(String, Option<usize>, String),
}

impl Window {
    fn ask(&mut self, ask: Ask) {
        self.ask = Some(ask);
        self.fresh = true;
    }
}

impl Customize {
    /// Whether the window is open: the toolbars' buttons are dragged then, not pressed.
    pub fn is_open(&self) -> bool {
        self.window.is_some()
    }

    /// Whether something is asked over the window.
    pub(super) fn is_asking(&self) -> bool {
        self.menu_ask.is_some() || self.window.as_ref().is_some_and(|w| w.ask.is_some())
    }

    /// The shortcuts in force.
    pub fn shortcuts(&self) -> &Shortcuts {
        &self.shortcuts
    }
}

/// Open the Customize window.
pub(super) fn open(app: &mut App) {
    app.editor.end_drag();
    app.customize.window.get_or_insert_default();
}

/// Take up the toolbars, menus and shortcuts in the settings file. Gives back what in it could not be
/// used.
pub fn load(app: &mut App) -> Vec<String> {
    // With no file yet, all is as at first. One that cannot be read is told of with the extras.
    let Some(Ok(text)) = app.settings.as_ref().map(std::fs::read_to_string) else {
        return Vec::new();
    };
    let (toolbars, shortcuts, mut problems) = kept::from_text(&text);
    let (menus, wrong) = kept_menus::from_text(&text);
    problems.extend(wrong);
    app.customize.menus = menus;
    app.toolbars = toolbars;
    app.customize.shortcuts = Arc::new(shortcuts);
    app.customize.kept = now(app);
    problems
}

/// The toolbars, shortcuts and menus as they are now.
fn now(app: &App) -> (Toolbars, Arc<Shortcuts>, Menus) {
    (app.toolbars.clone(), app.customize.shortcuts.clone(), app.customize.menus.clone())
}

/// Keep the toolbars, menus and shortcuts for the next start, when they changed.
pub(super) fn keep(app: &mut App) {
    let Some(file) = &app.settings else { return };
    let kept = &app.customize.kept;
    let Customize { shortcuts, menus, .. } = &app.customize;
    if kept.0 == app.toolbars && kept.1 == *shortcuts && kept.2 == *menus {
        return;
    }
    let written = kept::write(file, &app.toolbars, shortcuts, menus);
    // One that failed is not tried again until the next change.
    app.customize.kept = now(app);
    if let Err(why) = written {
        if app.save.is_open() {
            eprintln!("cannot keep the toolbars, menus and shortcuts: {why}");
        } else {
            app.save.notice(&preferences::not_kept(&why), None);
        }
    }
}

/// Put the shortcuts in force for this frame.
pub(super) fn use_shortcuts(app: &App, ctx: &egui::Context) {
    shortcuts::use_in(ctx, &app.customize.shortcuts);
}

/// While the window is open, the rest of the app gets no keys: they are kept for the window.
pub(super) fn hold_keys(app: &mut App, ctx: &egui::Context) {
    // A box over it has them to itself.
    let is_open = app.customize.is_open() || app.customize.menu_ask.is_some();
    if !is_open || app.save.is_open() {
        return;
    }
    app.customize.held = ctx.input_mut(|input| {
        let (keys, others) = std::mem::take(&mut input.events).into_iter().partition(|event| {
            matches!(
                event,
                Event::Key { .. }
                    | Event::Text(_)
                    | Event::Ime(_)
                    | Event::Copy
                    | Event::Cut
                    | Event::Paste(_)
                    | Event::PasteImage(_)
            )
        });
        input.events = others;
        keys
    });
}

/// Show the Customize window, if it is open, and what is asked about the menus.
pub(super) fn show(app: &mut App, ctx: &egui::Context) {
    let held = std::mem::take(&mut app.customize.held);
    match app.customize.window.take() {
        Some(window) => show_window(app, ctx, window, held),
        None => ctx.input_mut(|input| input.events.extend(held)),
    }
    // A box about a menu has its own topic, with the window open or not.
    if app.customize.menu_ask.is_some() {
        super::help::key_in_window(app, ctx, "Changing the menus");
    } else if app.customize.is_open() {
        super::help::key_in_window(app, ctx, "Customize window");
    }
    menu_asks::show(app, ctx);
}

fn show_window(app: &mut App, ctx: &egui::Context, mut window: Window, held: Vec<Event>) {
    let mut left = false;
    if window.listening && app.customize.menu_ask.is_none() {
        for event in &held {
            if matches!(event, Event::Key { key: Key::Escape, pressed: true, .. }) {
                left = true;
            } else if let Some(pressed) = shortcuts::pressed(event) {
                window.pressed = Some(pressed);
            }
        }
    } else {
        ctx.input_mut(|input| input.events.extend(held));
    }

    let asking = window.ask.is_some() || app.customize.menu_ask.is_some();
    // Escape closes a list first, and is a box's own.
    let escape = !asking
        && !app.save.is_open()
        && !egui::Popup::is_any_open(ctx)
        && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, Key::Escape));
    let mut open = true;
    let mut closed = false;
    let middle = ctx.content_rect().center();
    egui::Window::new("Customize")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_pos(middle - SIZE / 2.0 + vec2(0.0, 30.0))
        .show(ctx, |ui| {
            let (all, _) = ui.allocate_exact_size(SIZE, Sense::hover());
            ui.scope_builder(UiBuilder::new().max_rect(all), |ui| {
                closed = contents(app, ui, &mut window, left);
            });
        });
    if let Some(ask) = window.ask.take() {
        answer(app, ctx, &mut window, ask);
    }
    if open && !closed && !escape {
        app.customize.window = Some(window);
    } else {
        app.customize.dragged = None;
        app.customize.changing = Changing::default();
        ctx.request_repaint();
    }
}

/// Ask this over the window, and do what is answered.
fn answer(app: &mut App, ctx: &egui::Context, window: &mut Window, ask: Ask) {
    let fresh = std::mem::take(&mut window.fresh);
    let sure = |title: &str, text: &str| {
        save::message(ctx, title, Sign::Question, text, &["Yes", "No"], fresh)
    };
    let picked = match &ask {
        Ask::Name(bar, name) => {
            let title = if bar.is_some() { "Rename Toolbar" } else { "New Toolbar" };
            let mut name = name.clone();
            let picked = save::line(ctx, title, "Toolbar name:", &mut name, fresh);
            if picked == Some(0) {
                match app.toolbars.wrong_name(&name, *bar) {
                    Some(wrong) => window.ask(Ask::Wrong(wrong, *bar, name)),
                    None => {
                        let at = bar.unwrap_or(app.toolbars.bars.len());
                        match bar {
                            Some(bar) => app.toolbars.bars[*bar].name = name.trim().to_string(),
                            None => app.toolbars.add(&name),
                        }
                        window.bar = Some(at);
                    }
                }
            } else if picked.is_none() {
                window.ask = Some(Ask::Name(*bar, name));
            }
            if picked.is_some() {
                ctx.request_repaint();
            }
            return;
        }
        Ask::Wrong(wrong, bar, name) => {
            let sign = Sign::Warning;
            let picked = save::message(ctx, "Toolbar Name", sign, wrong, &["OK"], fresh);
            if picked.is_some() {
                window.ask(Ask::Name(*bar, name.clone()));
                ctx.request_repaint();
                return;
            }
            picked
        }
        Ask::Delete(bar) => {
            let name = &app.toolbars.bars[*bar].name;
            let text = format!("Are you sure you want to delete the toolbar \"{name}\"?");
            sure("Confirm Delete", &text)
        }
        Ask::ResetBar(bar) => {
            let name = &app.toolbars.bars[*bar].name;
            let text = format!(
                "Are you sure you want to put the buttons of the toolbar \"{name}\" back as they \
                 were at first?"
            );
            sure("Reset Toolbar", &text)
        }
        Ask::ResetKeys => sure(
            "Reset All",
            "Are you sure you want to put all shortcuts back as they were at first?",
        ),
    };
    match picked {
        None => window.ask = Some(ask),
        Some(0) => match ask {
            Ask::Delete(bar) => {
                app.toolbars.bars.remove(bar);
                window.bar = None;
            }
            Ask::ResetBar(bar) => app.toolbars.reset(bar),
            Ask::ResetKeys => {
                app.customize.shortcuts = Arc::default();
                window.assigned = None;
            }
            Ask::Name(..) | Ask::Wrong(..) => {}
        },
        Some(_) => {}
    }
    if picked.is_some() {
        ctx.request_repaint();
    }
}

/// The tabs, the one shown, and Close under it. Returns whether Close was clicked. `left`: Escape
/// was pressed in the shortcut box.
fn contents(app: &mut App, ui: &mut Ui, window: &mut Window, left: bool) -> bool {
    let edge = colours::windows::of(ui.ctx()).edge;
    ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0, edge);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (tab, name) in TABS {
            let shown = window.tab == tab;
            let button = Button::selectable(shown, words(name)).min_size(vec2(84.0, 22.0));
            let response = ui.add(button);
            response.widget_info(|| WidgetInfo::selected(Role::Tab, true, shown, name));
            if response.clicked() {
                window.tab = tab;
            }
        }
    });
    ui.separator();
    let all = ui.available_rect_before_wrap();
    let (inside, foot) = all.split_top_bottom_at_y(all.bottom() - 34.0);
    if window.tab != Tab::Keyboard {
        window.listening = false;
    }
    ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| match window.tab {
        Tab::Toolbars => toolbars_tab(app, ui, window),
        Tab::Commands => commands_tab(app, ui, window),
        Tab::Keyboard => keyboard_tab(app, ui, window, left),
        Tab::Options => options_tab(&mut app.toolbars, ui),
    });
    let close = foot.with_min_x(foot.right() - 84.0).with_min_y(foot.bottom() - 26.0);
    ui.put(close, Button::new("Close")).clicked()
}

/// A list in this place.
fn list(ui: &mut Ui, at: Rect, name: &str, contents: impl FnOnce(&mut Ui)) {
    let colours = colours::windows::of(ui.ctx());
    ui.painter().rect_filled(at, CornerRadius::ZERO, colours.field);
    let edge = Stroke::new(1.0, colours.edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
    ui.scope_builder(UiBuilder::new().max_rect(at.shrink(2.0)), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical().id_salt(name).auto_shrink(false).show(ui, contents);
    });
}

/// A row of a list.
fn row(ui: &mut Ui, name: &str, icon: Option<Option<Icon>>, picked: bool, drags: bool) -> Response {
    let sense = if drags { Sense::click_and_drag() } else { Sense::click() };
    let (at, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
    response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, picked, name));
    let colours = colours::windows::of(ui.ctx());
    if picked {
        ui.painter().rect_filled(at, CornerRadius::ZERO, colours.picked);
    }
    if response.has_focus() || (drags && response.hovered()) {
        let edge = Stroke::new(1.0, if drags { colours.active_edge } else { colours.words });
        ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
    }
    let mut from = at.left_center() + vec2(5.0, 0.0);
    // A list with icons keeps their room on rows with none.
    if let Some(icon) = icon {
        if let Some(icon) = icon {
            let corner = from - vec2(0.0, icons::SIZE / 2.0);
            let place = Rect::from_min_size(corner.round(), vec2(icons::SIZE, icons::SIZE));
            icons::draw(ui.painter(), place, icon, true);
        }
        from.x += icons::SIZE + 6.0;
    }
    let ink = if picked { colours.picked_words } else { colours.words };
    ui.painter().text(from, Align2::LEFT_CENTER, name, FontId::proportional(12.0), ink);
    response
}

/// Which toolbars are shown, and those of the person's own.
fn toolbars_tab(app: &mut App, ui: &mut Ui, window: &mut Window) {
    ui.label(words("Toolbars:"));
    let all = ui.available_rect_before_wrap();
    let (at, side) = all.split_left_right_at_x(all.right() - 104.0);
    list(ui, at, "toolbars", |ui| {
        let mut line = |ui: &mut Ui, name: &str, bar: Option<usize>, shown: &mut bool| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(4.0);
                // Without the menu bar there would be no way to most commands.
                let tick = ui.add_enabled(bar.is_some(), Checkbox::without_text(shown));
                tick.widget_info(|| {
                    WidgetInfo::selected(Role::CheckBox, bar.is_some(), *shown, name)
                });
                if row(ui, name, None, window.bar == bar, false).clicked() || tick.clicked() {
                    window.bar = bar;
                }
            });
        };
        line(ui, "Menu Bar", None, &mut true);
        for bar in 0..app.toolbars.bars.len() {
            let name = app.toolbars.bars[bar].name.clone();
            let was = app.toolbars.is_shown(bar);
            let mut shown = was;
            line(ui, &name, Some(bar), &mut shown);
            if shown != was {
                app.toolbars.show(bar, shown);
            }
        }
    });
    ui.scope_builder(UiBuilder::new().max_rect(side.with_min_x(side.left() + 10.0)), |ui| {
        let own = window.bar.filter(|bar| *bar >= BUILT_IN.len());
        let built_in = window.bar.filter(|bar| *bar < BUILT_IN.len());
        let button = |ui: &mut Ui, name: &str, can: bool| {
            ui.add_enabled(can, Button::new(name).min_size(vec2(94.0, 26.0))).clicked()
        };
        if button(ui, "New...", app.toolbars.has_room()) {
            let free = (1..).map(|n| format!("Custom {n}"));
            let mut free = free.filter(|name| app.toolbars.wrong_name(name, None).is_none());
            window.ask(Ask::Name(None, free.next().unwrap_or_default()));
        }
        if button(ui, "Rename...", own.is_some())
            && let Some(bar) = own
        {
            window.ask(Ask::Name(Some(bar), app.toolbars.bars[bar].name.clone()));
        }
        if button(ui, "Delete", own.is_some())
            && let Some(bar) = own
        {
            window.ask(Ask::Delete(bar));
        }
        // The menu bar is picked when no toolbar is.
        if button(ui, "Reset...", built_in.is_some() || window.bar.is_none()) {
            match built_in {
                Some(bar) => window.ask(Ask::ResetBar(bar)),
                None => ask_about_menus(app, MenuAsk::Reset),
            }
        }
    });
}

/// The commands of a category: a menu's, or all of them by name.
fn commands_of(app: &App, category: usize) -> Vec<&'static Listed> {
    let listed = listed().iter().filter(|one| app.shows(one.command));
    match MENUS.get(category) {
        Some(menu) => listed.filter(|one| one.category == menu.name).collect(),
        None => {
            // As in the original, the Publish button is not among them.
            let mut all: Vec<_> = listed.filter(|one| !same(one.command, &PUBLISH)).collect();
            all.sort_by_key(|one| one.command.name.to_lowercase());
            all
        }
    }
}

/// Mark this row of a list when an extra adds its command.
fn mark_extra(app: &App, ui: &Ui, row: &Response, command: &Command) {
    if let Some(highlight) = app.highlight_of(command) {
        extra_mark::mark(ui.painter(), row.rect, row.rect.right() - BADGE_ROOM, highlight);
    }
}

/// The commands, to be dragged to a toolbar or a menu.
fn commands_tab(app: &mut App, ui: &mut Ui, window: &mut Window) {
    let is_new_menu = window.category == MENUS.len() + 2;
    ui.label(words(if is_new_menu {
        "To make a menu of your own: drag New Menu out of this dialog box to the menu bar or into \
         a menu. Right-click it there to rename or delete it."
    } else {
        "To add a command: select a category and drag the command out of this dialog box to a \
         toolbar or a menu. To remove one, drag it off its toolbar or menu."
    }));
    ui.add_space(4.0);
    let all = ui.available_rect_before_wrap();
    let (left, right) = all.split_left_right_at_x(all.left() + 150.0);
    let under = |ui: &mut Ui, at: Rect, title: &str| {
        let from = at.left_top() + vec2(0.0, 1.0);
        let font = FontId::proportional(12.0);
        let ink = colours::windows::of(ui.ctx()).words;
        ui.painter().text(from, Align2::LEFT_TOP, title, font, ink);
        at.with_min_y(at.top() + 18.0)
    };
    let at = under(ui, left, "Categories:");
    list(ui, at, "categories", |ui| {
        let names = MENUS.iter().map(|menu| menu.name).chain([ALL, MENUS_AS_BUTTONS, NEW_MENU]);
        for (index, name) in names.enumerate() {
            if row(ui, name, None, window.category == index, false).clicked() {
                window.category = index;
            }
        }
    });
    let at = under(ui, right.with_min_x(right.left() + 10.0), "Commands:");
    if is_new_menu {
        list(ui, at, "new menu", |ui| {
            let response = row(ui, NEW_MENU, Some(None), false, true);
            if response.drag_started() {
                app.customize.changing.carried = Some(Carried::NEW_MENU);
            }
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
        });
        return;
    }
    let tools: Vec<Tool> = if window.category > MENUS.len() {
        MENU_BUTTONS.to_vec()
    } else {
        let commands = commands_of(app, window.category).into_iter();
        commands.map(|one| Tool::for_command(one.command)).collect()
    };
    // Each category from its top.
    list(ui, at, &format!("commands of {}", window.category), |ui| {
        for tool in tools {
            let Some(command) = tool.command() else { continue };
            let response = row(ui, plain_name(command), Some(command.icon), false, true);
            mark_extra(app, ui, &response, command);
            if response.drag_started() {
                app.customize.dragged = Some(Dragged { tool, from: None });
            }
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
        }
    });
}

/// The commands' shortcuts, and a box to press a new one in.
fn keyboard_tab(app: &mut App, ui: &mut Ui, window: &mut Window, left: bool) {
    let all = ui.available_rect_before_wrap();
    let (commands, keys) = all.split_left_right_at_x(all.left() + 200.0);
    ui.scope_builder(UiBuilder::new().max_rect(commands), |ui| {
        ui.label(words("Category:"));
        let name = |at: usize| MENUS.get(at).map_or(ALL, |menu| menu.name);
        let shown = name(window.keys_category);
        let menu = ComboBox::from_id_salt("keyboard category").selected_text(shown).width(190.0);
        let menu = menu.height(300.0).show_ui(ui, |ui| {
            for at in 0..=MENUS.len() {
                if ui.selectable_label(window.keys_category == at, name(at)).clicked() {
                    window.keys_category = at;
                }
            }
        });
        let info = || WidgetInfo::labeled(Role::ComboBox, true, format!("Category: {shown}"));
        menu.response.widget_info(info);
        ui.label(words("Commands:"));
        let at = ui.available_rect_before_wrap();
        let at = at.with_max_y(at.bottom() - 40.0);
        list(ui, at, &format!("keys of {}", window.keys_category), |ui| {
            for one in commands_of(app, window.keys_category) {
                let picked = window.command.is_some_and(|command| same(command, one.command));
                let icon = Some(one.command.icon);
                let response = row(ui, plain_name(one.command), icon, picked, false);
                mark_extra(app, ui, &response, one.command);
                if response.clicked() {
                    window.command = Some(one.command);
                    (window.assigned, window.pressed) = (None, None);
                }
            }
        });
    });
    let picked = window.command;
    ui.scope_builder(UiBuilder::new().max_rect(keys.with_min_x(keys.left() + 10.0)), |ui| {
        ui.label(words("Key assignments:"));
        let assigned = picked.map(|command| app.customize.shortcuts.of(command));
        let assigned = assigned.unwrap_or_default();
        let (at, _) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0), Sense::hover());
        list(ui, at, "key assignments", |ui| {
            for key in &assigned {
                let is_picked = window.assigned == Some(*key);
                if row(ui, &shortcut_text(key, ui.ctx().os()), None, is_picked, false).clicked() {
                    window.assigned = Some(*key);
                }
            }
        });
        ui.label(words("Press new shortcut key:"));
        shortcut_box(ui, window, picked.is_some(), left);
        let pressed = window.pressed.and_then(Result::ok);
        let holder = pressed.and_then(|key| app.customize.shortcuts.holder(key));
        let says = match (window.pressed, holder) {
            (Some(Err(why)), _) => why.to_string(),
            (Some(Ok(_)), Some(holder)) => {
                format!("Currently assigned to: {}", plain_name(holder))
            }
            (Some(Ok(_)), None) => "Currently not assigned.".to_string(),
            (None, _) => String::new(),
        };
        ui.add_sized(vec2(ui.available_width(), 32.0), egui::Label::new(words(&says)).wrap());
        let button = |ui: &mut Ui, name: &str, can: bool| {
            ui.add_enabled(can, Button::new(name).min_size(vec2(68.0, 26.0))).clicked()
        };
        ui.horizontal(|ui| {
            let new = pressed.filter(|key| !assigned.contains(key));
            if button(ui, "Assign", picked.is_some() && new.is_some())
                && let (Some(command), Some(key)) = (picked, new)
            {
                Arc::make_mut(&mut app.customize.shortcuts).assign(command, key);
                (window.assigned, window.pressed) = (Some(key), None);
            }
            let old = window.assigned.filter(|key| assigned.contains(key));
            if button(ui, "Remove", old.is_some())
                && let (Some(command), Some(key)) = (picked, old)
            {
                Arc::make_mut(&mut app.customize.shortcuts).remove(command, key);
                window.assigned = None;
            }
            if button(ui, "Reset All", *app.customize.shortcuts != Shortcuts::default()) {
                window.ask(Ask::ResetKeys);
            }
        });
    });
    let foot = commands.with_min_y(commands.bottom() - 36.0).with_max_x(all.right());
    ui.scope_builder(UiBuilder::new().max_rect(foot), |ui| {
        ui.label(words("Description:"));
        ui.label(words(picked.map_or("", |command| command.help)));
    });
}

/// The box that shows the shortcut pressed while it has the keyboard.
fn shortcut_box(ui: &mut Ui, window: &mut Window, enabled: bool, left: bool) {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (at, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), sense);
    let id: Id = response.id;
    if response.clicked() {
        response.request_focus();
    }
    if left {
        response.surrender_focus();
    }
    let listening = enabled && response.has_focus() && !left;
    if listening {
        // Tab and the arrows are keys to assign too.
        let all =
            EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(id, all));
    }
    window.listening = listening;
    let text = match window.pressed {
        Some(Ok(key)) => shortcut_text(&key, ui.ctx().os()),
        _ => String::new(),
    };
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::TextInput, enabled, "Press new shortcut key:");
        info.current_text_value = Some(text.clone());
        info
    });
    let colours = colours::windows::of(ui.ctx());
    let edge = match listening {
        true => Stroke::new(1.5, colours.active_edge),
        false => Stroke::new(1.0, colours.edge),
    };
    let face = if enabled { colours.field } else { colours.field_off };
    ui.painter().rect(at, CornerRadius::ZERO, face, edge, StrokeKind::Inside);
    let from = at.left_center() + vec2(6.0, 0.0);
    let (shown, ink) = match (text.is_empty(), enabled, listening) {
        (false, ..) => (text.as_str(), colours.words),
        (_, false, _) => ("Pick a command first", colours.hint),
        (_, _, false) => ("Click here, then press the keys", colours.hint),
        (_, _, true) => ("Press the keys now", colours.hint),
    };
    ui.painter().text(from, Align2::LEFT_CENTER, shown, FontId::proportional(12.0), ink);
}

fn options_tab(toolbars: &mut Toolbars, ui: &mut Ui) {
    group(ui, "Other", |ui| {
        ui.checkbox(&mut toolbars.large_icons, words("Large icons"));
        ui.checkbox(&mut toolbars.tips, words("Show ScreenTips on toolbars"));
        ui.add_enabled_ui(toolbars.tips, |ui| {
            ui.indent("tips", |ui| {
                let text = words("Show shortcut keys in ScreenTips");
                ui.checkbox(&mut toolbars.keys_in_tips, text);
            });
        });
    });
}
