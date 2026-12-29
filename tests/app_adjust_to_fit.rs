//! Adjust to Fit: which part of a photo an empty photo frame gets, driven in the app's window from
//! the double-click to the saved scrapbook. The rules are in research/adding-pictures.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, PointerButton, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::recent::Recent;
use openscrap::app::{App, object, save};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Crop, Item, ItemKind, Page, PictureLook, Placement, Size};
use openscrap::project::{Document, ObjectBody};

const RED: [u8; 3] = [200, 30, 30];
const BLUE: [u8; 3] = [40, 60, 200];
/// Where the square frame is, in inches.
const PLACE: Placement = Placement::new(1.0, 1.0, 3.0, 3.0);
/// The middle of the photo, in the frame's shape.
const MIDDLE: Crop = Crop { x: 0.25, y: 0.0, width: 0.5, height: 1.0 };

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With beach.png, 400 by 200: its left half red, its right half blue.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-adjust-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(path.join("pictures")).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        let halves = |x: u32, _: u32| image::Rgb(if x < 200 { RED } else { BLUE });
        image::RgbImage::from_fn(400, 200, halves).save(folder.beach()).unwrap();
        folder
    }

    fn beach(&self) -> PathBuf {
        self.0.join("pictures/beach.png")
    }

    fn file(&self) -> PathBuf {
        self.0.join("scrapbooks/Mine/Mine.sbm")
    }

    /// The app on a page with an empty photo frame, saved as `Mine`.
    fn app(&self) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        page.add(ItemKind::Photo { source: String::new() }, PLACE);
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = Some(self.0.join("pictures"));
        app.pictures.documents = None;
        let app = RefCell::new(app);
        let mut h = harness(&app);
        save::save_as(&mut app.borrow_mut());
        h.run();
        h.get_by_role(Role::TextInput).focus();
        h.run();
        key(&mut h, Modifiers::COMMAND, Key::A);
        h.get_by_role(Role::TextInput).type_text("Mine");
        h.run();
        press(&mut h, "OK");
        drop(h);
        assert!(self.file().is_file());
        app
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn builder() -> egui_kittest::HarnessBuilder<()> {
    Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200).with_step_dt(1.0 / 60.0)
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

/// Press the button that is on top: a box is drawn after the window it is over.
fn press(h: &mut Harness<'_>, button: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, button).last();
    named.unwrap_or_else(|| panic!("no button {button}")).click();
    h.run();
}

fn button(h: &mut Harness<'_>, pos: Pos2, pressed: bool) {
    let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
    h.event(egui::Event::PointerMoved(pos));
    h.event(egui::Event::PointerButton { pos, button, pressed, modifiers });
    h.step();
}

fn drag(h: &mut Harness<'_>, from: Pos2, to: Pos2) {
    button(h, from, true);
    h.event(egui::Event::PointerMoved(to));
    h.step();
    button(h, to, false);
    h.run();
}

/// Double-click the frame and pick the beach.
fn pick_beach(h: &mut Harness<'_>, app: &RefCell<App>) {
    let at = app.borrow().editor.to_screen((2.0, 2.0));
    for pressed in [true, false, true, false] {
        button(h, at, pressed);
    }
    h.run();
    h.get_by_role_and_label(Role::ListBoxOption, "beach.png").click();
    h.run();
    press(h, "OK");
    assert!(is_open(h));
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_label_contains("Please select the area that you'd like to use.").is_some()
}

/// Where the whole beach is in the window: as wide as its room, 16 in from the edge.
fn beach(h: &Harness<'_>) -> Rect {
    let area = h.get_by_role_and_label(Role::Image, "The area to use").rect();
    let width = area.width() - 32.0;
    Rect::from_center_size(area.center(), vec2(width, width / 2.0))
}

fn item(app: &RefCell<App>) -> Item {
    app.borrow().editor.page.items()[0].clone()
}

fn near(a: Crop, b: Crop) {
    let pairs = [(a.x, b.x), (a.y, b.y), (a.width, b.width), (a.height, b.height)];
    assert!(pairs.iter().all(|(a, b)| (a - b).abs() < 0.005), "{a:?} is not {b:?}");
}

