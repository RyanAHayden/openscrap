//! The command table: every command of the menus, with its name, shortcut, status help, icon and
//! what it does. Menus, toolbars and shortcuts all read it, so a command is described once.
//!
//! The table is made of parts, one per menu, each in the file that also holds the menu's actions
//! ([`super::file`], [`super::edit`]...). A command is a `static` there, so a toolbar or another
//! menu names it directly (`&edit::UNDO`). [`MENUS`] puts the parts in the original's order and
//! [`all`] walks them. A command with no action yet ([`Action::NotBuilt`]) is greyed everywhere:
//! building it means giving it [`Command::on_editor`] or [`Command::on_app`] in its own file.

use egui::os::OperatingSystem;
use egui::{Event, Key, KeyboardShortcut, Modifiers};

use super::customize::shortcuts;
use super::icons::Icon;
use super::{App, align, edit, effects, file, help, object, page, view};
use crate::editor::Editor;
use crate::features::Extra;

/// One command of the app.
#[derive(Debug, Clone, Copy)]
pub struct Command {
    /// Its name, as its menu shows it.
    pub name: &'static str,
    /// Its shortcut, shown beside the name.
    pub shortcut: Option<KeyboardShortcut>,
    /// A second shortcut that also runs it, shown nowhere.
    pub also: Option<KeyboardShortcut>,
    /// What it does, in one line, for the status bar.
    pub help: &'static str,
    /// Its picture, when it has one.
    pub icon: Option<Icon>,
    /// What it does, and when it can.
    pub action: Action,
    /// Whether what it shows or hides is shown, when it is such a command: a tick in its menu.
    pub ticked: Option<fn(&App) -> bool>,
    /// The change it would take back or do again, which its menu says after its name.
    pub step: Option<fn(&Editor) -> Option<&'static str>>,
    /// The extra that adds it, when the original lacks it: it is shown only while that is on.
    pub extra: Option<Extra>,
}

/// What a command does.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    /// Nothing yet: it is always greyed.
    NotBuilt,
    /// It works on the page editor alone.
    OnEditor {
        /// Does it.
        run: fn(&mut Editor),
        /// Whether it can be done now; greyed when not.
        enabled: fn(&Editor) -> bool,
    },
    /// It needs the whole app (a window to open, a file to save).
    OnApp {
        /// Does it.
        run: fn(&mut App),
        /// Whether it can be done now; greyed when not.
        enabled: fn(&App) -> bool,
    },
}

impl Command {
    /// A command that is not built yet.
    pub const fn new(name: &'static str, help: &'static str) -> Command {
        Command {
            name,
            shortcut: None,
            also: None,
            help,
            icon: None,
            action: Action::NotBuilt,
            ticked: None,
            step: None,
            extra: None,
        }
    }

    /// With this shortcut.
    pub const fn key(mut self, modifiers: Modifiers, key: Key) -> Command {
        self.shortcut = Some(KeyboardShortcut::new(modifiers, key));
        self
    }

    /// With a second shortcut, not shown.
    pub const fn also(mut self, modifiers: Modifiers, key: Key) -> Command {
        self.also = Some(KeyboardShortcut::new(modifiers, key));
        self
    }

    /// With this icon.
    pub const fn icon(mut self, icon: Icon) -> Command {
        self.icon = Some(icon);
        self
    }

    /// Doing this to the page editor, whenever `enabled` says it can.
    pub const fn on_editor(
        mut self,
        run: fn(&mut Editor),
        enabled: fn(&Editor) -> bool,
    ) -> Command {
        self.action = Action::OnEditor { run, enabled };
        self
    }

    /// Doing this to the app, whenever `enabled` says it can.
    pub const fn on_app(mut self, run: fn(&mut App), enabled: fn(&App) -> bool) -> Command {
        self.action = Action::OnApp { run, enabled };
        self
    }

    /// With a tick in its menu while `ticked` says so.
    pub const fn ticked(mut self, ticked: fn(&App) -> bool) -> Command {
        self.ticked = Some(ticked);
        self
    }

    /// With the change that `step` names after its name in its menu.
    pub const fn step(mut self, step: fn(&Editor) -> Option<&'static str>) -> Command {
        self.step = Some(step);
        self
    }

    /// What its menu row says now: its name, and the change it is about when there is one ("Undo
    /// object move").
    pub fn row_name(&self, editor: &Editor) -> String {
        match self.step.and_then(|step| step(editor)) {
            Some(step) => format!("{} {step}", self.name),
            None => self.name.to_string(),
        }
    }

    /// Added by this extra: shown only while it is on, and marked then.
    pub const fn extra(mut self, extra: Extra) -> Command {
        self.extra = Some(extra);
        self
    }

    /// Whether it can be done now.
    pub fn enabled(&self, app: &App) -> bool {
        match self.action {
            Action::OnApp { enabled, .. } => enabled(app),
            _ => self.enabled_on_editor(&app.editor),
        }
    }

    /// Whether it can be done now to the page editor alone.
    pub fn enabled_on_editor(&self, editor: &Editor) -> bool {
        matches!(self.action, Action::OnEditor { enabled, .. } if enabled(editor))
    }

    /// Do it. Returns false, with nothing done, when it cannot be done now.
    pub fn run(&self, app: &mut App) -> bool {
        match self.action {
            Action::OnApp { run, enabled } if enabled(app) => {
                run(app);
                true
            }
            _ => self.run_on_editor(&mut app.editor),
        }
    }

    /// Do it to the page editor. Returns false, with nothing done, when it cannot be done now or
    /// needs the whole app.
    pub fn run_on_editor(&self, editor: &mut Editor) -> bool {
        match self.action {
            Action::OnEditor { run, enabled } if enabled(editor) => {
                run(editor);
                true
            }
            _ => false,
        }
    }

