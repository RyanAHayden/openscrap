//! Save, Save As and the "Save changes to <name>.sbm?" question on New, Open and Exit, driven in
//! the app's window. What the original does is in research/saving.md.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;

use egui::{Key, Modifiers, Role, ViewportCommand, ViewportEvent, ViewportId, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::open::Browsing;
use openscrap::app::save::documents_folder;
use openscrap::app::{App, file};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement};

thread_local! {
    /// The file the test picks in the system's file window.
    static BROWSED: Cell<Option<PathBuf>> = const { Cell::new(None) };

    /// Where this test's trash is.
    static TRASH: RefCell<PathBuf> = const { RefCell::new(PathBuf::new()) };
}

/// Put this in the test's trash. One of the same name there stays, as in the system's.
fn to_trash(path: &Path) -> Result<(), trash::Error> {
    let mut to = TRASH.with_borrow(|trash| trash.join(path.file_name().unwrap()));
    while to.exists() {
        to.as_mut_os_string().push(" again");
    }
    fs::rename(path, to).map_err(|e| trash::Error::Unknown { description: e.to_string() })
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "openscrap-save-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(path.join("trash")).unwrap();
        TRASH.set(path.join("trash"));
        Folder(path)
    }

    /// A project "Trip" with a photo, in a folder of its own that holds other files too.
    fn trip(&self) -> PathBuf {
        let folder = self.0.join("first");
        let images = folder.join("Resources/AutoPlay/Images");
        fs::create_dir_all(&images).unwrap();
        fs::write(images.join("beach day.jpg"), b"the photo").unwrap();
        fs::write(folder.join("thumbnail.dat"), b"small").unwrap();
        fs::write(folder.join("taxes.txt"), b"not the project's").unwrap();
        let from = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/project/photo.sbm");
        let file = folder.join("Trip.sbm");
        fs::copy(from, &file).unwrap();
        file
    }

    fn scrapbooks(&self) -> PathBuf {
        self.0.join("scrapbooks")
    }

    /// A scrapbook "Zoo" with another scrapbook and a photo of the person's own in its folder.
    fn zoo(&self) -> PathBuf {
        let zoo = self.scrapbooks().join("Zoo");
        fs::create_dir_all(zoo.join("mine")).unwrap();
        fs::write(zoo.join("Zoo.sbm"), b"another scrapbook").unwrap();
        fs::write(zoo.join("Farm.sbm"), b"a second scrapbook").unwrap();
        fs::write(zoo.join("mine/cow.jpg"), b"the only copy").unwrap();
        zoo
    }

    /// The app on this project file, or on an empty page.
    fn app(&self, file: Option<&Path>) -> RefCell<App> {
        let mut app = match file {
            Some(file) => App::new(open(file)),
            None => App::blank(Extras::none()),
        };
        app.save.folder = Some(self.scrapbooks());
        app.open.browse = |_, _| {
            let (tell, answer) = channel();
            tell.send(BROWSED.take()).unwrap();
            Browsing::new(answer)
        };
        // However busy the machine is, a project file is open at once.
        app.open.at_once = Duration::from_secs(60);
        app.open.trash = to_trash;
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn open(file: &Path) -> Editor {
    Editor::open(file, Extras::none()).unwrap()
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 640.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn ctrl(h: &mut Harness<'_>, key: Key) {
    h.key_press_modifiers(Modifiers::COMMAND, key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

fn save_as(h: &mut Harness<'_>) {
    press(h, "File");
    h.get_by_role_and_label(Role::MenuItem, "Save As...").click();
    h.run();
}

/// Pick this file with the Open window's Browse.
fn browse(h: &mut Harness<'_>, file: &Path) {
    BROWSED.set(Some(file.to_path_buf()));
    press(h, "Browse...");
    h.run();
}

/// Put this in the open box's field.
fn write(h: &mut Harness<'_>, text: &str) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(text.to_string()));
    h.run();
}

fn field(h: &Harness<'_>) -> String {
    h.get_by_role(Role::TextInput).accesskit_node().value().unwrap_or_default().to_string()
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

/// Whether a box is open.
fn asked(h: &Harness<'_>) -> bool {
    ["Cancel", "OK", "No"]
        .iter()
        .any(|name| h.query_by_role_and_label(Role::Button, name).is_some())
}

/// Whether the window was told this in the last frame.
fn told(h: &Harness<'_>, what: &ViewportCommand) -> bool {
    h.output().viewport_output.values().any(|v| v.commands.contains(what))
}

/// Click the window's own close button. Returns what the window was told.
fn close_window(h: &mut Harness<'_>) -> Vec<ViewportCommand> {
    let window = h.input_mut().viewports.entry(ViewportId::ROOT).or_default();
    window.events.push(ViewportEvent::Close);
    h.step();
    let told = h.output().viewport_output.values().flat_map(|v| v.commands.clone()).collect();
    h.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.clear();
    h.run();
    told
}

/// Move the page's top item, as one change to undo.
fn edit(app: &RefCell<App>) {
    let editor = &mut app.borrow_mut().editor;
    let (before, id) = (editor.page.clone(), *editor.page.ids().last().unwrap());
    editor.move_by(id, 0.5, 0.25);
    editor.remember(before);
}

/// The two pages show the same, up to the 16 digits the project file keeps.
fn assert_same(got: &Page, want: &Page) {
    assert_eq!(got.len(), want.len());
    for (got, want) in got.items().iter().zip(want.items()) {
        assert_eq!(got.kind, want.kind);
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} is not {b}");
        let (g, w): (Placement, Placement) = (got.placement, want.placement);
        near(g.x, w.x);
        near(g.y, w.y);
        near(g.size.width, w.size.width);
        near(g.size.height, w.size.height);
    }
}

/// The names in a folder.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn save_is_greyed_until_something_changes_and_writes_the_page() {
    let folder = Folder::new();
    let trip = folder.trip();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    let old = fs::read(&trip).unwrap();
    assert!(!file::SAVE.enabled(&app.borrow()), "greyed: nothing changed");
    ctrl(&mut h, Key::S);
    assert_eq!(fs::read(&trip).unwrap(), old);

    edit(&app);
    h.run();
    assert!(file::SAVE.enabled(&app.borrow()));
    app.borrow_mut().editor.undo();
    assert!(!file::SAVE.enabled(&app.borrow()), "the change was taken back");
    app.borrow_mut().editor.redo();

    ctrl(&mut h, Key::S);
    assert!(!file::SAVE.enabled(&app.borrow()), "greyed again");
    assert_ne!(fs::read(&trip).unwrap(), old);
    assert_same(&open(&trip).page, &app.borrow().editor.page);
    let first = trip.parent().unwrap();
    let here = ["Resources", "Trip.sbm", "taxes.txt", "thumbnail.dat"];
    assert_eq!(names(first), here, "nothing else is left there");
    assert!(app.borrow().editor.can_undo(), "Undo goes on after a save");
    app.borrow_mut().editor.undo();
    assert!(file::SAVE.enabled(&app.borrow()), "no longer as saved");
}

#[test]
fn a_change_on_a_page_that_is_not_shown_is_saved_too() {
    let folder = Folder::new();
    let trip = folder.trip();
    let mut editor = open(&trip);
    let mut pages = editor.project().unwrap();
    pages.pages.push(pages.pages[0].clone());
    editor =
        Editor::from_project(pages, Some(trip.parent().unwrap().into()), Extras::none()).unwrap();
    editor.saved_to(&trip);
    let app = RefCell::new(App::new(editor));
    let mut h = harness(&app);
    edit(&app);
    app.borrow_mut().editor.show_page(1);
    h.run();
    assert!(file::SAVE.enabled(&app.borrow()));
    ctrl(&mut h, Key::S);
    assert!(!file::SAVE.enabled(&app.borrow()));
    let again = open(&trip);
    assert_eq!(again.page_count(), 2);
    app.borrow_mut().editor.show_page(0);
    assert_same(&again.page, &app.borrow().editor.page);
}

#[test]
fn save_as_makes_a_copy_that_opens_with_the_first_folder_gone() {
    let folder = Folder::new();
    let trip = folder.trip();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    let old = fs::read(&trip).unwrap();
    edit(&app);
    save_as(&mut h);
    assert_eq!(field(&h), "Copy of Trip");
    h.key_press(Key::Enter);
    h.run();
    assert!(!asked(&h));
    assert_eq!(fs::read(&trip).unwrap(), old, "the first one stays as it was saved");
    assert_eq!(names(&folder.scrapbooks()), ["Copy of Trip"]);
    let copy = folder.scrapbooks().join("Copy of Trip");
    assert_eq!(names(&copy), ["Copy of Trip.sbm", "Resources", "thumbnail.dat"]);

    fs::remove_dir_all(trip.parent().unwrap()).unwrap();
    let file = copy.join("Copy of Trip.sbm");
    let again = open(&file);
    assert_same(&again.page, &app.borrow().editor.page);
    let photo = again.page.items().iter().find_map(|item| match &item.kind {
        ItemKind::Photo { source } => Some(source.clone()),
        _ => None,
    });
    let photo = photo.expect("the photo");
    assert_eq!(fs::read(again.images.resolve(&photo).unwrap()).unwrap(), b"the photo");

    // The app goes on with the copy.
    assert!(!file::SAVE.enabled(&app.borrow()));
    assert_eq!(app.borrow().editor.file(), Some(file.as_path()));
    assert!(app.borrow().editor.images.resolve(&photo).unwrap().starts_with(&copy));
    edit(&app);
    ctrl(&mut h, Key::S);
    assert_same(&open(&file).page, &app.borrow().editor.page);
}

#[test]
fn a_picture_beside_the_project_file_is_copied_too() {
    let folder = Folder::new();
    let trip = folder.trip();
    let first = trip.parent().unwrap();
    fs::remove_dir_all(first.join("Resources")).unwrap();
    fs::create_dir_all(first.join("AutoPlay/Images")).unwrap();
    fs::write(first.join("AutoPlay/Images/beach day.jpg"), b"beside").unwrap();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    save_as(&mut h);
    press(&mut h, "OK");
    let copied = folder.scrapbooks().join("Copy of Trip/Resources/AutoPlay/Images/beach day.jpg");
    assert_eq!(fs::read(copied).unwrap(), b"beside");
}

#[test]
fn a_picture_only_undo_brings_back_is_copied_too() {
    let folder = Folder::new();
    let trip = folder.trip();
    let first = trip.parent().unwrap();
    fs::rename(first.join("Resources/AutoPlay"), first.join("AutoPlay")).unwrap();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    let ids = app.borrow().editor.page.ids();
    app.borrow_mut().editor.select(ids);
    app.borrow_mut().editor.delete();
    save_as(&mut h);
    press(&mut h, "OK");
    let copied = folder.scrapbooks().join("Copy of Trip/Resources/AutoPlay/Images/beach day.jpg");
    assert_eq!(fs::read(copied).unwrap(), b"the photo");
}

#[test]
fn a_scrapbook_left_aside_by_a_cut_off_save_gets_its_name_back() {
    let folder = Folder::new();
    let app = folder.app(None);
    let at = |name: &str| folder.scrapbooks().join(name);
    for (name, file) in [(".Zoo.old", "Zoo.sbm"), (".Sea.old", "Sea.sbm"), (".x.old", "note")] {
        fs::create_dir_all(at(name)).unwrap();
        fs::write(at(name).join(file), b"old").unwrap();
    }
    fs::create_dir_all(at("Sea")).unwrap();
    app.borrow().save.restore();
    assert_eq!(names(&folder.scrapbooks()), [".Sea.old", ".x.old", "Sea", "Zoo"]);
    assert_eq!(fs::read(at("Zoo/Zoo.sbm")).unwrap(), b"old");
}

#[test]
fn enter_held_down_does_not_also_answer_the_next_box() {
    let folder = Folder::new();
    let taken = folder.scrapbooks().join("Zoo");
    fs::create_dir_all(&taken).unwrap();
    fs::write(taken.join("Zoo.sbm"), b"another scrapbook").unwrap();
    let app = folder.app(Some(&folder.trip()));
    let mut h = harness(&app);
    save_as(&mut h);
    write(&mut h, "Zoo");
    h.key_down(Key::Enter);
    h.run();
    for _ in 0..3 {
        h.event(egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: true,
            modifiers: Modifiers::NONE,
        });
        h.run();
    }
    assert!(shows(&h, "already exists"));
    assert_eq!(fs::read(taken.join("Zoo.sbm")).unwrap(), b"another scrapbook");
}

#[test]
fn a_page_never_saved_is_asked_a_name() {
    let folder = Folder::new();
    let app = folder.app(None);
    let mut h = harness(&app);
    assert!(!file::SAVE.enabled(&app.borrow()));
    app.borrow_mut().editor.add_caption();
    ctrl(&mut h, Key::S);
    assert_eq!(field(&h), "My Scrapbook");
    write(&mut h, "Été 2026");
    press(&mut h, "OK");
    let file = folder.scrapbooks().join("Été 2026/Été 2026.sbm");
    assert_same(&open(&file).page, &app.borrow().editor.page);
    assert!(app.borrow_mut().editor.undo(), "Undo goes on");
    assert_eq!(app.borrow().editor.page.len(), 0);
    ctrl(&mut h, Key::S);
    assert_eq!(open(&file).page.len(), 0);
}

#[test]
fn names_that_cannot_be_are_refused_and_can_be_mended() {
    let folder = Folder::new();
    let app = folder.app(Some(&folder.trip()));
    let mut h = harness(&app);
    save_as(&mut h);
    for (name, why) in [("a/b", "cannot contain"), (" ", "must enter"), ("..", "must enter")] {
        write(&mut h, name);
        h.key_press(Key::Enter);
        h.run();
        assert!(shows(&h, why), "{name:?}");
        press(&mut h, "OK");
        assert_eq!(field(&h), name, "back in the box");
    }
    h.key_press(Key::Escape);
    h.run();
    assert!(!asked(&h));
    assert!(!folder.scrapbooks().exists(), "nothing was written");
}

#[test]
fn a_name_that_is_taken_is_replaced_only_after_yes() {
    let folder = Folder::new();
    let taken = folder.scrapbooks().join("Zoo");
    fs::create_dir_all(&taken).unwrap();
    fs::write(taken.join("Zoo.sbm"), b"another scrapbook").unwrap();
    fs::write(taken.join("old.txt"), b"").unwrap();
    let app = folder.app(Some(&folder.trip()));
    let mut h = harness(&app);
    save_as(&mut h);
    write(&mut h, "Zoo");
    press(&mut h, "OK");
    assert!(shows(&h, "A scrapbook called \"Zoo\" already exists."));
    press(&mut h, "No");
    assert_eq!(fs::read(taken.join("Zoo.sbm")).unwrap(), b"another scrapbook");
    assert_eq!(field(&h), "Zoo");
    press(&mut h, "OK");
    press(&mut h, "Yes");
    assert_eq!(names(&taken), ["Resources", "Zoo.sbm", "thumbnail.dat"]);
    assert_eq!(names(&folder.scrapbooks()), ["Zoo"]);
    open(&taken.join("Zoo.sbm"));

    // It is the open one now, so it cannot be replaced by itself.
    save_as(&mut h);
    write(&mut h, "Zoo");
    press(&mut h, "OK");
    assert!(shows(&h, "already the name and save location"));
    open(&taken.join("Zoo.sbm"));
}

/// Answer Save As with "Zoo", which is taken, and the question with Yes.
fn save_over_zoo(h: &mut Harness<'_>) {
    save_as(h);
    write(h, "Zoo");
    press(h, "OK");
    press(h, "Yes");
}

/// All that [`Folder::zoo`] made is in this folder.
fn assert_whole_zoo(zoo: &Path) {
    assert_eq!(names(zoo), ["Farm.sbm", "Zoo.sbm", "mine"]);
    assert_eq!(fs::read(zoo.join("Zoo.sbm")).unwrap(), b"another scrapbook");
    assert_eq!(fs::read(zoo.join("Farm.sbm")).unwrap(), b"a second scrapbook");
    assert_eq!(fs::read(zoo.join("mine/cow.jpg")).unwrap(), b"the only copy");
}

#[test]
fn what_else_a_replaced_folder_held_is_in_the_trash() {
    let folder = Folder::new();
    let zoo = folder.zoo();
    let app = folder.app(Some(&folder.trip()));
    let mut h = harness(&app);
    save_over_zoo(&mut h);
    assert_eq!(app.borrow().editor.file(), Some(zoo.join("Zoo.sbm").as_path()));
    assert_eq!(names(&zoo), ["Resources", "Zoo.sbm", "thumbnail.dat"]);
    assert_eq!(names(&folder.scrapbooks()), ["Zoo"]);
    // Under a name that is not hidden, and can be put back beside the new scrapbook.
    assert_eq!(names(&folder.0.join("trash")), ["Zoo (replaced)"]);
    assert_whole_zoo(&folder.0.join("trash/Zoo (replaced)"));
}

#[test]
fn a_folder_the_trash_refuses_is_not_replaced() {
    let folder = Folder::new();
    let zoo = folder.zoo();
    let trip = folder.trip();
    let app = folder.app(Some(&trip));
    // Windows' code for a full disk.
    app.borrow_mut().open.trash = |_| {
        let description = "windows error".to_string();
        Err(trash::Error::Os { code: 0x8027_0032_u32 as i32, description })
    };
    let mut h = harness(&app);
    save_over_zoo(&mut h);
    assert!(shows(&h, "The scrapbook could not be saved."));
    assert!(shows(&h, "could not go to the trash because the disk is full."));
    assert_eq!(names(&folder.scrapbooks()), ["Zoo"], "nothing else is left there");
    assert_whole_zoo(&zoo);
    assert_eq!(app.borrow().editor.file(), Some(trip.as_path()));
    press(&mut h, "OK");
    assert_eq!(field(&h), "Zoo", "another name can be given");
}

#[test]
fn a_folder_left_aside_by_a_cut_off_save_goes_to_the_trash_too() {
    let folder = Folder::new();
    let zoo = folder.zoo();
    let at = |name: &str| folder.scrapbooks().join(name);
    fs::rename(&zoo, at(".Zoo.old")).unwrap();
    fs::create_dir_all(&zoo).unwrap();
    fs::write(zoo.join("Zoo.sbm"), b"newer").unwrap();
    // The person's own: the name is not free.
    fs::create_dir_all(at("Zoo (replaced)")).unwrap();
    let app = folder.app(Some(&folder.trip()));
    let mut h = harness(&app);
    save_over_zoo(&mut h);
    assert_eq!(names(&folder.scrapbooks()), ["Zoo", "Zoo (replaced)"]);
    let trash = folder.0.join("trash");
    assert_eq!(names(&trash), ["Zoo (replaced 2)", "Zoo (replaced 2) again"]);
    assert_whole_zoo(&trash.join("Zoo (replaced 2)"));
    assert_eq!(fs::read(trash.join("Zoo (replaced 2) again/Zoo.sbm")).unwrap(), b"newer");
}

#[test]
fn a_save_that_fails_keeps_the_old_file_and_says_so() {
    let folder = Folder::new();
    let trip = folder.trip();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    let old = fs::read(&trip).unwrap();
    edit(&app);
    // A folder has the name of the file the save writes first.
    let blocked = trip.with_file_name(".Trip.sbm.saving");
    fs::create_dir(&blocked).unwrap();
    ctrl(&mut h, Key::N);
    press(&mut h, "Yes");
    assert!(shows(&h, "The scrapbook could not be saved."));
    press(&mut h, "OK");
    assert_eq!(fs::read(&trip).unwrap(), old);
    assert_eq!(app.borrow().editor.file(), Some(trip.as_path()), "New does not go on");
    assert!(file::SAVE.enabled(&app.borrow()), "still to be saved");
    fs::remove_dir(&blocked).unwrap();
    ctrl(&mut h, Key::S);
    assert_same(&open(&trip).page, &app.borrow().editor.page);

    // Save As that fails leaves the scrapbook it would replace.
    let taken = folder.scrapbooks().join("Zoo");
    fs::create_dir_all(&taken).unwrap();
    fs::write(taken.join("Zoo.sbm"), b"another scrapbook").unwrap();
    fs::write(folder.scrapbooks().join(".Zoo.saving"), b"in the way").unwrap();
    save_as(&mut h);
    write(&mut h, "Zoo");
    press(&mut h, "OK");
    press(&mut h, "Yes");
    assert!(shows(&h, "The scrapbook could not be saved."));
    assert_eq!(fs::read(taken.join("Zoo.sbm")).unwrap(), b"another scrapbook");
}

#[cfg(unix)]
#[test]
fn a_read_only_file_is_not_replaced() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new();
    let trip = folder.trip();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    let old = fs::read(&trip).unwrap();
    edit(&app);
    fs::set_permissions(&trip, fs::Permissions::from_mode(0o444)).unwrap();
    ctrl(&mut h, Key::S);
    assert!(shows(&h, "read-only"));
    assert_eq!(fs::read(&trip).unwrap(), old);
    press(&mut h, "OK");
    fs::set_permissions(&trip, fs::Permissions::from_mode(0o640)).unwrap();
    ctrl(&mut h, Key::S);
    assert_ne!(fs::read(&trip).unwrap(), old);
    assert_eq!(fs::metadata(&trip).unwrap().permissions().mode() & 0o777, 0o640, "kept");
}

#[test]
fn new_asks_and_goes_on_after_yes_or_no_but_not_after_cancel() {
    let folder = Folder::new();
    let trip = folder.trip();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    let old = fs::read(&trip).unwrap();
    edit(&app);
    let edited = app.borrow().editor.page.clone();

    ctrl(&mut h, Key::N);
    assert!(shows(&h, "Save changes to Trip.sbm?"));
    ctrl(&mut h, Key::Z);
    assert_eq!(app.borrow().editor.page, edited, "the page gets no keys under the question");
    press(&mut h, "Cancel");
    assert!(!asked(&h));
    assert_eq!(app.borrow().editor.page, edited);
    ctrl(&mut h, Key::N);
    h.key_press(Key::Escape);
    h.run();
    assert!(!asked(&h), "Escape is Cancel");
    assert_eq!(app.borrow().editor.page, edited);
    assert_eq!(fs::read(&trip).unwrap(), old);

    ctrl(&mut h, Key::N);
    press(&mut h, "No");
    assert_eq!(app.borrow().editor.page, edited, "still there while a theme is picked");
    press(&mut h, "OK");
    assert_eq!(app.borrow().editor.page.len(), 0, "a new scrapbook");
    let made = folder.scrapbooks().join("My Scrapbook/My Scrapbook.sbm");
    assert_eq!(app.borrow().editor.file(), Some(made.as_path()));
    assert_eq!(fs::read(&trip).unwrap(), old, "not saved");

    // With nothing to save there is nothing to ask.
    ctrl(&mut h, Key::N);
    assert!(!shows(&h, "Save changes to"));
    assert!(shows(&h, "Blank Scrapbook"));

    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    edit(&app);
    ctrl(&mut h, Key::N);
    h.key_press(Key::Enter);
    h.run();
    assert!(shows(&h, "Blank Scrapbook"), "Enter is Yes, and New goes on");
    assert_same(&open(&trip).page, &edited);
}

#[test]
fn open_asks_once_the_file_is_picked() {
    let folder = Folder::new();
    let trip = folder.trip();
    let app = folder.app(None);
    let mut h = harness(&app);
    app.borrow_mut().editor.add_caption();
    ctrl(&mut h, Key::O);
    browse(&mut h, &trip);
    assert!(shows(&h, "Save changes to My Scrapbook.sbm?"));
    press(&mut h, "Yes");
    // A page never saved needs a name first. Cancel there stops the opening, too.
    assert_eq!(field(&h), "My Scrapbook");
    press(&mut h, "Cancel");
    assert_eq!(app.borrow().editor.file(), None);
    assert_eq!(app.borrow().editor.page.len(), 1);

    ctrl(&mut h, Key::O);
    browse(&mut h, &trip);
    press(&mut h, "Yes");
    press(&mut h, "OK");
    assert_eq!(app.borrow().editor.file(), Some(trip.as_path()));
    assert_eq!(app.borrow().editor.page, open(&trip).page);
    assert_eq!(open(&folder.scrapbooks().join("My Scrapbook/My Scrapbook.sbm")).page.len(), 1);

    // No drops the changes and opens.
    edit(&app);
    ctrl(&mut h, Key::O);
    browse(&mut h, &trip);
    press(&mut h, "No");
    assert!(!asked(&h));
    assert_eq!(app.borrow().editor.page, open(&trip).page);

    // One that is no scrapbook leaves the open one open.
    ctrl(&mut h, Key::O);
    browse(&mut h, Path::new("/nowhere/none.sbm"));
    assert!(shows(&h, "The scrapbook could not be opened."));
    assert_eq!(app.borrow().editor.file(), Some(trip.as_path()));
}

#[test]
fn exit_and_the_windows_close_button_ask_too() {
    let folder = Folder::new();
    let trip = folder.trip();
    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    let old = fs::read(&trip).unwrap();
    assert!(close_window(&mut h).is_empty(), "nothing to save: it may close");

    edit(&app);
    assert!(close_window(&mut h).contains(&ViewportCommand::CancelClose), "it stays open");
    assert!(shows(&h, "Save changes to Trip.sbm?"));
    press(&mut h, "Cancel");
    assert!(!asked(&h));

    ctrl(&mut h, Key::Q);
    assert!(shows(&h, "Save changes to Trip.sbm?"));
    h.key_down(Key::N);
    h.step();
    assert!(told(&h, &ViewportCommand::Close), "No closes the app");
    h.key_up(Key::N);
    h.run();
    assert_eq!(fs::read(&trip).unwrap(), old);
    assert!(close_window(&mut h).is_empty(), "and it is not asked again");

    let app = folder.app(Some(&trip));
    let mut h = harness(&app);
    edit(&app);
    ctrl(&mut h, Key::Q);
    h.key_down(Key::Y);
    h.step();
    assert!(told(&h, &ViewportCommand::Close), "Yes closes the app");
    assert_same(&open(&trip).page, &app.borrow().editor.page);
}

#[test]
fn the_documents_folder_is_the_desktops() {
    let home = Path::new("/home/ann");
    let at = |dirs| documents_folder(home, dirs);
    assert_eq!(at(""), Path::new("/home/ann/Documents"));
    assert_eq!(at("# x\nXDG_DOCUMENTS_DIR=\"$HOME/Papiere\"\n"), Path::new("/home/ann/Papiere"));
    assert_eq!(at("XDG_DOCUMENTS_DIR=\"/data/docs\""), Path::new("/data/docs"));
}
