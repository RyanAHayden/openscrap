//! The Help menu: the Help window and its topics, and the About box.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, PointerButton, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::{Command, Entry, MENUS, all};
use openscrap::app::open::Browsing;
use openscrap::app::recent::Recent;
use openscrap::app::{
    App, customize, edit, effects, file, help, object, page, toolbars, view, welcome,
};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size};
use openscrap::project::PictureKind;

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
                Entry::Line | Entry::Recent(_) | Entry::OwnToolbars(_) => {}
                // Not shown while its extra is off (tests/app_remove_background.rs).
                Entry::Command(command) if command.extra.is_some() => {
                    assert!(!says(h, command.help), "{} is in the help", command.name);
                }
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

/// The text's `### ` lines are subheadings, without their marks.
#[test]
fn subheadings_show_no_marks() {
    let app = blank();
    let mut h = harness(&app);
    press(&mut h, Key::F1);
    let mut subheadings = Vec::new();
    let mut title = "";
    for line in include_str!("../docs/help.md").lines() {
        if let Some(name) = line.strip_prefix("## ") {
            title = name;
        } else if let Some(name) = line.strip_prefix("### ") {
            subheadings.push((title, name));
        }
    }
    assert!(subheadings.contains(&("Preferences", "Auto-saves")));
    for (title, name) in subheadings {
        topic(&mut h, title);
        assert!(says(&h, name), "{title} has no subheading {name}");
        assert!(!says(&h, &format!("### {name}")), "{title} shows the marks of {name}");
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
    // The new caption's window.
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run();
    assert_eq!(app.borrow().editor.page.items().len(), 1);
}

#[test]
fn about_names_no_other_program() {
    let app = blank();
    let mut h = harness(&app);
    pick(&mut h, "About openscrap");
    assert!(h.query_all_by_label_contains("Scrapbook MAX").next().is_none());
    assert!(says(&h, "An open-source digital scrapbooking app"));
    assert!(says(&h, "openscrap is an independent project with content of its own."));
}

#[test]
fn the_help_menu_has_no_users_guide_or_web_pages() {
    let names: Vec<_> = help::MENU
        .iter()
        .filter_map(|entry| match entry {
            Entry::Command(command) => Some(command.name),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["openscrap Help", "About openscrap"]);

    let app = blank();
    let mut h = harness(&app);
    press(&mut h, Key::F1);
    topic(&mut h, "Help menu");
    assert!(h.query_all_by_label_contains("User's Guide").next().is_none());
}

#[test]
fn neither_help_nor_customize_shows_the_commands_left_out() {
    const GONE: [&str; 4] = ["Email...", "Order Prints Online...", "Home Page", "Online Community"];
    let none = |h: &Harness<'_>, place: &str| {
        for name in GONE.into_iter().chain(["Email", "Order Prints Online", "(not built yet)"]) {
            assert!(h.query_all_by_label(name).next().is_none(), "{name} is in {place}");
        }
    };
    let app = blank();
    let mut h = harness(&app);
    press(&mut h, Key::F1);
    for menu in &MENUS {
        let title = format!("{} menu", menu.name);
        topic(&mut h, &title);
        none(&h, &title);
    }
    app.borrow_mut().help.page = None;
    h.run();

    assert!(toolbars::CUSTOMIZE.run(&mut app.borrow_mut()));
    h.run();
    h.get_by_role_and_label(Role::Tab, "Commands").click();
    h.run();
    // The list has all its rows, those scrolled out of sight too.
    for category in ["File", "Help", "All Commands"] {
        h.query_all_by_label(category).last().unwrap().click();
        h.run();
        none(&h, category);
    }
    // All Commands is what was looked through.
    assert!(h.query_all_by_label("About openscrap").next().is_some());
}

/// The help's topic that is shown, by its title.
fn shown(app: &RefCell<App>) -> Option<&'static str> {
    let at = app.borrow().help.page?;
    let text: &'static str = include_str!("../docs/help.md");
    let mut titles = text.lines().filter_map(|line| line.strip_prefix("## "));
    Some(titles.nth(at).expect("a topic of docs/help.md"))
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With a picture, an English dictionary and a place for scrapbooks.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-help-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(path.join("pictures")).unwrap();
        fs::create_dir_all(path.join("hunspell")).unwrap();
        fs::create_dir_all(path.join("scrapbooks")).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        image::RgbImage::from_pixel(40, 30, image::Rgb([200, 30, 30]))
            .save(folder.picture())
            .unwrap();
        fs::write(folder.0.join("hunspell/en_US.dic"), "1\nwe\n").unwrap();
        fs::write(folder.0.join("hunspell/en_US.aff"), "SET UTF-8\n").unwrap();
        folder
    }

    fn picture(&self) -> PathBuf {
        self.0.join("pictures/beach.png")
    }

    /// The app with nothing changed on its page.
    fn untouched(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        RefCell::new(app)
    }

    /// The app on a page with a photo, selected, and an empty photo frame.
    fn app(&self) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        let frame = Placement::new(4.0, 4.0, 3.0, 3.0);
        page.add(ItemKind::Photo { source: String::new() }, frame);
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.settings = Some(self.0.join("config/settings"));
        app.pictures.pictures = Some(self.0.join("pictures"));
        app.pictures.documents = Some(self.0.join("pictures"));
        app.spelling.folders = vec![self.0.join("hunspell")];
        app.spelling.language = Some("en-US".to_string());
        let photo =
            app.editor.add_picture(PictureKind::Photo, &self.picture(), Some((0.0, 0.0))).unwrap();
        app.editor.select(vec![photo]);
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A window of the app, run a few frames at a time: some keep themselves drawn.
fn window_harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run_steps(4);
    h
}

