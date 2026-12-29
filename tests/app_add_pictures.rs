//! Adding a photo, an embellishment and a paper scrap from the gallery and from folders, filling an
//! empty photo frame, and dropping picture files on the page, driven in the app's window. What the
//! original does is in research/adding-pictures.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, PointerButton, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::drop::AddAs;
use openscrap::app::recent::Recent;
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::{Editor, fitting_crop, new_picture_size};
use openscrap::features::Extras;
use openscrap::model::{Crop, Item, ItemKind, Page, Paper, Placement, Size};
use openscrap::project::PictureKind;

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With a small gallery of the user's own, and their Pictures and Documents.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-pictures-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let folder = Folder(path.canonicalize().unwrap_or(path));
        let gallery = folder.content().join("Gallery/Images");
        for (file, size, colour) in [
            ("Embellishments/Buttons/_sbmax.jpg", (96, 96), RED),
            ("Embellishments/Buttons/button-1.png", (60, 40), RED),
            ("Embellishments/Buttons/button-2.png", (2000, 1000), BLUE),
            ("Embellishments/Charms/charm-1.png", (50, 50), GREEN),
            ("Paper Scraps/Brick/brick-001.jpg", (100, 100), RED),
            ("Paper Scraps/Brick/brick-002.jpg", (100, 100), BLUE),
            ("Paper Scraps/Cloth/cloth-aqua.jpg", (100, 100), GREEN),
            ("Photos/bunny.jpg", (640, 512), GREEN),
        ] {
            picture(&gallery.join(file), size, colour);
        }
        for (file, size, colour) in [
            ("Beach.jpg", (300, 200), BLUE),
            ("big.jpg", (3000, 1500), RED),
            ("old.gif", (30, 20), GREEN),
            ("scan.tif", (30, 20), GREEN),
            ("paint.bmp", (30, 20), GREEN),
            (".hidden.png", (30, 20), GREEN),
            ("trip/tall.png", (100, 400), GREEN),
        ] {
            picture(&folder.pictures().join(file), size, colour);
        }
        fs::write(folder.pictures().join("notes.txt"), "no picture").unwrap();
        fs::write(folder.pictures().join("broken.png"), "no picture either").unwrap();
        fs::create_dir_all(folder.0.join("home/Documents")).unwrap();
        folder
    }

    fn content(&self) -> PathBuf {
        // Not in the Documents folder, which the windows list.
        self.0.join("content")
    }

    fn pictures(&self) -> PathBuf {
        self.0.join("home/Pictures")
    }

    fn scrapbooks(&self) -> PathBuf {
        self.0.join("scrapbooks")
    }

    /// The app on this editor, with that gallery.
    fn app_on(&self, editor: Editor) -> RefCell<App> {
        let mut app = App::new(editor);
        app.save.folder = Some(self.scrapbooks());
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = Some(self.pictures());
        app.pictures.documents = Some(self.0.join("home/Documents"));
        let user = Some(ContentRoot::new(self.content()));
        app.use_content(Content { builtin: None, user });
        RefCell::new(app)
    }

    /// The app on an empty page of 8 by 8 inches that was never saved.
    fn app(&self) -> RefCell<App> {
        self.app_on(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()))
    }

    /// The app on a scrapbook with this page, saved as `Mine`.
    fn app_with(&self, page: Page) -> RefCell<App> {
        let app = self.app_on(Editor::new(page, Extras::none()));
        let mut h = harness(&app);
        openscrap::app::save::save_as(&mut app.borrow_mut());
        h.run();
        h.get_by_role(Role::TextInput).focus();
        h.run();
        ctrl(&mut h, Key::A);
        h.get_by_role(Role::TextInput).type_text("Mine");
        h.run();
        press(&mut h, "OK");
        drop(h);
        assert!(app.borrow().editor.file().is_some());
        app
    }

    /// The pictures copied into the scrapbook `Mine`.
    fn copied(&self) -> Vec<String> {
        let images = self.scrapbooks().join("Mine/Resources/AutoPlay/Images");
        let there = fs::read_dir(images).into_iter().flatten().flatten();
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

const RED: [u8; 3] = [200, 30, 30];
const GREEN: [u8; 3] = [30, 160, 60];
const BLUE: [u8; 3] = [40, 60, 200];

fn picture(file: &Path, (width, height): (u32, u32), colour: [u8; 3]) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    image::RgbImage::from_pixel(width, height, image::Rgb(colour)).save(file).unwrap();
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    // It draws again for each small picture that was read.
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn ctrl(h: &mut Harness<'_>, key: Key) {
    h.key_press_modifiers(Modifiers::COMMAND, key);
    h.run();
}

fn key(h: &mut Harness<'_>, key: Key) {
    h.key_press(key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    // A notice is drawn after the window it is over, which has an OK too.
    let buttons: Vec<_> = h.query_all_by_role(Role::Button).collect();
    let named =
        |one: &&egui_kittest::Node<'_>| one.accesskit_node().label().as_deref() == Some(button);
    buttons.iter().rfind(named).unwrap_or_else(|| panic!("no button {button}")).click();
    drop(buttons);
    h.run();
}

fn pick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
}

fn open_folder(h: &mut Harness<'_>, name: &str) {
    pick(h, name);
    press(h, "OK");
}

fn listed(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption);
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

fn picked(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption).filter(|one| {
        let node = one.accesskit_node();
        node.is_selected() == Some(true) || node.toggled() == Some(Toggled::True)
    });
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn double_click(h: &mut Harness<'_>, at: Pos2) {
    h.hover_at(at);
    // Long enough after the last click to be none of the two.
    h.run_steps(30);
    for _ in 0..2 {
        for pressed in [true, false] {
            let event = egui::Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            h.event(event);
            h.step();
        }
    }
    h.run();
}

/// A file as the window system gives a dropped one.
#[derive(Debug)]
struct File(PathBuf);

impl egui::DroppedFile for File {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Drop these files on this place of the page, in inches.
fn drop_on(h: &mut Harness<'_>, app: &RefCell<App>, files: &[PathBuf], page: (f64, f64)) {
    let at = app.borrow().editor.to_screen(page);
    for file in files {
        h.input_mut().dropped_files.push(Arc::new(File(file.clone())));
    }
    h.step();
    // The pointer is told of only after the files.
    h.hover_at(at);
    h.run();
}

/// The items of the page shown, bottom first.
fn items(app: &RefCell<App>) -> Vec<Item> {
    app.borrow().editor.page.items().to_vec()
}

/// An item's kind, the file's name it shows, and its place in page pixels at 200 per inch.
fn seen(item: &Item) -> (&'static str, String, [f64; 4]) {
    let (kind, source) = match &item.kind {
        ItemKind::Photo { source } => ("photo", source),
        ItemKind::Embellishment { source } => ("embellishment", source),
        ItemKind::Paper { paper: Paper::Image(source) } => ("paper", source),
        other => panic!("not a picture: {other:?}"),
    };
    let name = source.strip_prefix("AutoPlay\\Images\\").expect("in the project").to_string();
    let p = &item.placement;
    let place = [p.x, p.y, p.size.width, p.size.height].map(|v| (v * 2000.0).round() / 10.0);
    (kind, name, place)
}

fn frame_page() -> Page {
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.add(ItemKind::Photo { source: String::new() }, Placement::new(1.0, 1.0, 3.0, 3.0));
    page
}

#[test]
fn one_of_each_is_added_saved_and_there_again() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    ctrl(&mut h, Key::Num2);
    assert!(shows(&h, "Category") || listed(&h).contains(&"Buttons".to_string()));
    assert_eq!(listed(&h), ["Buttons", "Charms", "button-1", "button-2"]);
    assert_eq!(picked(&h), ["Buttons"], "the first set, and no file");
    pick(&mut h, "button-1");
    press(&mut h, "OK");
    assert_eq!(items(&app).len(), 0, "its properties come first");
    press(&mut h, "OK");
    assert_eq!(items(&app).len(), 1);

    ctrl(&mut h, Key::Num3);
    pick(&mut h, "Cloth");
    assert_eq!(listed(&h), ["Brick", "Cloth", "cloth-aqua"]);
    pick(&mut h, "cloth-aqua");
    press(&mut h, "OK");
    press(&mut h, "OK");

    ctrl(&mut h, Key::Num1);
    let there = ["trip", "Beach.jpg", "big.jpg", "broken.png", "old.gif", "paint.bmp", "scan.tif"];
    assert_eq!(listed(&h), there, "folders first; no hidden files and no texts");
    press(&mut h, "Gallery");
    pick(&mut h, "bunny.jpg");
    press(&mut h, "OK");
    press(&mut h, "OK");
    // It is large enough to be read beside the window, which waits for it.
    let until = Instant::now() + Duration::from_secs(60);
    while items(&app).len() < 3 {
        assert!(Instant::now() < until, "the photo is never on the page");
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
    h.run();

    let added: Vec<_> = items(&app).iter().map(seen).collect();
    let expected = [
        ("embellishment", "button-1.png".to_string(), [0.0, 0.0, 60.0, 40.0]),
        ("paper", "cloth-aqua.jpg".to_string(), [0.0, 0.0, 800.0, 800.0]),
        ("photo", "bunny.jpg".to_string(), [0.0, 0.0, 640.0, 512.0]),
    ];
    assert_eq!(added, expected);
    assert_eq!(app.borrow().editor.selected, Some(items(&app)[2].id), "the new one is selected");
    ctrl(&mut h, Key::Z);
    assert_eq!(items(&app).len(), 2, "each is one step to undo");
    ctrl(&mut h, Key::Y);

    // The page never had a folder: its pictures go into the scrapbook when it gets one.
    ctrl(&mut h, Key::S);
    press(&mut h, "OK");
    drop(h);
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    fs::remove_dir_all(folder.pictures()).unwrap();
    fs::remove_dir_all(folder.content()).unwrap();
    let mut again = Editor::open(&file, Extras::none()).unwrap();
    let back: Vec<_> = again.page.items().iter().map(seen).collect();
    assert_eq!(back, expected);
    let page = again.page.clone();
    assert_eq!(again.images.missing(&page), Vec::<String>::new());
}

#[test]
fn a_new_picture_gets_the_originals_size() {
    use PictureKind::*;
    // Measured in the original: kind, picture, page, size, all in pixels.
    for (kind, picture, page, size) in [
        (Photo, (300.0, 200.0), (1600.0, 1600.0), (300.0, 200.0)),
        (Photo, (4000.0, 3000.0), (1600.0, 1600.0), (800.0, 600.0)),
        (Photo, (1000.0, 3000.0), (600.0, 1500.0), (250.0, 750.0)),
        (Photo, (1500.0, 1000.0), (2400.0, 2400.0), (1200.0, 800.0)),
        (Embellishment, (600.0, 600.0), (1600.0, 1600.0), (600.0, 600.0)),
        (Embellishment, (1500.0, 1000.0), (1600.0, 1600.0), (1500.0, 1000.0)),
        (Embellishment, (4000.0, 3000.0), (1600.0, 1600.0), (1600.0, 1200.0)),
        (PaperScrap, (100.0, 100.0), (1600.0, 1600.0), (800.0, 800.0)),
        (PaperScrap, (100.0, 100.0), (600.0, 1500.0), (300.0, 300.0)),
        (PaperScrap, (1000.0, 3000.0), (600.0, 1500.0), (250.0, 750.0)),
    ] {
        let got = new_picture_size(kind, picture, page);
        let near = (got.0 - size.0).abs() < 1e-9 && (got.1 - size.1).abs() < 1e-9;
        assert!(near, "{kind:?} {picture:?} on {page:?}: {got:?}, not {size:?}");
    }
}

#[test]
fn a_double_click_on_an_empty_frame_fills_it() {
    let folder = Folder::new();
    let app = folder.app_with(frame_page());
    let mut h = harness(&app);
    let at = app.borrow().editor.to_screen((2.0, 2.0));
    double_click(&mut h, at);
    assert!(listed(&h).contains(&"Beach.jpg".to_string()), "Select Photo is open");
    pick(&mut h, "Beach.jpg");
    press(&mut h, "OK");
    // Adjust to Fit has the middle picked.
    press(&mut h, "OK");
    let filled = &items(&app)[0];
    assert_eq!(seen(filled), ("photo", "Beach.jpg".into(), [200.0, 200.0, 600.0, 600.0]));
    let crop = filled.look.crop;
    assert!((crop.x - 1.0 / 6.0).abs() < 1e-9 && (crop.width - 2.0 / 3.0).abs() < 1e-9);
    assert_eq!((crop.y, crop.height), (0.0, 1.0), "the middle, in the frame's shape");
    assert_eq!(folder.copied(), ["Beach.jpg"]);

    ctrl(&mut h, Key::S);
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    let again = Editor::open(&file, Extras::none()).unwrap();
    assert_eq!(seen(&again.page.items()[0]), seen(filled));
    let back = again.page.items()[0].look.crop;
    assert!((back.x - crop.x).abs() < 1e-9 && (back.width - crop.width).abs() < 1e-9);

    // A filled frame shows its properties, and the empty page asks for nothing.
    double_click(&mut h, at);
    assert!(listed(&h).is_empty());
    assert!(shows(&h, "Change Picture..."), "Photo Properties is open");
    press(&mut h, "Cancel");
    assert!(!shows(&h, "Change Picture..."));
    let empty = app.borrow().editor.to_screen((6.0, 6.0));
    double_click(&mut h, empty);
    assert!(listed(&h).is_empty());
    ctrl(&mut h, Key::Z);
    assert_eq!(items(&app)[0].kind, ItemKind::Photo { source: String::new() });
}

#[test]
fn a_dropped_picture_asks_what_it_is_and_goes_where_it_was_dropped() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    let mut h = harness(&app);
    let beach = folder.pictures().join("Beach.jpg");
    drop_on(&mut h, &app, std::slice::from_ref(&beach), (2.0, 3.0));
    let choices = h.query_all_by_role(Role::RadioButton);
    let choices: Vec<_> = choices
        .map(|one| {
            let node = one.accesskit_node();
            (node.label().unwrap().to_string(), node.toggled() == Some(Toggled::True))
        })
        .collect();
    let expected = [
        ("Photo", true),
        ("Embellishment", false),
        ("Paper Scrap", false),
        ("Background", false),
        ("Background (tile)", false),
    ];
    assert_eq!(choices, expected.map(|(name, on)| (name.to_string(), on)));
    h.get_by_role_and_label(Role::RadioButton, "Embellishment").click();
    h.run();
    press(&mut h, "OK");
    let (kind, name, [x, y, width, height]) = seen(&items(&app)[0]);
    assert_eq!((kind, name.as_str(), width, height), ("embellishment", "Beach.jpg", 300.0, 200.0));
    assert!((x - 400.0).abs() < 2.0 && (y - 600.0).abs() < 2.0, "at the pointer: {x}, {y}");

    // Cancel passes over one of several; the next is asked about.
    let files = [folder.pictures().join("old.gif"), folder.pictures().join("scan.tif")];
    drop_on(&mut h, &app, &files, (1.0, 1.0));
    press(&mut h, "Cancel");
    press(&mut h, "OK");
    assert_eq!(items(&app).len(), 2);
    assert_eq!(seen(&items(&app)[1]).1, "scan.tif");
    assert_eq!(h.query_all_by_role(Role::RadioButton).count(), 0, "nothing more is asked");

    // What is no picture is told, and nothing is added.
    drop_on(&mut h, &app, &[folder.pictures().join("notes.txt")], (1.0, 1.0));
    assert!(shows(&h, "\"notes.txt\" is not a picture"));
    press(&mut h, "OK");

    ctrl(&mut h, Key::S);
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    let again = Editor::open(&file, Extras::none()).unwrap();
    let back: Vec<_> = again.page.items().iter().map(seen).collect();
    assert_eq!(back, items(&app).iter().map(seen).collect::<Vec<_>>());
}

#[test]
fn a_picture_stays_where_it_was_let_go_when_the_mouse_moves_on() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    let mut h = harness(&app);
    let let_go = app.borrow().editor.to_screen((2.0, 3.0));
    let next = app.borrow().editor.to_screen((5.0, 6.0));
    app.borrow().drops.tell(vec![folder.pictures().join("Beach.jpg")], let_go);
    h.hover_at(next);
    h.run();
    press(&mut h, "OK");
    let (_, name, [x, y, ..]) = seen(&items(&app)[0]);
    assert_eq!(name, "Beach.jpg");
    assert!((x - 400.0).abs() < 2.0 && (y - 600.0).abs() < 2.0, "where it was let go: {x}, {y}");
}