#[test]
fn the_part_that_is_picked_is_saved() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    let empty = app.borrow().editor.page.clone();
    pick_beach(&mut h, &app);
    assert_eq!(app.borrow().editor.page, empty, "nothing before OK");

    // The box to the right, as far as the photo goes, and then its left top corner in by half.
    let photo = beach(&h);
    drag(&mut h, photo.center(), photo.center() + vec2(photo.width(), 0.0));
    let corner = photo.center_top();
    drag(&mut h, corner, corner + vec2(photo.width() / 4.0, photo.height() / 2.0));
    press(&mut h, "OK");
    assert!(!is_open(&h));
    let filled = item(&app);
    assert_eq!(filled.kind, ItemKind::Photo { source: "AutoPlay\\Images\\beach.png".into() });
    assert_eq!(filled.placement, PLACE, "the frame stays");
    let crop = filled.look.crop;
    near(crop, Crop { x: 0.75, y: 0.5, width: 0.25, height: 0.5 });
    assert!((crop.width * 2.0 - crop.height).abs() < 1e-9, "still square");

    key(&mut h, Modifiers::COMMAND, Key::S);
    let again = Editor::open(&folder.file(), Extras::none()).unwrap();
    let back = again.page.items()[0].look.crop;
    for (a, b) in [(back.x, crop.x), (back.y, crop.y), (back.width, crop.width)] {
        assert!((a - b).abs() < 1e-9, "{back:?} is not {crop:?}");
    }
    // As the original writes it: the crop's scale, and how far in it is in the photo's pixels.
    let document = Document::read(&folder.file()).unwrap();
    let ObjectBody::Picture(saved) = &document.pages[0].objects[0].body else { panic!() };
    let of = &saved.image.transforms;
    assert_eq!((of.source_width, of.source_height), (Some(400.0), Some(200.0)));
    let kept = of.crop_matrix;
    for (saved, wanted) in [(kept.sx, 0.25), (kept.sy, 0.5), (kept.tx, 300.0), (kept.ty, 100.0)] {
        assert!((saved - wanted).abs() < wanted * 0.02, "{kept:?}");
    }

    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(app.borrow().editor.page, empty, "one step to undo");
}

#[test]
fn the_middle_is_picked_at_first_and_cancel_leaves_the_frame_empty() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    let empty = app.borrow().editor.page.clone();
    pick_beach(&mut h, &app);
    press(&mut h, "Cancel");
    assert!(!is_open(&h));
    pick_beach(&mut h, &app);
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!is_open(&h));
    assert_eq!(app.borrow().editor.page, empty);
    assert!(!folder.0.join("scrapbooks/Mine/Resources/AutoPlay/Images/beach.png").exists());

    pick_beach(&mut h, &app);
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(!is_open(&h), "Enter is OK");
    assert_eq!(item(&app).look.crop, MIDDLE);
}

#[test]
fn a_photo_that_is_gone_is_told_and_the_window_stays() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    pick_beach(&mut h, &app);
    let away = folder.0.join("away.png");
    fs::rename(folder.beach(), &away).unwrap();
    press(&mut h, "OK");
    assert!(h.query_by_label_contains("The picture could not be added.").is_some());
    press(&mut h, "OK");
    assert!(is_open(&h));
    assert_eq!(item(&app).kind, ItemKind::Photo { source: String::new() });
    fs::rename(&away, folder.beach()).unwrap();
    press(&mut h, "OK");
    assert_eq!(item(&app).look.crop, MIDDLE);
}

