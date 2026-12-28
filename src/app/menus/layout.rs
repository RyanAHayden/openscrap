//! What is in the menu bar and in each menu, in what order: the built-in menus as the person
//! changed them, and the menus they made. The rules are in `research/customize.md`.

use std::sync::OnceLock;

use crate::app::commands::{Command, Entry, MENUS};
use crate::app::customize::shortcuts::same;
use crate::app::toolbars::{MENU_BUTTONS, PUBLISH, Tool};

/// The name of the menu bar's own list.
pub const BAR: &str = "";
/// The built-in menu that the Publish button opens.
const PUBLISH_TO: &str = "Publish To";
/// The longest name a menu can have.
const LONGEST_NAME: usize = 40;
/// Before a menu's name in the settings file.
pub(in crate::app) const MENU: &str = "menu ";

/// The menu bar and its menus as they are set. A menu is here once, whatever shows it: a change to
/// it is seen everywhere.
#[derive(Debug, Clone, PartialEq)]
pub struct Menus {
    /// The menu bar's list, then every built-in menu's, then those of the person's own menus.
    lists: Vec<List>,
}

/// What is in one menu, or in the menu bar.
#[derive(Debug, Clone, PartialEq)]
pub struct List {
    pub name: String,
    pub items: Vec<Placed>,
}

/// An item in its menu. A built-in menu keeps its own items that were taken off, hidden, so that
/// one a later version adds can be told from them.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub item: Item,
    pub shown: bool,
}

/// One thing in a menu.
#[derive(Debug, Clone)]
pub enum Item {
    /// A row of the command table. Never an [`Entry::Menu`]: that is an [`Item::Menu`].
    Entry(Entry),
    /// The menu with this name.
    Menu(String),
}

impl PartialEq for Item {
    fn eq(&self, other: &Item) -> bool {
        match (self, other) {
            (Item::Menu(one), Item::Menu(other)) => one == other,
            (Item::Entry(Entry::Command(one)), Item::Entry(Entry::Command(other))) => {
                same(one, other)
            }
            (Item::Entry(one), Item::Entry(other)) => {
                std::mem::discriminant(one) == std::mem::discriminant(other)
            }
            _ => false,
        }
    }
}

impl From<&Entry> for Item {
    fn from(entry: &Entry) -> Item {
        match entry {
            Entry::Menu(name, _) => Item::Menu(name.to_string()),
            entry => Item::Entry(*entry),
        }
    }
}

impl From<Tool> for Item {
    fn from(tool: Tool) -> Item {
        match tool {
            Tool::Button(command, _) => Item::Entry(Entry::Command(command)),
            Tool::Menu(..) => Item::Menu(menu_of(&tool).to_string()),
            Tool::Line => Item::Entry(Entry::Line),
        }
    }
}

/// The name of the menu this toolbar button opens; a button that opens none has none.
pub(in crate::app) fn menu_of(tool: &Tool) -> &'static str {
    match tool {
        Tool::Menu(command, ..) if same(command, &PUBLISH) => PUBLISH_TO,
        Tool::Menu(command, ..) => command.name,
        Tool::Button(..) | Tool::Line => "",
    }
}

impl Item {
    /// The command, when it is one.
    pub(in crate::app) fn command(&self) -> Option<&'static Command> {
        match self {
            Item::Entry(Entry::Command(command)) => Some(command),
            _ => None,
        }
    }

    /// The toolbar button that does the same, if there is one.
    pub(in crate::app) fn tool(&self) -> Option<Tool> {
        match self {
            Item::Entry(Entry::Command(command)) => Some(Tool::for_command(command)),
            Item::Menu(name) => MENU_BUTTONS.iter().find(|tool| menu_of(tool) == name).copied(),
            Item::Entry(_) => None,
        }
    }

    /// What the settings file calls it.
    pub(in crate::app) fn path(&self) -> String {
        match self {
            Item::Menu(name) => format!("{MENU}{name}"),
            Item::Entry(Entry::Command(command)) => Tool::Button(command, "").path(),
            Item::Entry(Entry::Recent(_)) => "recent projects".to_string(),
            Item::Entry(Entry::OwnToolbars(_)) => "own toolbars".to_string(),
            Item::Entry(Entry::Line | Entry::Menu(..)) => Tool::Line.path(),
        }
    }

    /// What the settings file calls this. A menu's name is taken as it is.
    pub(in crate::app) fn from_path(path: &str) -> Option<Item> {
        if let Some(name) = path.strip_prefix(MENU) {
            return Some(Item::Menu(name.trim().to_string()));
        }
        let built_in = first().lists.iter().flat_map(|list| &list.items);
        let known = built_in.map(|placed| &placed.item).find(|item| item.path() == path);
        known.cloned().or_else(|| Tool::from_path(path).map(Item::from))
    }

    fn shown(self) -> Placed {
        Placed { item: self, shown: true }
    }
}