#[test]
fn a_dropped_file_that_fails_does_not_keep_the_next_one_out() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    let mut h = harness(&app);
    let gone = folder.0.join("a/gone.png");
    picture(&gone, (400, 300), RED);
    drop_on(&mut h, &app, &[gone.clone(), folder.pictures().join("big.jpg")], (0.0, 0.0));
    fs::remove_file(&gone).unwrap();
    press(&mut h, "OK");
    assert!(shows(&h, "The picture could not be added."));
    press(&mut h, "OK");
    h.get_by_role_and_label(Role::RadioButton, "Embellishment").click();
    h.run();
    press(&mut h, "OK");
    // It is large enough to be read beside the window, which waits for it.
    step_until(&mut h, "the next one is added", |_| items(&app).len() == 1);
    let (_, name, [_, _, width, height]) = seen(&items(&app)[0]);
    assert_eq!((name.as_str(), width, height), ("big.jpg", 1024.0, 512.0), "at most 1024 a side");
}

#[test]
fn the_sets_start_at_the_top_each_time_the_window_opens() {
    let folder = Folder::new();
    for number in 10..30 {
        for kind in ["Embellishments", "Paper Scraps", "Backgrounds"] {
            let file = format!("Gallery/Images/{kind}/Set {number}/one.png");
            picture(&folder.content().join(file), (30, 20), GREEN);
        }
    }
    let app = folder.app();
    let mut h = harness(&app);
    for (key, first) in [(Key::Num2, "Buttons"), (Key::Num3, "Brick")] {
        ctrl(&mut h, key);
        let top = h.get_by_role_and_label(Role::ListBoxOption, first).rect();
        h.hover_at(top.center());
        h.run();
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -10_000.0),
            source: egui::MouseWheelSource::Unknown,
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        });
        // The scrolling is spread over some frames.
        h.run_steps(20);
        h.run();
        assert!(!listed(&h).contains(&first.to_string()), "scrolled out of sight");
        // Picking one leaves the list where it is.
        pick(&mut h, "Set 29");
        assert_eq!(picked(&h), ["Set 29"]);
        press(&mut h, "Cancel");

        ctrl(&mut h, key);
        assert_eq!(h.get_by_role_and_label(Role::ListBoxOption, first).rect(), top);
        assert_eq!(picked(&h), [first]);
        press(&mut h, "Cancel");
    }
}

