//! Edit > Preferences driven in the app's window: each field is changed, the app is started again,
//! and what was set is in force. Also auto-save and its purge. The rules are in
//! research/preferences.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::drop::AddAs;
use openscrap::app::preferences::{self, BlankPage, Preferences};
use openscrap::app::recent::Recent;
use openscrap::app::{App, edit, file, settings};
use openscrap::editor::{Editor, UNDO_LEVELS};
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Resolution, Size, SizeUnit};
use openscrap::page_render::Sampling;
use openscrap::project::{Document, PictureKind};

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With a picture, and a scrapbook made with the original.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-preferences-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        picture(&folder.0.join("beach.png"));
        let theirs = folder.theirs().join("Theirs");
        fs::create_dir_all(&theirs).unwrap();
        Document::new_blank("").write(&theirs.join("Theirs.sbm")).unwrap();
        folder
    }

    fn theirs(&self) -> PathBuf {
        self.0.join("documents/Scrapbook MAX! 2.0/Projects")
    }

    fn settings(&self) -> PathBuf {
        self.0.join("config/settings")
    }

    fn autosaves(&self) -> PathBuf {
        self.0.join("documents/openscrap/Auto-Save")
    }

    /// The app as it starts, with what the settings file says.
    fn start(&self) -> RefCell<App> {
        let page = Page::new(Size::new(8.0, 8.0));
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = Some(self.0.clone());
        app.pictures.documents = Some(self.0.clone());
        app.settings = Some(self.settings());
        app.autosave.folder = Some(self.autosaves());
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        app.open.originals = vec![self.theirs()];
        RefCell::new(app)
    }

    /// The names of the auto-saves, in order.
    fn copies(&self) -> Vec<String> {
        let there = fs::read_dir(self.autosaves()).into_iter().flatten().flatten();
        let mut names: Vec<String> =
            there.map(|one| one.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn picture(file: &Path) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    image::RgbImage::from_pixel(40, 30, image::Rgb([200, 30, 30])).save(file).unwrap();
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

/// Press the button that is on top: a box is drawn after the window it is over.
fn press(h: &mut Harness<'_>, button: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, button).last();
    named.unwrap_or_else(|| panic!("no button {button}")).click();
    h.run();
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::ListBoxOption, "Display Quality").is_some()
}

/// Open Preferences on this page.
fn show(h: &mut Harness<'_>, app: &RefCell<App>, page: &str) {
    if !is_open(h) {
        assert!(edit::PREFERENCES.run(&mut app.borrow_mut()));
        h.run();
    }
    h.get_by_role_and_label(Role::ListBoxOption, page).click();
    h.run();
}

fn tick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::CheckBox, name).click();
    h.run();
}

/// Type this in a number's field.
fn number(h: &mut Harness<'_>, name: &str, value: &str) {
    h.get_by_role_and_label(Role::SpinButton, name).click();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(value.to_string()));
    h.run();
    key(h, Modifiers::NONE, Key::Tab);
}

fn enter(h: &mut Harness<'_>, field: &str, text: &str) {
    h.get_by_role_and_label(Role::TextInput, field).focus();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    h.get_by_role_and_label(Role::TextInput, field).type_text(text);
    h.run();
}

fn choose(h: &mut Harness<'_>, list: &str, name: &str) {
    let is = |one: &egui_kittest::Node<'_>| {
        one.accesskit_node().label().is_some_and(|label| label.starts_with(list))
    };
    let lists: Vec<_> = h.query_all_by_role(Role::ComboBox).collect();
    lists.iter().find(|one| is(one)).unwrap_or_else(|| panic!("no list {list}")).click();
    drop(lists);
    h.run();
    h.query_all_by_label(name).last().unwrap_or_else(|| panic!("no {name}")).click();
    h.run();
}

fn pick_colour(h: &mut Harness<'_>, name: &str, rgb: [u8; 3]) {
    h.get_by_role_and_label(Role::ColorWell, name).click();
    h.run();
    for (part, value) in ["Red", "Green", "Blue"].into_iter().zip(rgb) {
        number(h, part, &value.to_string());
    }
    key(h, Modifiers::NONE, Key::Escape);
    assert!(is_open(h), "Escape closes only the colour picker");
}