/// Pictures to look at: `target/tmp/adjust-to-fit-shots`.
#[test]
fn the_window_and_the_filled_frame_are_drawn() {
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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("adjust-to-fit-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = builder()
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        picture
    };
    let near = |picture: &image::RgbaImage, at: Pos2, colour: [u8; 3]| {
        let p = picture.get_pixel(at.x as u32, at.y as u32).0;
        assert!((0..3).all(|i| p[i].abs_diff(colour[i]) < 8), "{at:?} is {p:?}, not {colour:?}");
    };
    pick_beach(&mut h, &app);
    let photo = beach(&h);
    let window = shot(&mut h, "window");
    near(&window, photo.center() - vec2(20.0, 0.0), RED);
    near(&window, photo.center() + vec2(20.0, 0.0), BLUE);
    let outside = window.get_pixel(photo.left() as u32 + 20, photo.center().y as u32).0;
    assert!(outside[0] < 150, "darker outside the box: {outside:?}");
    drag(&mut h, photo.center(), photo.center() + vec2(photo.width(), 0.0));
    shot(&mut h, "moved");
    press(&mut h, "OK");
    let page = shot(&mut h, "page");
    for x in [1.2, 3.8] {
        near(&page, app.borrow().editor.to_screen((x, 3.0)), BLUE);
    }

    // A mirrored frame shows the photo mirrored in the window too, and gets the part under the box.
    key(&mut h, Modifiers::COMMAND, Key::Z);
    {
        let page = &mut app.borrow_mut().editor.page;
        let (id, look) = (page.ids()[0], page.items()[0].look.clone());
        page.set_look(id, PictureLook { flip_x: true, ..look }).unwrap();
    }
    pick_beach(&mut h, &app);
    let window = shot(&mut h, "mirrored");
    near(&window, photo.center() - vec2(20.0, 0.0), BLUE);
    near(&window, photo.center() + vec2(20.0, 0.0), RED);
    drag(&mut h, photo.center(), photo.center() + vec2(photo.width(), 0.0));
    press(&mut h, "OK");
    let page = shot(&mut h, "mirrored-page");
    for x in [1.2, 3.8] {
        near(&page, app.borrow().editor.to_screen((x, 3.0)), RED);
    }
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

/// The windows that show a photo that was just picked.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shows {
    AdjustToFit,
    NewPhoto,
    ChangePicture,
}

const WINDOWS: [Shows; 3] = [Shows::AdjustToFit, Shows::NewPhoto, Shows::ChangePicture];

/// Select Photo, opened for this window, with this file picked in it.
fn pick_for(h: &mut Harness<'_>, app: &RefCell<App>, window: Shows, name: &str) {
    match window {
        Shows::AdjustToFit => {
            let at = app.borrow().editor.to_screen((2.0, 2.0));
            for pressed in [true, false, true, false] {
                button(h, at, pressed);
            }
        }
        Shows::NewPhoto => assert!(object::PHOTO.run(&mut app.borrow_mut())),
        Shows::ChangePicture => {
            let photo = app.borrow().editor.page.ids()[0];
            app.borrow_mut().editor.select(vec![photo]);
            key(h, Modifiers::COMMAND, Key::Enter);
            press(h, "Change Picture...");
        }
    }
    h.run();
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
}

fn window_is_open(h: &Harness<'_>, window: Shows) -> bool {
    match window {
        Shows::AdjustToFit => is_open(h),
        _ => h.query_by_role_and_label(Role::Tab, "Advanced").is_some(),
    }
}

/// Whether the middle of the window's preview is red, as the large photo is.
fn shows_red(h: &mut Harness<'_>, window: Shows) -> bool {
    let at = if window == Shows::AdjustToFit {
        h.get_by_role_and_label(Role::Image, "The area to use").rect().center()
    } else {
        let above = h.get_by_label("Preview").rect().bottom();
        let below = h.get_by_role_and_label(Role::Button, "Crop").rect().top();
        Pos2::new(500.0, (above + below) / 2.0)
    };
    let [r, g, ..] = h.render().unwrap().get_pixel(at.x as u32, at.y as u32).0;
    r > 150 && g < 80
}

/// Other programs can hold a frame up, not in each of a few tries.
const TRIES: usize = if cfg!(debug_assertions) { 2 } else { 5 };

/// How long this thread has worked, without the times it waited; `None` where that is not told.
fn worked() -> Option<Duration> {
    let times = fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(Duration::from_nanos(times.split_whitespace().next()?.parse().ok()?))
}

/// How long something took. A busy machine makes each of these longer, for a frame as for reading the
/// photo, so frames are compared with that reading and not with a fixed time.
#[derive(Debug, Clone, Copy, Default)]
struct Took {
    real: Duration,
    /// What this thread worked of it, where that is known.
    own: Option<Duration>,
}