/// The menus as they are at first.
pub(in crate::app) fn first() -> &'static Menus {
    static FIRST: OnceLock<Menus> = OnceLock::new();
    FIRST.get_or_init(|| {
        let bar = MENUS.iter().map(|menu| Item::Menu(menu.name.to_string()).shown());
        let bar = List { name: BAR.to_string(), items: bar.collect() };
        let menus = MENU_BUTTONS.iter().filter_map(|tool| match tool {
            Tool::Menu(_, _, entries) => Some(List {
                name: menu_of(tool).to_string(),
                items: entries.iter().map(|entry| Item::from(entry).shown()).collect(),
            }),
            _ => None,
        });
        Menus { lists: std::iter::once(bar).chain(menus).collect() }
    })
}

impl Default for Menus {
    fn default() -> Menus {
        first().clone()
    }
}

impl List {
    /// The items to see, each with its place.
    pub fn shown(&self) -> impl Iterator<Item = (usize, &Item)> {
        let shown = self.items.iter().enumerate().filter(|(_, placed)| placed.shown);
        shown.map(|(at, placed)| (at, &placed.item))
    }

    fn place_of(&self, item: &Item) -> Option<usize> {
        self.items.iter().position(|placed| placed.item == *item)
    }
}

impl Menus {
    /// Every list: the menu bar's, the built-in menus', then those of the person's own.
    pub fn lists(&self) -> &[List] {
        &self.lists
    }

    /// The menu with this name, or the menu bar.
    pub fn list(&self, name: &str) -> Option<&List> {
        self.lists.iter().find(|list| list.name == name)
    }

    fn list_mut(&mut self, name: &str) -> Option<&mut List> {
        self.lists.iter_mut().find(|list| list.name == name)
    }

    /// The names of the menus in the menu bar, each with its place.
    pub fn in_bar(&self) -> impl Iterator<Item = (usize, &str)> {
        self.lists[0].shown().filter_map(|(at, item)| match item {
            Item::Menu(name) => Some((at, name.as_str())),
            Item::Entry(_) => None,
        })
    }

    /// Whether the person made this menu.
    pub fn is_own(&self, name: &str) -> bool {
        self.list(name).is_some() && first().list(name).is_none()
    }

    /// Why a menu cannot have this name; `now` is the name it has, when it is there already.
    pub fn wrong_name(&self, name: &str, now: Option<&str>) -> Option<String> {
        let name = name.trim();
        if name.is_empty() {
            return Some("Please enter a name for the menu.".to_string());
        }
        if name.chars().count() > LONGEST_NAME {
            return Some(format!("A menu's name can be {LONGEST_NAME} characters long at most."));
        }
        // The settings file has them between names.
        if name.contains(['=', '#', ',']) || name.contains(char::is_control) {
            return Some("A menu's name cannot have = # or , in it.".to_string());
        }
        let lower = name.to_lowercase();
        let mut others = self.lists.iter().filter(|list| Some(list.name.as_str()) != now);
        others
            .any(|list| list.name.to_lowercase() == lower)
            .then(|| format!("There is a menu called \"{name}\" already."))
    }

