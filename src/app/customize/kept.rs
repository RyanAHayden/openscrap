//! The toolbars, menus and shortcuts in the user's settings file: a line `name = value` for each thing
//! that was changed. The file's other lines are left as they are.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::kept_menus;
use super::shortcuts::{self, Shortcuts, listed};
use crate::app::menus::layout::Menus;
use crate::app::save::replace_file;
use crate::app::toolbars::Tool;
use crate::app::toolbars::bars::{BUILT_IN, MOST_OWN, Placed, Toolbars};

const SHOWN: &str = "toolbars shown";
/// Then the toolbar's name: what is on it.
const BAR: &str = "toolbar ";
/// Then the command: its shortcuts.
const SHORTCUT: &str = "shortcut ";
/// Before a button that is on its toolbar, but hidden.
pub(super) const HIDDEN: &str = "hidden ";
const LARGE: &str = "large toolbar icons";
// Not "toolbar tips": that is a toolbar called "tips".
const TIPS: &str = "show toolbar tips";
const KEYS_IN_TIPS: &str = "shortcuts in toolbar tips";

/// The lines that say what was changed.
fn lines(toolbars: &Toolbars, keys: &Shortcuts, menus: &Menus) -> Vec<String> {
    let first = Toolbars::default();
    let mut lines = Vec::new();
    for (at, bar) in toolbars.bars.iter().enumerate() {
        if first.bars.get(at) != Some(bar) {
            let tool = |placed: &Placed| {
                let hidden = if placed.shown { "" } else { HIDDEN };
                format!("{hidden}{}", placed.tool.path())
            };
            let tools: Vec<_> = bar.tools.iter().map(tool).collect();
            lines.push(format!("{BAR}{} = {}", bar.name, tools.join(", ")));
        }
    }
    let shown = |toolbars: &Toolbars| {
        let bars = toolbars.bars.iter().enumerate();
        let names: Vec<_> = bars
            .filter(|(at, _)| toolbars.is_shown(*at))
            .map(|(_, bar)| bar.name.clone())
            .collect();
        names.join(", ")
    };
    // One of the person's own that is hidden is on a line above, and not on this one.
    if shown(toolbars) != shown(&first) || toolbars.bars.len() > BUILT_IN.len() {
        lines.push(format!("{SHOWN} = {}", shown(toolbars)));
    }
    for (name, now, first) in [
        (LARGE, toolbars.large_icons, first.large_icons),
        (TIPS, toolbars.tips, first.tips),
        (KEYS_IN_TIPS, toolbars.keys_in_tips, first.keys_in_tips),
    ] {
        if now != first {
            lines.push(format!("{name} = {}", if now { "yes" } else { "no" }));
        }
    }
    lines.extend(kept_menus::lines(menus));
    for (one, keys) in keys.changed() {
        let keys: Vec<_> = keys.iter().map(shortcuts::to_text).collect();
        lines.push(format!("{SHORTCUT}{} = {}", one.path, keys.join(", ")));
    }
    lines
}

/// A line's name and value, without a comment after them.
pub(super) fn parts(line: &str) -> Option<(&str, &str)> {
    let (name, value) = line.split('#').next()?.split_once('=')?;
    Some((name.trim(), value.trim()))
}

/// What this name starts with, whatever its letters' size, taken off it.
pub(super) fn after<'a>(name: &'a str, start: &str) -> Option<&'a str> {
    let (first, rest) = name.split_at_checked(start.len())?;
    first.eq_ignore_ascii_case(start).then_some(rest.trim())
}

/// Whether a line with this name is about the toolbars or shortcuts.
fn is_ours(name: &str) -> bool {
    [SHOWN, LARGE, TIPS, KEYS_IN_TIPS].iter().any(|one| one.eq_ignore_ascii_case(name))
        || [BAR, SHORTCUT].iter().any(|start| after(name, start).is_some())
}

