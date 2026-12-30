//! A double-click on a theme, a page to import, a picture in Select Photo and an empty photo frame,
//! when drawing is slow and when it is quick. The rule is in research/opening.md; the list of
//! scrapbooks is tested for it in tests/app_open.rs. And how soon the window of what was double-clicked
//! on the page is there.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, PointerButton, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::recent::Recent;
use openscrap::app::{App, object, page};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, Size, TextItem};
use took::Took;

mod took;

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
        self.app_on(page)
    }

    fn app_on(&self, page: Page) -> RefCell<App> {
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

/// Other programs can hold one frame up, not the quickest of a few.
const TRIES: usize = if cfg!(debug_assertions) { 2 } else { 5 };

/// Double-click here on the page. How long the frame of the second click took, or the one after it,
/// which shows the window: the longer of the two.
fn double_click(h: &mut Harness<'_>, at: Pos2) -> Took {
    click(h, at);
    h.step();
    click(h, at);
    let frames = [(); 2].map(|()| Took::time_of(|| h.step()));
    assert!(h.query_by_role_and_label(Role::Button, "Cancel").is_some(), "no window yet");
    frames[0].longer(frames[1])
}

/// A graphics card to draw with; `None` on a machine without one.
fn graphics() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    if made.is_err() {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter on this machine");
    }
    made.ok()
}

/// How long shrinking a large photo for its preview takes: the slow work no window may wait for. The
/// longest of a few: on a busy machine one of them may be let through as if it were not busy.
fn shrinking() -> Took {
    // As large as the page keeps one of 6000 by 4000 pixels.
    let kept = image::RgbaImage::new(4096, 2731);
    let shrink = || drop(std::hint::black_box(image::imageops::thumbnail(&kept, 900, 600)));
    (0..3).map(|_| Took::time_of(shrink)).fold(Took::default(), Took::longer)
}

/// The quickest of these took less than half of the slow work.
fn is_quick(what: &str, took: &[Took], slow: Took) {
    let quickest = took.iter().copied().reduce(Took::shorter).unwrap();
    println!("{what}: {quickest:?} at best of {took:?}; shrinking a photo takes {slow:?}");
    assert!(!quickest.reaches(slow, 2), "{what} took {quickest:?}, shrinking a photo {slow:?}");
}

/// The window of a photo of 6000 by 4000 pixels is there at once, the first time and the second, and
/// its preview a moment later.
#[test]
fn a_large_photo_opens_at_once() {
    let folder = Folder::new();
    let file = folder.0.join("large.jpg");
    image::RgbImage::from_pixel(6000, 4000, image::Rgb([200, 30, 30])).save(&file).unwrap();
    let slow = shrinking();
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for _ in 0..TRIES {
        let Some(made) = graphics() else { return };
        // Read anew each time, so that nothing is kept of it.
        let mut page = Page::new(Size::new(8.0, 8.0));
        let photo = ItemKind::Photo { source: file.to_str().unwrap().to_string() };
        page.add(photo, Placement::new(1.0, 1.0, 6.0, 4.0));
        let app = folder.app_on(page);
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        let mut h = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_max_steps(200)
            .with_step_dt(1.0 / 60.0)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
            .build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        // Wait for the window's first drawing, as a real window is drawn before a double-click.
        // On Windows without a graphics card it takes 2.5 to 3.1 s in the software renderer (R24).
        h.render().unwrap();
        // The middle of the preview: red once the photo is in it.
        let shows_photo = |h: &mut Harness<'_>| {
            let top = h.get_by_label("Preview").rect().bottom();
            let below = h.get_by_role_and_label(Role::Button, "Crop").rect().top();
            let [r, g, b, _] = h.render().unwrap().get_pixel(500, ((top + below) / 2.0) as u32).0;
            assert!(g.abs_diff(b) < 8, "neither the photo nor the checkers: {r} {g} {b}");
            r.abs_diff(g) > 100
        };
        let at = app.borrow().editor.to_screen((4.0, 3.0));
        // The page shows the photo a moment later.
        while app.borrow().editor.page_loads() {
            std::thread::sleep(Duration::from_millis(2));
            h.step();
        }
        // The preview is drawn beside the window.
        let wait_for_photo = |h: &mut Harness<'_>| {
            let until = Instant::now() + Duration::from_secs(60);
            while !shows_photo(h) {
                assert!(Instant::now() < until, "the preview never shows the photo");
                std::thread::sleep(Duration::from_millis(2));
                h.step();
            }
        };
        first.push(double_click(&mut h, at));
        wait_for_photo(&mut h);
        h.get_by_role_and_label(Role::Button, "Cancel").click();
        h.run();
        // That the small copy is kept is tested in src/app/picture_properties/preview/beside.rs.
        second.push(double_click(&mut h, at));
        wait_for_photo(&mut h);
    }
    is_quick("the first time", &first, slow);
    is_quick("the second time", &second, slow);
}

