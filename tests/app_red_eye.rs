//! Effects > Red Eye Removal, driven in the app's window: the box is dragged over a made red pupil,
//! and only what is in it changes. The rules are in research/effects.md, section 9.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Pos2, Role, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use image::{Rgba, RgbaImage};
use openscrap::app::{App, effects};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Item, ItemKind, Page, Placement, Size};

const WORKING: &str = "Processing image...";
const SKIN: Rgba<u8> = Rgba([224, 172, 140, 255]);
const RED: Rgba<u8> = Rgba([210, 40, 50, 255]);
/// The middles of two red pupils, 6 pixels in radius.
const EYES: [(i32, i32); 2] = [(50, 40), (150, 40)];
/// The box at first: a fifth of the photo's height, in its middle.
const SIDE: i32 = 24;
const MIDDLE: (f32, f32) = (100.0, 60.0);
/// How far beyond the picture the box can still be taken hold of, in points.
const REACH: f32 = 9.0;

/// A scrapbook's folder with a photo of a face, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-app-red-eye-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(folder.pictures()).unwrap();
        face().save(folder.pictures().join("face.png")).unwrap();
        folder
    }

    fn pictures(&self) -> PathBuf {
        self.0.join("Resources/AutoPlay/Images")
    }

    /// The app on a saved scrapbook with the photo, which is selected.
    fn app(&self) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        let photo = ItemKind::Photo { source: "AutoPlay\\Images\\face.png".into() };
        page.add(photo, Placement::new(1.0, 1.0, 5.0, 3.0));
        let bytes = Editor::new(page, Extras::none()).as_project().save_in(&self.0).unwrap();
        fs::write(self.0.join("Mine.sbm"), bytes.to_bytes()).unwrap();
        let mut app = App::new(self.open());
        let id = app.editor.page.ids()[0];
        app.editor.select(vec![id]);
        RefCell::new(app)
    }

    fn open(&self) -> Editor {
        Editor::open(&self.0.join("Mine.sbm"), Extras::none()).unwrap()
    }

    fn made(&self) -> RgbaImage {
        image::open(self.pictures().join("face_1.png")).unwrap().into_rgba8()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn in_pupil(x: i32, y: i32, eye: (i32, i32)) -> bool {
    (x - eye.0).pow(2) + (y - eye.1).pow(2) <= 36
}

/// Skin, with two red pupils in white eyes.
fn face() -> RgbaImage {
    RgbaImage::from_fn(200, 120, |x, y| {
        let (x, y) = (x as i32, y as i32);
        if EYES.iter().any(|eye| in_pupil(x, y, *eye)) {
            RED
        } else if EYES.iter().any(|eye| (x - eye.0).abs() < 16 && (y - eye.1).abs() < 9) {
            Rgba([250, 248, 248, 255])
        } else {
            SKIN
        }
    })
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

fn open(h: &mut Harness<'_>, app: &RefCell<App>) {
    assert!(effects::RED_EYE.run(&mut app.borrow_mut()), "the menu item is lit");
    h.run();
    wait(h);
}

fn wait(h: &mut Harness<'_>) {
    let until = Instant::now() + Duration::from_secs(60);
    while h.query_by_label(WORKING).is_some() {
        assert!(Instant::now() < until, "never done");
        std::thread::sleep(Duration::from_millis(2));
        h.run();
    }
}

/// The button that is on top: the toolbar has an Undo too.
fn top<'a>(h: &'a Harness<'_>, button: &'a str) -> egui_kittest::Node<'a> {
    let named = h.query_all_by_role_and_label(Role::Button, button).last();
    named.unwrap_or_else(|| panic!("no button {button}"))
}

fn press(h: &mut Harness<'_>, button: &str) {
    top(h, button).click();
    h.run();
    wait(h);
}

fn can_press(h: &Harness<'_>, button: &str) -> bool {
    !top(h, button).accesskit_node().is_disabled()
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::Button, "Apply").is_some()
}

fn value(h: &Harness<'_>, name: &str) -> f64 {
    let field = h.get_by_role_and_label(Role::SpinButton, name);
    field.accesskit_node().numeric_value().unwrap()
}

fn number(h: &mut Harness<'_>, name: &str, value: &str) {
    h.get_by_role_and_label(Role::SpinButton, name).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run();
    h.event(egui::Event::Text(value.to_string()));
    h.run();
    h.key_press(Key::Tab);
    h.run();
}