    /// A name no menu has yet.
    pub fn free_name(&self) -> String {
        let names =
            std::iter::once("New Menu".to_string()).chain((2..).map(|n| format!("New Menu {n}")));
        names.into_iter().find(|name| self.wrong_name(name, None).is_none()).unwrap_or_default()
    }

    /// Whether this menu is `other`, or `other` is to be seen somewhere in it.
    fn leads_to(&self, menu: &str, other: &str) -> bool {
        menu == other
            || self.list(menu).is_some_and(|list| {
                list.shown().any(|(_, item)| match item {
                    Item::Menu(inner) => self.leads_to(inner, other),
                    Item::Entry(_) => false,
                })
            })
    }

    /// Whether this can be put there: the menu bar holds only menus, and no menu is in itself.
    pub fn can_hold(&self, list: &str, item: &Item) -> bool {
        match item {
            Item::Menu(name) => {
                self.list(name).is_some() && (list == BAR || !self.leads_to(name, list))
            }
            Item::Entry(_) => list != BAR,
        }
    }

    /// Put an item in a menu, before the one at this place. One that is there already moves.
    pub fn place(&mut self, list: &str, mut at: usize, item: Item) {
        if !self.can_hold(list, &item) {
            return;
        }
        let Some(list) = self.list_mut(list) else { return };
        if let Some(was) = list.place_of(&item) {
            list.items.remove(was);
            if was < at {
                at -= 1;
            }
        }
        list.items.insert(at.min(list.items.len()), item.shown());
    }

    /// Take an item off a menu. One the menu has at first is only hidden.
    pub fn take_off(&mut self, list: &str, item: &Item) {
        let built_in = first().list(list).is_some_and(|first| first.place_of(item).is_some());
        let Some(list) = self.list_mut(list) else { return };
        let Some(at) = list.place_of(item) else { return };
        if built_in {
            list.items[at].shown = false;
        } else {
            list.items.remove(at);
        }
        self.drop_unused();
    }

    /// Make a menu with nothing in it, there.
    pub fn make(&mut self, list: &str, at: usize, name: &str) {
        let name = name.trim().to_string();
        self.lists.push(List { name: name.clone(), items: Vec::new() });
        self.place(list, at, Item::Menu(name));
    }

    /// Give a menu of the person's own this name.
    pub fn rename(&mut self, old: &str, new: &str) {
        let (is, was) = (new.trim().to_string(), Item::Menu(old.to_string()));
        for list in &mut self.lists {
            if list.name == old {
                list.name.clone_from(&is);
            }
            for placed in list.items.iter_mut().filter(|placed| placed.item == was) {
                placed.item = Item::Menu(is.clone());
            }
        }
    }

    /// Delete a menu of the person's own, and their own menus in it.
    pub fn delete(&mut self, name: &str) {
        let item = Item::Menu(name.to_string());
        for list in &mut self.lists {
            list.items.retain(|placed| placed.item != item);
        }
        self.drop_unused();
    }

    /// Let go of the person's own menus that are nowhere any more.
    fn drop_unused(&mut self) {
        let used = |name: &str| {
            let mut built_in = self.lists.iter().take(first().lists.len());
            built_in.any(|list| self.leads_to(&list.name, name))
        };
        let used: Vec<bool> = self.lists.iter().map(|list| used(&list.name)).collect();
        let mut used = used.into_iter();
        self.lists.retain(|_| used.next().unwrap_or(true));
    }

