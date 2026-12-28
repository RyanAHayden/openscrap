//! What is on each toolbar, in what order, and which toolbars and buttons are shown: the built-in
//! three and the person's own.

use super::{ALIGN, COMMON, MENU_BUTTONS, PUBLISH, STANDARD, Tool, publish_button};
use crate::app::App;
use crate::app::commands::Command;
use crate::app::customize::shortcuts::{listed, plain_name, same};

/// The built-in toolbars' names and what is on them. They come first in [`Toolbars::bars`].
pub const BUILT_IN: [(&str, &[Tool]); 3] =
    [("Standard", STANDARD), ("Common", COMMON), ("Align", ALIGN)];
/// How many toolbars of their own a person can have.
pub const MOST_OWN: usize = 10;
/// The longest name a toolbar can have.
const LONGEST_NAME: usize = 40;

/// The toolbars as they are set.
#[derive(Debug, Clone, PartialEq)]
pub struct Toolbars {
    /// Whether each built-in toolbar is shown.
    pub standard: bool,
    pub common: bool,
    pub align: bool,
    /// Standard, Common and Align, then the person's own.
    pub bars: Vec<Bar>,
    pub large_icons: bool,
    /// Whether a button under the pointer shows its tooltip, and its shortcut in it.
    pub tips: bool,
    pub keys_in_tips: bool,
}

/// One toolbar.
#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    pub name: String,
    pub tools: Vec<Placed>,
    /// Whether it is shown, when it is the person's own.
    shown: bool,
}

/// A button on a toolbar, or a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub tool: Tool,
    pub shown: bool,
}

impl Default for Toolbars {
    /// As in the original: Standard and Common shown, Align not.
    fn default() -> Toolbars {
        let bar = |(name, tools): (&str, &[Tool])| Bar {
            name: name.to_string(),
            tools: all_shown(tools),
            shown: true,
        };
        Toolbars {
            standard: true,
            common: true,
            align: false,
            bars: BUILT_IN.map(bar).to_vec(),
            large_icons: false,
            tips: true,
            keys_in_tips: false,
        }
    }
}

fn all_shown(tools: &[Tool]) -> Vec<Placed> {
    tools.iter().map(|tool| Placed { tool: *tool, shown: true }).collect()
}

impl PartialEq for Tool {
    fn eq(&self, other: &Tool) -> bool {
        match (self, other) {
            (Tool::Button(one, _), Tool::Button(other, _))
            | (Tool::Menu(one, ..), Tool::Menu(other, ..)) => same(one, other),
            (Tool::Line, Tool::Line) => true,
            _ => false,
        }
    }
}

impl Tool {
    /// The button for this command, with the tooltip it has on a built-in toolbar.
    pub fn for_command(command: &'static Command) -> Tool {
        if same(command, &PUBLISH) {
            return publish_button();
        }
        let built_in = BUILT_IN.iter().flat_map(|(_, tools)| tools.iter());
        let known = built_in.copied().find(|tool| *tool == Tool::Button(command, ""));
        known.unwrap_or(Tool::Button(command, plain_name(command)))
    }

    /// The command that gives its icon, name and shortcut. A line has none.
    pub fn command(&self) -> Option<&'static Command> {
        match self {
            Tool::Button(command, _) | Tool::Menu(command, ..) => Some(command),
            Tool::Line => None,
        }
    }

    /// What the settings file calls it.
    pub fn path(&self) -> String {
        match self {
            Tool::Line => "|".to_string(),
            Tool::Menu(command, ..) if !same(command, &PUBLISH) => {
                format!("menu {}", command.name)
            }
            Tool::Menu(command, ..) | Tool::Button(command, _) => {
                let found = listed().iter().find(|one| same(one.command, command));
                found.map(|one| one.path.clone()).unwrap_or_default()
            }
        }
    }

    /// What the settings file calls this.
    pub fn from_path(path: &str) -> Option<Tool> {
        if path == "|" {
            return Some(Tool::Line);
        }
        if let Some(menu) = MENU_BUTTONS.iter().find(|tool| tool.path() == path) {
            return Some(*menu);
        }
        let found = listed().iter().find(|one| one.path == path)?;
        Some(Tool::for_command(found.command))
    }
}

impl Toolbars {
    pub fn is_shown(&self, bar: usize) -> bool {
        match bar {
            0 => self.standard,
            1 => self.common,
            2 => self.align,
            _ => self.bars.get(bar).is_some_and(|bar| bar.shown),
        }
    }

    pub fn show(&mut self, bar: usize, shown: bool) {
        match bar {
            0 => self.standard = shown,
            1 => self.common = shown,
            2 => self.align = shown,
            _ => {
                if let Some(bar) = self.bars.get_mut(bar) {
                    bar.shown = shown;
                }
            }
        }
    }

    /// The names of the person's own toolbars.
    pub fn own_names(&self) -> impl Iterator<Item = &str> {
        self.bars.iter().skip(BUILT_IN.len()).map(|bar| bar.name.as_str())
    }

