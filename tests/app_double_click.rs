//! A double-click on a theme, a page to import, a picture in Select Photo and an empty photo frame,
//! when drawing is slow and when it is quick. The rule is in research/opening.md; the list of
//! scrapbooks is tested for it in tests/app_open.rs.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::{Key, Modifiers, PointerButton, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::recent::Recent;
use openscrap::app::{App, page};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size};

/// A second click that waited for a slow frame, and one that came too late, with quick frames.
const SLOW_FRAME: &[f64] = &[0.4];
fn too_late() -> Vec<f64> {
    (1..=30).map(|frame| f64::from(frame) / 60.0).collect()
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With the scrapbook Trip and the picture beach.png.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-double-click-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        let trip = folder.0.join("scrapbooks/Trip");
        fs::create_dir_all(&trip).unwrap();
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        fs::copy(blank, trip.join("Trip.sbm")).unwrap();
        fs::create_dir_all(folder.0.join("pictures")).unwrap();
        let beach = image::RgbImage::from_pixel(30, 20, image::Rgb([40, 60, 200]));
        beach.save(folder.0.join("pictures/beach.png")).unwrap();
        folder
    }

    /// The app on a page of 8 by 8 inches with two empty photo frames.
    fn app(&self) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        for x in [1.0, 5.0] {
            let empty = ItemKind::Photo { source: String::new() };
            page.add(empty, Placement::new(x, 1.0, 2.0, 2.0));
        }
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = Some(self.0.join("pictures"));
        app.pictures.documents = None;
        RefCell::new(app)
    }
}

impl Drop for Folder {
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

fn click(h: &mut Harness<'_>, pos: Pos2) {
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.input_mut().events.extend([egui::Event::PointerMoved(pos), button(true), button(false)]);
}

/// Click the first place in a frame of its own, then draw a frame at each of these times after it,
/// in seconds, with a click on the second place in the last one.
fn click_two(h: &mut Harness<'_>, places: [Pos2; 2], frames: &[f64]) {
    let first = h.ctx.input(|input| input.time) + 1.0;
    h.input_mut().time = Some(first);
    click(h, places[0]);
    h.step();
    for (at, after) in frames.iter().enumerate() {
        h.input_mut().time = Some(first + after);
        if at + 1 == frames.len() {
            click(h, places[1]);
        }
        h.step();
    }
    // The clock runs by itself again.
    h.input_mut().time = None;
    h.run();
}

fn click_twice(h: &mut Harness<'_>, name: &str, frames: &[f64]) {
    let at = h.get_by_role_and_label(Role::ListBoxOption, name).rect().center();
    click_two(h, [at, at], frames);
}

fn lists(h: &Harness<'_>, name: &str) -> bool {
    h.query_by_role_and_label(Role::ListBoxOption, name).is_some()
}

#[test]
fn a_theme_makes_a_scrapbook() {
    for (frames, double) in [(SLOW_FRAME.to_vec(), true), (too_late(), false)] {
        let folder = Folder::new();
        let app = folder.app();
        let mut h = harness(&app);
        h.key_press_modifiers(Modifiers::COMMAND, Key::N);
        h.run();
        let theme = "Blank Scrapbook";
        assert!(lists(&h, theme));
        click_twice(&mut h, theme, &frames);
        assert_eq!(!lists(&h, theme), double);
    }
}

#[test]
fn a_page_is_imported() {
    for (frames, double) in [(SLOW_FRAME.to_vec(), true), (too_late(), false)] {
        let folder = Folder::new();
        let app = folder.app();
        let mut h = harness(&app);
        assert!(page::IMPORT.run(&mut app.borrow_mut()));
        h.run();
        click_twice(&mut h, "Page 1", &frames);
        assert_eq!(app.borrow().editor.page_count(), if double { 2 } else { 1 });
    }
}

#[test]
fn a_picture_is_taken() {
    for (frames, double) in [(SLOW_FRAME.to_vec(), true), (too_late(), false)] {
        let folder = Folder::new();
        let app = folder.app();
        let mut h = harness(&app);
        h.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
        h.run();
        click_twice(&mut h, "beach.png", &frames);
        assert_eq!(!lists(&h, "beach.png"), double);
    }
}

#[test]
fn an_empty_photo_frame_asks_for_its_photo() {
    for (frames, double) in [(SLOW_FRAME.to_vec(), true), (too_late(), false)] {
        let folder = Folder::new();
        let app = folder.app();
        let mut h = harness(&app);
        let at = app.borrow().editor.to_screen((2.0, 2.0));
        click_two(&mut h, [at, at], &frames);
        assert_eq!(lists(&h, "beach.png"), double);
    }
}

#[test]
fn a_click_on_each_of_two_frames_is_no_double_click() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    let places =
        [app.borrow().editor.to_screen((2.0, 2.0)), app.borrow().editor.to_screen((6.0, 2.0))];
    click_two(&mut h, places, SLOW_FRAME);
    assert!(!lists(&h, "beach.png"));
    let second = app.borrow().editor.page.ids()[1];
    assert_eq!(app.borrow().editor.selection(), [second]);
}