fn run(h: &mut Harness<'_>, app: &RefCell<App>, command: &Command) {
    assert!(command.run(&mut app.borrow_mut()), "{} is greyed", command.name);
    h.run_steps(4);
}

/// Press the button that is on top: a box is drawn after the window it is over.
fn click(h: &mut Harness<'_>, role: Role, name: &str) {
    let named = h.query_all_by_role_and_label(role, name).last();
    named.unwrap_or_else(|| panic!("no {name}")).click();
    h.run_steps(4);
}

#[track_caller]
fn f1_opens(h: &mut Harness<'_>, app: &RefCell<App>, title: &str) {
    h.key_press(Key::F1);
    h.run_steps(4);
    assert_eq!(shown(app), Some(title), "by F1");
    assert!(says(h, title), "{title} is drawn");
}

/// The window's own Help button, with the Help window closed first.
fn help_button_opens(h: &mut Harness<'_>, app: &RefCell<App>, title: &str) {
    app.borrow_mut().help.page = None;
    h.run_steps(4);
    click(h, Role::Button, "Help");
    assert_eq!(shown(app), Some(title), "by the Help button");
}

/// Each command's window, on a fresh app: F1 there, and its Help button if it has one.
#[test]
fn f1_and_help_open_each_windows_topic() {
    let folder = Folder::new();
    let windows: &[(&Command, &str, bool)] = &[
        // With changes, New asks about them first.
        (&file::NEW, "Saving your scrapbook", false),
        (&file::SAVE_AS, "Saving your scrapbook", false),
        (&file::EXPORT_TEMPLATE, "Templates", true),
        (&edit::PREFERENCES, "Preferences", true),
        (&object::EMBELLISHMENT, "Adding pictures", false),
        (&object::PAPER_SCRAP, "Adding pictures", false),
        (&object::PROPERTIES, "Picture Properties", true),
        (&object::CAPTION, "Text Properties", true),
        (&effects::ADVANCED, "Image Effects", true),
        (&effects::RED_EYE, "Red Eye Removal", true),
        (&effects::ERASER, "Eraser", true),
        (&page::ADD, "Pages", false),
        (&page::RENAME, "Pages", false),
        (&page::ORGANIZE, "Pages", true),
        (&page::IMPORT, "Pages", false),
        (&page::SETTINGS, "Page Settings", true),
        (&file::PRINT_SETUP, "Printing", true),
        (&toolbars::CUSTOMIZE, "Customize window", false),
    ];
    for &(command, title, button) in windows {
        let app = folder.app();
        let mut h = window_harness(&app);
        run(&mut h, &app, command);
        f1_opens(&mut h, &app, title);
        if button {
            help_button_opens(&mut h, &app, title);
        }
    }
    for (command, title) in [(&file::NEW, "New scrapbook"), (&file::OPEN, "Opening a scrapbook")] {
        let app = folder.untouched();
        let mut h = window_harness(&app);
        run(&mut h, &app, command);
        f1_opens(&mut h, &app, title);
    }
}