    /// Why a toolbar cannot have this name; `bar` is the one that would get it, when it is there
    /// already.
    pub fn wrong_name(&self, name: &str, bar: Option<usize>) -> Option<String> {
        let name = name.trim();
        if name.is_empty() {
            return Some("Please enter a name for the toolbar.".to_string());
        }
        if name.chars().count() > LONGEST_NAME {
            return Some(format!(
                "A toolbar's name can be {LONGEST_NAME} characters long at most."
            ));
        }
        // The settings file has them between names.
        if name.contains(['=', '#', ',']) || name.contains(char::is_control) {
            return Some("A toolbar's name cannot have = # or , in it.".to_string());
        }
        let lower = name.to_lowercase();
        let taken =
            |(at, other): (usize, &Bar)| Some(at) != bar && other.name.to_lowercase() == lower;
        if lower == "menu bar" || self.bars.iter().enumerate().any(taken) {
            return Some(format!("There is a toolbar called \"{name}\" already."));
        }
        None
    }

    /// Whether another toolbar can be made.
    pub fn has_room(&self) -> bool {
        self.bars.len() < BUILT_IN.len() + MOST_OWN
    }

    /// Make a toolbar with nothing on it, and show it.
    pub fn add(&mut self, name: &str) {
        self.bars.push(Bar { name: name.trim().to_string(), tools: Vec::new(), shown: true });
    }

    /// Put a button on a toolbar, before the one at this place. One that is there already moves.
    pub fn place(&mut self, bar: usize, mut at: usize, tool: Tool) {
        let Some(bar) = self.bars.get_mut(bar) else { return };
        if let Some(was) = bar.tools.iter().position(|placed| placed.tool == tool) {
            bar.tools.remove(was);
            if was < at {
                at -= 1;
            }
        }
        bar.tools.insert(at.min(bar.tools.len()), Placed { tool, shown: true });
    }

    /// Take a button off a toolbar. A built-in toolbar's own is only hidden, so Add or Remove
    /// Buttons can bring it back.
    pub fn take_off(&mut self, bar: usize, tool: Tool) {
        let own = BUILT_IN.get(bar).is_some_and(|(_, tools)| tools.contains(&tool));
        let Some(bar) = self.bars.get_mut(bar) else { return };
        let Some(at) = bar.tools.iter().position(|placed| placed.tool == tool) else { return };
        if own {
            bar.tools[at].shown = false;
        } else {
            bar.tools.remove(at);
        }
    }

    /// Put the buttons of a built-in toolbar back as they were at first.
    pub fn reset(&mut self, bar: usize) {
        if let Some((_, tools)) = BUILT_IN.get(bar) {
            self.bars[bar].tools = all_shown(tools);
        }
    }

    /// Give a toolbar these buttons, as the settings file has them. A built-in toolbar's button
    /// that is not among them is new in this version: it goes after the one it follows.
    pub(in crate::app) fn restore(&mut self, bar: usize, mut tools: Vec<Placed>) {
        let built_in = BUILT_IN.get(bar).map_or(&[][..], |(_, tools)| tools);
        let mut after = 0;
        for tool in built_in.iter().filter(|tool| **tool != Tool::Line) {
            let there = tools.iter().position(|placed| placed.tool == *tool);
            after = 1 + there.unwrap_or_else(|| {
                tools.insert(after, Placed { tool: *tool, shown: true });
                after
            });
        }
        if let Some(bar) = self.bars.get_mut(bar) {
            bar.tools = tools;
        }
    }
}

/// The rows of View > Toolbars for the person's own toolbars, first to last. A row is shown while
/// there is a toolbar for it, under that toolbar's name.
pub static OWN_ROWS: [Command; MOST_OWN] = [
    row::<0>(),
    row::<1>(),
    row::<2>(),
    row::<3>(),
    row::<4>(),
    row::<5>(),
    row::<6>(),
    row::<7>(),
    row::<8>(),
    row::<9>(),
];

const fn row<const AT: usize>() -> Command {
    Command::new("Own toolbar", "Show or hide this toolbar of your own")
        .on_app(toggle::<AT>, |app| BUILT_IN.len() + AT < app.toolbars.bars.len())
        .ticked(|app| app.toolbars.is_shown(BUILT_IN.len() + AT))
}

fn toggle<const AT: usize>(app: &mut App) {
    let bar = BUILT_IN.len() + AT;
    let shown = app.toolbars.is_shown(bar);
    app.toolbars.show(bar, !shown);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::file;

    #[test]
    fn every_button_is_found_by_its_path() {
        let menus = MENU_BUTTONS.iter().copied();
        let commands = listed().iter().map(|one| Tool::for_command(one.command));
        for tool in menus.chain(commands).chain([Tool::Line]) {
            assert_eq!(Tool::from_path(&tool.path()), Some(tool), "{}", tool.path());
        }
    }

    #[test]
    fn a_button_the_settings_do_not_know_yet_goes_where_it_belongs() {
        let mut toolbars = Toolbars::default();
        let whole = toolbars.bars[0].tools.clone();
        let mut without = whole.clone();
        without.remove(1);
        toolbars.restore(0, without);
        assert_eq!(toolbars.bars[0].tools, whole);
    }

    #[test]
    fn a_button_moves_within_its_toolbar_both_ways() {
        let mut toolbars = Toolbars::default();
        let new = Tool::for_command(&file::NEW);
        toolbars.place(0, 3, new);
        assert!(toolbars.bars[0].tools[2].tool == new);
        toolbars.place(0, 0, new);
        assert_eq!(toolbars, Toolbars::default());
    }
}
