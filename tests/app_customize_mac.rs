//! The Keyboard tab of the Customize window with a Mac's keys: Control without Command is refused,
//! and Command keys are taken and run their command. Shortcuts are written with Command there, and
//! with Ctrl elsewhere and in the settings file. The rules are in research/customize.md.

use std::cell::RefCell;

use egui::os::OperatingSystem;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::toolbars::CUSTOMIZE;
use openscrap::features::Extras;

/// Command held on a Mac, as the window tells of it: Control is its own key.
const COMMAND: Modifiers =
    Modifiers { alt: false, ctrl: false, shift: false, mac_cmd: true, command: true };
/// Control held on a Mac: `command` is not set, as it is elsewhere.
const CONTROL: Modifiers =
    Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: false, command: false };

const REFUSED: &str = "Hold Command, not Control.";

fn pick(h: &mut Harness<'_>, role: Role, name: &str) {
    let named = h.query_all_by_role_and_label(role, name).last();
    named.unwrap_or_else(|| panic!("no {role:?} {name}")).click();
    h.run();
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn captions(app: &RefCell<App>) -> usize {
    app.borrow().editor.page.items().len()
}

#[test]
fn control_alone_is_refused_and_command_is_taken() {
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.ctx.set_os(OperatingSystem::Mac);
    h.run();
    assert!(CUSTOMIZE.run(&mut app.borrow_mut()));
    h.run();
    pick(&mut h, Role::Tab, "Keyboard");
    pick(&mut h, Role::ComboBox, "Category: File");
    pick(&mut h, Role::Button, "Object");
    pick(&mut h, Role::ListBoxOption, "Caption");
    pick(&mut h, Role::TextInput, "Press new shortcut key:");

    let assign = |h: &Harness<'_>| {
        !h.get_by_role_and_label(Role::Button, "Assign").accesskit_node().is_disabled()
    };
    for held in [CONTROL, CONTROL | Modifiers::SHIFT, CONTROL | Modifiers::ALT] {
        key(&mut h, held, Key::K);
        assert!(h.query_by_label(REFUSED).is_some(), "{held:?}");
        assert!(!assign(&h), "{held:?}");
    }

    key(&mut h, COMMAND, Key::K);
    assert!(h.query_by_label(REFUSED).is_none());
    assert!(assign(&h));
    pick(&mut h, Role::Button, "Assign");
    pick(&mut h, Role::Button, "Close");

    // Command runs it, Control does not: Caption opens a window, and OK there adds the caption.
    key(&mut h, CONTROL, Key::K);
    assert!(h.query_by_role_and_label(Role::Button, "OK").is_none());
    key(&mut h, COMMAND, Key::K);
    pick(&mut h, Role::Button, "OK");
    assert_eq!(captions(&app), 1);
}

/// Give Caption the shortcut Command+Shift+K in the Customize window, and look for it on screen:
/// in the box, Key assignments, a tooltip and the Object menu. `held` is how it is written.
fn shows_command_as(os: OperatingSystem, command: Modifiers, held: &str) {
    let folder = std::env::temp_dir().join(format!("openscrap-keys-{}-{os:?}", std::process::id()));
    let settings = folder.join("settings");
    let mut app = App::blank(Extras::none());
    app.settings = Some(settings.clone());
    app.toolbars.keys_in_tips = true;
    let app = RefCell::new(app);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.ctx.set_os(os);
    h.run();
    assert!(CUSTOMIZE.run(&mut app.borrow_mut()));
    h.run();
    pick(&mut h, Role::Tab, "Keyboard");
    pick(&mut h, Role::ComboBox, "Category: File");
    pick(&mut h, Role::Button, "Object");
    pick(&mut h, Role::ListBoxOption, "Caption");
    let row = |h: &Harness<'_>, keys: &str| {
        h.query_by_role_and_label(Role::ListBoxOption, &format!("{held}+{keys}")).is_some()
    };
    assert!(row(&h, "4"), "Key assignments, {os:?}");
    pick(&mut h, Role::TextInput, "Press new shortcut key:");
    key(&mut h, command | Modifiers::SHIFT, Key::K);
    let shown = h.get_by_role_and_label(Role::TextInput, "Press new shortcut key:");
    assert_eq!(shown.accesskit_node().value(), Some(format!("{held}+Shift+K")), "{os:?}");
    pick(&mut h, Role::Button, "Assign");
    assert!(row(&h, "Shift+K"), "Key assignments, {os:?}");
    pick(&mut h, Role::Button, "Close");

    let new = h.query_all_by_role_and_label(Role::Button, "New").next().unwrap().rect().center();
    h.hover_at(new);
    h.run_steps(60);
    let tip = format!("New ({held}+N)");
    assert!(h.query_by_role_and_label(Role::Label, &tip).is_some(), "{tip}, {os:?}");

    pick(&mut h, Role::Button, "Object");
    let row = h.get_by_role_and_label(Role::MenuItem, "Caption");
    let shown = row.accesskit_node().data().keyboard_shortcut().map(str::to_string);
    assert_eq!(shown, Some(format!("{held}+4")), "{os:?}");

    // The settings file is the same on every system.
    let kept = std::fs::read_to_string(&settings).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(kept.contains("shortcut Object > Caption = Ctrl+4, Ctrl+Shift+K\n"), "{kept}");
}

#[test]
fn a_mac_shows_command_and_keeps_ctrl_in_the_settings_file() {
    shows_command_as(OperatingSystem::Mac, COMMAND, "Command");
}

#[test]
fn other_systems_show_ctrl() {
    for os in [OperatingSystem::Nix, OperatingSystem::Windows] {
        shows_command_as(os, Modifiers::CTRL | Modifiers::COMMAND, "Ctrl");
    }
}