/// Publish and Print Preview draw the pages: only where there is a GPU. Set
/// `OPENSCRAP_REQUIRE_GPU=1` to make that a failure.
#[test]
fn f1_and_help_open_the_publish_windows_topics() {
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
    let folder = Folder::new();
    let pdf_html = "A PDF or web pages of your scrapbook";
    let windows: &[(&Command, &str, bool)] = &[
        (&file::IMAGES, "Pictures of your pages", true),
        (&page::SAVE_AS_IMAGE, "Pictures of your pages", true),
        (&file::PDF, pdf_html, true),
        (&file::HTML, pdf_html, true),
        (&file::PRINT, "Printing", false),
        (&file::PRINT_PREVIEW, "Printing", false),
    ];
    for &(command, title, button) in windows {
        let app = folder.app();
        app.borrow_mut().editor.attach_gpu(&rs).unwrap();
        let mut h = window_harness(&app);
        run(&mut h, &app, command);
        f1_opens(&mut h, &app, title);
        if button {
            help_button_opens(&mut h, &app, title);
        }
    }

    // What is said once the pages are printed, here to a file.
    let app = folder.app();
    app.borrow_mut().editor.attach_gpu(&rs).unwrap();
    app.borrow_mut().publishing.browse = |_, wanted| {
        let (tell, answer) = channel();
        tell.send(Some(wanted.offered().to_path_buf())).unwrap();
        Browsing::new(answer)
    };
    let mut h = window_harness(&app);
    run(&mut h, &app, &file::PRINT);
    let until = Instant::now() + Duration::from_secs(120);
    let wait = |h: &mut Harness<'_>, what: &dyn Fn(&Harness<'_>) -> bool| {
        while !what(h) {
            assert!(Instant::now() < until, "never done");
            std::thread::sleep(Duration::from_millis(20));
            h.run_steps(2);
        }
    };
    wait(&mut h, &|h| h.query_by_label_contains("Looking for printers").is_none());
    click(&mut h, Role::CheckBox, "Print to file");
    click(&mut h, Role::Button, "OK");
    wait(&mut h, &|h| h.query_by_label_contains("printed to the file").is_some());
    f1_opens(&mut h, &app, "Printing");
}

