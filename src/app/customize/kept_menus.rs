//! The menu bar in the user's settings file: a line for the bar and one for each menu that was
//! changed or made.

use super::kept::{HIDDEN, after, list, parts};
use crate::app::menus::layout::{self, BAR, Item, List, MENU, Menus, Placed};

/// What is in the menu bar.
const MENUS: &str = "menus";

/// Whether a line with this name is about the menus.
pub(super) fn is_ours(name: &str) -> bool {
    name.eq_ignore_ascii_case(MENUS) || after(name, MENU).is_some()
}

/// The lines that say what was changed.
pub(super) fn lines(menus: &Menus) -> impl Iterator<Item = String> {
    let changed = menus.lists().iter().filter(|now| layout::first().list(&now.name) != Some(now));
    changed.map(|changed| {
        let item = |placed: &Placed| {
            format!("{}{}", if placed.shown { "" } else { HIDDEN }, placed.item.path())
        };
        let items: Vec<_> = changed.items.iter().map(item).collect();
        let name = match changed.name.as_str() {
            BAR => MENUS.to_string(),
            name => format!("{MENU}{name}"),
        };
        format!("{name} = {}", items.join(", "))
    })
}

/// The menus in this text, and what in it could not be used.
pub fn from_text(text: &str) -> (Menus, Vec<String>) {
    let mut problems = Vec::new();
    let mut found: Vec<List> = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let Some((name, value)) = parts(line).filter(|(name, _)| is_ours(name)) else { continue };
        let mut wrong = |what: &str| {
            problems.push(format!("settings file, line {}: {name}: {what}", at + 1));
        };
        let mut items = Vec::new();
        for path in list(value) {
            let (path, shown) = match after(path, HIDDEN) {
                Some(path) => (path, false),
                None => (path, true),
            };
            match Item::from_path(path) {
                Some(item) => items.push(Placed { item, shown }),
                None => wrong(&format!("there is no command \"{path}\"")),
            }
        }
        let menu = after(name, MENU).unwrap_or(BAR);
        let same = |list: &&List| list.name.to_lowercase() == menu.to_lowercase();
        let known = layout::first().lists().iter().find(same).map(|list| list.name.clone());
        if known.is_none()
            && let Some(why) = Menus::default().wrong_name(menu, None)
        {
            wrong(&why);
            continue;
        }
        // Of two lines for one menu, the last counts.
        found.retain(|list| !same(&list));
        found.push(List { name: known.unwrap_or_else(|| menu.to_string()), items });
    }
    let (menus, wrong) = Menus::restored(found);
    problems.extend(wrong.into_iter().map(|(menu, item)| {
        let place = if menu == BAR { "the menu bar".to_string() } else { format!("menu {menu}") };
        format!("settings file: \"{}\" cannot be in {place}", item.path())
    }));
    (menus, problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::commands::Entry;
    use crate::app::edit;

    fn text(menus: &Menus) -> String {
        lines(menus).map(|line| format!("{line}\n")).collect()
    }

    #[test]
    fn changed_menus_are_kept_and_unchanged_ones_not_written() {
        assert_eq!(text(&Menus::default()), "");
        let mut menus = Menus::default();
        let undo = Item::Entry(Entry::Command(&edit::UNDO));
        menus.make(BAR, 2, "bar");
        menus.place("bar", 0, undo.clone());
        menus.take_off("Edit", &undo);
        menus.make("bar", 1, "Hidden things");
        menus.place("Hidden things", 0, Item::Menu("Arrange".to_string()));
        menus.take_off(BAR, &Item::Menu("Help".to_string()));
        let text = text(&menus);
        assert_eq!(from_text(&text), (menus, Vec::new()), "{text}");
        assert!(text.contains("menu bar = Edit > Undo, menu Hidden things\n"), "{text}");
    }

    #[test]
    fn what_cannot_be_used_is_said_and_the_rest_counts() {
        let (menus, problems) = from_text(
            "menu Mine = Edit > Undo, Edit > Nothing, menu Lost, menu Mine\n\
             menus = menu Mine, menu File, Edit > Undo\n\
             menu a#b = Edit > Undo\n",
        );
        // Edit > Nothing, the three that cannot be where they are, and a menu with no value.
        assert_eq!(problems.len(), 4, "{problems:?}");
        assert_eq!(menus.list("Mine").unwrap().items.len(), 1);
        assert_eq!(menus.in_bar().next(), Some((0, "Mine")));
        assert_eq!(menus.in_bar().count(), 9, "menus the line does not name are still there");
    }

    #[test]
    fn an_item_the_settings_do_not_know_yet_goes_where_it_belongs() {
        let mut menus = Menus::default();
        menus.take_off("Edit", &Item::Entry(Entry::Command(&edit::REDO)));
        let without = text(&menus).replace("Edit > Undo, ", "");
        assert_eq!(from_text(&without), (menus, Vec::new()), "{without}");
    }
}
