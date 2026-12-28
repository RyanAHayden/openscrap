//! Which keys run which command: the command table's, but for those the person changed in the
//! Customize window.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use egui::{Context, Event, Id, Key, KeyboardShortcut, Modifiers};

use crate::app::commands::{Command, Entry, MENUS};
use crate::app::toolbars::PUBLISH;

/// A command that can be put on a toolbar and given shortcuts.
#[derive(Debug, Clone)]
pub struct Listed {
    pub command: &'static Command,
    /// The menu it is in, its category in the Customize window.
    pub category: &'static str,
    /// What the settings file calls it: its menus and its name ("Edit > Arrange > Bring Forward").
    pub path: String,
}

/// Every command of the menus once, menu by menu, and the Publish button's.
pub fn listed() -> &'static [Listed] {
    static LISTED: OnceLock<Vec<Listed>> = OnceLock::new();
    fn walk(entries: &'static [Entry], category: &'static str, under: &str, to: &mut Vec<Listed>) {
        for entry in entries {
            match entry {
                Entry::Command(command) => {
                    if !to.iter().any(|one| same(one.command, command)) {
                        let path = format!("{under} > {}", plain_name(command));
                        to.push(Listed { command, category, path });
                    }
                }
                Entry::Menu(name, entries) => {
                    walk(entries, category, &format!("{under} > {name}"), to);
                }
                Entry::Line | Entry::Recent(_) | Entry::OwnToolbars(_) => {}
            }
        }
    }
    LISTED.get_or_init(|| {
        let mut found = Vec::new();
        for menu in &MENUS {
            walk(menu.entries, menu.name, menu.name, &mut found);
        }
        let path = plain_name(&PUBLISH).to_string();
        found.push(Listed { command: &PUBLISH, category: "File", path });
        found
    })
}

/// A command's name without the dots that say it opens a window.
pub fn plain_name(command: &Command) -> &'static str {
    command.name.trim_end_matches("...")
}

/// Whether these are one command: a right-click menu has some under a name with dots.
pub fn same(one: &Command, other: &Command) -> bool {
    plain_name(one) == plain_name(other) && one.help == other.help
}

/// The shortcuts a command has until they are changed. The first is the one shown.
fn defaults(command: &Command) -> Vec<KeyboardShortcut> {
    [command.shortcut, command.also].into_iter().flatten().collect()
}

/// The shortcuts in force.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shortcuts {
    /// The commands whose shortcuts are not the table's, by their place in [`listed`].
    changed: BTreeMap<usize, Vec<KeyboardShortcut>>,
}

impl Shortcuts {
    /// This command's shortcuts, the one its menu shows first.
    pub fn of(&self, command: &Command) -> Vec<KeyboardShortcut> {
        // Most often nothing was changed: no need to look the command up.
        let changed = self.changed.iter().find(|(at, _)| same(listed()[**at].command, command));
        changed.map_or_else(|| defaults(command), |(_, keys)| keys.clone())
    }

    /// The command this shortcut runs.
    pub fn holder(&self, shortcut: KeyboardShortcut) -> Option<&'static Command> {
        let mut commands = listed().iter().map(|one| one.command);
        commands.find(|command| self.of(command).contains(&shortcut))
    }

    /// Give a command these shortcuts and no others.
    pub fn set(&mut self, command: &Command, keys: Vec<KeyboardShortcut>) {
        let Some(at) = listed().iter().position(|one| same(one.command, command)) else { return };
        if keys == defaults(command) {
            self.changed.remove(&at);
        } else {
            self.changed.insert(at, keys);
        }
    }

    /// Give a command one more shortcut, taken from the command that had it.
    pub fn assign(&mut self, command: &Command, shortcut: KeyboardShortcut) {
        while let Some(holder) = self.holder(shortcut).filter(|holder| !same(holder, command)) {
            self.remove(holder, shortcut);
        }
        let mut keys = self.of(command);
        if !keys.contains(&shortcut) {
            keys.push(shortcut);
            self.set(command, keys);
        }
    }

    /// Take a shortcut from a command.
    pub fn remove(&mut self, command: &Command, shortcut: KeyboardShortcut) {
        let mut keys = self.of(command);
        keys.retain(|key| *key != shortcut);
        self.set(command, keys);
    }

    /// The commands whose shortcuts were changed, and what they are now.
    pub fn changed(&self) -> impl Iterator<Item = (&'static Listed, &[KeyboardShortcut])> {
        self.changed.iter().map(|(at, keys)| (&listed()[*at], keys.as_slice()))
    }
}