/// Where a pixel of the photo, as it is shown, is on the screen.
fn spot(h: &Harness<'_>, (x, y): (f32, f32)) -> Pos2 {
    let at = h.get_by_label("Selection").rect().shrink(REACH);
    at.min + vec2(x / 200.0, y / 120.0) * at.size()
}

fn drag(h: &mut Harness<'_>, from: (f32, f32), to: (f32, f32)) {
    let (from, to): (Pos2, Pos2) = (spot(h, from), spot(h, to));
    h.drag_at(from);
    h.run();
    h.hover_at(pos2((from.x + to.x) / 2.0, to.y));
    h.run();
    h.hover_at(to);
    h.run();
    h.drop_at(to);
    h.run();
}

fn item(app: &RefCell<App>) -> Item {
    app.borrow().editor.page.items().last().unwrap().clone()
}

fn is_red(p: &Rgba<u8>) -> bool {
    p[0] > p[1].saturating_add(40)
}

/// Only the pupil at `eye` changed, in the box of this many pixels round it.
fn only_this_one_is_fixed(made: &RgbaImage, eye: (i32, i32), side: i32) {
    let before = face();
    for (x, y, now) in made.enumerate_pixels() {
        let (x, y) = (x as i32, y as i32);
        let was = before.get_pixel(x as u32, y as u32).0;
        // A drag can be a pixel off.
        let inside = (x - eye.0).abs() <= side / 2 + 1 && (y - eye.1).abs() <= side / 2 + 1;
        if inside && in_pupil(x, y, eye) {
            assert_eq!(now.0, [45, 45, 45, 255], "the pupil at {x}, {y}");
        } else {
            assert_eq!(now.0, was, "what is not red, or outside, at {x}, {y}");
        }
    }
}

/// The message is there. Close it: the window under it has an OK too.
fn no_red_is_told(h: &mut Harness<'_>) {
    assert!(h.query_by_label_contains("No red was found").is_some());
    h.key_press(Key::Enter);
    h.run();
    assert!(h.query_by_label_contains("No red was found").is_none());
}

#[test]
fn a_red_pupil_is_fixed_and_all_outside_the_box_stays() {
    let folder = Folder::new();
    let app = folder.app();
    let before = item(&app);
    let mut h = harness(&app);
    open(&mut h, &app);
    assert_eq!((value(&h, "Saturation threshold:"), value(&h, "Color range:")), (50.0, 15.0));
    assert!(!can_press(&h, "Undo"));
    let (x, y) = EYES[0];
    drag(&mut h, MIDDLE, (x as f32, y as f32));
    press(&mut h, "Apply");
    assert_eq!(item(&app), before, "the page waits for OK");
    assert!(!folder.pictures().join("face_1.png").exists());
    press(&mut h, "OK");
    assert!(!is_open(&h));
    only_this_one_is_fixed(&folder.made(), EYES[0], SIDE);
    // Saved, and read again.
    let made = ItemKind::Photo { source: "AutoPlay\\Images\\face_1.png".into() };
    assert_eq!(item(&app).kind, made);
    h.key_press_modifiers(Modifiers::COMMAND, Key::S);
    h.run();
    assert_eq!(folder.open().page.items().last().unwrap().kind, made);
    // One step to undo.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run();
    assert_eq!(item(&app), before);
}

#[test]
fn a_press_beside_the_box_brings_it_there_and_a_corner_stretches_it() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    open(&mut h, &app);
    // The right eye, with a click.
    let (x, y) = (EYES[1].0 as f32, EYES[1].1 as f32);
    let at = spot(&h, (x, y));
    h.drag_at(at);
    h.run();
    h.drop_at(at);
    h.run();
    // Its top-left corner goes to the middle of the pupil: only that quarter is in the box.
    let half = SIDE as f32 / 2.0;
    drag(&mut h, (x - half, y - half), (x, y));
    press(&mut h, "Apply");
    press(&mut h, "OK");
    let made = folder.made();
    let red =
        |dx: i32, dy: i32| is_red(made.get_pixel((EYES[1].0 + dx) as u32, (EYES[1].1 + dy) as u32));
    assert!(!red(2, 2), "in the box");
    assert!(red(-2, -2) && red(2, -2) && red(-2, 2), "outside it");
    assert!(is_red(made.get_pixel(EYES[0].0 as u32, EYES[0].1 as u32)), "the other eye");
}

