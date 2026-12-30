//! A paper scrap's pattern moved, turned and zoomed with the mouse in the preview of Paper Scrap
//! Properties: what OK, Cancel, Undo and a save keep, and what the page shows. The rules are in
//! research/picture-properties.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use image::RgbaImage;
use openscrap::app::App;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{
    ItemKind, PATTERN_AS_IS, Page, Paper, PictureLook, Placement, Shadow, ShadowStyle, Size,
};
use openscrap::page_render::{Gpu, Images, render_page};
use openscrap::project::{Document, Image, ObjectBody, PictureKind};
use openscrap::project_model::{LoadedPage, ProjectPages};

const RED: [u8; 3] = [200, 30, 30];
const BLUE: [u8; 3] = [40, 60, 200];
const PLACE: Placement = Placement::new(1.0, 1.0, 3.0, 2.0);
/// Page pixels to a point of the preview: the scrap is 2 inches high, in 214 points less 2 x 16.
const PIXELS: f64 = 200.0 / 91.0;

/// A scrapbook of the test's own, gone when the test ends.
struct Book(PathBuf);

impl Book {
    /// With one item of this kind on its page, which shows a picture 100 x 60 pixels large: its left
    /// half red, its right half blue.
    fn new(kind: PictureKind) -> Book {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-pattern-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        let book = Book(path.canonicalize().unwrap());
        fs::create_dir_all(book.picture().parent().unwrap()).unwrap();
        let halves = |x: u32, _: u32| image::Rgb(if x < 50 { RED } else { BLUE });
        image::RgbImage::from_fn(100, 60, halves).save(book.picture()).unwrap();
        let source = "halves.png".to_string();
        let mut page = Page::new(Size::new(8.0, 8.0));
        page.add(
            match kind {
                PictureKind::PaperScrap => ItemKind::Paper { paper: Paper::Image(source) },
                _ => ItemKind::Photo { source },
            },
            PLACE,
        );
        let mut project = ProjectPages::load(&Document::new_blank(""));
        project.pages = vec![LoadedPage::new("Page 1", page)];
        book.write(&project);
        book
    }

    fn write(&self, project: &ProjectPages) {
        let folder = self.0.join("Mine");
        project.save_in(&folder).unwrap().write(&self.file()).unwrap();
    }

    fn picture(&self) -> PathBuf {
        self.0.join("Mine/Resources/halves.png")
    }

    fn file(&self) -> PathBuf {
        self.0.join("Mine/Mine.sbm")
    }

    /// The app on the scrapbook as it is on the disk, with its item selected.
    fn app(&self) -> RefCell<App> {
        let mut editor = Editor::open(&self.file(), Extras::none()).unwrap();
        editor.select(editor.page.ids());
        RefCell::new(App::new(editor))
    }

    fn saved(&self) -> Image {
        let document = Document::read(&self.file()).unwrap();
        let object = document.pages.into_iter().flat_map(|page| page.objects).next().unwrap();
        let ObjectBody::Picture(picture) = object.body else { panic!("no picture") };
        picture.image
    }
}

impl Drop for Book {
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

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

/// Object > Properties. Gives back the middle of its preview, where the scrap's middle is.
fn open(h: &mut Harness<'_>) -> Pos2 {
    key(h, Modifiers::COMMAND, Key::Enter);
    // The preview is under its name, 214 high.
    let name = h.get_by_label("Preview").rect();
    egui::pos2(500.0, name.bottom() + 110.75)
}

fn drag(h: &mut Harness<'_>, from: Pos2, to: Pos2, modifiers: Modifiers) {
    for (at, pressed) in [(from, None), (from, Some(true)), (to, None), (to, Some(false))] {
        let event = match pressed {
            None => Event::PointerMoved(at),
            Some(pressed) => {
                let button = egui::PointerButton::Primary;
                Event::PointerButton { pos: at, button, pressed, modifiers }
            }
        };
        h.event_modifiers(event, modifiers);
        h.run();
    }
}

fn wheel(h: &mut Harness<'_>, at: Pos2, notches: f32, modifiers: Modifiers) {
    h.hover_at(at);
    h.run();
    let event = Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, notches),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers,
    };
    h.event_modifiers(event, modifiers);
    h.run();
}