/// The names in the list on show.
fn listed(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption);
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

/// Start again, and check that the preferences are those that were in force.
fn restarted(folder: &Folder, app: &RefCell<App>) -> RefCell<App> {
    let again = folder.start();
    assert_eq!(again.borrow().preferences(), app.borrow().preferences());
    again
}

/// Move the first item this many times.
fn change(app: &RefCell<App>, times: usize) {
    let editor = &mut app.borrow_mut().editor;
    for _ in 0..times {
        let before = editor.page.clone();
        let item = editor.page.ids()[0];
        editor.move_by(item, 0.1, 0.0);
        editor.remember(before);
    }
}

fn undone(app: &RefCell<App>) -> usize {
    let editor = &mut app.borrow_mut().editor;
    (0..).take_while(|_| editor.undo()).count()
}

#[test]
fn the_defaults_are_the_originals_and_cancel_changes_nothing() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    let set = app.borrow().preferences().clone();
    assert_eq!(set, Preferences::default());
    let auto = set.autosave;
    assert_eq!((auto.enabled, auto.interval, auto.purge_level), (true, 30, 5));
    assert_eq!((set.editor.undo_levels, set.drop_as), (10, None));

    show(&mut h, &app, "Document");
    let pages = [
        "Document",
        "Environment",
        "Content",
        "Spell Checker",
        "Blank Project Defaults",
        "Display Quality",
    ];
    assert_eq!(listed(&h), pages);
    tick(&mut h, "Enabled");
    show(&mut h, &app, "Content");
    tick(&mut h, "Show project files");
    press(&mut h, "Cancel");
    assert!(!is_open(&h));
    show(&mut h, &app, "Document");
    tick(&mut h, "Enabled");
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!is_open(&h));
    // The arrows go through the pages, and Enter is OK.
    assert!(edit::PREFERENCES.run(&mut app.borrow_mut()));
    h.run();
    key(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert!(h.query_by_role_and_label(Role::ColorWell, "Selected").is_some());
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(!is_open(&h));
    assert_eq!(*app.borrow().preferences(), set);
    assert!(!folder.settings().exists(), "defaults are not written");
}

#[test]
fn undo_levels_and_auto_save_are_kept() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    app.borrow_mut().editor.add_caption();
    change(&app, 20);
    assert_eq!(undone(&app), UNDO_LEVELS);
    change(&app, 10);

    show(&mut h, &app, "Document");
    number(&mut h, "Undo levels:", "3");
    number(&mut h, "Interval:", "12");
    number(&mut h, "Purge level:", "2");
    press(&mut h, "OK");
    assert_eq!(undone(&app), 3, "the older changes are let go at once");

    let app = restarted(&folder, &app);
    let auto = app.borrow().preferences().autosave;
    assert_eq!((auto.enabled, auto.interval, auto.purge_level), (true, 12, 2));
    app.borrow_mut().editor.add_caption();
    change(&app, 20);
    assert_eq!(undone(&app), 3);

    // Another scrapbook goes by them too.
    let mut h = harness(&app);
    app.borrow_mut().editor.add_caption();
    key(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, "No");
    press(&mut h, "OK");
    assert!(app.borrow().editor.file().is_some());
    app.borrow_mut().editor.add_caption();
    change(&app, 20);
    assert_eq!(undone(&app), 3);

    show(&mut h, &app, "Document");
    tick(&mut h, "Enabled");
    number(&mut h, "Undo levels:", "15");
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    assert!(!app.borrow().preferences().autosave.enabled);
    app.borrow_mut().editor.add_caption();
    change(&app, 20);
    assert_eq!(undone(&app), 15);
}

