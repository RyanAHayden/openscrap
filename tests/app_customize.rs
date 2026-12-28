//! The Customize window and Add or Remove Buttons driven in the app's window: buttons are hidden,
//! moved and put on toolbars, shortcuts changed, the app is started again and has all of it, and
//! Reset puts it back. The rules are in research/customize.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::toolbars::CUSTOMIZE;
use openscrap::app::{App, customize, edit, preferences};
use openscrap::features::Extras;

/// A settings file of the test's own, gone when the test ends.
struct Settings(PathBuf);

impl Settings {
    fn new() -> Settings {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-customize-{}-{made}", std::process::id());
        Settings(std::env::temp_dir().join(name))
    }

    fn file(&self) -> PathBuf {
        self.0.join("settings")
    }

    fn text(&self) -> String {
        fs::read_to_string(self.file()).unwrap_or_default()
    }

    /// The app as it starts, with what the settings file says.
    fn start(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.settings = Some(self.file());
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        assert_eq!(customize::load(&mut app), Vec::<String>::new());
        RefCell::new(app)
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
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

/// The names of the toolbar buttons on screen, row by row.
fn buttons(h: &Harness<'_>) -> Vec<String> {
    let mut found: Vec<(String, Rect)> = h
        .query_all_by_role(Role::Button)
        .map(|b| (b.accesskit_node().label().unwrap_or_default().to_string(), b.rect()))
        .filter(|(_, rect)| rect.height() == 30.0 && rect.width() > 15.0)
        .collect();
    found.sort_by(|a, b| (a.1.top(), a.1.left()).partial_cmp(&(b.1.top(), b.1.left())).unwrap());
    found.into_iter().map(|b| b.0).collect()
}

fn has(h: &Harness<'_>, button: &str) -> bool {
    buttons(h).iter().any(|name| name == button)
}

fn place(h: &Harness<'_>, button: &str) -> Pos2 {
    let mut named = h.query_all_by_role_and_label(Role::Button, button);
    named.find(|b| b.rect().height() == 30.0).expect(button).rect().center()
}

fn press(h: &mut Harness<'_>, button: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, button).last();
    named.unwrap_or_else(|| panic!("no button {button}")).click();
    h.run();
}

fn pick(h: &mut Harness<'_>, role: Role, name: &str) {
    let named = h.query_all_by_role_and_label(role, name).last();
    named.unwrap_or_else(|| panic!("no {role:?} {name}")).click();
    h.run();
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn open(h: &mut Harness<'_>, app: &RefCell<App>, tab: &str) {
    if !app.borrow().customize.is_open() {
        assert!(CUSTOMIZE.run(&mut app.borrow_mut()));
        h.run();
    }
    pick(h, Role::Tab, tab);
}

fn drag(h: &mut Harness<'_>, from: Pos2, to: Pos2) {
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    // In steps: a drag starts once the pointer has moved a little.
    for part in [0.3, 0.7, 1.0] {
        h.hover_at(from + (to - from) * part);
        h.run();
    }
    h.drop_at(to);
    h.run();
}

/// Open the menu at a toolbar's end, the first or the second, and the list of this toolbar.
fn add_or_remove(h: &mut Harness<'_>, at: usize, toolbar: &str) {
    let ends: Vec<_> =
        h.query_all_by_role_and_label(Role::Button, "Add or Remove Buttons").collect();
    ends[at].click();
    h.run();
    h.get_by_role_and_label(Role::MenuItem, toolbar).hover();
    h.run_steps(8);
}

fn ticked(h: &Harness<'_>, row: &str) -> bool {
    let node = h.get_by_role_and_label(Role::MenuItem, row);
    node.accesskit_node().toggled() == Some(Toggled::True)
}

fn captions(app: &RefCell<App>) -> usize {
    app.borrow().editor.page.items().len()
}

/// Pick a command on the Keyboard tab and press keys in the shortcut box.
fn press_new(h: &mut Harness<'_>, command: &str, modifiers: Modifiers, pressed: Key) {
    pick(h, Role::ListBoxOption, command);
    pick(h, Role::TextInput, "Press new shortcut key:");
    key(h, modifiers, pressed);
}

fn category(h: &mut Harness<'_>, now: &str, to: &str) {
    pick(h, Role::ComboBox, &format!("Category: {now}"));
    let named = h.query_all_by_role_and_label(Role::Button, to).last();
    named.unwrap_or_else(|| panic!("no category {to}")).click();
    h.run();
}

#[test]
fn a_hidden_button_and_a_changed_shortcut_are_kept_until_reset() {
    let settings = Settings::new();
    fs::create_dir_all(&settings.0).unwrap();
    fs::write(settings.file(), "# mine\nundo levels = 20\n").unwrap();
    {
        let app = settings.start();
        let mut h = harness(&app);
        let all = buttons(&h);
        add_or_remove(&mut h, 0, "Standard");
        assert!(ticked(&h, "Save"));
        pick(&mut h, Role::MenuItem, "Save");
        assert!(!ticked(&h, "Save"), "the list stays open");
        key(&mut h, Modifiers::NONE, Key::Escape);
        key(&mut h, Modifiers::NONE, Key::Escape);
        let fewer: Vec<_> = all.into_iter().filter(|name| name != "Save").collect();
        assert_eq!(buttons(&h), fewer);

        open(&mut h, &app, "Keyboard");
        category(&mut h, "File", "Object");
        press_new(&mut h, "Caption", Modifiers::COMMAND, Key::K);
        assert!(h.query_by_label("Currently not assigned.").is_some());
        press(&mut h, "Assign");
        assert!(h.query_by_role_and_label(Role::ListBoxOption, "Ctrl+K").is_some());
        pick(&mut h, Role::ListBoxOption, "Ctrl+4");
        press(&mut h, "Remove");
        assert_eq!(captions(&app), 0, "the page gets no keys while the window is open");
        press(&mut h, "Close");
        key(&mut h, Modifiers::COMMAND, Key::Num4);
        assert_eq!(captions(&app), 0);
        key(&mut h, Modifiers::COMMAND, Key::K);
        press(&mut h, "OK");
        assert_eq!(captions(&app), 1);
    }
    assert!(settings.text().starts_with("# mine\nundo levels = 20\n"));
    {
        let app = settings.start();
        let mut h = harness(&app);
        assert!(!has(&h, "Save") && has(&h, "Open"));
        key(&mut h, Modifiers::COMMAND, Key::K);
        press(&mut h, "OK");
        assert_eq!(captions(&app), 1);
        // The menu shows it too.
        press(&mut h, "Object");
        let row = h.get_by_role_and_label(Role::MenuItem, "Caption");
        assert_eq!(row.accesskit_node().data().keyboard_shortcut(), Some("Ctrl+K"));
        key(&mut h, Modifiers::NONE, Key::Escape);

        open(&mut h, &app, "Toolbars");
        pick(&mut h, Role::ListBoxOption, "Standard");
        press(&mut h, "Reset...");
        press(&mut h, "Yes");
        pick(&mut h, Role::Tab, "Keyboard");
        press(&mut h, "Reset All");
        press(&mut h, "Yes");
        press(&mut h, "Close");
        assert!(has(&h, "Save"));
        key(&mut h, Modifiers::COMMAND, Key::K);
        assert_eq!(captions(&app), 1);
        key(&mut h, Modifiers::COMMAND, Key::Num4);
        press(&mut h, "OK");
        assert_eq!(captions(&app), 2);
    }
    assert_eq!(settings.text(), "# mine\nundo levels = 20\n");
}

#[test]
fn a_toolbar_of_ones_own_is_made_filled_renamed_and_deleted() {
    let settings = Settings::new();
    {
        let app = settings.start();
        let mut h = harness(&app);
        open(&mut h, &app, "Toolbars");
        let greyed = |h: &Harness<'_>, name: &str| {
            h.get_by_role_and_label(Role::Button, name).accesskit_node().is_disabled()
        };
        pick(&mut h, Role::ListBoxOption, "Common");
        assert!(greyed(&h, "Rename...") && greyed(&h, "Delete") && !greyed(&h, "Reset..."));

        // A name that is taken is asked for again.
        press(&mut h, "New...");
        h.event(egui::Event::Text("common".to_string()));
        h.run();
        key(&mut h, Modifiers::NONE, Key::Enter);
        assert_eq!(app.borrow().toolbars.bars.len(), 3);
        press(&mut h, "OK");
        key(&mut h, Modifiers::COMMAND, Key::A);
        h.event(egui::Event::Text("Mine".to_string()));
        h.run();
        press(&mut h, "OK");
        assert_eq!(app.borrow().toolbars.bars[3].name, "Mine");

        // Zoom In has no icon: its button shows its name.
        pick(&mut h, Role::Tab, "Commands");
        pick(&mut h, Role::ListBoxOption, "View");
        let end = h
            .query_all_by_role_and_label(Role::Button, "Add or Remove Buttons")
            .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
            .unwrap()
            .rect();
        let on_mine = end.left_center() - vec2(10.0, 0.0);
        let from = h.get_by_role_and_label(Role::ListBoxOption, "Zoom In").rect().center();
        drag(&mut h, from, on_mine);
        pick(&mut h, Role::ListBoxOption, "Built-in Menus");
        let from = h.get_by_role_and_label(Role::ListBoxOption, "Arrange").rect().center();
        drag(&mut h, from, on_mine - vec2(15.0, 0.0));
        assert_eq!(buttons(&h)[22..], ["Arrange", "Zoom In"], "Arrange went before Zoom In");

        // Undo goes from Standard to Mine; Save is dragged off.
        let (undo, save) = (place(&h, "Undo"), place(&h, "Save"));
        drag(&mut h, undo, on_mine + vec2(120.0, 0.0));
        drag(&mut h, save, egui::pos2(60.0, 600.0));
        assert_eq!(buttons(&h).iter().filter(|name| *name == "Undo").count(), 1);
        assert_eq!(buttons(&h).last().unwrap(), "Undo");
        assert!(!has(&h, "Save"));
        press(&mut h, "Close");
        let before = app.borrow().editor.zoom_percent();
        press(&mut h, "Zoom In");
        assert!(app.borrow().editor.zoom_percent() > before);
        press(&mut h, "Arrange");
        assert!(h.query_by_role_and_label(Role::MenuItem, "Bring Forward").is_some());
    }
    let app = settings.start();
    let mut h = harness(&app);
    assert_eq!(buttons(&h)[20..], ["Arrange", "Zoom In", "Undo"]);
    open(&mut h, &app, "Toolbars");
    pick(&mut h, Role::CheckBox, "Mine");
    assert!(!has(&h, "Zoom In"));
    press(&mut h, "Rename...");
    h.event(egui::Event::Text("Zooming".to_string()));
    h.run();
    press(&mut h, "OK");
    press(&mut h, "Close");

    // It is in View > Toolbars, under its name.
    press(&mut h, "View");
    h.get_by_role_and_label(Role::MenuItem, "Toolbars").hover();
    h.run_steps(8);
    assert!(!ticked(&h, "Zooming"));
    pick(&mut h, Role::MenuItem, "Zooming");
    assert!(has(&h, "Zoom In"));

    open(&mut h, &app, "Toolbars");
    pick(&mut h, Role::ListBoxOption, "Zooming");
    press(&mut h, "Delete");
    press(&mut h, "Yes");
    assert!(!has(&h, "Zoom In"));
    assert!(!settings.text().contains("Zooming"), "{}", settings.text());
}

#[test]
fn a_shortcut_is_taken_from_the_command_that_had_it() {
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h = harness(&app);
    open(&mut h, &app, "Keyboard");
    category(&mut h, "File", "Object");
    // Paste's key, which egui tells of in its own way.
    pick(&mut h, Role::ListBoxOption, "Caption");
    pick(&mut h, Role::TextInput, "Press new shortcut key:");
    h.event(egui::Event::Paste("words".to_string()));
    h.run();
    assert!(h.query_by_label("Currently assigned to: Paste").is_some());
    press(&mut h, "Assign");
    assert!(app.borrow().customize.shortcuts().of(&edit::PASTE).is_empty());

    // Keys the app needs are refused, and Tab is a key like others.
    press_new(&mut h, "Caption", Modifiers::NONE, Key::ArrowUp);
    assert!(h.query_by_label("The arrow keys move the selected objects.").is_some());
    press_new(&mut h, "Caption", Modifiers::NONE, Key::Tab);
    assert!(h.query_by_label_contains("Currently assigned to: ").is_some());
    // Escape leaves the box, then closes the window.
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(app.borrow().customize.is_open());
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!app.borrow().customize.is_open());

    h.event(egui::Event::Paste("words".to_string()));
    h.run();
    press(&mut h, "OK");
    assert_eq!(captions(&app), 1);
}

#[test]
fn buttons_with_no_room_are_in_the_menu_at_the_end() {
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h =
        Harness::builder().with_size(vec2(380.0, 500.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    assert!(!has(&h, "Help") && has(&h, "Send To Back"));
    let ends: Vec<_> =
        h.query_all_by_role_and_label(Role::Button, "Add or Remove Buttons").collect();
    assert!(ends.iter().all(|end| end.rect().right() <= 380.0));
    ends[1].click();
    h.run();
    for toolbar in ["Standard", "Common"] {
        assert!(h.query_by_role_and_label(Role::MenuItem, toolbar).is_some(), "{toolbar}");
    }
    pick(&mut h, Role::MenuItem, "openscrap Help");
    assert!(app.borrow().help.page.is_some());
}

#[test]
fn options_change_the_icons_and_the_tooltips() {
    let settings = Settings::new();
    let app = settings.start();
    let mut h = harness(&app);
    open(&mut h, &app, "Options");
    pick(&mut h, Role::CheckBox, "Show shortcut keys in ScreenTips");
    press(&mut h, "Close");
    let tip = |h: &mut Harness<'_>| {
        let at = place(h, "New");
        h.hover_at(egui::pos2(500.0, 600.0));
        h.run();
        h.hover_at(at);
        h.run_steps(60);
        let shown = h.query_by_role_and_label(Role::Label, "New (Ctrl+N)").is_some();
        shown || h.query_by_role_and_label(Role::Label, "New").is_some()
    };
    assert!(tip(&mut h));
    assert!(h.query_by_role_and_label(Role::Label, "New (Ctrl+N)").is_some());
    open(&mut h, &app, "Options");
    pick(&mut h, Role::CheckBox, "Show ScreenTips on toolbars");
    press(&mut h, "Close");
    assert!(!tip(&mut h));
    open(&mut h, &app, "Options");
    pick(&mut h, Role::CheckBox, "Large icons");
    let new = h.get_by_role_and_label(Role::Button, "New").rect();
    assert_eq!(new.size(), vec2(40.0, 40.0));
    let again = settings.start();
    let toolbars = &again.borrow().toolbars;
    assert!(toolbars.large_icons && !toolbars.tips && toolbars.keys_in_tips);
}

/// Pictures to look at: `target/tmp/customize-shots`.
#[test]
fn the_window_is_drawn() {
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
        .with_size(vec2(900.0, 640.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("customize-shots");
    fs::create_dir_all(&dir).unwrap();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        picture
    };
    let start = shot(&mut h, "start");
    add_or_remove(&mut h, 1, "Common");
    assert_ne!(shot(&mut h, "add-or-remove"), start);
    key(&mut h, Modifiers::NONE, Key::Escape);
    key(&mut h, Modifiers::NONE, Key::Escape);
    app.borrow_mut().toolbars.add("Mine");
    let zoom = openscrap::app::toolbars::Tool::for_command(&openscrap::app::view::ZOOM_IN);
    app.borrow_mut().toolbars.place(3, 0, zoom);
    for tab in ["Toolbars", "Commands", "Keyboard", "Options"] {
        open(&mut h, &app, tab);
        if tab == "Keyboard" {
            press_new(&mut h, "New", Modifiers::COMMAND, Key::Z);
        }
        assert_ne!(shot(&mut h, tab), start);
    }
    open(&mut h, &app, "Commands");
    let from = h.get_by_role_and_label(Role::ListBoxOption, "Save").rect().center();
    h.hover_at(from);
    h.drag_at(from);
    h.run();
    let to = place(&h, "Undo");
    h.hover_at(from + vec2(20.0, 0.0));
    h.run();
    h.hover_at(to);
    h.run();
    assert_ne!(shot(&mut h, "dragging"), start);
}