/// Windows over other windows, and those no command opens.
#[test]
fn f1_and_help_follow_the_window_on_top() {
    let folder = Folder::new();

    // Welcome, and the question its close button leads to.
    let app = folder.app();
    welcome::start(&mut app.borrow_mut());
    let mut h = window_harness(&app);
    f1_opens(&mut h, &app, "Getting started");
    drop(h);

    // Shadow Settings over Picture Properties, and Select Shape.
    let app = folder.app();
    let mut h = window_harness(&app);
    run(&mut h, &app, &object::PROPERTIES);
    click(&mut h, Role::Button, "Settings...");
    f1_opens(&mut h, &app, "Shadow Settings");
    help_button_opens(&mut h, &app, "Shadow Settings");
    app.borrow_mut().help.page = None;
    click(&mut h, Role::Button, "Cancel");
    f1_opens(&mut h, &app, "Picture Properties");
    app.borrow_mut().help.page = None;
    click(&mut h, Role::Button, "Select...");
    f1_opens(&mut h, &app, "Picture Properties");
    drop(h);

    // Spelling and Shadow Settings over Text Properties.
    let app = folder.app();
    let mut h = window_harness(&app);
    run(&mut h, &app, &object::CAPTION);
    h.event(egui::Event::Text("sumer".to_string()));
    h.run_steps(4);
    click(&mut h, Role::Button, "Spelling");
    f1_opens(&mut h, &app, "Spelling window");
    app.borrow_mut().help.page = None;
    click(&mut h, Role::Button, "Close");
    click(&mut h, Role::CheckBox, "Shadow");
    click(&mut h, Role::Button, "Settings...");
    f1_opens(&mut h, &app, "Shadow Settings");
    help_button_opens(&mut h, &app, "Shadow Settings");
    drop(h);

    // Adjust to Fit, after a photo is picked for the empty frame.
    let app = folder.app();
    let mut h = window_harness(&app);
    let at = app.borrow().editor.to_screen((5.5, 5.5));
    for pressed in [true, false, true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        h.event(egui::Event::PointerMoved(at));
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        h.step();
    }
    h.run_steps(4);
    f1_opens(&mut h, &app, "Adding pictures");
    app.borrow_mut().help.page = None;
    h.run_steps(4);
    click(&mut h, Role::ListBoxOption, "beach.png");
    click(&mut h, Role::Button, "OK");
    f1_opens(&mut h, &app, "Adjust to Fit");
    drop(h);

    // The Drag and Drop Assistant.
    let app = folder.app();
    let mut h = window_harness(&app);
    h.input_mut().dropped_files.push(Arc::new(Dropped(folder.picture())));
    h.step();
    h.hover_at(app.borrow().editor.to_screen((2.0, 2.0)));
    h.run_steps(4);
    f1_opens(&mut h, &app, "Drag and Drop Assistant");
    drop(h);

    // A box over the Customize window.
    let app = folder.app();
    let mut h = window_harness(&app);
    run(&mut h, &app, &toolbars::CUSTOMIZE);
    click(&mut h, Role::Button, "New...");
    f1_opens(&mut h, &app, "Customize window");
    drop(h);

    // A box about the menus, asked with the Customize window closed.
    let app = folder.app();
    fs::create_dir_all(folder.0.join("config")).unwrap();
    fs::write(folder.0.join("config/settings"), "menu Publish To = Object > Caption\n").unwrap();
    assert_eq!(customize::load(&mut app.borrow_mut()), Vec::<String>::new());
    let mut h = window_harness(&app);
    run(&mut h, &app, &view::RESET_MENU);
    f1_opens(&mut h, &app, "Changing the menus");
    drop(h);

    // The About box gives way to its topic.
    let app = folder.app();
    let mut h = window_harness(&app);
    h.key_press(Key::F12);
    h.run_steps(4);
    f1_opens(&mut h, &app, "About box");
    assert!(!app.borrow().help.about);
}

/// The Help window is over the window it is about, and works there.
#[test]
fn the_help_window_works_over_a_window() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window_harness(&app);
    // Open before the window is.
    f1_opens(&mut h, &app, "Getting started");
    run(&mut h, &app, &edit::PREFERENCES);
    f1_opens(&mut h, &app, "Preferences");
    let row = h.query_all_by_label("Printing").next().expect("the topic's row");
    row.scroll_to_me();
    h.run_steps(4);
    h.query_all_by_label("Printing").next().unwrap().click();
    h.run_steps(4);
    assert_eq!(shown(&app), Some("Printing"), "a topic is picked over the window");
    h.get_by_label("Close window").click();
    h.run_steps(4);
    assert_eq!(shown(&app), None);
    // The window under it is still there.
    f1_opens(&mut h, &app, "Preferences");
}

/// A file as the window system gives a dropped one.
#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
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
    for title in ["The page editor", "Templates", "File menu"] {
        topic(&mut h, title);
        assert_ne!(shot(&mut h, title), first);
    }
    app.borrow_mut().help.page = None;
    press(&mut h, Key::F12);
    assert_ne!(shot(&mut h, "about"), start);
    press(&mut h, Key::Escape);
    assert!(edit::PREFERENCES.run(&mut app.borrow_mut()));
    h.run();
    let window = shot(&mut h, "preferences");
    press(&mut h, Key::F1);
    assert_ne!(shot(&mut h, "help-over-preferences"), window);
}
