//! The Page menu driven in the app's window: Add, Remove, Rename, Duplicate and Organize, their
//! Undo, the page limit, and what a save keeps. What the original does is in research/page-tabs.md.

use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::recent::Recent;
use openscrap::app::{App, page};
use openscrap::editor::{Editor, MAX_PAGES};
use openscrap::features::Extras;
use openscrap::install::{Found, Install};
use openscrap::model::{Page, Paper, Rgba, Size};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-pages-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    /// An install with the theme Garden, whose list names its one page.
    fn install(&self) -> Install {
        let root = self.0.join("prefix/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
        fs::create_dir_all(root.join("Gallery")).unwrap();
        fs::create_dir_all(root.join("Templates")).unwrap();
        let theme = |name: &str, files: &[(&str, &[u8])]| {
            fs::write(root.join("Templates").join(name), zipped(files)).unwrap();
        };
        theme("Blank Scrapbook.sm2t", &[("_sbm_template.sbm", &fixture("blank.sbm"))]);
        let map = "<FileMap><PageTemplate TemplateName=\"Garden Page 1\" \
                   Thumbnail=\"_pgImage_0.jpg\" PageName=\"Page 1\"/></FileMap>";
        theme(
            "Garden.sm2t",
            &[
                ("Resources/AutoPlay/Images/leaf.png", &leaf()),
                ("Resources/AutoPlay/Images/unused.png", &leaf()),
                ("_pgImage_0.jpg", &leaf()),
                ("_pagemap.xml", map.as_bytes()),
                ("_sbm_template.sbm", &fixture("template.sbm")),
            ],
        );
        Install::open(&root, Found::Configured).unwrap()
    }

    /// A saved scrapbook of these pages, open in the app with the themes of [`Folder::install`].
    fn app(&self, pages: &[(&str, f64, f64)]) -> RefCell<App> {
        let mut project = ProjectPages::load(&Document::parse(&fixture("blank.sbm")).unwrap());
        project.pages = pages
            .iter()
            .map(|(name, width, height)| {
                LoadedPage::new(name, Page::new(Size::new(*width, *height)))
            })
            .collect();
        let book = self.0.join("Book");
        fs::create_dir_all(book.join("Resources")).unwrap();
        let file = book.join("Book.sbm");
        fs::write(&file, project.save_in(&book).unwrap().to_bytes()).unwrap();
        let mut app = App::new(Editor::open(&file, Extras::none()).unwrap());
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.new.settings = Some(self.0.join("config/settings"));
        app.use_install(&self.install());
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    Rgba { r, g, b, a: 255 }
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project").join(name))
        .unwrap()
}

fn leaf() -> Vec<u8> {
    square([20, 160, 60])
}

fn square(color: [u8; 3]) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    let picture = image::RgbImage::from_pixel(136, 136, image::Rgb(color));
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

const THREE: [(&str, f64, f64); 3] =
    [("Page 1", 5.0, 5.0), ("Page 2", 12.0, 8.0), ("Page 3", 8.0, 11.0)];

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(1000.0, 720.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn undo(h: &mut Harness<'_>) {
    key(h, Modifiers::COMMAND, Key::Z);
}

fn redo(h: &mut Harness<'_>) {
    key(h, Modifiers::COMMAND, Key::Y);
}

/// Press a box's button. The menu bar, above it, has a Help too.
fn press(h: &mut Harness<'_>, button: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, button);
    named.max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    h.run();
}

/// Run a command of the Page menu that has no key.
fn run(h: &mut Harness<'_>, app: &RefCell<App>, command: &openscrap::app::commands::Command) {
    assert!(command.run(&mut app.borrow_mut()));
    h.run();
}

/// Put this in the box's field, in place of what is in it.
fn name(h: &mut Harness<'_>, text: &str) {
    h.get_by_role(Role::TextInput).focus();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    if text.is_empty() {
        return key(h, Modifiers::NONE, Key::Delete);
    }
    h.get_by_role(Role::TextInput).type_text(text);
    h.run();
}

fn typed(h: &Harness<'_>) -> String {
    h.get_by_role(Role::TextInput).accesskit_node().value().unwrap_or_default()
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn names(app: &RefCell<App>) -> Vec<String> {
    let editor = &app.borrow().editor;
    (0..editor.page_count()).map(|at| editor.page_name(at).unwrap()).collect()
}

fn shown(app: &RefCell<App>) -> usize {
    app.borrow().editor.page_index()
}

fn go_to(h: &mut Harness<'_>, app: &RefCell<App>, page: usize) {
    app.borrow_mut().editor.show_page(page);
    h.run();
}

/// Save, and give back the scrapbook as it is read from the disk.
fn saved(h: &mut Harness<'_>, app: &RefCell<App>) -> ProjectPages {
    key(h, Modifiers::COMMAND, Key::S);
    assert!(!app.borrow().editor.changed(), "saved");
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    let read = ProjectPages::load(&Document::read(&file).unwrap());
    let now = app.borrow().editor.project().unwrap();
    let page = |page: &LoadedPage| (page.name().to_string(), page.page.clone());
    assert!(read.pages.iter().map(page).eq(now.pages.iter().map(page)), "all the pages");
    read
}

#[test]
fn add_puts_an_empty_page_as_large_as_the_largest_after_the_last() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    app.borrow_mut().editor.page.background = Paper::Solid(rgb(200, 30, 30));
    let mut h = harness(&app);
    key(&mut h, Modifiers::NONE, Key::Insert);
    let options = h.query_all_by_role(Role::ListBoxOption);
    let offered: Vec<String> =
        options.map(|one| one.accesskit_node().label().unwrap().to_string()).collect();
    assert_eq!(offered, ["Blank Page", "Garden Page 1"]);
    assert_eq!(typed(&h), "Page 4");
    press(&mut h, "OK");
    assert_eq!(names(&app), ["Page 1", "Page 2", "Page 3", "Page 4"]);
    assert_eq!(shown(&app), 3);
    let page = app.borrow().editor.page.clone();
    assert_eq!((page.size.width, page.size.height), (12.0, 8.0), "Page 2's, not the page shown's");
    assert_eq!(page.background, Paper::Solid(rgb(255, 255, 255)));

    let read = saved(&mut h, &app);
    assert_eq!((read.pages[3].name(), read.pages[3].dpi()), ("Page 4", 200.0));

    // The page shown when it was added is back, whichever is shown now.
    go_to(&mut h, &app, 1);
    undo(&mut h);
    assert_eq!((names(&app).len(), shown(&app)), (3, 0));
    assert!(app.borrow().editor.changed());
    redo(&mut h);
    assert_eq!((names(&app).len(), shown(&app)), (4, 3));
    assert!(!app.borrow().editor.changed());
}

#[test]
fn add_offers_the_lowest_free_number_and_refuses_no_name_and_a_taken_one() {
    let folder = Folder::new();
    let app = folder.app(&[("Page 1", 5.0, 5.0), ("page 3", 5.0, 5.0)]);
    let mut h = harness(&app);
    key(&mut h, Modifiers::NONE, Key::Insert);
    assert_eq!(typed(&h), "Page 2");
    name(&mut h, "  ");
    press(&mut h, "OK");
    assert!(shows(&h, "Enter a page name."));
    key(&mut h, Modifiers::NONE, Key::Enter);
    name(&mut h, "Page 3");
    press(&mut h, "OK");
    assert!(shows(&h, "A page with the name \"Page 3\" already exists in your scrapbook."));
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(typed(&h), "Page 3", "the window is back as it was");
    press(&mut h, "Cancel");
    assert_eq!(names(&app).len(), 2);
    assert!(!app.borrow().editor.changed() && !app.borrow().editor.can_undo());
}

#[test]
fn add_a_themes_page_and_save_copies_its_pictures() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    let mut h = harness(&app);
    key(&mut h, Modifiers::NONE, Key::Insert);
    h.get_by_role_and_label(Role::ListBoxOption, "Garden Page 1").click();
    h.run();
    assert_eq!(typed(&h), "Page 4", "picking a theme leaves the name");
    name(&mut h, "Caf\u{e9} & <garden>");
    press(&mut h, "OK");
    let page = app.borrow().editor.page.clone();
    let theirs = ProjectPages::load(&Document::parse(&fixture("template.sbm")).unwrap());
    assert_eq!(page.size, theirs.pages[0].page.size);
    assert_eq!(page.len(), theirs.pages[0].page.len());
    let leaf_at =
        |app: &RefCell<App>| app.borrow().editor.images.resolve("AutoPlay\\Images\\leaf.png");
    let waits = leaf_at(&app).expect("shown before the save");
    let images = folder.0.join("Book/Resources/AutoPlay/Images");
    assert!(!images.exists(), "nothing is put in the scrapbook before the save");

    let read = saved(&mut h, &app);
    assert_eq!(read.pages[3].name(), "Caf\u{e9} & <garden>");
    assert_eq!(fs::read(images.join("leaf.png")).unwrap(), leaf());
    assert!(!images.join("unused.png").exists(), "only what the page shows");
    assert_eq!(leaf_at(&app), Some(images.join("leaf.png")));
    drop(h);
    drop(app);
    assert!(!waits.exists(), "gone with the app");
}

/// The colour of the leaf this page of the scrapbook shows, and of its background's picture.
fn leaf_and_background(editor: &Editor, page: &Page) -> [Option<[u8; 3]>; 2] {
    let named = openscrap::page_render::sources(page);
    ["leaf", "garden bg"].map(|name| {
        let source = named.iter().find(|source| source.contains(name)).unwrap();
        let file = editor.images.resolve(source)?;
        Some(image::load_from_memory(&fs::read(file).unwrap()).unwrap().to_rgb8()[(0, 0)].0)
    })
}

#[test]
fn a_themes_picture_named_as_another_of_the_scrapbook_gets_a_name_of_its_own() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    // The scrapbook has a page with a leaf and a background of its own. The theme's leaf is
    // another one, and the theme does not have its background's file.
    let (red, blue) = ([200, 30, 30], [30, 30, 200]);
    let images = folder.0.join("Book/Resources/AutoPlay/Images");
    fs::create_dir_all(&images).unwrap();
    fs::write(images.join("leaf.png"), square(red)).unwrap();
    fs::write(images.join("garden bg.jpg"), square(blue)).unwrap();
    let mut own = ProjectPages::load(&Document::parse(&fixture("template.sbm")).unwrap()).pages;
    let mut own = own.swap_remove(0);
    own.set_name("Ours");
    app.borrow_mut().editor.add_page(own);

    let mut h = harness(&app);
    // The second time the theme's leaf is there already, and is not copied again.
    for _ in 0..2 {
        key(&mut h, Modifiers::NONE, Key::Insert);
        h.get_by_role_and_label(Role::ListBoxOption, "Garden Page 1").click();
        h.run();
        press(&mut h, "OK");
    }
    let right = |editor: &Editor, pages: &[LoadedPage]| {
        let shows = |at: usize| leaf_and_background(editor, &pages[at].page);
        assert_eq!(shows(3), [Some(red), Some(blue)], "the scrapbook's own");
        assert_eq!(shows(4), [Some([20, 160, 60]), None], "the theme's");
        assert_eq!(shows(5), [Some([20, 160, 60]), None], "the theme's again");
    };
    let pages = app.borrow().editor.project().unwrap().pages;
    right(&app.borrow().editor, &pages);

    let read = saved(&mut h, &app);
    right(&app.borrow().editor, &read.pages);
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    right(&Editor::open(&file, Extras::none()).unwrap(), &read.pages);
    let mut there: Vec<_> =
        fs::read_dir(&images).unwrap().map(|file| file.unwrap().file_name()).collect();
    there.sort();
    assert_eq!(there, ["garden bg.jpg", "leaf.png", "leaf_1.png"]);
}