#[test]
fn colours_are_drawn_and_kept() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    show(&mut h, &app, "Environment");
    let colours = [
        ("Selected", [10, 20, 30]),
        ("Grouped", [40, 50, 60]),
        ("Pinned", [70, 80, 90]),
        ("Background", [100, 110, 120]),
    ];
    for (name, rgb) in colours {
        pick_colour(&mut h, name, rgb);
    }
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    let _h = harness(&app);
    let editor = &mut app.borrow_mut().editor;
    let frame = ItemKind::Photo { source: String::new() };
    let [a, b, c, d] = [0.0, 1.0, 2.0, 3.0]
        .map(|x| editor.page.add(frame.clone(), Placement::new(x, 1.0, 0.8, 0.8)));
    editor.page.set_pinned(a, true);
    let group = editor.page.group_objects(&[b, c]).unwrap();
    let drawn = |editor: &mut Editor, id| {
        editor.select(vec![id]);
        editor.outlines()[0].colour
    };
    assert_eq!(drawn(editor, d), [10, 20, 30, 255]);
    assert_eq!(drawn(editor, group), [40, 50, 60, 255]);
    assert_eq!(drawn(editor, a), [70, 80, 90, 255]);
    assert_eq!(editor.preferences().stage, [100, 110, 120, 255]);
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

fn drop_beach(h: &mut Harness<'_>, app: &RefCell<App>, folder: &Folder) {
    h.input_mut().dropped_files.push(Arc::new(Dropped(folder.0.join("beach.png"))));
    h.step();
    let at = app.borrow().editor.to_screen((2.0, 2.0));
    h.hover_at(at);
    h.run();
}

#[test]
fn not_asking_about_dropped_pictures_is_kept_and_taken_back() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    drop_beach(&mut h, &app, &folder);
    h.get_by_role_and_label(Role::RadioButton, "Paper Scrap").click();
    h.run();
    tick(&mut h, "Don't ask me this anymore");
    press(&mut h, "OK");
    let paper = Some(AddAs::Item(PictureKind::PaperScrap));
    assert_eq!(app.borrow().preferences().drop_as, paper);

    let app = restarted(&folder, &app);
    let mut h = harness(&app);
    drop_beach(&mut h, &app, &folder);
    assert_eq!(h.query_all_by_role(Role::RadioButton).count(), 0, "nothing is asked");
    let page = app.borrow().editor.page.clone();
    assert!(matches!(page.items()[0].kind, ItemKind::Paper { .. }));

    // Unticked and ticked again before OK, it is still what was picked.
    show(&mut h, &app, "Environment");
    tick(&mut h, "Automatically create object (don't ask)");
    tick(&mut h, "Automatically create object (don't ask)");
    press(&mut h, "OK");
    assert_eq!(app.borrow().drops.always, paper);

    show(&mut h, &app, "Environment");
    tick(&mut h, "Automatically create object (don't ask)");
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    let mut h = harness(&app);
    drop_beach(&mut h, &app, &folder);
    assert_eq!(h.query_all_by_role(Role::RadioButton).count(), 5, "it is asked again");
    press(&mut h, "Cancel");

    // Ticked here, a picture becomes what the assistant offers first.
    show(&mut h, &app, "Environment");
    tick(&mut h, "Automatically create object (don't ask)");
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    assert_eq!(app.borrow().drops.always, Some(AddAs::Item(PictureKind::Photo)));
}

/// Whether File > Open lists the scrapbook made with the original.
fn lists_theirs(h: &mut Harness<'_>, app: &RefCell<App>) -> bool {
    assert!(file::OPEN.run(&mut app.borrow_mut()));
    h.run();
    let there = listed(h).iter().any(|name| name == "Theirs");
    press(h, "Cancel");
    there
}

#[test]
fn the_originals_scrapbooks_are_left_out() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    assert!(lists_theirs(&mut h, &app));
    show(&mut h, &app, "Content");
    tick(&mut h, "Show project files");
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    let mut h = harness(&app);
    assert!(!lists_theirs(&mut h, &app));
}

#[test]
fn no_other_program_is_named() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    show(&mut h, &app, "Document");
    for page in listed(&h) {
        show(&mut h, &app, &page);
        assert!(h.query_all_by_label_contains("Scrapbook MAX").next().is_none(), "{page}");
    }
    show(&mut h, &app, "Content");
    assert!(h.query_all_by_label_contains("Older Scrapbooks").next().is_some());
}