/// The things between the commas.
pub(super) fn list(value: &str) -> impl Iterator<Item = &str> {
    value.split(',').map(str::trim).filter(|one| !one.is_empty())
}

/// The toolbars and shortcuts in this text, and what in it could not be used.
pub fn from_text(text: &str) -> (Toolbars, Shortcuts, Vec<String>) {
    let (mut toolbars, mut keys) = (Toolbars::default(), Shortcuts::default());
    let mut problems = Vec::new();
    let mut shown = None;
    let mut changed = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let Some((name, value)) = parts(line).filter(|(name, _)| is_ours(name)) else { continue };
        let mut wrong = |what: &str| {
            problems.push(format!("settings file, line {}: {name}: {what}", at + 1));
        };
        if let Some(path) = after(name, SHORTCUT) {
            let Some(one) = listed().iter().find(|one| one.path.eq_ignore_ascii_case(path)) else {
                wrong("there is no such command");
                continue;
            };
            let mut found = Vec::new();
            for text in list(value) {
                match shortcuts::from_text(text) {
                    Some(key) => found.push(key),
                    None => wrong(&format!("\"{text}\" cannot be a shortcut")),
                }
            }
            changed.push((one.command, found));
        } else if name.eq_ignore_ascii_case(SHOWN) {
            shown = Some((at, value));
        } else if let Some(bar_name) = after(name, BAR) {
            let mut tools: Vec<Placed> = Vec::new();
            for path in list(value) {
                let (path, shown) = match after(path, HIDDEN) {
                    Some(path) => (path, false),
                    None => (path, true),
                };
                match Tool::from_path(path) {
                    Some(tool) if tool == Tool::Line || tools.iter().all(|t| t.tool != tool) => {
                        tools.push(Placed { tool, shown });
                    }
                    Some(_) => {}
                    None => wrong(&format!("there is no button \"{path}\"")),
                }
            }
            let known = toolbars.bars.iter().position(|b| b.name.eq_ignore_ascii_case(bar_name));
            if let Some(bar) = known {
                toolbars.restore(bar, tools);
            } else if !toolbars.has_room() {
                wrong(&format!("there can be {MOST_OWN} toolbars of your own at most"));
            } else if let Some(why) = toolbars.wrong_name(bar_name, None) {
                wrong(&why);
            } else {
                toolbars.add(bar_name);
                toolbars.restore(toolbars.bars.len() - 1, tools);
            }
        } else {
            let set = match value.to_lowercase().as_str() {
                "yes" => true,
                "no" => false,
                _ => {
                    wrong(&format!("cannot be \"{value}\""));
                    continue;
                }
            };
            if name.eq_ignore_ascii_case(LARGE) {
                toolbars.large_icons = set;
            } else if name.eq_ignore_ascii_case(TIPS) {
                toolbars.tips = set;
            } else {
                toolbars.keys_in_tips = set;
            }
        }
    }
    // First all the commands that lost a shortcut, then those that got one.
    for (command, _) in &changed {
        keys.set(command, Vec::new());
    }
    for (command, found) in changed {
        keys.set(command, Vec::new());
        for key in &found {
            keys.assign(command, *key);
        }
        if found.is_empty() {
            keys.set(command, found);
        }
    }
    if let Some((at, value)) = shown {
        (0..toolbars.bars.len()).for_each(|bar| toolbars.show(bar, false));
        for name in list(value) {
            match toolbars.bars.iter().position(|bar| bar.name.eq_ignore_ascii_case(name)) {
                Some(bar) => toolbars.show(bar, true),
                None => problems.push(format!(
                    "settings file, line {}: {SHOWN}: there is no toolbar \"{name}\"",
                    at + 1
                )),
            }
        }
    }
    (toolbars, keys, problems)
}

