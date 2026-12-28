//! Rename and Delete on a theme in the Create New Scrapbook window, driven in the app's window. What
//! the original does is in research/new-scrapbook.md.

use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::features::Extras;
use openscrap::template::{file_name, rename_theme};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

thread_local! {
    /// Where this test's trash is.
    static TRASH: RefCell<PathBuf> = const { RefCell::new(PathBuf::new()) };
}

/// A folder of the test's own with the user's themes in it, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// The user's themes: Blank Scrapbook, Garden and Sea.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-themes-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(folder.trash()).unwrap();
        fs::create_dir_all(folder.themes()).unwrap();
        for name in ["Blank Scrapbook", "Garden", "Sea"] {
            fs::write(folder.theme(name), template()).unwrap();
        }
        TRASH.set(folder.trash());
        folder
    }

    fn themes(&self) -> PathBuf {
        self.0.join("documents/Templates")
    }

    fn theme(&self, name: &str) -> PathBuf {
        self.themes().join(format!("{name}.sm2t"))
    }

    fn trash(&self) -> PathBuf {
        self.0.join("trash")
    }

    fn app(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.0.join("documents/Projects"));
        app.open.trash = |path| {
            let to = TRASH.with_borrow(|trash| trash.join(path.file_name().unwrap()));
            fs::rename(path, to).map_err(|e| trash::Error::Unknown { description: e.to_string() })
        };
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn template() -> Vec<u8> {
    let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("_sbm_template.sbm", SimpleFileOptions::default()).unwrap();
    zip.write_all(&fs::read(pages).unwrap()).unwrap();
    zip.finish().unwrap().into_inner()
}

/// The app's window with Create New Scrapbook open.
fn window(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(1000.0, 720.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    h
}

fn key(h: &mut Harness<'_>, key: Key) {
    h.key_press(key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

/// Pick this row of the theme's right-click menu.
fn menu(h: &mut Harness<'_>, theme: &str, row: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, theme).click_secondary();
    h.run();
    h.get_by_label(row).click();
    h.run();
}

/// Type a new name in the field under the theme, which has its old name selected.
fn typed(h: &mut Harness<'_>, name: &str) {
    let fields: Vec<_> = h.query_all_by_role(Role::TextInput).collect();
    let field = fields.iter().find(|field| field.is_focused()).expect("a field has the focus");
    field.type_text(name);
    h.run();
}

fn listed(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption);
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

fn picked(h: &Harness<'_>) -> Option<String> {
    let mut options = h.query_all_by_role(Role::ListBoxOption);
    let one = options.find(|one| {
        let node = one.accesskit_node();
        node.is_selected() == Some(true) || node.toggled() == Some(Toggled::True)
    })?;
    one.accesskit_node().label().map(|label| label.to_string())
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

#[test]
fn a_theme_is_renamed_in_the_list_and_on_the_disk() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    menu(&mut h, "Garden", "Rename");
    typed(&mut h, "Zoo: day/1");
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h), ["Blank Scrapbook", "Sea", "Zoo_ day_1"]);
    assert!(folder.theme("Zoo_ day_1").is_file() && !folder.theme("Garden").exists());

    // It is the picked one: OK makes the scrapbook from it.
    press(&mut h, "OK");
    let made = app.borrow().editor.file().map(Path::to_path_buf).expect("a scrapbook was made");
    assert!(fs::read_to_string(made).unwrap().contains("Zoo_ day_1.sm2t"));
}

#[test]
fn escape_and_an_empty_name_leave_the_theme_and_a_click_elsewhere_renames_it() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    menu(&mut h, "Garden", "Rename");
    typed(&mut h, "Zoo");
    key(&mut h, Key::Escape);
    assert_eq!(listed(&h), ["Blank Scrapbook", "Garden", "Sea"], "the window is still open");
    menu(&mut h, "Garden", "Rename");
    typed(&mut h, " .");
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h), ["Blank Scrapbook", "Garden", "Sea"]);
    menu(&mut h, "Garden", "Rename");
    typed(&mut h, "garden");
    h.get_by_role_and_label(Role::ListBoxOption, "Sea").click();
    h.run();
    assert_eq!(listed(&h), ["Blank Scrapbook", "garden", "Sea"]);
    assert_eq!(picked(&h).as_deref(), Some("Sea"), "the theme clicked is picked");
}