/// What the size's fields show: preset, width, height, unit and resolution.
fn size_fields(h: &Harness<'_>) -> [String; 5] {
    let list = |name: &str| {
        let mut lists = h.query_all_by_role(Role::ComboBox);
        let shown = lists.find_map(|one| {
            let label = one.accesskit_node().label().unwrap_or_default().to_string();
            label.strip_prefix(name).map(str::to_string)
        });
        shown.unwrap_or_else(|| panic!("no list {name}"))
    };
    let typed = |name| {
        let field = h.get_by_role_and_label(Role::TextInput, name);
        field.accesskit_node().value().unwrap_or_default()
    };
    [
        list("Presets: "),
        typed("Width:"),
        typed("Height:"),
        list("Size units: "),
        typed("Resolution:"),
    ]
}

#[test]
fn a_blank_page_is_4k_until_a_size_is_saved() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    show(&mut h, &app, "Blank Project Defaults");
    let four_k = ["4K - Wide (3840 x 2160)", "3840", "2160", "Pixels", "400"];
    assert_eq!(size_fields(&h), four_k);
    press(&mut h, "OK");
    assert_eq!(app.borrow().preferences().blank_page, BlankPage::default());
    assert!(!folder.settings().exists(), "the default is not written");

    // The other presets are at 200, and 8 x 8 at 200 is kept.
    show(&mut h, &app, "Blank Project Defaults");
    choose(&mut h, "Presets:", "Regular Scrapbook - Square (8 x 8)");
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    let square = BlankPage {
        width: 8.0,
        height: 8.0,
        unit: SizeUnit::Inches,
        resolution: Resolution::default(),
    };
    assert_eq!(app.borrow().preferences().blank_page, square);
    let mut h = harness(&app);
    show(&mut h, &app, "Blank Project Defaults");
    let eight = ["Regular Scrapbook - Square (8 x 8)", "8", "8", "Inches", "200"];
    assert_eq!(size_fields(&h), eight);
}

/// Older versions left out what was at the default of then: 8 x 8 inches at 200.
#[test]
fn a_size_an_older_version_saved_stays() {
    let old = "blank page width = 12\nblank page height = 12\n";
    let (set, problems) = settings::from_text(old);
    assert!(problems.is_empty(), "{problems:?}");
    let page = set.blank_page;
    assert_eq!((page.width, page.height), (12.0, 12.0));
    assert_eq!((page.unit, page.resolution), (SizeUnit::Inches, Resolution::default()));
    let new = settings::with_preferences(old, &set);
    assert!(new.contains("blank page resolution = 200\n"), "{new}");
    assert_eq!(settings::from_text(&new).0, set);

    let (set, _) = settings::from_text("blank page resolution = 300\n");
    assert_eq!((set.blank_page.width, set.blank_page.height), (8.0, 8.0));
    let (set, problems) = settings::from_text("blank page width = wide\n");
    assert_eq!((set.blank_page, problems.len()), (BlankPage::default(), 1));
}

#[test]
fn a_blank_scrapbook_has_the_size_that_was_set() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    show(&mut h, &app, "Blank Project Defaults");
    choose(&mut h, "Presets:", "Letter - Wide (11 x 8.5)");
    enter(&mut h, "Width:", "nothing");
    show(&mut h, &app, "Document");
    press(&mut h, "OK");
    assert!(h.query_by_label_contains("Enter a width").is_some());
    press(&mut h, "OK");
    // The page with what is wrong is shown.
    enter(&mut h, "Width:", "20");
    enter(&mut h, "Height:", "10");
    choose(&mut h, "Resolution units:", "Pixels/Centimeter");
    enter(&mut h, "Resolution:", "100");
    press(&mut h, "OK");
    assert!(!is_open(&h));

    let app = restarted(&folder, &app);
    let set = BlankPage {
        width: 20.0,
        height: 10.0,
        unit: SizeUnit::Inches,
        resolution: Resolution { pixels: 100.0, per_cm: true },
    };
    assert_eq!(app.borrow().preferences().blank_page, set);
    let mut h = harness(&app);
    key(&mut h, Modifiers::COMMAND, Key::N);
    press(&mut h, "OK");
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    let page = &Document::read(&file).unwrap().pages[0];
    assert_eq!((page.width, page.height), (5080.0, 2540.0));
    let size = &page.size;
    assert_eq!((size.width, size.height, size.resolution), (20.0, 10.0, 100.0));
    assert_eq!((size.resolution_unit, size.height_width_unit), (1, 1));
    let shown = app.borrow().editor.page.clone();
    assert_eq!((shown.resolution, shown.size_unit), (set.resolution, set.unit));
}

