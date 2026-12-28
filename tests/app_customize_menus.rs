//! The menu bar changed in the app's window while the Customize window is open: a menu is made,
//! commands are dragged in and out of menus, the app is started again and has all of it, and Reset
//! Menu puts it back. The rules are in research/customize.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::{Key, Modifiers, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::toolbars::CUSTOMIZE;
use openscrap::app::{App, customize, view};
use openscrap::features::Extras;

/// A settings file of the test's own, gone when the test ends.
struct Settings(PathBuf);

impl Settings {
    fn new() -> Settings {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-customize-menus-{}-{made}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("settings"), "# mine\n").unwrap();
        Settings(folder)
    }

    fn text(&self) -> String {
        fs::read_to_string(self.0.join("settings")).unwrap()
    }

    /// The app as it starts, with what the settings file says.
    fn start(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.settings = Some(self.0.join("settings"));
        assert_eq!(customize::load(&mut app), Vec::<String>::new());
        RefCell::new(app)
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const SIZE: egui::Vec2 = vec2(1100.0, 760.0);

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(SIZE)
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// The titles in the menu bar, left to right, and where they are.
fn titles(h: &Harness<'_>) -> Vec<(String, Rect)> {
    let mut found: Vec<_> = h
        .query_all_by_role(Role::Button)
        .map(|b| (b.accesskit_node().label().unwrap_or_default().to_string(), b.rect()))
        .filter(|(_, rect)| rect.top() < 10.0)
        .collect();
    found.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    found
}

fn names(h: &Harness<'_>) -> Vec<String> {
    titles(h).into_iter().map(|title| title.0).collect()
}

fn title(h: &Harness<'_>, name: &str) -> Rect {
    let found = titles(h).into_iter().find(|title| title.0 == name);
    found.unwrap_or_else(|| panic!("no menu {name}")).1
}

/// The rows of the open menus.
fn rows(h: &Harness<'_>) -> Vec<String> {
    let rows = h.query_all_by_role(Role::MenuItem);
    rows.map(|row| row.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

fn click(h: &mut Harness<'_>, role: Role, name: &str) {
    let named = h.query_all_by_role_and_label(role, name).last();
    named.unwrap_or_else(|| panic!("no {role:?} {name}")).click();
    h.run();
}

fn click_at(h: &mut Harness<'_>, at: Pos2) {
    h.hover_at(at);
    h.run();
    h.drag_at(at);
    h.run();
    h.drop_at(at);
    h.run();
}

fn open_menu(h: &mut Harness<'_>, name: &str) {
    let at = title(h, name).center();
    click_at(h, at);
}

fn row(h: &Harness<'_>, name: &str) -> Rect {
    h.get_by_role_and_label(Role::MenuItem, name).rect()
}

fn listed(h: &Harness<'_>, name: &str) -> Pos2 {
    h.get_by_role_and_label(Role::ListBoxOption, name).rect().center()
}

/// Drag from here over these places, and let go at the last.
fn drag(h: &mut Harness<'_>, from: Pos2, over: &[Pos2]) {
    hold(h, from, over);
    h.drop_at(*over.last().unwrap());
    h.run();
}

fn hold(h: &mut Harness<'_>, from: Pos2, over: &[Pos2]) {
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    let mut last = from;
    for to in over {
        for part in [0.3, 0.7, 1.0] {
            h.hover_at(last + (*to - last) * part);
            h.run();
        }
        last = *to;
    }
}

fn open_commands(h: &mut Harness<'_>, app: &RefCell<App>, category: &str) {
    if !app.borrow().customize.is_open() {
        assert!(CUSTOMIZE.run(&mut app.borrow_mut()));
        h.run();
    }
    click(h, Role::Tab, "Commands");
    click(h, Role::ListBoxOption, category);
}

fn type_name(h: &mut Harness<'_>, name: &str) {
    h.event(egui::Event::Text(name.to_string()));
    h.run();
    click(h, Role::Button, "OK");
}

/// Drag New Menu to the menu bar, in front of this menu, and call it this.
fn make_menu(h: &mut Harness<'_>, app: &RefCell<App>, before: &str, name: &str) {
    open_commands(h, app, "New Menu");
    let to = title(h, before).left_center() + vec2(4.0, 0.0);
    let from = h.query_all_by_role_and_label(Role::ListBoxOption, "New Menu");
    let from = from.map(|row| row.rect()).max_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
    drag(h, from.center(), &[to]);
    type_name(h, name);
}

/// Nowhere near a menu, a toolbar or the Customize window.
const AWAY: Pos2 = egui::pos2(1050.0, 700.0);

const FIRST: [&str; 8] = ["File", "Edit", "Align", "Page", "Object", "Effects", "View", "Help"];

#[test]
fn a_menu_of_ones_own_is_kept_until_the_menu_bar_is_reset() {
    let settings = Settings::new();
    {
        let app = settings.start();
        let mut h = harness(&app);
        assert!(!view::RESET_MENU.enabled(&app.borrow()), "nothing to put back yet");
        make_menu(&mut h, &app, "Align", "Mine");
        assert_eq!(names(&h)[..4], ["File", "Edit", "Mine", "Align"]);

        // From the window over the title, which opens the menu, and into it.
        open_commands(&mut h, &app, "Object");
        let mine = title(&h, "Mine");
        let inside = mine.left_bottom() + vec2(20.0, 12.0);
        let from = listed(&h, "Caption");
        drag(&mut h, from, &[mine.center(), inside]);
        assert_eq!(rows(&h), ["Caption"]);
        // On the title: at the end.
        let from = listed(&h, "Ribbon Text");
        drag(&mut h, from, &[mine.center()]);
        assert_eq!(rows(&h), ["Caption", "Ribbon Text"]);

        // Out of Edit into Mine, before Caption; and off Edit altogether.
        open_menu(&mut h, "Edit");
        let from = row(&h, "Undo").center();
        drag(&mut h, from, &[mine.center(), inside]);
        assert_eq!(rows(&h), ["Undo", "Caption", "Ribbon Text"]);
        open_menu(&mut h, "Edit");
        assert!(!rows(&h).contains(&"Undo".to_string()));
        let from = row(&h, "Redo").center();
        drag(&mut h, from, &[AWAY]);
        assert!(!rows(&h).contains(&"Redo".to_string()));
        assert_eq!(app.borrow().editor.page.items().len(), 0, "nothing ran");
    }
    assert!(settings.text().starts_with("# mine\n"));
    {
        let app = settings.start();
        let mut h = harness(&app);
        assert_eq!(names(&h)[..4], ["File", "Edit", "Mine", "Align"]);
        open_menu(&mut h, "Mine");
        assert_eq!(rows(&h), ["Undo", "Caption", "Ribbon Text"]);
        click(&mut h, Role::MenuItem, "Caption");
        // Its window is answered first.
        click(&mut h, Role::Button, "OK");
        assert_eq!(app.borrow().editor.page.items().len(), 1);
        open_menu(&mut h, "Edit");
        assert_eq!(rows(&h)[0], "Cut", "no line is left at the top");
        h.key_press(Key::Escape);
        h.run();

        // The menu's command asks first.
        open_menu(&mut h, "View");
        click(&mut h, Role::MenuItem, "Reset Menu");
        click(&mut h, Role::Button, "No");
        assert_eq!(names(&h).len(), 9);
        h.key_press_modifiers(Modifiers::COMMAND | Modifiers::ALT, Key::R);
        h.run();
        click(&mut h, Role::Button, "Yes");
        assert_eq!(names(&h), FIRST);
        open_menu(&mut h, "Edit");
        assert_eq!(rows(&h)[..2], ["Undo add caption", "Redo"]);
    }
    assert_eq!(settings.text(), "# mine\n");
}

#[test]
fn menus_move_and_go_and_ones_own_is_renamed_and_deleted() {
    let settings = Settings::new();
    let app = settings.start();
    let mut h = harness(&app);
    make_menu(&mut h, &app, "File", "Mine");

    // A built-in menu goes in a menu, and never in itself.
    open_commands(&mut h, &app, "Built-in Menus");
    let mine = title(&h, "Mine");
    let from = listed(&h, "Arrange");
    drag(&mut h, from, &[mine.center(), mine.left_bottom() + vec2(20.0, 12.0)]);
    assert_eq!(rows(&h), ["Arrange"]);
    let row_at = row(&h, "Arrange").center();
    click_at(&mut h, row_at);
    assert!(rows(&h).contains(&"Bring Forward".to_string()), "it opens beside its row");
    let inner = row(&h, "Bring Forward").center();
    drag(&mut h, mine.center(), &[inner]);
    assert_eq!(names(&h)[0], "Mine", "Mine cannot be in Arrange: Arrange is in Mine");

    // Help goes to the front, View off the bar.
    let (help, view) = (title(&h, "Help").center(), title(&h, "View").center());
    drag(&mut h, help, &[mine.left_center() + vec2(3.0, 0.0)]);
    let view_now = view + vec2(title(&h, "Help").width(), 0.0);
    drag(&mut h, view_now, &[AWAY]);
    assert_eq!(names(&h), ["Help", "Mine", "File", "Edit", "Align", "Page", "Object", "Effects"]);

    // Renamed by a right-click; a name that is taken is asked for again.
    let at = title(&h, "Mine").center();
    h.hover_at(at);
    h.run();
    for pressed in [true, false] {
        let (button, modifiers) = (egui::PointerButton::Secondary, Modifiers::NONE);
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        h.run();
    }
    click(&mut h, Role::MenuItem, "Rename...");
    type_name(&mut h, "file");
    click(&mut h, Role::Button, "OK");
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    type_name(&mut h, "Favourites");
    assert_eq!(names(&h)[1], "Favourites");
    assert!(settings.text().contains("menu Favourites = menu Arrange\n"), "{}", settings.text());

    // Dragged off, it asks first.
    let at = title(&h, "Favourites").center();
    drag(&mut h, at, &[AWAY]);
    click(&mut h, Role::Button, "No");
    assert_eq!(names(&h)[1], "Favourites");
    drag(&mut h, at, &[AWAY]);
    click(&mut h, Role::Button, "Yes");
    assert_eq!(names(&h)[..2], ["Help", "File"]);

    // Reset... for the menu bar, on the Toolbars tab, brings View back.
    click(&mut h, Role::Tab, "Toolbars");
    click(&mut h, Role::ListBoxOption, "Menu Bar");
    click(&mut h, Role::Button, "Reset...");
    click(&mut h, Role::Button, "Yes");
    assert_eq!(names(&h), FIRST);
    assert_eq!(settings.text(), "# mine\n");
}

#[test]
fn a_command_goes_from_a_toolbar_to_a_menu_and_back() {
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h = harness(&app);
    open_commands(&mut h, &app, "File");
    let button = |h: &Harness<'_>, name: &str| {
        let mut named = h.query_all_by_role_and_label(Role::Button, name);
        named.find(|b| b.rect().height() == 30.0).map(|b| b.rect().center())
    };
    let to = title(&h, "Page").center();
    let from = button(&h, "Bring Forward").unwrap();
    drag(&mut h, from, &[to]);
    assert_eq!(rows(&h).last().unwrap(), "Bring Forward");
    assert!(button(&h, "Bring Forward").is_none());
    let (from, to) = (row(&h, "Bring Forward").center(), button(&h, "Page Settings").unwrap());
    drag(&mut h, from, &[to]);
    assert!(button(&h, "Bring Forward").is_some());
    assert!(!rows(&h).contains(&"Bring Forward".to_string()));
    // Just under Redo, over the line: the end of that group, not the start of the next.
    open_menu(&mut h, "Edit");
    let from = button(&h, "Page Settings").unwrap();
    let under_redo = row(&h, "Redo").center_bottom() + vec2(0.0, 2.0);
    drag(&mut h, from, &[under_redo]);
    assert_eq!(rows(&h)[..4], ["Undo", "Redo", "Settings...", "Cut"]);
    assert!(row(&h, "Settings...").top() < row(&h, "Redo").bottom() + 1.0);
    // A command has no place in the menu bar itself: it stays where it was.
    let from = button(&h, "Bring Forward").unwrap();
    drag(&mut h, from, &[egui::pos2(900.0, 8.0)]);
    assert!(button(&h, "Bring Forward").is_some());
    assert_eq!(names(&h), FIRST);
}

#[test]
fn a_menu_button_on_a_toolbar_shows_the_menu_as_it_was_changed() {
    let settings = Settings::new();
    fs::write(settings.0.join("settings"), "menu Publish To = Object > Caption\n").unwrap();
    let app = settings.start();
    let mut h = harness(&app);
    click(&mut h, Role::Button, "Publish");
    assert_eq!(rows(&h).last().unwrap(), "Caption", "after those the line does not name");
}

#[test]
fn menus_with_no_room_go_on_a_second_row() {
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h =
        Harness::builder().with_size(vec2(220.0, 500.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let help = h.query_all_by_role_and_label(Role::Button, "Help");
    let help = help.map(|b| b.rect()).min_by(|a, b| a.top().total_cmp(&b.top())).unwrap();
    assert!(help.top() > 10.0 && help.right() <= 220.0, "{help:?}");
    click_at(&mut h, help.center());
    assert!(rows(&h).contains(&"openscrap Help".to_string()));
}

/// Pictures to look at: `target/tmp/customize-menus-shots`.
#[test]
fn the_menus_are_drawn_while_they_are_changed() {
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
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h = Harness::builder()
        .with_size(SIZE)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("customize-menus-shots");
    fs::create_dir_all(&dir).unwrap();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        picture
    };
    let start = shot(&mut h, "start");
    make_menu(&mut h, &app, "Help", "Mine");
    open_menu(&mut h, "Edit");
    let at = row(&h, "Arrange").center();
    click_at(&mut h, at);
    let open = shot(&mut h, "open");
    assert_ne!(open, start);
    let (from, to) = (row(&h, "Copy").center(), row(&h, "Send Backward"));
    let over = [row(&h, "Arrange").center(), to.left_center() + vec2(30.0, -4.0)];
    hold(&mut h, from, &over);
    assert_ne!(shot(&mut h, "dragging-a-command"), open);
    h.drop_at(to.center());
    h.run();
    let (from, to) = (title(&h, "Mine").center(), title(&h, "Page").left_center());
    hold(&mut h, from, &[to + vec2(3.0, 0.0)]);
    assert_ne!(shot(&mut h, "dragging-a-menu"), open);
}