#[test]
fn what_is_clicked_to_end_the_typing_loses_no_name_and_changes_no_other_theme() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    // OK takes the name first.
    menu(&mut h, "Garden", "Rename");
    typed(&mut h, "Zoo");
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run();
    assert!(folder.theme("Zoo").exists());
    if app.borrow().editor.file().is_some() {
        h.key_press_modifiers(Modifiers::COMMAND, Key::N);
        h.run();
    }
    // The list is in another order after it: the menu of the one clicked does not end up on another.
    menu(&mut h, "Zoo", "Rename");
    typed(&mut h, "Garden");
    h.get_by_role_and_label(Role::ListBoxOption, "Sea").click_secondary();
    h.run();
    assert_eq!(listed(&h), ["Blank Scrapbook", "Garden", "Sea"]);
    menu(&mut h, "Sea", "Delete");
    assert!(shows(&h, "Send template \"Sea\" to the"));
}

#[test]
fn a_taken_name_is_told_and_neither_theme_changes() {
    let folder = Folder::new();
    fs::write(folder.theme("Sea"), b"the other theme").unwrap();
    let app = folder.app();
    let mut h = window(&app);
    for name in ["sea", "Blank Scrapbook"] {
        menu(&mut h, "Garden", "Rename");
        typed(&mut h, name);
        key(&mut h, Key::Enter);
        assert!(shows(&h, &format!("A template named '{name}' already exists")));
        key(&mut h, Key::Enter);
    }
    assert_eq!(listed(&h), ["Blank Scrapbook", "Garden", "Sea"]);
    assert_eq!(fs::read(folder.theme("Sea")).unwrap(), b"the other theme");
    let error = rename_theme(&folder.theme("Garden"), "Sea").unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
}

#[test]
fn delete_asks_and_puts_the_theme_in_the_trash() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    menu(&mut h, "Garden", "Delete");
    assert!(shows(&h, "Send template \"Garden\" to the"));
    key(&mut h, Key::Escape);
    assert!(folder.theme("Garden").exists());
    assert_eq!(listed(&h).len(), 3, "the window is back");
    menu(&mut h, "Garden", "Delete");
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h), ["Blank Scrapbook", "Sea"]);
    assert!(!folder.theme("Garden").exists());
    assert!(folder.trash().join("Garden.sm2t").is_file(), "it can be got back");
}

#[test]
fn blank_scrapbook_stays() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    for row in ["Rename", "Delete"] {
        menu(&mut h, "Blank Scrapbook", row);
        assert!(shows(&h, "Blank Scrapbook cannot be renamed or deleted"));
        key(&mut h, Key::Enter);
        assert_eq!(listed(&h).len(), 3);
    }
    assert!(folder.theme("Blank Scrapbook").exists());
}

#[cfg(unix)]
#[test]
fn a_read_only_install_gives_a_notice() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new();
    let app = folder.app();
    let allow = |mode| {
        fs::set_permissions(folder.themes(), fs::Permissions::from_mode(mode)).unwrap();
    };
    allow(0o555);
    if fs::write(folder.themes().join("probe"), b"").is_ok() {
        eprintln!("skipped: this user can write to a read-only folder");
        return;
    }
    let mut h = window(&app);
    menu(&mut h, "Garden", "Rename");
    typed(&mut h, "Zoo");
    key(&mut h, Key::Enter);
    let renamed = shows(&h, "The template could not be renamed.");
    key(&mut h, Key::Enter);
    menu(&mut h, "Garden", "Delete");
    key(&mut h, Key::Enter);
    let deleted = shows(&h, "The template could not be sent to the ");
    key(&mut h, Key::Enter);
    let left = listed(&h);
    allow(0o755);
    assert!(renamed && deleted, "each is told");
    assert_eq!(left, ["Blank Scrapbook", "Garden", "Sea"]);
}

#[test]
fn a_name_is_made_fit_for_a_file() {
    assert_eq!(file_name(" a<b>|c. "), "a_b__c");
    assert_eq!(file_name("..\\up"), "_up");
    assert_eq!(file_name(" .. "), "");
}

/// The second click brings the window to the front, over the menu that is open already.
#[test]
fn a_second_right_click_beside_the_open_menu_leaves_it_in_front() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    let garden = h.get_by_role_and_label(Role::ListBoxOption, "Garden").rect();
    // The menu opens right and down of the first click, so the second one is not on it.
    for at in [garden.center(), garden.center() - vec2(30.0, 30.0)] {
        h.hover_at(at);
        h.run();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            h.run();
        }
    }
    h.get_by_role_and_label(Role::MenuItem, "Delete").click();
    h.run();
    assert!(shows(&h, "Send template \"Garden\" to the"));
}