#[test]
fn a_themes_page_goes_along_with_save_as() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    let mut h = harness(&app);
    key(&mut h, Modifiers::NONE, Key::Insert);
    h.get_by_role_and_label(Role::ListBoxOption, "Garden Page 1").click();
    h.run();
    press(&mut h, "OK");
    app.borrow_mut().editor.undo();
    openscrap::app::save::save_as(&mut app.borrow_mut());
    h.run();
    press(&mut h, "OK");
    let copy = folder.0.join("scrapbooks/Copy of Book");
    assert!(copy.join("Copy of Book.sbm").exists());
    assert!(copy.join("Resources/AutoPlay/Images/leaf.png").exists(), "for a Redo");
}

#[test]
fn remove_asks_then_shows_the_next_page_or_the_last() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    let mut h = harness(&app);
    go_to(&mut h, &app, 1);
    key(&mut h, Modifiers::COMMAND, Key::Delete);
    assert!(shows(&h, "Are you sure you want to delete this page?"));
    key(&mut h, Modifiers::NONE, Key::N);
    assert_eq!(names(&app).len(), 3);
    key(&mut h, Modifiers::COMMAND, Key::Delete);
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 3".to_string(), 1));
    key(&mut h, Modifiers::COMMAND, Key::Delete);
    press(&mut h, "Yes");
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1".to_string(), 0));
    assert_eq!(saved(&mut h, &app).pages.len(), 1);

    key(&mut h, Modifiers::COMMAND, Key::Delete);
    assert!(shows(&h, "it is the only page. All projects must have at least one page in them."));
    press(&mut h, "OK");
    assert_eq!(names(&app).len(), 1);

    // The page that comes back is shown; a Redo from another page leaves that one shown.
    undo(&mut h);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 3".to_string(), 1));
    undo(&mut h);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 2,Page 3".to_string(), 1));
    go_to(&mut h, &app, 2);
    redo(&mut h);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 3".to_string(), 1));
    undo(&mut h);
    assert_eq!(shown(&app), 1, "the page that came back");
}