fn look(app: &RefCell<App>) -> PictureLook {
    app.borrow().editor.page.items().last().unwrap().look.clone()
}

fn near(got: [f64; 6], want: [f64; 6]) {
    // The mouse is told in points: a place is known to about a page pixel.
    let within = |at: usize| if at < 4 { 0.01 } else { 2.0 };
    let same = (0..6).all(|at| (got[at] - want[at]).abs() < within(at));
    assert!(same, "{got:?} is not {want:?}");
}

/// Save, and check that the look is there again in the file as it is shown.
fn save_and_reopen(h: &mut Harness<'_>, app: &RefCell<App>, book: &Book) {
    key(h, Modifiers::COMMAND, Key::S);
    assert!(!app.borrow().editor.changed(), "saved");
    let (back, now) = (look(&book.app()), look(app));
    let same = back.pattern.iter().zip(now.pattern).all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(same, "{:?} is not {:?}", back.pattern, now.pattern);
    assert_eq!(PictureLook { pattern: now.pattern, ..back }, now);
}

#[test]
fn the_mouse_moves_turns_and_zooms_the_pattern() {
    let book = Book::new(PictureKind::PaperScrap);
    let app = book.app();
    let mut h = harness(&app);
    let before = look(&app);
    assert_eq!(before.pattern, PATTERN_AS_IS);
    // Half the scrap, in page pixels: it is turned and zoomed about this.
    let (mx, my) = (300.0, 200.0);
    let moved = [1.0, 0.0, 0.0, 1.0, 30.0 * PIXELS, 10.0 * PIXELS];
    // A quarter turn clockwise: (x, y) from the middle goes to (-y, x).
    let turned = [0.0, 1.0, -1.0, 0.0, mx + my - moved[5], my - mx + moved[4]];
    let by = 1.05 * 1.05;
    let at = |v: f64, m: f64| m + (v - m) * by;
    let zoomed = [0.0, by, -by, 0.0, at(turned[4], mx), at(turned[5], my)];

    for button in ["Cancel", "OK"] {
        let middle = open(&mut h);
        // Without a key the mouse changes nothing.
        drag(&mut h, middle, middle + vec2(30.0, 10.0), Modifiers::NONE);
        wheel(&mut h, middle, 2.0, Modifiers::NONE);
        drag(&mut h, middle, middle + vec2(30.0, 10.0), Modifiers::COMMAND);
        drag(&mut h, middle + vec2(60.0, 0.0), middle + vec2(0.0, 60.0), Modifiers::ALT);
        wheel(&mut h, middle, 2.0, Modifiers::COMMAND);
        assert_eq!(look(&app), before, "nothing changes before OK");
        press(&mut h, button);
        if button == "Cancel" {
            assert_eq!(look(&app), before);
            assert!(!app.borrow().editor.can_undo());
        }
    }
    let after = look(&app);
    near(after.pattern, zoomed);
    assert_eq!(PictureLook { pattern: PATTERN_AS_IS, ..after.clone() }, before);
    save_and_reopen(&mut h, &app, &book);
    let saved = book.saved().transforms;
    let m = saved.preadjust_matrix;
    near([m.sx, m.shy, m.shx, m.sy, m.tx, m.ty], after.pattern);
    assert_eq!((saved.flip_x, saved.flip_y), (false, false));

    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(look(&app), before, "one step");
    save_and_reopen(&mut h, &app, &book);
    key(&mut h, Modifiers::COMMAND, Key::Y);
    assert_eq!(look(&app), after);
    save_and_reopen(&mut h, &app, &book);

    // It goes on from what the file has, one gesture at a time.
    let app = book.app();
    let mut h = harness(&app);
    let middle = open(&mut h);
    drag(&mut h, middle, middle + vec2(-20.0, 0.0), Modifiers::COMMAND);
    press(&mut h, "OK");
    let [a, b, c, d, x, y] = zoomed;
    near(look(&app).pattern, [a, b, c, d, x - 20.0 * PIXELS, y]);
    save_and_reopen(&mut h, &app, &book);
}