#[test]
fn display_quality_is_kept_and_goes_by_the_zoom() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    let zoomed = |h: &mut Harness<'_>, app: &RefCell<App>, percent| {
        app.borrow_mut().editor.zoom_to(percent);
        h.run();
        app.borrow().editor.sampling()
    };
    assert_eq!(zoomed(&mut h, &app, 50.0), Sampling::Bilinear);
    assert_eq!(zoomed(&mut h, &app, 200.0), Sampling::Bicubic);
    show(&mut h, &app, "Display Quality");
    choose(&mut h, "When zoomed out:", "bicubic (highest quality)");
    choose(&mut h, "When zoomed in:", "nearest neighbor (fastest)");
    press(&mut h, "OK");
    show(&mut h, &app, "Display Quality");
    choose(&mut h, "For temporary images:", "nearest neighbor (fastest)");
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    let mut h = harness(&app);
    assert_eq!(zoomed(&mut h, &app, 200.0), Sampling::Nearest);
    assert_eq!(zoomed(&mut h, &app, 50.0), Sampling::Bicubic);

    // While something is dragged it is the third.
    let frame = ItemKind::Photo { source: String::new() };
    app.borrow_mut().editor.page.add(frame, Placement::new(2.0, 2.0, 4.0, 4.0));
    h.run();
    let at = app.borrow().editor.to_screen((4.0, 4.0));
    h.hover_at(at);
    h.run();
    h.drag_at(at);
    h.run();
    h.hover_at(at + vec2(20.0, 20.0));
    h.run();
    assert_eq!(app.borrow().editor.sampling(), Sampling::Nearest);
    h.drop_at(at + vec2(20.0, 20.0));
    h.run();
    assert_eq!(app.borrow().editor.sampling(), Sampling::Bicubic);
}

#[test]
fn the_settings_files_other_lines_stay() {
    let folder = Folder::new();
    let file = folder.settings();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let text = "# mine\nextras = clipart-search # a note\nundo levels = 4\nother = /a = b # c\n";
    fs::write(&file, text).unwrap();
    let app = folder.start();
    assert_eq!(app.borrow().preferences().editor.undo_levels, 4);
    let mut h = harness(&app);
    show(&mut h, &app, "Document");
    number(&mut h, "Undo levels:", "10");
    number(&mut h, "Interval:", "7");
    press(&mut h, "OK");
    let now = fs::read_to_string(&file).unwrap();
    let left = "# mine\nextras = clipart-search # a note\nother = /a = b # c\n";
    assert_eq!(now, format!("{left}auto-save interval = 7\n"));

    // What cannot be is said, and is at its default.
    let wrong = "undo levels = 0\nselected color = red\nBlank Page Width = 1e9\nauto-save = NO\n";
    let (set, problems) = settings::from_text(wrong);
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems[0].contains("line 1") && problems[1].contains("line 2"), "{problems:?}");
    let mut wanted = Preferences::default();
    wanted.autosave.enabled = false;
    assert_eq!(set, wanted);
}

#[test]
fn settings_that_cannot_be_kept_are_said_so_and_used() {
    let folder = Folder::new();
    let app = folder.start();
    // A folder has its name.
    fs::create_dir_all(folder.settings()).unwrap();
    let mut h = harness(&app);
    show(&mut h, &app, "Document");
    number(&mut h, "Undo levels:", "2");
    press(&mut h, "OK");
    assert!(h.query_by_label_contains("could not be kept").is_some());
    press(&mut h, "OK");
    assert_eq!(app.borrow().editor.preferences().undo_levels, 2);
}

/// Draw until the auto-saves are these, or it takes too long.
fn wait_for(h: &mut Harness<'_>, folder: &Folder, wanted: &[&str]) {
    let until = Instant::now() + Duration::from_secs(20);
    while folder.copies() != wanted && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
    assert_eq!(folder.copies(), wanted);
}