trait Join {
    fn join(&self) -> String;
}

impl Join for Vec<String> {
    fn join(&self) -> String {
        <[String]>::join(self, ",")
    }
}

#[test]
fn rename_takes_a_name_no_other_page_has() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    let mut h = harness(&app);
    go_to(&mut h, &app, 1);
    run(&mut h, &app, &page::RENAME);
    assert!(shows(&h, "Please enter your new page name:"));
    assert_eq!(typed(&h), "Page 2");
    name(&mut h, "");
    press(&mut h, "OK");
    assert!(shows(&h, "Please enter a page name."));
    press(&mut h, "OK");
    name(&mut h, "PAGE 3");
    press(&mut h, "OK");
    assert!(shows(&h, "The specified page name already exists. Please choose a different name."));
    press(&mut h, "OK");
    name(&mut h, "Page 2");
    press(&mut h, "OK");
    assert!(!app.borrow().editor.can_undo(), "its own name changes nothing");

    run(&mut h, &app, &page::RENAME);
    name(&mut h, "Our garden");
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(names(&app).join(), "Page 1,Our garden,Page 3");
    assert!(app.borrow().editor.changed(), "a name is asked about when it is not saved");
    assert_eq!(saved(&mut h, &app).pages[1].name(), "Our garden");

    go_to(&mut h, &app, 0);
    undo(&mut h);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 2,Page 3".to_string(), 1));
    go_to(&mut h, &app, 0);
    redo(&mut h);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Our garden,Page 3".to_string(), 1));
}