/// This text with these toolbars, menus and shortcuts in it in place of those it had.
pub fn with(text: &str, toolbars: &Toolbars, keys: &Shortcuts, menus: &Menus) -> String {
    let new = lines(toolbars, keys, menus);
    // A command this version does not have may be a later one's: its line stays.
    let known = |name: &str| {
        after(name, SHORTCUT)
            .is_none_or(|path| listed().iter().any(|one| one.path.eq_ignore_ascii_case(path)))
    };
    let ours = |line: &&str| {
        parts(line)
            .is_some_and(|(name, _)| (is_ours(name) && known(name)) || kept_menus::is_ours(name))
    };
    if text.lines().filter(ours).eq(new.iter().map(String::as_str)) {
        return text.to_string();
    }
    let others = text.lines().filter(|line| !ours(line));
    others.chain(new.iter().map(String::as_str)).map(|line| format!("{line}\n")).collect()
}

/// Keep these toolbars, menus and shortcuts in this settings file.
pub(super) fn write(
    file: &Path,
    toolbars: &Toolbars,
    keys: &Shortcuts,
    menus: &Menus,
) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{}: {e}", file.display());
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(at(e)),
    };
    let new = with(&text, toolbars, keys, menus);
    if new == text {
        return Ok(());
    }
    fs::create_dir_all(file.parent().unwrap_or(Path::new(""))).map_err(at)?;
    replace_file(file, new.as_bytes()).map_err(at)
}

#[cfg(test)]
mod tests {
    use egui::{Key, KeyboardShortcut, Modifiers};

    use super::*;
    use crate::app::{edit, file, view};

    #[test]
    fn everything_that_can_be_changed_is_kept() {
        let mut toolbars = Toolbars::default();
        toolbars.take_off(0, Tool::for_command(&file::NEW));
        toolbars.add("My tools");
        toolbars.place(3, 0, Tool::for_command(&view::ZOOM_IN));
        toolbars.place(3, 0, crate::app::toolbars::MENU_BUTTONS[1]);
        toolbars.add("Hidden one");
        toolbars.show(4, false);
        toolbars.show(1, false);
        (toolbars.large_icons, toolbars.tips, toolbars.keys_in_tips) = (true, false, true);
        let mut keys = Shortcuts::default();
        // Undo's key goes to New, and New's to Undo; Redo has none.
        let ctrl = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
        keys.assign(&file::NEW, ctrl(Key::Z));
        keys.assign(&edit::UNDO, ctrl(Key::N));
        keys.set(&edit::REDO, Vec::new());

        let start = "# mine\nextras = a\nundo levels = 20\n";
        let mut menus = Menus::default();
        menus.make("File", 0, "Mine");
        let text = with(start, &toolbars, &keys, &menus);
        assert!(text.starts_with(start), "{text}");
        let read = from_text(&text);
        assert_eq!(read, (toolbars.clone(), keys.clone(), Vec::new()), "{text}");
        assert_eq!(kept_menus::from_text(&text), (menus.clone(), Vec::new()), "{text}");
        assert_eq!(with(&text, &toolbars, &keys, &menus), text);
        assert_eq!(
            with(&text, &Toolbars::default(), &Shortcuts::default(), &Menus::default()),
            start
        );
    }

    #[test]
    fn what_cannot_be_used_is_said_and_the_rest_counts() {
        let text = "toolbar Standard = File > New, File > Nothing\n\
                    shortcut Edit > Undo = Ctrl+Nothing, Ctrl+U\n\
                    shortcut Edit > Nothing = Ctrl+J\n\
                    toolbars shown = Align, Nothing\n\
                    show toolbar tips = maybe\n";
        let (toolbars, keys, problems) = from_text(text);
        assert_eq!(problems.len(), 5, "{problems:?}");
        assert!(toolbars.align && !toolbars.standard && toolbars.tips);
        let undo = KeyboardShortcut::new(Modifiers::COMMAND, Key::U);
        assert_eq!(keys.of(&edit::UNDO), [undo]);
        let kept = with(text, &Toolbars::default(), &Shortcuts::default(), &Menus::default());
        assert_eq!(kept, "shortcut Edit > Nothing = Ctrl+J\n", "a later version's may be");
    }
}