#[test]
fn my_pictures_is_my_documents_when_there_is_none() {
    let folder = Folder::new();
    picture(&folder.0.join("home/Documents/doc.png"), (30, 20), RED);
    let app = folder.app();
    app.borrow_mut().pictures.pictures = None;
    let mut h = harness(&app);
    ctrl(&mut h, Key::Num1);
    assert_eq!(listed(&h), ["doc.png"]);
}

#[test]
fn a_dropped_picture_can_be_the_background_and_the_question_can_be_left_out() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    let mut h = harness(&app);
    let beach = folder.pictures().join("Beach.jpg");
    drop_on(&mut h, &app, std::slice::from_ref(&beach), (2.0, 3.0));
    h.get_by_role_and_label(Role::RadioButton, "Background (tile)").click();
    h.run();
    press(&mut h, "OK");
    let background = Paper::Image("AutoPlay\\Images\\Beach.jpg".into());
    let page = app.borrow().editor.page.clone();
    assert_eq!((&page.background, page.background_tiled, page.len()), (&background, true, 0));
    ctrl(&mut h, Key::S);
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    let again = Editor::open(&file, Extras::none()).unwrap().page;
    assert_eq!((again.background, again.background_tiled), (background, true));
    ctrl(&mut h, Key::Z);
    assert_eq!(app.borrow().editor.page.background, Page::new(Size::new(8.0, 8.0)).background);

    drop_on(&mut h, &app, std::slice::from_ref(&beach), (2.0, 3.0));
    h.get_by_label("Don't ask me this anymore").click();
    h.run();
    press(&mut h, "OK");
    assert_eq!(app.borrow().drops.always, Some(AddAs::Item(PictureKind::Photo)));
    let files = [folder.pictures().join("old.gif"), folder.pictures().join("scan.tif")];
    drop_on(&mut h, &app, &files, (4.0, 4.0));
    assert_eq!(items(&app).len(), 3, "both are added with no question");
    assert_eq!(h.query_all_by_role(Role::RadioButton).count(), 0);
}