impl Took {
    fn time_of(work: impl FnOnce()) -> Took {
        let (from, before) = (Instant::now(), worked());
        work();
        let own = before.zip(worked()).map(|(before, after)| after - before);
        Took { real: from.elapsed(), own }
    }

    /// The longer, or the shorter, of each.
    fn longer(self, other: Took) -> Took {
        Took { real: self.real.max(other.real), own: self.own.max(other.own) }
    }

    fn shorter(self, other: Took) -> Took {
        Took { real: self.real.min(other.real), own: self.own.min(other.own) }
    }

    /// Whether a frame that took this long read the photo, or waited for it, when `reading` it takes
    /// that long.
    ///
    /// The thread's own work may be a small part of the reading: a 50th, which is about 15 ms on a
    /// machine with nothing else to do. In a debug build, where a frame is many times slower and the
    /// photo is smaller, a quarter.
    ///
    /// Real time also has the waits, for the reading thread or for other programs: a quarter. In a
    /// debug build it counts only where the own work is not known. A frame can also wait for the
    /// preview's first drawing with a new renderer, and a graphics driver that draws on the processor
    /// needs long for that. It says nothing about reading the photo.
    fn holds_up(self, reading: Took) -> bool {
        let part = if cfg!(debug_assertions) { 4 } else { 50 };
        let worked = self.own.zip(reading.own).map(|(own, reading)| own >= reading / part);
        let waited = self.real >= reading.real / 4;
        match worked {
            Some(worked) if cfg!(debug_assertions) => worked,
            Some(worked) => worked || waited,
            None => waited,
        }
    }
}

/// The window is there in the frame after OK, no frame reads the photo, and it shows in the end.
#[test]
fn a_large_photo_is_read_beside_the_window() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    // A debug build is many times slower: a smaller one there.
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    image::RgbImage::from_pixel(width, height, image::Rgb(RED)).save(&large).unwrap();
    let reading = Took::time_of(|| drop(openscrap::page_render::read_picture(&large).unwrap()));
    let mut slow = Vec::new();
    for window in WINDOWS {
        let mut longest = Vec::new();
        for _ in 0..TRIES {
            let Some(made) = graphics() else { return };
            let folder = Folder::new();
            fs::copy(&large, folder.0.join("pictures/large.jpg")).unwrap();
            let app = folder.app();
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            let mut h = builder()
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
                .build_ui(|ui| app.borrow_mut().ui(ui));
            h.run();
            if window == Shows::ChangePicture {
                pick_beach(&mut h, &app);
                press(&mut h, "OK");
            }
            pick_for(&mut h, &app, window, "large.jpg");
            h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
            let until = Instant::now() + Duration::from_secs(120);
            let (mut most_of_all, mut frames) = (Took::default(), 0);
            loop {
                most_of_all = most_of_all.longer(Took::time_of(|| h.step()));
                frames += 1;
                // egui measures a new window for a frame before it shows it.
                assert!(frames < 3 || window_is_open(&h, window), "{window:?} is not open yet");
                if frames > 2 && shows_red(&mut h, window) {
                    break;
                }
                assert!(Instant::now() < until, "{window:?} never shows the photo");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);
            // What was read is what the page gets.
            press(&mut h, "OK");
            assert!(!window_is_open(&h, window));
            let page = app.borrow().editor.page.clone();
            let ItemKind::Photo { source } = &page.items().last().unwrap().kind else { panic!() };
            assert_eq!(source, "AutoPlay\\Images\\large.jpg");
        }
        let best = longest.iter().copied().reduce(Took::shorter).unwrap();
        println!("{window:?}: longest frame {best:?} at best of {longest:?}; reading {reading:?}");
        if best.holds_up(reading) {
            slow.push((window, best));
        }
    }
    assert!(slow.is_empty(), "reading takes {reading:?}, too long beside it: {slow:?}");
}

