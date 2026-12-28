//! Effects > Eraser, driven in the app's window: what the brush rubs out and brings back, the mask
//! file and what a save writes of it, and Save, Load and Reset. The rules are in
//! research/effects.md, section 10.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use image::{ColorType, GrayImage, Luma, Rgba, RgbaImage};
use openscrap::app::eraser::Wanted;
use openscrap::app::open::Browsing;
use openscrap::app::{App, effects};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Crop, Item, ItemKind, Mask, Page, PictureLook, Placement, Size};
use openscrap::project::{Document, Image, Matrix, ObjectBody};

const WORKING: &str = "Processing image...";
/// The photo's size.
const PHOTO: (u32, u32) = (300, 200);

thread_local! {
    /// Answers the file window that is open, and what it was opened for.
    static WINDOW: RefCell<Option<(Wanted, Sender<Option<PathBuf>>)>> = const { RefCell::new(None) };
}

/// A scrapbook's folder with a photo, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-app-eraser-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(folder.pictures()).unwrap();
        let photo = RgbaImage::from_fn(PHOTO.0, PHOTO.1, |x, y| {
            Rgba([(x / 2) as u8, 160, (y / 2) as u8 + 100, 255])
        });
        photo.save(folder.pictures().join("beach.png")).unwrap();
        folder
    }

    fn pictures(&self) -> PathBuf {
        self.0.join("Resources/AutoPlay/Images")
    }

    fn file(&self) -> PathBuf {
        self.0.join("Mine.sbm")
    }

    /// The app on a saved scrapbook with the photo, shown like this and selected.
    fn app(&self, look: PictureLook) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        let photo = ItemKind::Photo { source: "AutoPlay\\Images\\beach.png".into() };
        let id = page.add(photo, Placement::new(1.0, 1.0, 6.0, 4.0));
        page.set_look(id, look).unwrap();
        let project = Editor::new(page, Extras::none()).as_project().save_in(&self.0).unwrap();
        fs::write(self.file(), project.to_bytes()).unwrap();
        RefCell::new(with_file_window(self.open()))
    }

    /// The scrapbook on the disk.
    fn open(&self) -> Editor {
        Editor::open(&self.file(), Extras::none()).unwrap()
    }

    /// The picture as the project file has it.
    fn written(&self) -> Image {
        let document = Document::read(&self.file()).unwrap();
        match &document.pages[0].objects[0].body {
            ObjectBody::Picture(picture) => picture.image.clone(),
            _ => panic!("no picture"),
        }
    }

    /// The erasers' files.
    fn erasers(&self) -> Vec<PathBuf> {
        let there = fs::read_dir(self.pictures()).unwrap().flatten().map(|entry| entry.path());
        there.filter(|file| name(file).starts_with("eraser_")).collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn name(file: &Path) -> String {
    file.file_name().unwrap().to_string_lossy().into_owned()
}

/// The app with its last item selected, and a file window that the test answers.
fn with_file_window(editor: Editor) -> App {
    let mut app = App::new(editor);
    app.eraser.browse = |_, wanted, _| {
        let (tell, answer) = channel();
        WINDOW.set(Some((wanted, tell)));
        Browsing::new(answer)
    };
    let id = *app.editor.page.ids().last().unwrap();
    app.editor.select(vec![id]);
    app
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
    assert!(effects::ERASER.run(&mut app.borrow_mut()), "the menu item is lit");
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

fn press(h: &mut Harness<'_>, button: &str) {
    h.query_all_by_role_and_label(Role::Button, button).last().unwrap().click();
    h.run();
    wait(h);
}

fn pick(h: &mut Harness<'_>, tool: &str) {
    h.get_by_role_and_label(Role::RadioButton, tool).click();
    h.run();
    assert!(ticked(h, Role::RadioButton, tool));
}

fn ticked(h: &Harness<'_>, role: Role, name: &str) -> bool {
    let node = h.get_by_role_and_label(role, name);
    node.accesskit_node().toggled() == Some(Toggled::True)
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn value(h: &Harness<'_>, name: &str) -> f64 {
    let field = h.get_by_role_and_label(Role::SpinButton, name);
    field.accesskit_node().numeric_value().unwrap()
}

fn number(h: &mut Harness<'_>, name: &str, value: &str) {
    h.get_by_role_and_label(Role::SpinButton, name).click();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(value.to_string()));
    h.run();
    key(h, Modifiers::NONE, Key::Tab);
}

/// Answer the file window with this file.
fn answer(h: &mut Harness<'_>, wanted: Wanted, file: Option<&Path>) {
    let (asked, tell) = WINDOW.take().expect("the file window is open");
    assert_eq!(asked, wanted);
    tell.send(file.map(Path::to_path_buf)).unwrap();
    let until = Instant::now() + Duration::from_secs(60);
    while h.query_by_label_contains("in the file window.").is_some() {
        assert!(Instant::now() < until, "never taken");
        h.run();
    }
    wait(h);
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::RadioButton, "Un-Erase").is_some()
}

/// Where a pixel of the photo, as it is shown, is on the screen.
fn spot(h: &Harness<'_>, (x, y): (f32, f32)) -> Pos2 {
    let room = h.get_by_label("Picture").rect().shrink(8.0);
    let own = vec2(PHOTO.0 as f32, PHOTO.1 as f32);
    let scale = (room.width() / own.x).min(room.height() / own.y);
    room.center() + (vec2(x, y) - own / 2.0) * scale
}

/// Draw a stroke from place to place.
fn stroke(h: &mut Harness<'_>, places: &[(f32, f32)]) {
    let places: Vec<Pos2> = places.iter().map(|place| spot(h, *place)).collect();
    h.drag_at(places[0]);
    h.run();
    for place in &places[1..] {
        h.hover_at(*place);
        h.run();
    }
    h.drop_at(places[places.len() - 1]);
    h.run();
}

fn item(app: &RefCell<App>) -> Item {
    app.borrow().editor.page.items().last().unwrap().clone()
}

/// The mask of the eraser the item has now.
fn mask(app: &RefCell<App>) -> GrayImage {
    let Mask { source, invert } = item(app).look.eraser.expect("an eraser");
    assert!(!invert);
    let file = app.borrow().editor.images.resolve(&source).unwrap();
    let mask = image::open(file).unwrap();
    assert_eq!(mask.color(), ColorType::L8);
    mask.into_luma8()
}

fn at(mask: &GrayImage, x: u32, y: u32) -> u8 {
    mask.get_pixel(x, y)[0]
}

#[test]
fn a_stroke_is_erased_and_partly_brought_back_and_kept_in_the_scrapbook() {
    let folder = Folder::new();
    let app = folder.app(PictureLook::default());
    let before = item(&app);
    let photo = fs::read(folder.pictures().join("beach.png")).unwrap();
    let mut h = harness(&app);
    open(&mut h, &app);
    stroke(&mut h, &[(60.0, 100.0), (150.0, 100.0), (240.0, 100.0)]);
    pick(&mut h, "Un-Erase");
    stroke(&mut h, &[(240.0, 100.0), (200.0, 100.0)]);
    assert_eq!(item(&app), before, "the page waits for OK");
    assert!(folder.erasers().is_empty());
    press(&mut h, "OK");
    assert!(!is_open(&h));
    // The picture's own size, white where it is kept.
    let made = mask(&app);
    assert_eq!(made.dimensions(), PHOTO);
    assert_eq!([at(&made, 100, 100), at(&made, 220, 100), at(&made, 100, 20)], [0, 255, 255]);
    let edge = at(&made, 100, 100 + 20);
    assert!(edge > 0 && edge < 255, "a soft edge: {edge}");
    let after = item(&app);
    assert_eq!(after.kind, before.kind);
    assert_eq!(fs::read(folder.pictures().join("beach.png")).unwrap(), photo);
    // Undone and done again, in one step.
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(item(&app), before);
    assert!(!app.borrow().editor.can_undo());
    key(&mut h, Modifiers::COMMAND, Key::Y);
    assert_eq!(item(&app), after);
    // Saved as the original does.
    key(&mut h, Modifiers::COMMAND, Key::S);
    let written = folder.written();
    let eraser = written.eraser.unwrap();
    assert!(eraser.apply && !eraser.invert);
    let number = eraser.file.strip_prefix("AutoPlay\\Images\\eraser_").unwrap();
    let number = number.strip_suffix(".png").unwrap();
    assert!(number.len() == 8 && number.chars().all(|c| c.is_ascii_hexdigit()), "{number}");
    let transforms = written.eraser_transforms.unwrap();
    assert_eq!((transforms.source_width, transforms.source_height), (Some(300.0), Some(200.0)));
    assert_eq!(transforms.preadjust_matrix, Matrix::IDENTITY);
    // And read again: the same mask, on the page and in the window.
    drop(h);
    let again = RefCell::new(with_file_window(folder.open()));
    assert_eq!(item(&again).look, after.look);
    assert!(mask(&again) == made);
    let mut h = harness(&again);
    open(&mut h, &again);
    pick(&mut h, "Un-Erase");
    // Off the picture's corner, where nothing is erased: the mask is written as it was read.
    stroke(&mut h, &[(5.0, 5.0)]);
    press(&mut h, "OK");
    assert_ne!(item(&again).look, after.look, "a new file");
    assert!(mask(&again) == made);
}

#[test]
fn a_quick_stroke_goes_to_its_end_and_a_quick_click_erases() {
    let folder = Folder::new();
    let app = folder.app(PictureLook::default());
    let mut h = harness(&app);
    open(&mut h, &app);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    // The last move and the button going up come in one frame.
    let (from, half, to) =
        (spot(&h, (50.0, 50.0)), spot(&h, (120.0, 50.0)), spot(&h, (250.0, 50.0)));
    h.drag_at(from);
    h.run();
    h.hover_at(half);
    h.run();
    h.input_mut().events.extend([egui::Event::PointerMoved(to), button(to, false)]);
    h.run();
    // The button goes down and up in one frame.
    let click = spot(&h, (150.0, 150.0));
    let moved = egui::Event::PointerMoved(click);
    h.input_mut().events.extend([moved, button(click, true), button(click, false)]);
    h.run();
    press(&mut h, "OK");
    let made = mask(&app);
    assert_eq!([at(&made, 100, 50), at(&made, 190, 50), at(&made, 250, 50)], [0; 3]);
    assert_eq!([at(&made, 150, 150), at(&made, 200, 100)], [0, 255], "a stroke of its own");
}

#[test]
fn a_mirrored_and_cropped_photo_is_erased_where_it_is_shown() {
    let folder = Folder::new();
    let crop = Crop { x: 0.1, y: 0.2, width: 0.5, height: 0.5 };
    let look = PictureLook { crop, flip_x: true, flip_y: true, ..PictureLook::default() };
    let app = folder.app(look.clone());
    let mut h = harness(&app);
    open(&mut h, &app);
    // Top left as it is shown: bottom right in the file.
    stroke(&mut h, &[(40.0, 30.0)]);
    press(&mut h, "OK");
    let made = mask(&app);
    assert_eq!([at(&made, 260, 170), at(&made, 40, 30)], [0, 255]);
    key(&mut h, Modifiers::COMMAND, Key::S);
    let written = folder.written();
    let transforms = written.eraser_transforms.unwrap();
    let mirror = Matrix { sx: -1.0, shy: 0.0, shx: 0.0, sy: -1.0, tx: 300.0, ty: 200.0 };
    assert_eq!(transforms.preadjust_matrix, mirror);
    assert_eq!(written.transforms.preadjust_matrix, mirror);
    assert!(transforms.flip_x && transforms.flip_y);
    assert_eq!(transforms.crop_matrix, Matrix::IDENTITY, "only the picture has the crop");
    let back = folder.open().page.items().first().unwrap().look.clone();
    assert_eq!(PictureLook { eraser: None, ..back }, look);
    // It turns over with the photo.
    app.borrow_mut().editor.flip_horizontal();
    key(&mut h, Modifiers::COMMAND, Key::S);
    let transforms = folder.written().eraser_transforms.unwrap();
    assert_eq!(transforms.preadjust_matrix, Matrix { sx: 1.0, tx: 0.0, ..mirror });
}

#[test]
fn an_eraser_is_saved_to_a_file_and_loaded_again() {
    let folder = Folder::new();
    let app = folder.app(PictureLook::default());
    let mut h = harness(&app);
    open(&mut h, &app);
    stroke(&mut h, &[(60.0, 60.0), (200.0, 150.0)]);
    press(&mut h, "Save");
    answer(&mut h, Wanted::Save, None);
    assert!(is_open(&h), "cancelled");
    press(&mut h, "Save");
    // Without an ending.
    answer(&mut h, Wanted::Save, Some(&folder.0.join("mine")));
    let saved = image::open(folder.0.join("mine.png")).unwrap();
    assert_eq!((saved.color(), saved.width(), saved.height()), (ColorType::L8, 300, 200));
    let saved = saved.into_luma8();
    assert_eq!([at(&saved, 60, 60), at(&saved, 280, 20)], [0, 255]);
    press(&mut h, "Reset");
    press(&mut h, "Load");
    answer(&mut h, Wanted::Load, Some(&folder.0.join("mine.png")));
    press(&mut h, "OK");
    assert!(mask(&app) == saved, "the same mask");
    // One of another size is stretched over the picture.
    let half = GrayImage::from_fn(30, 20, |x, _| Luma([if x < 15 { 0 } else { 255 }]));
    half.save(folder.0.join("half.png")).unwrap();
    open(&mut h, &app);
    press(&mut h, "Load");
    answer(&mut h, Wanted::Load, Some(&folder.0.join("half.png")));
    press(&mut h, "OK");
    let made = mask(&app);
    assert_eq!(made.dimensions(), PHOTO);
    assert_eq!([at(&made, 100, 100), at(&made, 200, 100)], [0, 255]);
    // What is no picture is told, and the window stays.
    fs::write(folder.0.join("no.png"), "no").unwrap();
    open(&mut h, &app);
    press(&mut h, "Load");
    answer(&mut h, Wanted::Load, Some(&folder.0.join("no.png")));
    assert!(h.query_by_label_contains("The eraser could not be loaded.").is_some());
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(is_open(&h));
}

#[test]
fn reset_brings_all_back_and_cancel_keeps_what_was() {
    let folder = Folder::new();
    let app = folder.app(PictureLook::default());
    let before = item(&app);
    let mut h = harness(&app);
    // Nothing is left to keep, or it is not wanted.
    for (reset, button) in [(true, "OK"), (false, "Cancel")] {
        open(&mut h, &app);
        stroke(&mut h, &[(100.0, 100.0)]);
        if reset {
            press(&mut h, "Reset");
        }
        press(&mut h, button);
        assert!(!is_open(&h));
    }
    open(&mut h, &app);
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!is_open(&h));
    assert_eq!(item(&app), before);
    assert!(!app.borrow().editor.can_undo());
    assert!(folder.erasers().is_empty());
    // One that is on the page goes.
    open(&mut h, &app);
    stroke(&mut h, &[(100.0, 100.0)]);
    press(&mut h, "OK");
    let erased = item(&app);
    open(&mut h, &app);
    press(&mut h, "OK");
    assert_eq!(item(&app), erased, "nothing was done");
    key(&mut h, Modifiers::COMMAND, Key::S);
    open(&mut h, &app);
    press(&mut h, "Reset");
    press(&mut h, "OK");
    assert_eq!(item(&app), before);
    key(&mut h, Modifiers::COMMAND, Key::S);
    assert!(!folder.written().eraser.unwrap().apply);
    assert_eq!(folder.open().page.items().first().unwrap().look.eraser, None);
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(item(&app), erased);
}