#[test]
fn the_zoom_has_ends() {
    let book = Book::new(PictureKind::PaperScrap);
    let app = book.app();
    let mut h = harness(&app);
    for (notches, end) in [(-200.0, 0.02), (400.0, 50.0)] {
        let middle = open(&mut h);
        wheel(&mut h, middle, notches, Modifiers::COMMAND);
        press(&mut h, "OK");
        // About the middle, all the way.
        near(look(&app).pattern, [end, 0.0, 0.0, end, 300.0 * (1.0 - end), 200.0 * (1.0 - end)]);
    }
}

#[test]
fn a_photo_has_no_pattern() {
    let book = Book::new(PictureKind::Photo);
    let app = book.app();
    let mut h = harness(&app);
    let before = look(&app);
    let middle = open(&mut h);
    drag(&mut h, middle, middle + vec2(30.0, 10.0), Modifiers::COMMAND);
    wheel(&mut h, middle, 2.0, Modifiers::COMMAND);
    press(&mut h, "OK");
    assert_eq!(look(&app), before);
}

#[test]
fn a_mirrored_pattern_and_one_turned_half_round_are_kept() {
    let book = Book::new(PictureKind::PaperScrap);
    let (sin, cos) = 2.5f64.sin_cos();
    for (flips, pattern) in [
        ((true, false), PATTERN_AS_IS),
        ((true, false), [1.0, 0.0, 0.0, 1.0, 12.0, -7.0]),
        ((false, true), [cos, sin, -sin, cos, 5.0, 6.0]),
        ((true, true), [2.0 * cos, 2.0 * sin, -2.0 * sin, 2.0 * cos, 0.0, 0.0]),
        ((false, false), [-1.0, 0.0, 0.0, -1.0, 31.0, 17.0]),
        ((false, false), PATTERN_AS_IS),
    ] {
        let mut editor = Editor::open(&book.file(), Extras::none()).unwrap();
        let id = editor.page.ids()[0];
        let own = editor.page.get(id).unwrap().look.clone();
        let look = PictureLook { flip_x: flips.0, flip_y: flips.1, pattern, ..own };
        editor.page.set_look(id, look).unwrap();
        book.write(&editor.as_project());
        let back = self::look(&book.app());
        assert_eq!((back.flip_x, back.flip_y), flips, "{pattern:?}");
        let same = back.pattern.iter().zip(pattern).all(|(a, b)| (a - b).abs() < 1e-9);
        assert!(same, "{:?} is not {pattern:?}", back.pattern);
    }
    let image = book.saved();
    assert_eq!(image.transforms.preadjust_matrix, openscrap::project::Matrix::IDENTITY);
}

/// The page with one paper scrap of the halves over a corner of it, 1 inch from the edges.
fn drawn(gpu: &mut Gpu, source: &Path, look: PictureLook) -> RgbaImage {
    let mut page = Page::new(Size::new(5.0, 4.0));
    let paper = Paper::Image(source.to_string_lossy().into_owned());
    let id = page.add(ItemKind::Paper { paper }, PLACE);
    page.set_look(id, look).unwrap();
    render_page(gpu, &page, &mut Images::new(), 200.0).unwrap()
}