/// A photo whose end is missing looks like one until it is read. It is told then, over the window it
/// was picked in, and nothing is changed.
#[test]
fn a_large_broken_photo_is_told() {
    // OK in the window while the photo is still being read makes no difference.
    for (window, at_once) in WINDOWS.into_iter().flat_map(|w| [(w, false), (w, true)]) {
        let folder = Folder::new();
        let broken = folder.0.join("pictures/broken.png");
        // Noise, so that the file is long.
        let noise = |x: u32, y: u32| {
            let mixed = (x ^ (y << 11)).wrapping_mul(0x9e37_79b1).rotate_left(13);
            image::Luma([(mixed.wrapping_mul(0x85eb_ca6b) >> 24) as u8])
        };
        image::GrayImage::from_fn(1200, 800, noise).save(&broken).unwrap();
        let bytes = fs::read(&broken).unwrap();
        fs::write(&broken, &bytes[..bytes.len() / 2]).unwrap();
        let app = folder.app();
        let mut h = harness(&app);
        if window == Shows::ChangePicture {
            pick_beach(&mut h, &app);
            press(&mut h, "OK");
        }
        let before = app.borrow().editor.page.clone();
        pick_for(&mut h, &app, window, "broken.png");
        let told = |h: &Harness<'_>| {
            h.query_by_label_contains("The picture could not be added.").is_some()
        };
        if at_once {
            h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
            for _ in 0..3 {
                h.step();
            }
            if !told(&h) {
                h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
                h.step();
            }
        } else {
            press(&mut h, "OK");
        }
        let until = Instant::now() + Duration::from_secs(60);
        while !told(&h) {
            assert!(Instant::now() < until, "{window:?} never tells");
            std::thread::sleep(Duration::from_millis(5));
            h.step();
        }
        press(&mut h, "OK");
        assert!(!told(&h), "{window:?} tells it once");
        let listed = h.query_by_role_and_label(Role::ListBoxOption, "broken.png").is_some();
        assert!(listed && !window_is_open(&h, window), "{window:?}: Select Photo is back");
        press(&mut h, "Cancel");
        if window == Shows::ChangePicture {
            assert!(window_is_open(&h, window), "the properties as they were");
            press(&mut h, "OK");
        }
        assert_eq!(app.borrow().editor.page, before, "{window:?}");
    }
}

/// When OK is pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pressed {
    /// Once the window shows the photo.
    Shown,
    /// In the first frames, while the photo is still being read.
    AtOnce,
}

/// From OK until the photo is on the page, no frame waits for it: it is not read a second time.
#[test]
fn ok_with_a_large_photo_does_not_hold_the_window_up() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    // A little noise, so that the file is as long as a photo's.
    let grain = |x: u32, y: u32| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        image::Rgb([180 + (mixed.wrapping_mul(0x85eb_ca6b) >> 27) as u8, 30, 30])
    };
    image::RgbImage::from_fn(width, height, grain).save(&large).unwrap();
    let reading = Took::time_of(|| drop(openscrap::page_render::read_picture(&large).unwrap()));
    let mut slow = Vec::new();
    for (window, pressed) in
        WINDOWS.into_iter().flat_map(|w| [(w, Pressed::Shown), (w, Pressed::AtOnce)])
    {
        let mut longest = Vec::new();
        for _ in 0..TRIES {
            let Some(made) = graphics() else { return };
            let folder = Folder::new();
            fs::copy(&large, folder.0.join("pictures/large.jpg")).unwrap();
            let app = folder.app();
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            let mut h = builder()
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
                .build_ui(|ui| app.borrow_mut().ui(ui));
            h.run();
            if window == Shows::ChangePicture {
                pick_beach(&mut h, &app);
                press(&mut h, "OK");
            }
            pick_for(&mut h, &app, window, "large.jpg");
            h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
            for _ in 0..3 {
                h.step();
            }
            let until = Instant::now() + Duration::from_secs(120);
            while pressed == Pressed::Shown && !shows_red(&mut h, window) {
                assert!(Instant::now() < until, "{window:?} never shows the photo");
                std::thread::sleep(Duration::from_millis(5));
                h.step();
            }
            h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
            // Right of the frame's middle, where the beach was blue.
            let at = app.borrow().editor.to_screen((3.5, 2.0));
            let mut most_of_all = Took::default();
            loop {
                most_of_all = most_of_all.longer(Took::time_of(|| h.step()));
                if !window_is_open(&h, window) {
                    let [r, g, ..] = h.render().unwrap().get_pixel(at.x as u32, at.y as u32).0;
                    if r > 150 && g < 80 {
                        break;
                    }
                }
                assert!(Instant::now() < until, "{window:?}: the photo is never on the page");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);
            let page = app.borrow().editor.page.clone();
            let ItemKind::Photo { source } = &page.items().last().unwrap().kind else { panic!() };
            assert_eq!(source, "AutoPlay\\Images\\large.jpg");
        }
        let best = longest.iter().copied().reduce(Took::shorter).unwrap();
        println!(
            "{window:?} {pressed:?}: longest frame {best:?} of {longest:?}; reading {reading:?}"
        );
        if best.holds_up(reading) {
            slow.push((window, pressed, best));
        }
    }
    assert!(slow.is_empty(), "reading takes {reading:?}, too long beside it: {slow:?}");
}

