//! The Help window's own text (docs/help.md) on each system: a Mac's says Command where the others
//! say Ctrl, as that is the key to hold there.

use std::cell::RefCell;

use egui::os::OperatingSystem;
use egui::{Key, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::commands::MENUS;
use openscrap::features::Extras;

const TEXT: &str = include_str!("../docs/help.md");

/// Every text on screen.
fn texts(h: &Harness<'_>) -> Vec<String> {
    let labels = h.query_all_by_role(Role::Label);
    labels
        .filter_map(|label| {
            let node = label.accesskit_node();
            node.label().or(node.value()).map(|text| text.to_string())
        })
        .collect()
}

/// The key is called `held` in all of these texts, never by its name on another system.
fn no_other(shown: &[String], held: &str, title: &str) {
    let other = if held == "Ctrl" { "Command+" } else { "Ctrl" };
    let wrong = shown.iter().find(|text| text.contains(other));
    assert_eq!(wrong, None, "{title} should say {held}");
}

/// Open each topic of the help with `os` as the system. Its lines are there, with `held` for Ctrl.
fn every_topic_says(os: OperatingSystem, held: &str) {
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h =
        Harness::builder().with_size(vec2(900.0, 640.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.ctx.set_os(os);
    h.run();
    h.key_press(Key::F1);
    h.run();
    let mut with_ctrl = 0;
    for (at, topic) in TEXT.split("\n## ").skip(1).enumerate() {
        app.borrow_mut().help.page = Some(at);
        h.run();
        let shown = texts(&h);
        let mut lines = topic.lines().filter(|line| !line.is_empty());
        let title = lines.next().unwrap();
        assert!(shown.iter().any(|text| text == title), "{title}, {os:?}");
        for line in lines.filter(|line| line.contains("Ctrl")) {
            with_ctrl += 1;
            let line = line.strip_prefix("- ").unwrap_or(line).replace("Ctrl", held);
            assert!(shown.contains(&line), "{title}, {os:?}: no {line:?}");
        }
        no_other(&shown, held, title);
    }
    assert!(with_ctrl > 0);
    // Then a topic for each menu, with its commands' shortcuts.
    let first = TEXT.split("\n## ").skip(1).count();
    for (at, menu) in MENUS.iter().enumerate() {
        app.borrow_mut().help.page = Some(first + at);
        h.run();
        let shown = texts(&h);
        let title = format!("{} menu", menu.name);
        assert!(shown.contains(&title), "{title}, {os:?}");
        no_other(&shown, held, &title);
    }
}

#[test]
fn a_mac_says_command() {
    every_topic_says(OperatingSystem::Mac, "Command");
}

#[test]
fn other_systems_say_ctrl() {
    for os in [OperatingSystem::Nix, OperatingSystem::Windows] {
        every_topic_says(os, "Ctrl");
    }
}