#[test]
fn the_page_shows_the_pattern_where_it_is() {
    let mut gpu = match Gpu::headless() {
        Ok(gpu) => gpu,
        Err(why) => {
            assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "{why}");
            eprintln!("skipped: {why}");
            return;
        }
    };
    let book = Book::new(PictureKind::PaperScrap);
    let source = book.picture();
    let mut check = |pattern: [f64; 6], what: &str| {
        let look = PictureLook { pattern, ..PictureLook::default() };
        let out = drawn(&mut gpu, &source, look);
        let [a, b, c, d, e, f] = pattern;
        let area = a * d - b * c;
        let mut looked = 0;
        for (x, y) in (5..600).step_by(23).flat_map(|x| (5..400).step_by(19).map(move |y| (x, y))) {
            // Back from the scrap to the picture, which repeats every 100 pixels across.
            let (sx, sy) = (f64::from(x) + 0.5 - e, f64::from(y) + 0.5 - f);
            let across = ((d * sx - c * sy) / area).rem_euclid(100.0);
            // Not where the two colours meet.
            if [0.0, 50.0, 100.0].iter().any(|edge| (across - edge).abs() < 3.0) {
                continue;
            }
            let want = if across < 50.0 { RED } else { BLUE };
            let got = out.get_pixel(200 + x, 200 + y).0;
            let same = (0..3).all(|i| got[i].abs_diff(want[i]) <= 3);
            assert!(same, "{what}: ({x}, {y}) is {got:?}, not {want:?}");
            looked += 1;
        }
        assert!(looked > 300, "{what}: {looked}");
        // The scrap's frame stays.
        for (x, y) in [(195, 300), (805, 300), (500, 195), (500, 605)] {
            assert_eq!(out.get_pixel(x, y).0, [255; 4], "{what}");
        }
    };
    check(PATTERN_AS_IS, "as it is");
    check([1.0, 0.0, 0.0, 1.0, 30.0, 10.0], "moved");
    let (sin, cos) = 0.6f64.sin_cos();
    check([cos, sin, -sin, cos, 40.0, -25.0], "turned");
    check([3.0 * cos, 3.0 * sin, -3.0 * sin, 3.0 * cos, 40.0, -25.0], "turned and zoomed");

    // The shadow of a see-through pattern goes along with it.
    let holes = book.0.join("holes.png");
    let hole = |x: u32, _: u32| image::Rgba([RED[0], 30, 30, if x < 50 { 255 } else { 0 }]);
    RgbaImage::from_fn(100, 60, hole).save(&holes).unwrap();
    let style = ShadowStyle { distance: 0.0, blur: 0.0, ..ShadowStyle::default() };
    let shadow = Shadow { enabled: true, global: false, style };
    let turned = [0.0, 1.0, -1.0, 0.0, 0.0, 0.0];
    let look = PictureLook { pattern: turned, shadow, ..PictureLook::default() };
    let out = drawn(&mut gpu, &holes, look);
    for (y, there) in [(25, true), (75, false), (125, true), (175, false)] {
        let got = out.get_pixel(500, 200 + y).0;
        assert_eq!(got[1] < 100, there, "{y} down: {got:?}");
    }
}

/// Pictures to look at: `target/tmp/paper-scrap-pattern-shots`. The preview is checked in them.
#[test]
fn the_preview_shows_the_pattern_where_it_is() {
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
    let book = Book::new(PictureKind::PaperScrap);
    let app = book.app();
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("paper-scrap-pattern-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let middle = open(&mut h);
    // What the mouse holds stays under it. This is in the middle of a red stripe.
    let mut held = middle + vec2((25.0 / PIXELS) as f32, 0.0);
    let mut last = None;
    let mut shot = |h: &mut Harness<'_>, name: &str, at: Pos2| {
        // The pointer is drawn, too.
        h.hover_at(egui::pos2(20.0, 600.0));
        // The preview is drawn beside the window: until then the last one stays.
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            h.run();
            let picture = h.render().unwrap();
            picture.save(dir.join(format!("{name}.png"))).unwrap();
            let p = picture.get_pixel(at.x as u32, at.y as u32).0;
            if last.as_ref() != Some(&picture) && (0..3).all(|i| p[i].abs_diff(RED[i]) < 8) {
                last = Some(picture);
                return;
            }
            assert!(Instant::now() < until, "{name}: {at:?} stays {p:?}, not red");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    shot(&mut h, "as-it-is", held);
    let to = held + vec2(27.0, 10.0);
    drag(&mut h, held, to, Modifiers::COMMAND);
    held = to;
    shot(&mut h, "moved", held);
    let from = held - middle;
    let to = middle + vec2(-from.y, from.x);
    drag(&mut h, held, to, Modifiers::ALT);
    shot(&mut h, "turned", to);
    wheel(&mut h, middle, 5.0, Modifiers::COMMAND);
    shot(&mut h, "zoomed", middle + (to - middle) * 1.05f32.powi(5));
}