#[test]
fn a_file_with_a_taken_name_gets_a_number_and_the_same_one_is_used_again() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    let (one, other) = (folder.0.join("a/Beach.jpg"), folder.0.join("b/BEACH.jpg"));
    picture(&one, (30, 20), RED);
    picture(&other, (30, 20), BLUE);
    let strange = folder.0.join("a/we\u{2764}ird.png");
    picture(&strange, (30, 20), BLUE);
    let mut app = app.borrow_mut();
    let mut add = |file: &Path| {
        let id = app.editor.add_picture(PictureKind::Photo, file, None).unwrap();
        seen(app.editor.page.get(id).unwrap()).1
    };
    assert_eq!(add(&one), "Beach.jpg");
    assert_eq!(add(&one), "Beach.jpg");
    assert_eq!(add(&other), "BEACH_1.jpg", "Windows takes both names for one");
    assert_eq!(add(&strange), "we_ird.png");
    assert_eq!(folder.copied(), ["BEACH_1.jpg", "Beach.jpg", "we_ird.png"]);
    let before = app.editor.page.clone();
    let broken = folder.pictures().join("broken.png");
    assert!(app.editor.add_picture(PictureKind::Photo, &broken, None).is_err());
    assert_eq!(app.editor.page, before);
    assert_eq!(folder.copied().len(), 3, "a broken file is not copied");
}