#[test]
fn the_window_opens_with_e_and_has_the_originals_settings() {
    let folder = Folder::new();
    let app = folder.app(PictureLook::default());
    let mut h = harness(&app);
    key(&mut h, Modifiers::NONE, Key::E);
    wait(&mut h);
    let tools = h.query_all_by_role(Role::RadioButton);
    let tools: Vec<_> = tools.map(|tool| tool.accesskit_node().label().unwrap()).collect();
    assert_eq!(tools, ["Erase", "Un-Erase", "Round brush", "Square brush"]);
    for tool in ["Erase", "Round brush"] {
        assert!(ticked(&h, Role::RadioButton, tool), "{tool}");
    }
    assert!(ticked(&h, Role::CheckBox, "Preview"));
    let settings = ["Size:", "Softness:", "Transparency:"].map(|name| value(&h, name));
    assert_eq!(settings, [50.0, 40.0, 0.0]);
    // They say what a stroke does.
    pick(&mut h, "Square brush");
    number(&mut h, "Size:", "20");
    number(&mut h, "Softness:", "0");
    number(&mut h, "Transparency:", "60");
    h.get_by_role_and_label(Role::CheckBox, "Preview").click();
    h.run();
    stroke(&mut h, &[(100.0, 100.0)]);
    press(&mut h, "OK");
    let made = mask(&app);
    // 60 percent is left, out to the corners.
    assert_eq!([at(&made, 100, 100), at(&made, 92, 92), at(&made, 107, 107)], [153; 3]);
    assert_eq!([at(&made, 88, 100), at(&made, 112, 112)], [255; 2]);
    open(&mut h, &app);
    press(&mut h, "Help");
    let title = h.query_all_by_label("Eraser");
    assert!(title.count() > 0);
}