/// The window of this app, whose page has just begun to read its photo: only now can the page be drawn
/// with it. `None` without a graphics card.
fn still_reading(app: &RefCell<App>) -> Option<Harness<'_>> {
    let made = graphics()?;
    let mut h = harness(app);
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    h.step();
    assert!(app.borrow().editor.page_loads());
    Some(h)
}

/// A page with one photo, of this file.
fn page_with(file: &Path) -> Page {
    let mut page = Page::new(Size::new(8.0, 8.0));
    let photo = ItemKind::Photo { source: file.to_str().unwrap().to_string() };
    page.add(photo, Placement::new(1.0, 1.0, 6.0, 4.0));
    page
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::Button, "Cancel").is_some()
}

fn can_crop(h: &Harness<'_>) -> bool {
    !h.get_by_role_and_label(Role::Button, "Crop").accesskit_node().is_disabled()
}

/// Frames until the page has all its pictures.
fn wait_for_page(h: &mut Harness<'_>, app: &RefCell<App>) {
    let until = Instant::now() + Duration::from_secs(60);
    while app.borrow().editor.page_loads() {
        assert!(Instant::now() < until, "the photo never came");
        std::thread::sleep(Duration::from_millis(2));
        h.step();
    }
    h.step();
}

const LOADING: &str = "Loading the picture...";

/// A double-click on a photo that is still being read opens its Properties at once. They say so, and
/// get the photo once it is there.
#[test]
fn a_photo_that_is_not_read_yet_opens_at_once() {
    let folder = Folder::new();
    let file = folder.0.join("unread.jpg");
    image::RgbImage::from_pixel(6000, 4000, image::Rgb([200, 30, 30])).save(&file).unwrap();
    let app = folder.app_on(page_with(&file));
    let Some(mut h) = still_reading(&app) else { return };
    let at = app.borrow().editor.to_screen((4.0, 3.0));
    double_click(&mut h, at);
    assert!(app.borrow().editor.page_loads(), "the window waited for the photo");
    assert!(h.query_by_label(LOADING).is_some(), "it does not say that the photo is loading");
    assert!(!can_crop(&h), "there is nothing to crop yet");
    wait_for_page(&mut h, &app);
    assert!(is_open(&h));
    assert!(h.query_by_label(LOADING).is_none(), "it still says that the photo is loading");
    assert!(can_crop(&h), "the photo cannot be cropped");
}

#[test]
fn properties_of_a_photo_that_is_not_read_yet_can_be_cancelled() {
    let folder = Folder::new();
    let file = folder.0.join("unread.jpg");
    image::RgbImage::from_pixel(6000, 4000, image::Rgb([200, 30, 30])).save(&file).unwrap();
    let app = folder.app_on(page_with(&file));
    let Some(mut h) = still_reading(&app) else { return };
    let at = app.borrow().editor.to_screen((4.0, 3.0));
    double_click(&mut h, at);
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.step();
    h.step();
    assert!(!is_open(&h), "Cancel does nothing");
    assert!(app.borrow().editor.page_loads(), "Cancel waited for the photo");
    wait_for_page(&mut h, &app);
    assert!(!is_open(&h), "it opened again");
    assert!(!app.borrow().editor.can_undo());
}