#[test]
fn a_very_small_box_can_still_be_moved() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    open(&mut h, &app);
    // Down to 5 pixels a side, about 10 points.
    let half = SIDE as f32 / 2.0;
    let end = (MIDDLE.0 + half, MIDDLE.1 + half);
    drag(&mut h, (MIDDLE.0 - half, MIDDLE.1 - half), (end.0 - 5.0, end.1 - 5.0));
    let (x, y) = EYES[0];
    drag(&mut h, (end.0 - 2.5, end.1 - 2.5), (x as f32 + 0.5, y as f32 + 0.5));
    press(&mut h, "Apply");
    press(&mut h, "OK");
    let made = folder.made();
    let red = made.pixels().zip(face().pixels()).filter(|(now, was)| now != was).count();
    assert_eq!(red, 25, "the box moved with its size");
    assert!(!is_red(made.get_pixel(x as u32, y as u32)));
}

#[test]
fn a_mirrored_photo_is_fixed_where_it_is_shown() {
    let folder = Folder::new();
    let app = folder.app();
    app.borrow_mut().editor.flip_horizontal();
    app.borrow_mut().editor.flip_vertical();
    let mut h = harness(&app);
    open(&mut h, &app);
    // The left eye is shown at the right, and at the bottom.
    let (x, y) = EYES[0];
    drag(&mut h, MIDDLE, (200.0 - x as f32, 120.0 - y as f32));
    press(&mut h, "Apply");
    press(&mut h, "OK");
    only_this_one_is_fixed(&folder.made(), EYES[0], SIDE);
}

#[test]
fn the_settings_say_what_is_red_and_undo_takes_back_an_apply() {
    let folder = Folder::new();
    let app = folder.app();
    let before = item(&app);
    let mut h = harness(&app);
    open(&mut h, &app);
    // No red in the box: that is told, and there is nothing to undo.
    press(&mut h, "Apply");
    no_red_is_told(&mut h);
    assert!(is_open(&h) && !can_press(&h, "Undo"));
    drag(&mut h, MIDDLE, (EYES[0].0 as f32, EYES[0].1 as f32));
    // The pupil is 81 percent strong.
    number(&mut h, "Saturation threshold:", "95");
    press(&mut h, "Apply");
    no_red_is_told(&mut h);
    number(&mut h, "Color range:", "5");
    assert_eq!((value(&h, "Saturation threshold:"), value(&h, "Color range:")), (95.0, 5.0));
    press(&mut h, "Default");
    assert_eq!((value(&h, "Saturation threshold:"), value(&h, "Color range:")), (50.0, 15.0));
    press(&mut h, "Apply");
    assert!(can_press(&h, "Undo"));
    press(&mut h, "Undo");
    assert!(!can_press(&h, "Undo"));
    // With nothing applied OK changes nothing, and so does Cancel.
    press(&mut h, "OK");
    open(&mut h, &app);
    drag(&mut h, MIDDLE, (EYES[0].0 as f32, EYES[0].1 as f32));
    press(&mut h, "Apply");
    h.key_press(Key::Escape);
    h.run();
    assert!(!is_open(&h));
    assert_eq!(item(&app), before);
    assert!(!app.borrow().editor.can_undo());
    assert!(!folder.pictures().join("face_1.png").exists());
}

#[test]
fn help_opens_the_topic_of_the_window() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    open(&mut h, &app);
    // The title bar is painted, not a label.
    assert!(h.query_by_label("Red Eye Removal").is_none());
    press(&mut h, "Help");
    assert!(h.query_all_by_label("Red Eye Removal").count() > 0);
}

/// Pictures to look at: `target/tmp/red-eye-shots`.
#[test]
fn the_window_is_drawn() {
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
    let app = folder.app();
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("red-eye-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    open(&mut h, &app);
    drag(&mut h, MIDDLE, (EYES[0].0 as f32, EYES[0].1 as f32));
    h.render().unwrap().save(dir.join("before.png")).unwrap();
    press(&mut h, "Apply");
    h.render().unwrap().save(dir.join("applied.png")).unwrap();
}