#[test]
fn a_picture_is_read_by_what_is_in_it() {
    let folder = Folder::new();
    let named = folder.0.join("a/png.jpg");
    picture(&folder.0.join("a/real.png"), (30, 20), RED);
    fs::rename(folder.0.join("a/real.png"), &named).unwrap();
    let app = folder.app();
    let mut app = app.borrow_mut();
    app.editor.add_picture(PictureKind::Photo, &named, None).unwrap();
    let page = app.editor.page.clone();
    assert!(app.editor.images.missing(&page).is_empty());
}

#[test]
fn the_picker_goes_through_folders_and_remembers_the_last() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    ctrl(&mut h, Key::Num3);
    press(&mut h, "OK");
    assert!(shows(&h, "Please select a file."));
    press(&mut h, "OK");
    press(&mut h, "Browse...");
    assert!(listed(&h).contains(&"Beach.jpg".to_string()), "My Pictures first");
    open_folder(&mut h, "trip");
    assert_eq!(listed(&h), ["tall.png"]);
    press(&mut h, "Back");
    assert!(listed(&h).contains(&"trip".to_string()));
    press(&mut h, "Gallery");
    assert_eq!(listed(&h), ["bunny.jpg"]);
    press(&mut h, "Up One Level");
    assert_eq!(listed(&h), ["Embellishments", "Paper Scraps", "Photos"]);
    press(&mut h, "My Documents");
    assert!(listed(&h).is_empty() && shows(&h, "There are no pictures in this folder."));
    press(&mut h, "My Computer");
    assert!(!listed(&h).is_empty());
    press(&mut h, "My Pictures");
    // The keyboard alone: the first entry is the folder, and its first the picture.
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h), ["tall.png"]);
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Enter);
    key(&mut h, Key::Enter);
    let added = seen(&items(&app)[0]);
    assert_eq!(added, ("paper", "tall.png".into(), [0.0, 0.0, 200.0, 800.0]));

    ctrl(&mut h, Key::Num1);
    assert_eq!(listed(&h), ["tall.png"], "the folder the last one came from");
    key(&mut h, Key::Backspace);
    pick(&mut h, "broken.png");
    press(&mut h, "OK");
    assert!(shows(&h, "The picture could not be added."));
    press(&mut h, "OK");
    key(&mut h, Key::Escape);
    assert!(listed(&h).is_empty());
    assert_eq!(items(&app).len(), 1);
}

#[test]
fn without_a_gallery_pictures_come_from_folders() {
    let folder = Folder::new();
    let app = folder.app();
    app.borrow_mut().use_content(Content::default());
    let mut h = harness(&app);
    ctrl(&mut h, Key::Num2);
    pick(&mut h, "Beach.jpg");
    press(&mut h, "OK");
    press(&mut h, "OK");
    assert_eq!(seen(&items(&app)[0]).0, "embellishment");
}

#[test]
fn a_crop_has_the_frames_shape_in_the_middle() {
    let tall = fitting_crop((200.0, 400.0), Size::new(2.0, 2.0));
    assert_eq!(tall, Crop { x: 0.0, y: 0.25, width: 1.0, height: 0.5 });
    assert_eq!(fitting_crop((300.0, 200.0), Size::new(3.0, 2.0)), Crop::WHOLE);
}