/// One that is broken and one that is gone, while the page still looks for them and when it is known.
#[test]
fn a_picture_that_cannot_be_read_says_so() {
    let folder = Folder::new();
    let broken = folder.0.join("broken.jpg");
    fs::write(&broken, "no picture").unwrap();
    for (file, says) in [
        (broken, "The picture cannot be read."),
        (folder.0.join("gone.jpg"), "The object's picture is not found."),
    ] {
        for known in [false, true] {
            let Some(made) = graphics() else { return };
            let app = folder.app_on(page_with(&file));
            let mut h = harness(&app);
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            h.step();
            if known {
                wait_for_page(&mut h, &app);
            }
            let at = app.borrow().editor.to_screen((4.0, 3.0));
            double_click(&mut h, at);
            wait_for_page(&mut h, &app);
            assert!(h.query_by_label(says).is_some(), "it does not say: {says}");
            assert!(h.query_by_label(LOADING).is_none());
            assert!(!can_crop(&h));
        }
    }
}

/// The preview of a picture the page shows has it from the window's first frame on, before its own is
/// drawn: also turned, under another object, partly out of view, and a paper scrap.
#[test]
fn the_preview_of_a_picture_the_page_shows_is_never_empty() {
    let folder = Folder::new();
    let file = folder.0.join("shown.png");
    // Left half red, right half blue.
    let halves = |x: u32, _: u32| image::Rgb(if x < 3000 { [200, 30, 30] } else { [40, 60, 200] });
    image::RgbImage::from_fn(6000, 4000, halves).save(&file).unwrap();
    let source = file.to_str().unwrap().to_string();
    let photo = ItemKind::Photo { source: source.clone() };
    let scrap = ItemKind::Paper { paper: Paper::Image(source) };
    let place = Placement::new(1.0, 1.0, 6.0, 4.0);
    // As wide as the picture is at the page's 200 pixels per inch.
    let whole = Placement::new(-11.0, -6.0, 30.0, 20.0);
    for (what, kind, place, covered) in [
        ("a photo", &photo, place, false),
        ("a turned photo", &photo, place.rotated(200.0), false),
        ("a photo under another object", &photo, place, true),
        ("a photo partly out of view", &photo, whole, false),
        ("a paper scrap", &scrap, whole, false),
    ] {
        let Some(made) = graphics() else { return };
        let mut page = Page::new(Size::new(8.0, 8.0));
        let id = page.add(kind.clone(), place);
        if covered {
            let green = Rgba { r: 30, g: 160, b: 60, a: 255 };
            page.add(ItemKind::Paper { paper: Paper::Solid(green) }, place);
        }
        let app = folder.app_on(page);
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        let mut h = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_max_steps(200)
            .with_step_dt(1.0 / 60.0)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
            .build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        h.render().unwrap();
        wait_for_page(&mut h, &app);
        app.borrow_mut().editor.select(vec![id]);
        h.step();
        assert!(object::PROPERTIES.run(&mut app.borrow_mut()));
        // The window is there in the frame after this one.
        h.step();
        // The first frames, and those in which its own takes the place.
        for frame in 0..40 {
            h.step();
            let top = h.get_by_label("Preview").rect().bottom();
            let below = h.get_by_role_and_label(Role::Button, "Change Picture...").rect().top();
            let shot = h.render().unwrap();
            let middle = ((top + below) / 2.0) as u32;
            let [left, right] = [440, 560].map(|x| shot.get_pixel(x, middle).0);
            assert!(left[0] > 150 && left[1] < 80, "{what}, frame {frame}: {left:?} is not red");
            assert!(right[2] > 150 && right[0] < 80, "{what}, frame {frame}: {right:?}, not blue");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// The same for one that is cut by a shape and by the eraser, partly out of view: what is cut away is not
/// seen before the preview's own drawing, either.
#[test]
fn the_first_preview_is_cut_as_on_the_page() {
    let folder = Folder::new();
    let save = |name: &str, picture: image::RgbImage| {
        let file = folder.0.join(name);
        picture.save(&file).unwrap();
        file.to_str().unwrap().to_string()
    };
    let source =
        save("red.png", image::RgbImage::from_pixel(6000, 4000, image::Rgb([200, 30, 30])));
    let kept = |keep: bool| image::Rgb([if keep { 255 } else { 0 }; 3]);
    // The shape keeps the left two thirds of the frame, and the eraser the right two thirds of the
    // picture, which is mirrored: the left two thirds, too, but for the top half.
    let shape = save("shape.png", image::RgbImage::from_fn(90, 60, |x, _| kept(x < 60)));
    let eraser =
        save("eraser.png", image::RgbImage::from_fn(90, 60, |x, y| kept(x > 30 && y > 30)));
    let photo = ItemKind::Photo { source: source.clone() };
    let scrap = ItemKind::Paper { paper: Paper::Image(source) };
    for (what, kind) in [("a photo", photo), ("a paper scrap", scrap)] {
        let Some(made) = graphics() else { return };
        let mut page = Page::new(Size::new(8.0, 8.0));
        let id = page.add(kind, Placement::new(-11.0, -6.0, 30.0, 20.0));
        let mask = |source: &String| Some(Mask { source: source.clone(), invert: false });
        let look = PictureLook {
            shape: mask(&shape),
            eraser: mask(&eraser),
            flip_x: true,
            ..PictureLook::default()
        };
        page.set_look(id, look).unwrap();
        let app = folder.app_on(page);
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        let mut h = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_max_steps(200)
            .with_step_dt(1.0 / 60.0)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
            .build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        h.render().unwrap();
        wait_for_page(&mut h, &app);
        app.borrow_mut().editor.select(vec![id]);
        h.step();
        assert!(object::PROPERTIES.run(&mut app.borrow_mut()));
        h.step();
        for frame in 0..40 {
            h.step();
            let top = h.get_by_label("Preview").rect().bottom();
            let below = h.get_by_role_and_label(Role::Button, "Change Picture...").rect().top();
            let shot = h.render().unwrap();
            let middle = (top + below) / 2.0;
            let red = [(440, 50.0), (440, -50.0), (610, 50.0)].map(|(x, down)| {
                let [r, g, ..] = shot.get_pixel(x, (middle + down) as u32).0;
                r > 150 && g < 80
            });
            assert_eq!(red, [true, false, false], "{what}, frame {frame}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn a_text_and_an_empty_photo_frame_open_at_once() {
    let folder = Folder::new();
    let made = graphics();
    let slow = shrinking();
    let empty = ItemKind::Photo { source: String::new() };
    for (what, kind) in [("a text", ItemKind::Text(TextItem::caption("Summer"))), ("empty", empty)]
    {
        let took: Vec<Took> = (0..TRIES)
            .map(|_| {
                let mut page = Page::new(Size::new(8.0, 8.0));
                page.add(kind.clone(), Placement::new(1.0, 1.0, 6.0, 4.0));
                let app = folder.app_on(page);
                if let Some(made) = &made {
                    app.borrow_mut().editor.attach_gpu(made).unwrap();
                }
                let mut h = harness(&app);
                // The page's first drawing is not what is timed.
                if let Some(made) = &made {
                    made.device.poll(egui_wgpu::wgpu::PollType::wait_indefinitely()).unwrap();
                }
                let at = app.borrow().editor.to_screen((4.0, 3.0));
                double_click(&mut h, at)
            })
            .collect();
        is_quick(what, &took, slow);
    }
}