#[test]
fn duplicate_puts_a_copy_after_the_last_page() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    app.borrow_mut().editor.page.background = Paper::Solid(rgb(200, 30, 30));
    app.borrow_mut().editor.add_caption();
    let mut h = harness(&app);
    let ctrl_shift = Modifiers::COMMAND | Modifiers::SHIFT;
    key(&mut h, ctrl_shift, Key::D);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 2,Page 3,Page 4".to_string(), 3));
    let pages = app.borrow().editor.project().unwrap().pages;
    assert_eq!((pages[3].page.len(), &pages[3].page), (1, &pages[0].page));

    // The two are apart: a change on one is not on the other.
    app.borrow_mut().editor.select_all();
    app.borrow_mut().editor.delete();
    let read = saved(&mut h, &app);
    assert_eq!((read.pages[0].page.len(), read.pages[3].page.len()), (1, 0));

    undo(&mut h);
    assert_eq!(app.borrow().editor.page.len(), 1);
    undo(&mut h);
    assert_eq!((names(&app).len(), shown(&app)), (3, 0));
    redo(&mut h);
    assert_eq!((names(&app).len(), shown(&app)), (4, 3));
}

#[test]
fn organize_moves_pages_and_the_same_page_stays_shown() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    let mut h = harness(&app);
    run(&mut h, &app, &page::ORGANIZE);
    let lit = |h: &Harness<'_>, name: &str| {
        !h.get_by_role_and_label(Role::Button, name).accesskit_node().is_disabled()
    };
    assert_eq!((lit(&h, "Move Up"), lit(&h, "Move Down")), (false, true));
    press(&mut h, "Move Down");
    press(&mut h, "Move Down");
    assert_eq!((lit(&h, "Move Up"), lit(&h, "Move Down")), (true, false));
    assert_eq!(names(&app).join(), "Page 1,Page 2,Page 3", "nothing yet");
    press(&mut h, "OK");
    assert_eq!((names(&app).join(), shown(&app)), ("Page 2,Page 3,Page 1".to_string(), 2));
    let read = saved(&mut h, &app);
    assert_eq!(
        read.pages.iter().map(|page| page.page.size.width).collect::<Vec<_>>(),
        [12.0, 8.0, 5.0]
    );

    // One step, back to the page shown on that side of it.
    go_to(&mut h, &app, 0);
    undo(&mut h);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 2,Page 3".to_string(), 0));
    redo(&mut h);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 2,Page 3,Page 1".to_string(), 0));
    undo(&mut h);

    // The same order again is no change, and Redo stays.
    run(&mut h, &app, &page::ORGANIZE);
    press(&mut h, "OK");
    assert!(app.borrow().editor.can_redo() && !app.borrow().editor.can_undo());
    // Another page of the list, by the keys; Cancel leaves all.
    run(&mut h, &app, &page::ORGANIZE);
    key(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, "Move Up");
    press(&mut h, "Cancel");
    assert_eq!(names(&app).join(), "Page 1,Page 2,Page 3");
}