/// The same frame filled with the same photo in the original (a 300x200 one in a square frame of
/// its Crafty Charm theme): what it saved, when its files are here.
#[test]
fn a_filled_frame_is_saved_as_the_original_saves_it() {
    let dumps = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f42");
    let (empty, filled) = (dumps.join("frame-empty.sbm"), dumps.join("frame-filled.sbm"));
    if !empty.is_file() || !filled.is_file() {
        eprintln!("skipped: the original's files are not here");
        return;
    }
    let folder = Folder::new();
    let theirs = Editor::open(&filled, Extras::none()).unwrap();
    let mine = folder.0.join("mine/mine.sbm");
    fs::create_dir_all(mine.parent().unwrap()).unwrap();
    fs::copy(&empty, &mine).unwrap();
    let mut editor = Editor::open(&mine, Extras::none()).unwrap();
    let source = |item: &Item| match &item.kind {
        ItemKind::Photo { source } => Some(source.clone()),
        _ => None,
    };
    let items = |editor: &Editor| editor.page.items().to_vec();
    let (before, after) = (items(&editor), items(&theirs));
    let at = (0..before.len()).find(|at| source(&before[*at]) != source(&after[*at])).unwrap();
    assert_eq!(source(&before[at]).as_deref(), Some(""));
    let name = source(&after[at]).unwrap().rsplit('\\').next().unwrap().to_string();
    let photo = folder.0.join(&name);
    picture(&photo, (300, 200), RED);
    let crop = fitting_crop((300.0, 200.0), before[at].placement.size);
    editor.fill_frame(before[at].id, &photo, crop).unwrap();
    let ours = items(&editor);
    assert_eq!(source(&ours[at]), source(&after[at]));
    assert_eq!(ours[at].placement, after[at].placement);
    let (a, b) = (ours[at].look.crop, after[at].look.crop);
    for (a, b) in [(a.x, b.x), (a.y, b.y), (a.width, b.width), (a.height, b.height)] {
        assert!((a - b).abs() < 1e-3, "{a} is not {b}");
    }
}

/// A renderer, or `None` when this machine has no GPU. Set `OPENSCRAP_REQUIRE_GPU=1` to make that a
/// failure instead of a skip.
fn renderer() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    match made {
        Ok(made) => Some(made),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => {
            eprintln!("skipped: no wgpu adapter on this machine");
            None
        }
    }
}