#[test]
fn copies_are_made_while_there_are_changes_and_the_oldest_are_deleted() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    show(&mut h, &app, "Document");
    number(&mut h, "Interval:", "1");
    number(&mut h, "Purge level:", "2");
    press(&mut h, "OK");
    let app = restarted(&folder, &app);
    app.borrow_mut().autosave.minute = Duration::from_millis(20);
    // Not one of ours: never deleted.
    let other = folder.autosaves().join("Mine - auto-save 0");
    fs::create_dir_all(&other).unwrap();

    let mut h = harness(&app);
    let quiet = |h: &mut Harness<'_>| {
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(10));
            h.step();
        }
    };
    quiet(&mut h);
    let zero = "Mine - auto-save 0";
    assert_eq!(folder.copies(), [zero], "nothing changed yet");

    // One that was never saved.
    let beach = folder.0.join("beach.png");
    let add = |app: &RefCell<App>| {
        let editor = &mut app.borrow_mut().editor;
        editor.add_picture(PictureKind::Photo, &beach, None).unwrap();
    };
    add(&app);
    wait_for(&mut h, &folder, &[zero, "My Scrapbook - auto-save 1"]);
    quiet(&mut h);
    assert_eq!(folder.copies().len(), 2, "the same pages are not copied twice");

    // One with a file, whose own file stays as it was.
    openscrap::app::save::save_as(&mut app.borrow_mut());
    h.run();
    enter_name(&mut h, "Trip");
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    let saved = fs::read(&file).unwrap();
    add(&app);
    let one = "My Scrapbook - auto-save 1";
    wait_for(&mut h, &folder, &[zero, one, "Trip - auto-save 2"]);
    add(&app);
    wait_for(&mut h, &folder, &[zero, "Trip - auto-save 2", "Trip - auto-save 3"]);
    assert_eq!(fs::read(&file).unwrap(), saved);
    assert!(app.borrow().editor.changed(), "it is still to be saved");

    // Saved: there is nothing to copy.
    key(&mut h, Modifiers::COMMAND, Key::S);
    quiet(&mut h);
    assert_eq!(folder.copies(), [zero, "Trip - auto-save 2", "Trip - auto-save 3"]);

    // A copy is a whole scrapbook, with its pictures.
    let copy = folder.autosaves().join("Trip - auto-save 3");
    let copied = copy.join("Trip - auto-save 3.sbm");
    let mut opened = Editor::open(&copied, Extras::none()).unwrap();
    assert_eq!(opened.page.len(), 3);
    let page = opened.page.clone();
    assert_eq!(opened.images.missing(&page), Vec::<String>::new());
    let found = opened.images.resolve("AutoPlay\\Images\\beach.png").unwrap();
    assert!(found.starts_with(&copy), "{found:?}");

    // Opened from there it is saved under a name of its own, for the copy goes in time.
    // Its folder is known by another name, too, as when the documents are behind a link.
    #[cfg(unix)]
    let opened = {
        let link = folder.0.join("link");
        std::os::unix::fs::symlink(folder.autosaves(), &link).unwrap();
        let file = link.join("Trip - auto-save 3/Trip - auto-save 3.sbm");
        Editor::open(&file, Extras::none()).unwrap()
    };
    app.borrow_mut().editor.show_instead(opened);
    add(&app);
    wait_for(&mut h, &folder, &[zero, "Trip - auto-save 3", "Trip - auto-save 4"]);
    add(&app);
    // The open one is not deleted.
    wait_for(
        &mut h,
        &folder,
        &[zero, "Trip - auto-save 3", "Trip - auto-save 4", "Trip - auto-save 5"],
    );
    let before = fs::read(&copied).unwrap();
    key(&mut h, Modifiers::COMMAND, Key::S);
    let field = h.get_by_role(Role::TextInput);
    assert_eq!(field.accesskit_node().value().as_deref(), Some("Trip"));
    press(&mut h, "OK");
    press(&mut h, "Yes");
    assert_eq!(app.borrow().editor.file(), Some(file.as_path()));
    assert_eq!(fs::read(&copied).unwrap(), before);
    assert_eq!(Editor::open(&file, Extras::none()).unwrap().page.len(), 5);
}

fn enter_name(h: &mut Harness<'_>, name: &str) {
    h.get_by_role(Role::TextInput).focus();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    h.get_by_role(Role::TextInput).type_text(name);
    h.run();
    press(h, "OK");
}