#[test]
fn organize_opens_the_help_over_its_window() {
    let folder = Folder::new();
    let app = folder.app(&THREE);
    let mut h = harness(&app);
    run(&mut h, &app, &page::ORGANIZE);
    press(&mut h, "Help");
    assert!(shows(&h, "Page > Organize changes the order of the pages."));
    // It takes clicks: another topic is picked.
    h.get_by_label("Getting started").click();
    h.run();
    assert_eq!(app.borrow().help.page, Some(0));
    app.borrow_mut().help.page = None;
    h.run();
    press(&mut h, "Move Down");
    press(&mut h, "OK");
    assert_eq!(names(&app).join(), "Page 2,Page 1,Page 3");
}

#[test]
fn a_scrapbook_has_250_pages_at_most() {
    let folder = Folder::new();
    let names_of: Vec<String> = (1..MAX_PAGES).map(|n| format!("Page {n}")).collect();
    let pages: Vec<(&str, f64, f64)> = names_of.iter().map(|n| (n.as_str(), 5.0, 5.0)).collect();
    let app = folder.app(&pages);
    let mut h = harness(&app);
    let ctrl_shift = Modifiers::COMMAND | Modifiers::SHIFT;
    key(&mut h, ctrl_shift, Key::D);
    assert_eq!(names(&app).len(), 250, "the last one fits");
    key(&mut h, ctrl_shift, Key::D);
    assert!(shows(&h, "openscrap is limited to 250 pages."));
    // The title is painted, not a label.
    press(&mut h, "OK");
    key(&mut h, Modifiers::NONE, Key::Insert);
    assert!(shows(&h, "openscrap is limited to 250 pages."));
    assert!(h.query_by_role(Role::TextInput).is_none(), "no Add Page window");
    press(&mut h, "OK");
    assert_eq!(names(&app).len(), 250);
}