/// Pictures to look at: `target/tmp/add-pictures-shots`.
#[test]
fn the_windows_and_the_added_pictures_are_drawn() {
    let Some(made) = renderer() else { return };
    let folder = Folder::new();
    let app = folder.app_with(frame_page());
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("add-pictures-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    // Steps until this many pixels are this colour: small pictures come when they are read.
    let shot = |h: &mut Harness<'_>, name: &str, colour: [u8; 3], least: usize| {
        let mut found = 0;
        for _ in 0..200 {
            h.run();
            let picture = h.render().unwrap();
            let near = |p: &image::Rgba<u8>| (0..3).all(|i| p.0[i].abs_diff(colour[i]) < 12);
            found = picture.pixels().filter(|p| near(p)).count();
            picture.save(dir.join(format!("{name}.png"))).unwrap();
            if found >= least {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("{name}: {found} pixels of {colour:?}, not {least}");
    };
    ctrl(&mut h, Key::Num2);
    shot(&mut h, "embellishment", BLUE, 96 * 40);
    press(&mut h, "OK");
    shot(&mut h, "nothing-picked", RED, 0);
    press(&mut h, "OK");
    key(&mut h, Key::Escape);
    ctrl(&mut h, Key::Num1);
    pick(&mut h, "Beach.jpg");
    shot(&mut h, "photo", RED, 96 * 40);
    key(&mut h, Key::Escape);
    let at = app.borrow().editor.to_screen((2.0, 2.0));
    double_click(&mut h, at);
    pick(&mut h, "Beach.jpg");
    press(&mut h, "OK");
    press(&mut h, "OK");
    shot(&mut h, "filled", BLUE, 1000);
    let tile = folder.pictures().join("tile.png");
    let halves = |x: u32, _: u32| image::Rgb(if x < 100 { RED } else { GREEN });
    image::RgbImage::from_fn(200, 200, halves).save(&tile).unwrap();
    drop_on(&mut h, &app, &[tile], (4.5, 4.0));
    shot(&mut h, "drop", RED, 60 * 100);
    h.get_by_role_and_label(Role::RadioButton, "Background (tile)").click();
    h.run();
    press(&mut h, "OK");
    shot(&mut h, "tiled", RED, 10_000);
    // A 200 pixel tile at its own size on a page of 1600: it is there 8 times across.
    let picture = h.render().unwrap();
    let (from, to) = {
        let app = app.borrow();
        (app.editor.to_screen((0.0, 7.5)), app.editor.to_screen((8.0, 7.5)))
    };
    let red = |x: u32| picture.get_pixel(x, from.y as u32).0[0] > 115;
    let row: Vec<bool> = (from.x as u32 + 2..to.x as u32 - 2).map(red).collect();
    assert_eq!(row.windows(2).filter(|two| two[0] != two[1]).count(), 15);
}

/// Other programs can hold a frame up, not in each of a few tries.
const TRIES: usize = if cfg!(debug_assertions) { 2 } else { 5 };

/// How long this thread has worked, without the times it waited; `None` where that is not told.
fn worked() -> Option<Duration> {
    let times = fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(Duration::from_nanos(times.split_whitespace().next()?.parse().ok()?))
}

/// How long this takes. In a debug build only this thread's own work counts, where that is known: a
/// frame can also wait for a graphics driver that draws on the processor.
fn time_of(work: impl FnOnce()) -> Duration {
    let own = || if cfg!(debug_assertions) { worked() } else { None };
    let (from, before) = (Instant::now(), own());
    work();
    match (before, own()) {
        (Some(before), Some(after)) => after - before,
        _ => from.elapsed(),
    }
}

/// A green picture of this size. A little noise, so that its file is as long as a real one.
fn green_noise(width: u32, height: u32) -> image::RgbImage {
    image::RgbImage::from_fn(width, height, |x, y| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        let noise = (mixed.wrapping_mul(0x85eb_ca6b) >> 27) as u8;
        image::Rgb([GREEN[0] + noise, GREEN[1] + noise, GREEN[2] + noise])
    })
}

/// Whether this place of the page is green in the window.
fn is_green(h: &mut Harness<'_>, app: &RefCell<App>, page: (f64, f64)) -> bool {
    let at = app.borrow().editor.to_screen(page);
    let [r, g, b, _] = h.render().unwrap().get_pixel(at.x as u32, at.y as u32).0;
    g > 130 && r < 100 && b < 130
}

/// Frames until this is so.
fn step_until(h: &mut Harness<'_>, what: &str, done: impl Fn(&Harness<'_>) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    while !done(h) {
        assert!(Instant::now() < until, "never: {what}");
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
}

/// From the answer until the page shows a large picture that was dropped on it, no frame waits for
/// the picture, whatever it becomes; nor from the drop, when nothing is asked.
#[test]
fn a_large_dropped_picture_does_not_hold_the_window_up() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    // A debug build is many times slower: there no frame may take a quarter of what reading a
    // smaller one takes.
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    green_noise(width, height).save(&large).unwrap();
    let reading = time_of(|| drop(openscrap::page_render::read_picture(&large).unwrap()));
    let most = if cfg!(debug_assertions) { reading / 4 } else { Duration::from_millis(16) };
    // What is picked, or `None` when nothing is asked, and whether it is read before OK.
    let mut cases = vec![(Some("Photo"), false), (Some("Background (tile)"), false), (None, false)];
    if !cfg!(debug_assertions) {
        let more = [("Photo", true), ("Embellishment", false), ("Paper Scrap", false)];
        cases.extend(more.map(|(name, read)| (Some(name), read)));
        cases.extend([(Some("Background"), false), (Some("Background"), true)]);
    }
    let mut slow = Vec::new();
    for (choice, read) in cases {
        let mut longest = Vec::new();
        for _ in 0..TRIES {
            let Some(made) = renderer() else { return };
            let folder = Folder::new();
            let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            let mut h = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_max_steps(200)
                .with_step_dt(1.0 / 60.0)
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
                .build_ui(|ui| app.borrow_mut().ui(ui));
            h.run();
            let to = app.borrow().editor.to_screen((1.0, 1.0));
            if choice.is_none() {
                app.borrow_mut().drops.always = Some(AddAs::Item(PictureKind::Photo));
            }
            app.borrow().drops.tell(vec![large.clone()], to);
            if let Some(choice) = choice {
                // One frame measures the window, the next shows it.
                h.step();
                h.step();
                h.get_by_role_and_label(Role::RadioButton, choice).click();
                h.step();
                let ready = Instant::now() + reading * 3 + Duration::from_millis(500);
                while read && Instant::now() < ready {
                    std::thread::sleep(Duration::from_millis(5));
                    h.step();
                }
                h.get_by_role_and_label(Role::Button, "OK").click();
            }
            let until = Instant::now() + Duration::from_secs(120);
            let mut most_of_all = Duration::ZERO;
            loop {
                most_of_all = most_of_all.max(time_of(|| h.step()));
                let page = app.borrow().editor.page.clone();
                let added = page.len() == 1 || matches!(page.background, Paper::Image(_));
                if added && is_green(&mut h, &app, (1.5, 1.5)) {
                    break;
                }
                assert!(Instant::now() < until, "{choice:?}: the page never shows it");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);
            assert_eq!(folder.copied(), ["large.jpg"]);
        }
        let best = *longest.iter().min().unwrap();
        println!(
            "{choice:?}, read before {read}: longest frame {best:?} of {longest:?}; reading {reading:?}"
        );
        if best >= most {
            slow.push((choice, read, best));
        }
    }
    assert!(slow.is_empty(), "longer than {most:?}: {slow:?}");
}

