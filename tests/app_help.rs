//! The Help menu: the Help window and its topics, the About box, and the User's Guide of the
//! user's own install.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::{Entry, MENUS, all};
use openscrap::app::{App, help};
use openscrap::features::Extras;

const WINDOW: egui::Vec2 = vec2(900.0, 640.0);

fn blank() -> RefCell<App> {
    RefCell::new(App::blank(Extras::none()))
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder().with_size(WINDOW).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn press(h: &mut Harness<'_>, key: Key) {
    h.key_press(key);
    h.run();
}

/// Pick an item of the Help menu. The Help toolbar button is under the menu bar's title.
fn pick(h: &mut Harness<'_>, item: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, "Help");
    named.min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    h.run();
    h.get_by_role_and_label(Role::MenuItem, item).click();
    h.run();
}

/// Whether these words are on screen, in a text of their own.
fn says(h: &Harness<'_>, words: &str) -> bool {
    h.query_all_by_role(Role::Label).any(|label| {
        let node = label.accesskit_node();
        node.label().or(node.value()).is_some_and(|text| text == words)
    })
}

fn topic(h: &mut Harness<'_>, title: &str) {
    // The list may be longer than the window.
    if let Some(row) = h.query_all_by_label(title).next() {
        row.scroll_to_me();
    }
    h.run();
    h.query_all_by_label(title).next().unwrap_or_else(|| panic!("no topic {title}")).click();
    h.run();
}

#[test]
fn help_opens_by_key_menu_and_button_and_closes() {
    let app = blank();
    let mut h = harness(&app);
    let open = || app.borrow().help.page.is_some();
    assert!(!open());

    press(&mut h, Key::F1);
    assert!(open() && says(&h, "Getting started"));
    // F1 again leaves the topic being read.
    topic(&mut h, "Toolbars");
    let at = app.borrow().help.page;
    assert_ne!(at, Some(0));
    press(&mut h, Key::F1);
    assert_eq!(app.borrow().help.page, at);
    h.get_by_label("Close window").click();
    h.run();
    assert!(!open());

    pick(&mut h, "openscrap Help");
    assert!(open());
    app.borrow_mut().help.page = None;
    h.run();
    let named = h.query_all_by_role_and_label(Role::Button, "Help");
    named.max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    h.run();
    assert!(open(), "by its toolbar button");
}

#[test]
fn help_covers_every_window_and_every_command() {
    let app = blank();
    let mut h = harness(&app);
    press(&mut h, Key::F1);
    let windows = ["The app window", "Toolbars", "The page editor", "Help window", "About box"];
    for title in windows {
        topic(&mut h, title);
        assert!(says(&h, title), "{title} is shown");
    }

    fn check(h: &Harness<'_>, entries: &[Entry]) {
        for entry in entries {
            match entry {
                Entry::Line | Entry::Recent(_) => {}
                Entry::Command(command) => {
                    assert!(says(h, command.name), "{} is not in the help", command.name);
                    assert!(says(h, command.help), "{} has no help line shown", command.name);
                    let keys = command.shortcut_text();
                    assert!(keys.is_empty() || says(h, &keys), "{} lacks {keys}", command.name);
                }
                Entry::Menu(name, entries) => {
                    assert!(says(h, name), "{name} is not in the help");
                    check(h, entries);
                }
            }
        }
    }
    for menu in &MENUS {
        topic(&mut h, &format!("{} menu", menu.name));
        check(&h, menu.entries);
    }
}

#[test]
fn every_command_has_a_help_line() {
    for command in all() {
        assert!(!command.help.trim().is_empty(), "{} has no help", command.name);
    }
}

#[test]
fn about_shows_the_version_and_closes_by_a_click_or_escape() {
    let app = blank();
    let mut h = harness(&app);
    let version = format!("Version {}", openscrap::VERSION);
    let open = |h: &Harness<'_>| {
        let open = app.borrow().help.about;
        assert_eq!(says(h, &version), open);
        open
    };
    pick(&mut h, "About openscrap");
    assert!(open(&h));
    h.get_by_label(&version).click();
    h.run();
    assert!(!open(&h), "a click on it");

    press(&mut h, Key::F12);
    assert!(open(&h));
    h.hover_at(egui::pos2(20.0, 600.0));
    h.drag_at(egui::pos2(20.0, 600.0));
    h.drop_at(egui::pos2(20.0, 600.0));
    h.run();
    assert!(!open(&h), "a click beside it");

    press(&mut h, Key::F12);
    // The page under it gets no keys: Ctrl+4 adds no caption.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num4);
    h.run();
    assert!(app.borrow().editor.page.items().is_empty() && open(&h));
    press(&mut h, Key::Escape);
    assert!(!open(&h), "Escape");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num4);
    h.run();
    assert_eq!(app.borrow().editor.page.items().len(), 1);
}