#[test]
fn the_page_a_new_scrapbook_starts_with_can_be_added_to_and_undone() {
    let app = RefCell::new(App::blank(Extras::none()));
    let mut h = harness(&app);
    app.borrow_mut().editor.add_caption();
    key(&mut h, Modifiers::NONE, Key::Insert);
    assert_eq!(typed(&h), "Page 2");
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!((names(&app).join(), shown(&app)), ("Page 1,Page 2".to_string(), 1));
    undo(&mut h);
    assert_eq!((names(&app).len(), app.borrow().editor.page.len()), (1, 1));
    undo(&mut h);
    assert!(app.borrow().editor.page.is_empty() && !app.borrow().editor.changed());
}

/// The shipped themes' pages, when this machine has the original (`OPENSCRAP_INSTALL`, or the
/// shared `context/`); otherwise passes. The scrapbook made is left in `target/tmp/shipped-pages`,
/// to open in the original.
#[test]
fn the_shipped_themes_pages_are_offered_and_added_whole() {
    let root = std::env::var_os("OPENSCRAP_INSTALL").map(PathBuf::from).unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0")
    });
    let Some(install) = Install::open(&root, Found::Configured) else { return };
    let folder = Folder::new();
    let app = folder.app(&THREE);
    app.borrow_mut().use_install(&install);
    app.borrow_mut().save.folder = Some(Path::new(env!("CARGO_TARGET_TMPDIR")).to_path_buf());
    let mut h = harness(&app);
    for (at, one) in ["Crafty Charm Page 3", "Hints of Autumn Page 2"].into_iter().enumerate() {
        key(&mut h, Modifiers::NONE, Key::Insert);
        assert_eq!(h.query_all_by_role(Role::ListBoxOption).count(), 11);
        h.get_by_role_and_label(Role::ListBoxOption, one).click();
        h.run();
        press(&mut h, "OK");
        assert_eq!(shown(&app), 3 + at, "{one}");
        let editor = &mut app.borrow_mut().editor;
        let page = editor.page.clone();
        assert!(page.len() > 3, "{one}");
        assert_eq!(editor.images.missing(&page), [""; 0], "{one}");
    }
    key(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, Key::D);
    run(&mut h, &app, &page::RENAME);
    name(&mut h, "Autumn again");
    press(&mut h, "OK");
    run(&mut h, &app, &page::ORGANIZE);
    press(&mut h, "Move Up");
    press(&mut h, "OK");
    let _ = fs::remove_dir_all(Path::new(env!("CARGO_TARGET_TMPDIR")).join("shipped-pages"));
    openscrap::app::save::save_as(&mut app.borrow_mut());
    h.run();
    name(&mut h, "shipped-pages");
    press(&mut h, "OK");
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    assert!(file.ends_with("shipped-pages/shipped-pages.sbm"), "{}", file.display());
    let mut again = Editor::open(&file, Extras::none()).unwrap();
    assert_eq!(names(&app).join(), "Page 1,Page 2,Page 3,Page 4,Autumn again,Page 5");
    for at in 3..6 {
        again.show_page(at);
        let page = again.page.clone();
        assert_eq!(again.images.missing(&page), [""; 0], "page {at}");
    }
}

/// Pictures of each window, to look at: `target/tmp/page-shots`.
#[test]
fn pictures_of_the_windows() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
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
    let app = folder.app(&THREE);
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-shots");
    fs::create_dir_all(&dir).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .renderer(renderer)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        picture
    };
    let commands = [
        ("add", &page::ADD),
        ("remove", &page::REMOVE),
        ("rename", &page::RENAME),
        ("organize", &page::ORGANIZE),
    ];
    for (name, command) in commands {
        run(&mut h, &app, command);
        let picture = shot(&mut h, name);
        if name == "add" {
            let green = picture.pixels().filter(|p| p.0[..3] == [20, 160, 60]).count();
            assert!(green > 136 * 130, "the page's picture is drawn: {green} green pixels");
        }
        if name == "organize" {
            press(&mut h, "Move Down");
            shot(&mut h, "organize-moved");
            press(&mut h, "Help");
            shot(&mut h, "organize-help");
        }
        key(&mut h, Modifiers::NONE, Key::Escape);
    }
}