#[test]
fn a_copy_that_fails_is_said_once_and_none_is_made_when_it_is_off() {
    let folder = Folder::new();
    let app = folder.start();
    app.borrow_mut().autosave.minute = Duration::from_micros(100);
    // A file is where the folder should be.
    fs::create_dir_all(folder.autosaves().parent().unwrap()).unwrap();
    fs::write(folder.autosaves(), "").unwrap();
    let mut h = harness(&app);
    app.borrow_mut().editor.add_caption();
    let steps = |h: &mut Harness<'_>| {
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(5));
            h.step();
        }
    };
    let said = |h: &Harness<'_>| h.query_by_label_contains("could not be auto-saved").is_some();
    steps(&mut h);
    assert!(said(&h));
    press(&mut h, "OK");
    steps(&mut h);
    assert!(!said(&h));

    fs::remove_file(folder.autosaves()).unwrap();
    let mut off = app.borrow().preferences().clone();
    off.autosave.enabled = false;
    app.borrow_mut().use_preferences(off);
    app.borrow_mut().editor.add_caption();
    steps(&mut h);
    assert_eq!(folder.copies(), Vec::<String>::new());
}

/// Pictures to look at: `target/tmp/preferences-shots`. The stage and a picture zoomed in are
/// checked as they are drawn.
#[test]
fn the_pages_are_drawn() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            eframe::egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let made = match made {
        Ok(made) => made,
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => return eprintln!("skipped: no wgpu adapter on this machine"),
    };
    let folder = Folder::new();
    // Left half black, right half white: how they meet tells the ways apart.
    let halves = |x: u32, _: u32| image::Rgb(if x < 4 { [0; 3] } else { [255; 3] });
    let small = folder.0.join("halves.png");
    image::RgbImage::from_fn(8, 8, halves).save(&small).unwrap();
    let app = folder.start();
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("preferences-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    for page in ["Document", "Environment", "Content", "Blank Project Defaults", "Display Quality"]
    {
        show(&mut h, &app, page);
        h.render().unwrap().save(dir.join(format!("{page}.png"))).unwrap();
    }
    press(&mut h, "Cancel");

    {
        let editor = &mut app.borrow_mut().editor;
        let id = editor.add_picture(PictureKind::Photo, &small, None).unwrap();
        editor.place(id, Placement::new(3.0, 3.0, 2.0, 2.0));
        editor.select(Vec::new());
    }
    let mut set = app.borrow().preferences().clone();
    set.editor.stage = [100, 110, 120, 255];
    app.borrow_mut().use_preferences(set);
    h.run();
    let corner = app.borrow().editor.stage().min;
    let stage = h.render().unwrap().get_pixel(corner.x as u32 + 3, corner.y as u32 + 3).0;
    assert_eq!(stage, [100, 110, 120, 255]);
    // The greys across the middle of the picture.
    let mut greys = |sampling: Sampling| {
        let mut set = app.borrow().preferences().clone();
        set.editor.zoomed_in = sampling;
        app.borrow_mut().use_preferences(set);
        app.borrow_mut().editor.zoom_to(100.0);
        h.run();
        let shot = h.render().unwrap();
        shot.save(dir.join(format!("{sampling:?}.png"))).unwrap();
        let editor = &app.borrow().editor;
        let (from, to) = (editor.to_screen((3.1, 3.5)), editor.to_screen((4.9, 3.5)));
        let mut seen: Vec<u8> = (from.x as u32..to.x as u32)
            .map(|x| shot.get_pixel(x, from.y as u32).0[0])
            .filter(|v| (5..250).contains(v))
            .collect();
        seen.sort();
        seen.dedup();
        seen
    };
    let (nearest, bilinear, bicubic) =
        (greys(Sampling::Nearest), greys(Sampling::Bilinear), greys(Sampling::Bicubic));
    assert!(nearest.len() <= 1, "a hard step: {nearest:?}");
    assert!(bilinear.len() > 10 && bicubic.len() > 10, "smooth: {bilinear:?} and {bicubic:?}");
    assert_ne!(bilinear, bicubic);
}