/// A made-up install with a guide in it, in a folder of this test's own.
fn install_with_guide(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(root.join("Docs")).unwrap();
    std::fs::write(root.join("Docs/User Guide.pdf"), b"%PDF-").unwrap();
    root
}

/// Run frames until this holds: the guide is opened beside the app, not in a frame.
fn wait(h: &mut Harness<'_>, what: &str, done: impl Fn(&Harness<'_>) -> bool) {
    let limit = Instant::now() + Duration::from_secs(30);
    while !done(h) {
        assert!(Instant::now() < limit, "{what}");
        std::thread::sleep(Duration::from_millis(5));
        h.run();
    }
}

#[test]
fn the_users_guide_opens_from_the_install_when_it_is_there() {
    let app = blank();
    assert!(!help::USERS_GUIDE.enabled(&app.borrow()), "greyed with no install");
    app.borrow_mut().help.find_users_guide(Path::new("/no/such/install"));
    assert!(!help::USERS_GUIDE.enabled(&app.borrow()), "greyed when the install has no guide");

    let root = install_with_guide("help-guide");
    app.borrow_mut().help.find_users_guide(&root);
    // Stands in for the system's PDF program: it leaves a note beside the guide.
    app.borrow_mut().help.open_file =
        |file| std::fs::write(file.with_extension("opened"), b"").map_err(|e| e.to_string());
    let note = root.join("Docs/User Guide.opened");
    let _ = std::fs::remove_file(&note);
    let mut h = harness(&app);
    pick(&mut h, help::USERS_GUIDE.name);
    wait(&mut h, "the guide opens", |_| note.is_file());
}

#[test]
fn a_users_guide_that_does_not_open_says_why() {
    let app = blank();
    let root = install_with_guide("help-guide-fails");
    app.borrow_mut().help.find_users_guide(&root);
    app.borrow_mut().help.open_file = |_| Err("no PDF program".to_string());
    let mut h = harness(&app);
    pick(&mut h, help::USERS_GUIDE.name);
    let text =
        format!("Cannot open {}: no PDF program", root.join("Docs/User Guide.pdf").display());
    wait(&mut h, "the message shows", |h| says(h, &text));
    press(&mut h, Key::Escape);
    assert!(!says(&h, &text));
}

/// Pictures to look at: `target/tmp/help-shots`.
#[test]
fn help_and_about_are_drawn() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let rs = match made {
        Ok(rs) => rs,
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => {
            eprintln!("skipped: no wgpu adapter on this machine");
            return;
        }
    };
    let app = blank();
    let mut h = Harness::builder()
        .with_size(WINDOW)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("help-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        picture
    };
    let start = shot(&mut h, "start");
    press(&mut h, Key::F1);
    let first = shot(&mut h, "help");
    assert_ne!(first, start);
    for title in ["The page editor", "File menu"] {
        topic(&mut h, title);
        assert_ne!(shot(&mut h, title), first);
    }
    app.borrow_mut().help.page = None;
    press(&mut h, Key::F12);
    assert_ne!(shot(&mut h, "about"), start);
}
