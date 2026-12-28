//! Effects > Remove Background, an extra, driven in the app's window: when it is shown, what it
//! erases and keeps erased, what it says when it changes nothing, and what a save keeps. The rules
//! are in research/effects.md, section 11.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use image::{ColorType, GrayImage, Luma, Rgba, RgbaImage};
use openscrap::app::toolbars::Tool;
use openscrap::app::{App, effects, toolbars};
use openscrap::editor::Editor;
use openscrap::features::{ACCENT, Extra, Extras};
use openscrap::model::{Item, ItemKind, Mask, Page, PictureLook, Placement, Size};

const NAME: &str = "Remove Background";
const WORKING: &str = "Processing image...";
const NO_SUBJECT: &str = "No clear subject was found in this picture.";
const REMOVED_ALREADY: &str = "The background of this picture is removed already.";
const NOTHING_LEFT: &str = "Everything but the background is erased";
/// The photo's size.
const PHOTO: (u32, u32) = (300, 200);

/// A scrapbook's folder with pictures, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-app-remove-background-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(folder.pictures()).unwrap();
        // An orange disc in the middle of blue-green.
        let disc = RgbaImage::from_fn(PHOTO.0, PHOTO.1, |x, y| {
            let inside = (f64::from(x) - 150.0).hypot(f64::from(y) - 100.0) < 60.0;
            Rgba(if inside { [210, 120, 50, 255] } else { [70, 120, 130, 255] })
        });
        disc.save(folder.pictures().join("disc.png")).unwrap();
        let flat = RgbaImage::from_pixel(PHOTO.0, PHOTO.1, Rgba([90, 140, 60, 255]));
        flat.save(folder.pictures().join("flat.png")).unwrap();
        folder
    }

    fn pictures(&self) -> PathBuf {
        self.0.join("Resources/AutoPlay/Images")
    }

    fn file(&self) -> PathBuf {
        self.0.join("Mine.sbm")
    }

    /// An eraser's mask that keeps what this says.
    fn eraser(&self, invert: bool, keeps: impl Fn(u32, u32) -> bool) -> PictureLook {
        let mask = GrayImage::from_fn(PHOTO.0, PHOTO.1, |x, y| {
            Luma([if keeps(x, y) != invert { 255 } else { 0 }])
        });
        mask.save(self.pictures().join("before.png")).unwrap();
        let source = "AutoPlay\\Images\\before.png".to_string();
        PictureLook { eraser: Some(Mask { source, invert }), ..PictureLook::default() }
    }

    /// The app on a saved scrapbook with this picture, shown like this and selected.
    fn app(&self, kind: ItemKind, look: PictureLook) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        let id = page.add(kind, Placement::new(1.0, 1.0, 6.0, 4.0));
        page.set_look(id, look).unwrap();
        let project = Editor::new(page, Extras::none()).as_project().save_in(&self.0).unwrap();
        fs::write(self.file(), project.to_bytes()).unwrap();
        RefCell::new(self.open(on()))
    }

    fn disc(&self, look: PictureLook) -> RefCell<App> {
        self.app(ItemKind::Photo { source: "AutoPlay\\Images\\disc.png".into() }, look)
    }

    /// The app on the scrapbook on the disk, its last item selected.
    fn open(&self, extras: Extras) -> App {
        let mut app = App::new(Editor::open(&self.file(), extras).unwrap());
        let id = *app.editor.page.ids().last().unwrap();
        app.editor.select(vec![id]);
        app
    }

    /// The files of the erasers that were made.
    fn erasers(&self) -> usize {
        let there = fs::read_dir(self.pictures()).unwrap().flatten();
        there.filter(|e| e.file_name().to_string_lossy().starts_with("eraser_")).count()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn on() -> Extras {
    let mut extras = Extras::none();
    extras.turn_on(Extra::RemoveBackground);
    extras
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

/// A menu's title is above everything else of that name.
fn open_menu(h: &mut Harness<'_>, name: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, name);
    named.min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    h.run();
}

/// Pick it in the menu, and wait until it is done.
fn remove_background(h: &mut Harness<'_>) {
    open_menu(h, "Effects");
    h.get_by_role_and_label(Role::MenuItem, NAME).click();
    h.run();
    let until = Instant::now() + Duration::from_secs(60);
    while h.query_by_label(WORKING).is_some() {
        assert!(Instant::now() < until, "never done");
        std::thread::sleep(Duration::from_millis(2));
        h.run();
    }
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn item(app: &RefCell<App>) -> Item {
    app.borrow().editor.page.items().last().unwrap().clone()
}

/// The mask the item has now.
fn mask(app: &RefCell<App>) -> GrayImage {
    let Mask { source, invert } = item(app).look.eraser.expect("an eraser");
    assert!(!invert);
    let file = app.borrow().editor.images.resolve(&source).unwrap();
    let mask = image::open(file).unwrap();
    assert_eq!(mask.color(), ColorType::L8);
    mask.into_luma8()
}

fn at(mask: &GrayImage, places: [(u32, u32); 3]) -> [u8; 3] {
    places.map(|(x, y)| mask.get_pixel(x, y)[0])
}

/// The disc's middle, a place in its left half, and the photo's corner.
const PLACES: [(u32, u32); 3] = [(150, 100), (110, 100), (5, 5)];

/// It says this, changed nothing, and goes away.
fn says_and_changes_nothing(app: &RefCell<App>, folder: &Folder, text: &str) {
    let (before, files, undo) = (item(app), folder.erasers(), app.borrow().editor.can_undo());
    let mut h = harness(app);
    remove_background(&mut h);
    assert!(h.query_by_label_contains(text).is_some(), "{text}");
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label_contains(text).is_none());
    assert_eq!(item(app), before);
    assert_eq!(app.borrow().editor.can_undo(), undo);
    assert_eq!(folder.erasers(), files);
}

#[test]
fn the_background_is_erased_in_one_step_and_saved_as_an_eraser() {
    let folder = Folder::new();
    let app = folder.disc(PictureLook::default());
    let before = item(&app);
    let photo = fs::read(folder.pictures().join("disc.png")).unwrap();
    let mut h = harness(&app);
    remove_background(&mut h);
    let (after, made) = (item(&app), mask(&app));
    assert_eq!(made.dimensions(), PHOTO);
    assert_eq!(at(&made, PLACES), [255, 255, 0]);
    assert_eq!(after.kind, before.kind);
    assert_eq!(fs::read(folder.pictures().join("disc.png")).unwrap(), photo);
    // One step, and the mark goes and comes with it.
    let marks = || app.borrow().editor.uses(before.id);
    assert_eq!(marks(), [Extra::RemoveBackground]);
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!((item(&app), marks()), (before.clone(), vec![]));
    assert!(!app.borrow().editor.can_undo());
    key(&mut h, Modifiers::COMMAND, Key::Y);
    assert_eq!((item(&app), marks()), (after.clone(), vec![Extra::RemoveBackground]));
    // Saved and read again, also with the extra off.
    key(&mut h, Modifiers::COMMAND, Key::S);
    drop(h);
    let again = RefCell::new(folder.open(Extras::none()));
    assert_eq!(item(&again).look, after.look);
    assert!(mask(&again) == made, "the same mask");
}

#[test]
fn what_was_erased_stays_erased() {
    for invert in [false, true] {
        let folder = Folder::new();
        let app = folder.disc(folder.eraser(invert, |x, _| x >= 130));
        let mut h = harness(&app);
        remove_background(&mut h);
        assert_eq!(at(&mask(&app), PLACES), [255, 0, 0], "inverted: {invert}");
        key(&mut h, Modifiers::COMMAND, Key::Z);
        let source = item(&app).look.eraser.unwrap().source;
        assert!(source.ends_with("before.png"), "{source}");
    }
}

#[test]
fn an_embellishment_can_lose_its_background_too() {
    let folder = Folder::new();
    let kind = ItemKind::Embellishment { source: "AutoPlay\\Images\\disc.png".into() };
    let app = folder.app(kind, PictureLook::default());
    remove_background(&mut harness(&app));
    assert_eq!(at(&mask(&app), PLACES), [255, 255, 0]);
}

#[test]
fn it_says_so_when_there_is_nothing_to_change() {
    let folder = Folder::new();
    let flat = ItemKind::Photo { source: "AutoPlay\\Images\\flat.png".into() };
    says_and_changes_nothing(&folder.app(flat, PictureLook::default()), &folder, NO_SUBJECT);
    // The disc was rubbed out: nothing would be left to see.
    let rubbed = folder.eraser(false, |x, _| x < 60);
    says_and_changes_nothing(&folder.disc(rubbed), &folder, NOTHING_LEFT);
    let all = folder.eraser(false, |_, _| false);
    says_and_changes_nothing(&folder.disc(all), &folder, NOTHING_LEFT);
    // Faint traces of it are left.
    let faint = folder.eraser(false, |x, _| x < 60);
    let file = folder.pictures().join("before.png");
    let mut mask = image::open(&file).unwrap().into_luma8();
    mask.pixels_mut().for_each(|keep| keep[0] = keep[0].max(10));
    mask.save(&file).unwrap();
    says_and_changes_nothing(&folder.disc(faint), &folder, NOTHING_LEFT);
    // A second time.
    let app = folder.disc(PictureLook::default());
    remove_background(&mut harness(&app));
    says_and_changes_nothing(&app, &folder, REMOVED_ALREADY);
}

#[test]
fn the_eraser_window_brings_the_background_back() {
    let folder = Folder::new();
    let app = folder.disc(PictureLook::default());
    let id = item(&app).id;
    let mut h = harness(&app);
    remove_background(&mut h);
    assert!(effects::ERASER.run(&mut app.borrow_mut()));
    for button in ["Reset", "OK"] {
        let until = Instant::now() + Duration::from_secs(60);
        h.run();
        while h.query_by_label(WORKING).is_some() {
            assert!(Instant::now() < until, "never opened");
            std::thread::sleep(Duration::from_millis(2));
            h.run();
        }
        h.query_all_by_role_and_label(Role::Button, button).last().unwrap().click();
        h.run();
    }
    assert_eq!(item(&app).look.eraser, None);
    assert_eq!(app.borrow().editor.uses(id), []);
}

#[test]
fn cancel_changes_nothing() {
    let folder = Folder::new();
    let app = folder.disc(PictureLook::default());
    let before = item(&app);
    let mut h = harness(&app);
    assert!(effects::REMOVE_BACKGROUND.run(&mut app.borrow_mut()));
    // One frame, so that the work cannot be done and taken before the key.
    h.step();
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_label(WORKING).is_none());
    std::thread::sleep(Duration::from_millis(300));
    h.run();
    assert_eq!(item(&app), before);
    assert!(!app.borrow().editor.can_undo());
}

/// The names of what has this role.
fn names(h: &Harness<'_>, role: Role) -> Vec<String> {
    let all = h.query_all_by_role(role);
    all.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

#[test]
fn it_is_nowhere_while_the_extra_is_off() {
    let folder = Folder::new();
    drop(folder.disc(PictureLook::default()));
    for (extras, seen) in [(on(), true), (Extras::none(), false)] {
        let app = RefCell::new(folder.open(extras));
        // The person put it on a toolbar.
        app.borrow_mut().toolbars.place(0, 0, Tool::for_command(&effects::REMOVE_BACKGROUND));
        assert_eq!(effects::REMOVE_BACKGROUND.enabled(&app.borrow()), seen);
        let mut h = harness(&app);
        let has = |h: &Harness<'_>, role| names(h, role).iter().any(|name| name == NAME);
        assert_eq!(has(&h, Role::Button), seen, "on a toolbar");
        open_menu(&mut h, "Effects");
        assert_eq!(has(&h, Role::MenuItem), seen, "in the menu");
        key(&mut h, Modifiers::NONE, Key::Escape);
        assert!(toolbars::CUSTOMIZE.run(&mut app.borrow_mut()));
        h.run();
        h.get_by_role_and_label(Role::Tab, "Commands").click();
        h.run();
        h.get_by_role_and_label(Role::ListBoxOption, "Effects").click();
        h.run();
        assert_eq!(has(&h, Role::ListBoxOption), seen, "in the Customize window");
        open_menu(&mut h, "Effects");
        assert_eq!(has(&h, Role::MenuItem), seen, "in the menu that is being changed");
    }
}

/// Pictures to look at: `target/tmp/remove-background-shots`.
#[test]
fn it_is_marked_as_an_extra() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let Ok(made) = made else {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter on this machine");
        return;
    };
    let folder = Folder::new();
    let app = folder.disc(PictureLook::default());
    app.borrow_mut().toolbars.place(0, 0, Tool::for_command(&effects::REMOVE_BACKGROUND));
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("remove-background-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    open_menu(&mut h, "Effects");
    let marked = |h: &mut Harness<'_>, role, name: &str| {
        let place = h.query_all_by_role_and_label(role, NAME).last().unwrap().rect();
        let shot = h.render().unwrap();
        shot.save(dir.join(name)).unwrap();
        let (x, y) = (place.left() as u32 + 1, place.center().y as u32);
        assert_eq!(shot.get_pixel(x, y).0, ACCENT, "{name}");
    };
    marked(&mut h, Role::Button, "toolbar.png");
    marked(&mut h, Role::MenuItem, "menu.png");
    key(&mut h, Modifiers::NONE, Key::Escape);
    remove_background(&mut h);
    h.render().unwrap().save(dir.join("page.png")).unwrap();
    // A second time: it says why it changes nothing.
    remove_background(&mut h);
    h.render().unwrap().save(dir.join("told.png")).unwrap();
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(toolbars::CUSTOMIZE.run(&mut app.borrow_mut()));
    h.run();
    h.get_by_role_and_label(Role::Tab, "Commands").click();
    h.run();
    h.get_by_role_and_label(Role::ListBoxOption, "Effects").click();
    h.run();
    marked(&mut h, Role::ListBoxOption, "customize.png");
    h.get_by_role_and_label(Role::Button, "Close").click();
    h.run();
    openscrap::app::help::HELP.run(&mut app.borrow_mut());
    h.run();
    // The list is longer than the window.
    h.get_by_label("Effects menu").scroll_to_me();
    h.run();
    h.get_by_label("Effects menu").click();
    h.run();
    assert!(h.query_by_label("Erase the background of the selected image").is_some());
    h.render().unwrap().save(dir.join("help.png")).unwrap();
}