fn in_force() -> Id {
    Id::unique("shortcuts in force")
}

/// Put these shortcuts in force: from now on [`of`] gives them.
pub(in crate::app) fn use_in(ctx: &Context, shortcuts: &Arc<Shortcuts>) {
    ctx.data_mut(|data| data.insert_temp(in_force(), shortcuts.clone()));
}

/// The shortcuts in force for this command: the table's when there is no app around the page
/// editor.
pub(crate) fn of(ctx: &Context, command: &Command) -> Vec<KeyboardShortcut> {
    let shortcuts = ctx.data(|data| data.get_temp::<Arc<Shortcuts>>(in_force()));
    shortcuts.map_or_else(|| defaults(command), |shortcuts| shortcuts.of(command))
}

/// The shortcut this event is a press of, if it can be one. `Err` says why it cannot.
pub(super) fn pressed(event: &Event) -> Option<Result<KeyboardShortcut, &'static str>> {
    let (key, held) = match event {
        Event::Key { key, pressed: true, modifiers, .. } => (*key, *modifiers),
        // egui gives these for the keys.
        Event::Copy => (Key::C, Modifiers::COMMAND),
        Event::Cut => (Key::X, Modifiers::COMMAND),
        Event::Paste(_) | Event::PasteImage(_) => (Key::V, Modifiers::COMMAND),
        _ => return None,
    };
    Some(checked(key, held))
}

/// These keys as a shortcut, when no part of the app needs them for itself.
fn checked(key: Key, held: Modifiers) -> Result<KeyboardShortcut, &'static str> {
    if held.ctrl && !held.command {
        return Err("Hold Command, not Control.");
    }
    let bare = !held.command && !held.alt;
    let arrow = matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight);
    if bare && arrow {
        return Err("The arrow keys move the selected objects.");
    }
    if bare && matches!(key, Key::Escape | Key::Enter | Key::Space) {
        return Err("Escape, Enter and Space answer windows and press buttons.");
    }
    let mut modifiers = if held.command { Modifiers::COMMAND } else { Modifiers::NONE };
    modifiers.alt = held.alt;
    modifiers.shift = held.shift;
    Ok(KeyboardShortcut::new(modifiers, key))
}

/// A shortcut as the settings file has it ("Ctrl+Shift+PageUp"): the same on every system, with
/// "Ctrl" on a Mac too.
pub(super) fn to_text(shortcut: &KeyboardShortcut) -> String {
    let held = shortcut.modifiers;
    let names = [(held.command, "Ctrl+"), (held.alt, "Alt+"), (held.shift, "Shift+")];
    let mut text: String = names.iter().filter(|(on, _)| *on).map(|(_, name)| *name).collect();
    text.push_str(shortcut.logical_key.name());
    text
}

/// The shortcut the settings file has as this.
pub(super) fn from_text(text: &str) -> Option<KeyboardShortcut> {
    let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
    let key = Key::from_name(parts.pop()?)?;
    let mut held = Modifiers::NONE;
    for part in parts {
        match part.to_lowercase().as_str() {
            "ctrl" => held = held.plus(Modifiers::COMMAND),
            "alt" => held.alt = true,
            "shift" => held.shift = true,
            _ => return None,
        }
    }
    checked(key, held).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_path_and_a_name_of_its_own() {
        for (at, one) in listed().iter().enumerate() {
            for other in &listed()[at + 1..] {
                assert_ne!(one.path, other.path);
                assert!(!same(one.command, other.command), "{}", one.path);
            }
            assert!(!one.path.contains(['=', '#', ',']), "{}", one.path);
        }
    }

    #[test]
    fn every_shortcut_is_kept_as_text() {
        for one in listed() {
            for key in defaults(one.command) {
                assert_eq!(from_text(&to_text(&key)), Some(key), "{}", one.path);
            }
        }
        for key in Key::ALL {
            let shortcut = KeyboardShortcut::new(Modifiers::COMMAND, *key);
            let text = to_text(&shortcut);
            assert_eq!(from_text(&text), Some(shortcut), "{text}");
            assert!(!text.contains(['=', '#', ',']), "{text}");
        }
        for wrong in ["", "Ctrl+", "Hyper+A", "Up", "Enter", "Ctrl+Nothing"] {
            assert_eq!(from_text(wrong), None, "{wrong}");
        }
    }
}