/// While a dropped picture is still being read after OK, the question waits as it was. Cancel then
/// passes over that one, and one that turns out to be broken is told; the next is asked about.
#[cfg(unix)]
#[test]
fn a_dropped_picture_that_is_still_read_can_be_cancelled() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    let before = app.borrow().editor.page.clone();
    let mut h = harness(&app);
    let file = folder.0.join("a/large.png");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let asks = |h: &Harness<'_>| h.query_all_by_role(Role::RadioButton).count() > 0;
    let picked = |h: &Harness<'_>, name: &str| {
        let one = h.get_by_role_and_label(Role::RadioButton, name);
        one.accesskit_node().toggled() == Some(Toggled::True)
    };
    for cancelled in [true, false] {
        let _ = fs::remove_file(&file);
        green_noise(900, 700).save(&file).unwrap();
        drop_on(&mut h, &app, &[file.clone(), folder.pictures().join("Beach.jpg")], (1.0, 1.0));
        assert!(asks(&h));
        h.get_by_role_and_label(Role::RadioButton, "Background").click();
        h.step();
        // Another file takes its place. A pipe: opening it waits until its other end is opened, too.
        // Then it is seen to be no picture. Each end waits for the other, so this one has a thread:
        // after Cancel the app may never come to open it.
        let let_go = || {
            let pipe = file.clone();
            std::thread::spawn(move || drop(fs::File::options().write(true).open(pipe)));
        };
        fs::remove_file(&file).unwrap();
        assert!(std::process::Command::new("mkfifo").arg(&file).status().unwrap().success());
        h.get_by_role_and_label(Role::Button, "OK").click();
        h.step();
        h.step();
        assert!(picked(&h, "Background"), "it waits as it was");
        assert_eq!(app.borrow().editor.page, before);
        if cancelled {
            h.get_by_role_and_label(Role::Button, "Cancel").click();
            h.step();
            h.step();
            assert!(asks(&h) && picked(&h, "Photo"), "the next one is asked about at once");
            let_go();
        } else {
            let_go();
            step_until(&mut h, "it is told", |h| shows(h, "The picture could not be added."));
            // The notice is in its place only after the frame that measures it.
            h.run();
            press(&mut h, "OK");
        }
        h.run();
        assert!(asks(&h), "nothing is asked after the first; cancelled: {cancelled}");
        assert!(picked(&h, "Photo"), "the next one is asked about");
        press(&mut h, "Cancel");
        assert!(!asks(&h));
        assert_eq!(app.borrow().editor.page, before, "nothing was added");
    }
}

/// That the choice could not be kept for the next start is told also when a large picture is still to
/// be read after the one that was asked about: once that one is added.
#[test]
fn a_choice_that_could_not_be_kept_is_told_after_a_large_picture() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    // A folder cannot be written as a file.
    let settings = folder.0.join("settings");
    fs::create_dir_all(&settings).unwrap();
    app.borrow_mut().settings = Some(settings);
    let mut h = harness(&app);
    let large = folder.0.join("large.png");
    green_noise(900, 700).save(&large).unwrap();
    drop_on(&mut h, &app, &[folder.pictures().join("Beach.jpg"), large], (1.0, 1.0));
    h.get_by_label("Don't ask me this anymore").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "OK").click();
    step_until(&mut h, "both are added", |_| items(&app).len() == 2);
    h.run();
    assert!(shows(&h, "could not be kept"), "it is told");
    press(&mut h, "OK");
    assert!(!shows(&h, "could not be kept"), "it is told once");
}

/// With no question, large pictures are added one after the other, and what is dropped meanwhile
/// after them. A broken one is told at the end and keeps none of the others out.
#[test]
fn large_pictures_are_added_in_turn_when_nothing_is_asked() {
    let folder = Folder::new();
    let app = folder.app_with(Page::new(Size::new(8.0, 8.0)));
    app.borrow_mut().drops.always = Some(AddAs::Item(PictureKind::Photo));
    let mut h = harness(&app);
    let [one, broken, two] = ["one.png", "broken.png", "two.png"].map(|name| folder.0.join(name));
    green_noise(900, 700).save(&one).unwrap();
    green_noise(1000, 700).save(&two).unwrap();
    let bytes = fs::read(&two).unwrap();
    fs::write(&broken, &bytes[..bytes.len() / 2]).unwrap();
    let to = app.borrow().editor.to_screen((1.0, 1.0));
    app.borrow().drops.tell(vec![one, broken, two], to);
    h.step();
    app.borrow().drops.tell(vec![folder.pictures().join("Beach.jpg")], to);
    h.step();
    step_until(&mut h, "the broken one is told", |h| shows(h, "The picture could not be added."));
    let names = |app: &RefCell<App>| -> Vec<String> {
        items(app).iter().map(|item| seen(item).1).collect()
    };
    assert_eq!(names(&app), ["one.png", "two.png"]);
    h.run();
    press(&mut h, "OK");
    step_until(&mut h, "the one dropped later", |_| items(&app).len() == 3);
    assert_eq!(names(&app), ["one.png", "two.png", "Beach.jpg"]);
    h.run();
    assert_eq!(h.query_all_by_role(Role::RadioButton).count(), 0);
}