    /// The menus with these lists in place of their own, as the settings file has them. A list of
    /// no built-in menu is one of the person's own. A built-in menu's item that is not in its list
    /// is new in this version: it goes after the one it follows. Gives back what cannot be there,
    /// with the menu it was in.
    pub(in crate::app) fn restored(found: Vec<List>) -> (Menus, Vec<(String, Item)>) {
        let mut menus = Menus::default();
        for list in &found {
            match menus.list_mut(&list.name) {
                Some(known) => known.items.clear(),
                None => menus.lists.push(List { name: list.name.clone(), items: Vec::new() }),
            }
        }
        let mut wrong = Vec::new();
        for List { name, items } in found {
            let mut all: Vec<Placed> = Vec::new();
            for placed in items {
                let line = placed.item == Item::Entry(Entry::Line);
                if line || all.iter().all(|other| other.item != placed.item) {
                    all.push(placed);
                }
            }
            let mut after = 0;
            let built_in = first().list(&name).map_or(&[][..], |list| &list.items);
            for new in built_in.iter().filter(|new| new.item != Item::Entry(Entry::Line)) {
                let there = all.iter().position(|placed| placed.item == new.item);
                after = 1 + there.unwrap_or_else(|| {
                    all.insert(after, new.clone());
                    after
                });
            }
            for placed in all {
                // One that is hidden is in no menu's way.
                let hidden = !placed.shown && built_in.iter().any(|one| one.item == placed.item);
                if !hidden && !menus.can_hold(&name, &placed.item) {
                    wrong.push((name.clone(), placed.item));
                } else if let Some(list) = menus.list_mut(&name) {
                    list.items.push(placed);
                }
            }
        }
        menus.drop_unused();
        (menus, wrong)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{edit, view};

    fn menu(name: &str) -> Item {
        Item::Menu(name.to_string())
    }

    #[test]
    fn every_item_is_found_by_its_path_and_every_menu_by_its_name() {
        for list in first().lists() {
            for placed in &list.items {
                let path = placed.item.path();
                assert_eq!(Item::from_path(&path).as_ref(), Some(&placed.item), "{path}");
                if let Item::Menu(name) = &placed.item {
                    assert!(first().list(name).is_some(), "{name}");
                }
            }
        }
    }

    #[test]
    fn no_menu_can_be_in_itself() {
        let mut menus = Menus::default();
        menus.make(BAR, 0, "Mine");
        menus.make("Mine", 0, "Inner");
        assert!(!menus.can_hold("Mine", &menu("Mine")));
        assert!(!menus.can_hold("Inner", &menu("Mine")));
        assert!(!menus.can_hold("Arrange", &menu("Edit")));
        assert!(menus.can_hold("Inner", &menu("Edit")) && menus.can_hold(BAR, &menu("Inner")));
        assert!(!menus.can_hold(BAR, &Item::Entry(Entry::Command(&edit::UNDO))));
    }

    #[test]
    fn a_menu_taken_out_can_hold_the_one_it_was_in() {
        let mut menus = Menus::default();
        menus.place(BAR, 0, menu("Arrange"));
        menus.take_off("Edit", &menu("Arrange"));
        menus.place("Arrange", 0, menu("Edit"));
        assert_eq!(menus.list("Arrange").unwrap().place_of(&menu("Edit")), Some(0));
        assert!(!menus.can_hold("Edit", &menu("Arrange")));
        let changed = menus.lists().iter().filter(|list| first().list(&list.name) != Some(list));
        assert_eq!(Menus::restored(changed.cloned().collect()), (menus.clone(), Vec::new()));
    }

    #[test]
    fn a_menu_that_is_nowhere_is_gone_with_those_in_it() {
        let mut menus = Menus::default();
        menus.make("View", 0, "Mine");
        menus.make("Mine", 0, "Inner");
        // View is hidden, not gone: Mine is still in it.
        menus.take_off(BAR, &menu("View"));
        assert!(menus.is_own("Mine") && menus.in_bar().all(|(_, name)| name != "View"));
        menus.delete("Mine");
        assert!(menus.list("Mine").is_none() && menus.list("Inner").is_none());
        menus.place(BAR, 6, menu("View"));
        assert_eq!(menus, Menus::default());
    }

    #[test]
    fn an_item_moves_within_its_menu_both_ways() {
        let mut menus = Menus::default();
        let zoom_in = Item::Entry(Entry::Command(&view::ZOOM_IN));
        menus.place("View", 3, zoom_in.clone());
        assert_eq!(menus.list("View").unwrap().place_of(&zoom_in), Some(2));
        menus.place("View", 0, zoom_in);
        assert_eq!(menus, Menus::default());
    }
}