#[test]
fn a_scrapbook_with_no_folder_takes_the_eraser_when_it_is_saved() {
    let folder = Folder::new();
    let mut editor = Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none());
    let kind = openscrap::project::PictureKind::Photo;
    editor.add_picture(kind, &folder.pictures().join("beach.png"), None).unwrap();
    let mut app = with_file_window(editor);
    app.save.folder = Some(folder.0.join("scrapbooks"));
    let app = RefCell::new(app);
    let mut h = harness(&app);
    open(&mut h, &app);
    stroke(&mut h, &[(100.0, 100.0)]);
    press(&mut h, "OK");
    let source = item(&app).look.eraser.unwrap().source;
    let waits = app.borrow().editor.images.resolve(&source).unwrap();
    assert!(folder.erasers().is_empty(), "not beside the photo");
    let made = mask(&app);
    key(&mut h, Modifiers::COMMAND, Key::S);
    press(&mut h, "OK");
    let book = folder.0.join("scrapbooks/My Scrapbook");
    let file = book.join("Resources/AutoPlay/Images").join(source.rsplit('\\').next().unwrap());
    assert!(image::open(file).unwrap().into_luma8() == made);
    fs::remove_file(waits).unwrap();
}

/// Pictures to look at: `target/tmp/eraser-shots`.
#[test]
fn the_window_and_the_page_are_drawn() {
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
    let app = folder.app(PictureLook { flip_x: true, ..PictureLook::default() });
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("eraser-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    open(&mut h, &app);
    stroke(&mut h, &[(40.0, 40.0), (150.0, 60.0), (260.0, 40.0)]);
    pick(&mut h, "Square brush");
    stroke(&mut h, &[(60.0, 150.0), (200.0, 150.0)]);
    let pixel = |shot: &RgbaImage, at: Pos2| shot.get_pixel(at.x as u32, at.y as u32).0;
    let (erased, kept) = (spot(&h, (150.0, 60.0)), spot(&h, (150.0, 100.0)));
    let shot = h.render().unwrap();
    shot.save(dir.join("preview.png")).unwrap();
    let grey = |[r, g, b, _]: [u8; 4]| r == g && g == b;
    assert!(grey(pixel(&shot, erased)), "the checkers show through");
    let photo = pixel(&shot, kept);
    assert!(!grey(photo));
    h.get_by_role_and_label(Role::CheckBox, "Preview").click();
    h.run();
    let shot = h.render().unwrap();
    shot.save(dir.join("no-preview.png")).unwrap();
    let [r, g, b, _] = pixel(&shot, erased);
    assert!(r > g && r > b, "under red");
    assert_eq!(pixel(&shot, kept), photo);
    press(&mut h, "OK");
    h.render().unwrap().save(dir.join("page.png")).unwrap();
}