/// Another file took the photo's place before OK, and reading it takes long: the window waits as it
/// was and can be cancelled. When that file is broken it is told, and the window stays.
#[cfg(unix)]
#[test]
fn a_photo_that_changed_is_read_again_at_ok() {
    for window in WINDOWS {
        let folder = Folder::new();
        let photo = folder.0.join("pictures/other.png");
        let app = folder.app();
        let mut h = harness(&app);
        if window == Shows::ChangePicture {
            pick_beach(&mut h, &app);
            press(&mut h, "OK");
        }
        fs::copy(folder.beach(), &photo).unwrap();
        let before = app.borrow().editor.page.clone();
        // A pipe: reading it waits until something is written.
        let to_pipe = || {
            fs::remove_file(&photo).unwrap();
            assert!(std::process::Command::new("mkfifo").arg(&photo).status().unwrap().success());
        };
        // The reader can be gone before it is written: it has seen then that this is no picture.
        let write_to_pipe = || drop(fs::write(&photo, "no picture"));
        let to_photo = || {
            fs::remove_file(&photo).unwrap();
            fs::copy(folder.beach(), &photo).unwrap();
        };
        let ok = |h: &mut Harness<'_>| {
            h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
            for _ in 0..5 {
                h.step();
            }
        };
        let step_until = |h: &mut Harness<'_>, done: &dyn Fn(&Harness<'_>) -> bool| {
            let until = Instant::now() + Duration::from_secs(60);
            while !done(h) {
                assert!(Instant::now() < until, "{window:?} waits for ever");
                std::thread::sleep(Duration::from_millis(5));
                h.step();
            }
        };

        pick_for(&mut h, &app, window, "other.png");
        press(&mut h, "OK");
        to_pipe();
        ok(&mut h);
        assert!(window_is_open(&h, window), "{window:?} waits");
        h.key_press(Key::Enter);
        h.step();
        assert!(window_is_open(&h, window), "{window:?} still waits");
        h.key_press(Key::Escape);
        h.step();
        h.step();
        assert!(!window_is_open(&h, window), "{window:?} is cancelled");
        write_to_pipe();
        h.run();
        assert_eq!(app.borrow().editor.page, before, "{window:?}: nothing after Cancel");

        to_photo();
        pick_for(&mut h, &app, window, "other.png");
        press(&mut h, "OK");
        to_pipe();
        ok(&mut h);
        write_to_pipe();
        step_until(&mut h, &|h| h.query_by_label_contains("could not be").is_some());
        assert_eq!(app.borrow().editor.page, before, "{window:?}");
        press(&mut h, "OK");
        assert!(window_is_open(&h, window), "{window:?} stays");

        to_photo();
        ok(&mut h);
        step_until(&mut h, &|h| !window_is_open(h, window));
        let ItemKind::Photo { source } =
            app.borrow().editor.page.items().last().unwrap().kind.clone()
        else {
            panic!()
        };
        assert_eq!(source, "AutoPlay\\Images\\other.png");
    }
}
