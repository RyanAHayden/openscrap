//! Adjust to Fit: which part of a photo an empty photo frame gets, driven in the app's window from
//! the double-click to the saved scrapbook. The rules are in research/adding-pictures.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::{Key, Modifiers, PointerButton, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::recent::Recent;
use openscrap::app::{App, save};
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