    /// Its shortcut as the menus write it ("Ctrl+Shift+Up Arrow") on the system this was built for,
    /// until it is changed; empty when it has none.
    pub fn shortcut_text(&self) -> String {
        let os = OperatingSystem::from_target_os();
        self.shortcut.map(|s| shortcut_text(&s, os)).unwrap_or_default()
    }

    /// The same for the shortcut it has now, on the system the app runs on.
    pub(super) fn shortcut_text_in(&self, ctx: &egui::Context) -> String {
        let keys = shortcuts::of(ctx, self);
        keys.first().map(|s| shortcut_text(s, ctx.os())).unwrap_or_default()
    }

    /// Whether one of its shortcuts was pressed this frame; the key press is used up.
    pub(super) fn pressed(&self, ctx: &egui::Context) -> bool {
        let keys = shortcuts::of(ctx, self);
        ctx.input_mut(|input| {
            let before = input.events.len();
            input.events.retain(|event| {
                // egui gives Ctrl+C, Ctrl+X and Ctrl+V as what they ask for, not as keys.
                let (key, modifiers) = match event {
                    Event::Key { key, pressed: true, modifiers, .. } => (key, modifiers),
                    Event::Copy => (&Key::C, &Modifiers::COMMAND),
                    Event::Cut => (&Key::X, &Modifiers::COMMAND),
                    Event::Paste(_) | Event::PasteImage(_) => (&Key::V, &Modifiers::COMMAND),
                    _ => return true,
                };
                // Exactly these modifiers: Ctrl+Alt+4 is not Ctrl+4, nor Ctrl+Shift+P Ctrl+P.
                !keys.iter().any(|shortcut| {
                    shortcut.logical_key == *key && modifiers.matches_exact(shortcut.modifiers)
                })
            });
            input.events.len() < before
        })
    }
}

/// A shortcut as the original's menus write it, but with Command for Ctrl on a Mac: that is the key
/// to hold there. The settings file has its own way ([`shortcuts::to_text`]), one for all systems.
pub(super) fn shortcut_text(shortcut: &KeyboardShortcut, os: OperatingSystem) -> String {
    let held = shortcut.modifiers;
    let command = if os.is_mac() { "Command+" } else { "Ctrl+" };
    let mut text = String::new();
    for (on, name) in [(held.command, command), (held.alt, "Alt+"), (held.shift, "Shift+")] {
        if on {
            text.push_str(name);
        }
    }
    text.push_str(match shortcut.logical_key {
        Key::ArrowUp => "Up Arrow",
        Key::ArrowDown => "Down Arrow",
        Key::PageUp => "Page Up",
        Key::PageDown => "Page Down",
        Key::Insert => "Ins",
        Key::Delete => "Del",
        key => key.name(),
    });
    text
}

/// One row of a menu.
#[derive(Debug, Clone, Copy)]
pub enum Entry {
    /// A command.
    Command(&'static Command),
    /// A line between groups of commands.
    Line,
    /// A menu that opens beside this one.
    Menu(&'static str, &'static [Entry]),
    /// The recent projects, a command for each; nothing when there are none.
    Recent(&'static [Command]),
    /// The person's own toolbars, a ticked or unticked command for each.
    OwnToolbars(&'static [Command]),
}

/// One menu of the menu bar.
#[derive(Debug, Clone, Copy)]
pub struct Menu {
    /// Its title in the menu bar.
    pub name: &'static str,
    /// Its rows, top to bottom.
    pub entries: &'static [Entry],
}

/// The menus, in the menu bar's order.
pub static MENUS: [Menu; 8] = [
    Menu { name: "File", entries: file::MENU },
    Menu { name: "Edit", entries: edit::MENU },
    Menu { name: "Align", entries: align::MENU },
    Menu { name: "Page", entries: page::MENU },
    Menu { name: "Object", entries: object::MENU },
    Menu { name: "Effects", entries: effects::MENU },
    Menu { name: "View", entries: view::MENU },
    Menu { name: "Help", entries: help::MENU },
];

/// Every command, menu by menu, submenus in place. One that is in two menus comes twice.
pub fn all() -> Vec<&'static Command> {
    fn walk(entries: &'static [Entry], found: &mut Vec<&'static Command>) {
        for entry in entries {
            match entry {
                Entry::Command(command) => found.push(command),
                Entry::Line | Entry::Recent(_) | Entry::OwnToolbars(_) => {}
                Entry::Menu(_, entries) => walk(entries, found),
            }
        }
    }
    let mut found = Vec::new();
    for menu in &MENUS {
        walk(menu.entries, &mut found);
    }
    found
}

/// Run the page editor's commands whose shortcuts were pressed. A greyed one leaves its key alone.
pub(crate) fn run_editor_shortcuts(editor: &mut Editor, ctx: &egui::Context) {
    for command in all() {
        if let Action::OnEditor { run, enabled } = command.action
            && enabled(editor)
            && command.pressed(ctx)
        {
            run(editor);
        }
    }
}

/// Run the app's own commands whose shortcuts were pressed; the page editor runs the others
/// itself ([`run_editor_shortcuts`]).
pub(super) fn run_app_shortcuts(app: &mut App, ctx: &egui::Context) {
    // A text field being typed in keeps its own keys.
    if ctx.text_edit_focused() {
        return;
    }
    for command in all() {
        if let Action::OnApp { run, enabled } = command.action
            && enabled(app)
            && command.pressed(ctx)
        {
            run(app);
        }
    }
}
