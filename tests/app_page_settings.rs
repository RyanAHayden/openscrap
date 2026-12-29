//! Page > Settings driven in the app's window: each field of its Background and Size tabs, the page
//! as it is drawn then, Undo, and what a save keeps. The rules are in research/page-settings.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::page_settings::{CUSTOM, PRESETS};
use openscrap::app::recent::Recent;
use openscrap::app::{App, page, save};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{
    ItemKind, Page, Paper, Placement, Resolution, Rgba, Size, SizeUnit, TextItem,
};
use openscrap::page_render::{Gpu, Images, render_page};
use openscrap::project::{Document, ObjectBody};

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

const RED: [u8; 3] = [200, 30, 30];
const GREEN: [u8; 3] = [30, 160, 60];
const BLUE: [u8; 3] = [40, 60, 200];

impl Folder {
    /// With a gallery of the user's own that has two backgrounds, and a folder of the user's pictures.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-settings-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        let sky = folder.content().join("Gallery/Images/Backgrounds/Sky");
        fs::create_dir_all(&sky).unwrap();
        fs::create_dir_all(folder.pictures()).unwrap();
        // Left half red, right half green.
        let halves = |x: u32, _: u32| image::Rgb(if x < 100 { RED } else { GREEN });
        image::RgbImage::from_fn(200, 200, halves).save(sky.join("halves.png")).unwrap();
        let plain = image::RgbImage::from_pixel(50, 50, image::Rgb(BLUE));
        plain.save(sky.join("plain.png")).unwrap();
        plain.save(folder.pictures().join("own.png")).unwrap();
        folder
    }

    fn content(&self) -> PathBuf {
        self.0.join("content")
    }

    fn pictures(&self) -> PathBuf {
        self.0.join("home/Pictures")
    }

    fn book(&self) -> PathBuf {
        self.0.join("scrapbooks/Mine")
    }

    /// The app on a scrapbook with this page, saved as `Mine`.
    fn app(&self, page: Page) -> RefCell<App> {
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = Some(self.pictures());
        app.pictures.documents = Some(self.pictures());
        let user = Some(ContentRoot::new(self.content()));
        app.use_content(Content { builtin: None, user });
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
        assert!(app.borrow().editor.file().is_some());
        app
    }

    /// The scrapbook as it is on the disk.
    fn document(&self) -> Document {
        Document::read(&self.book().join("Mine.sbm")).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn blank() -> Page {
    Page::new(Size::new(8.0, 8.0))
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

/// Press the button that is on top: a box is drawn after the window it is over.
fn press(h: &mut Harness<'_>, button: &str) {
    let named = h.query_all_by_role_and_label(Role::Button, button).last();
    named.unwrap_or_else(|| panic!("no button {button}")).click();
    h.run();
}

fn settings(h: &mut Harness<'_>, app: &RefCell<App>) {
    assert!(page::SETTINGS.run(&mut app.borrow_mut()));
    h.run();
    assert!(is_open(h));
}

fn size_tab(h: &mut Harness<'_>, app: &RefCell<App>) {
    settings(h, app);
    h.get_by_role_and_label(Role::Tab, "Size").click();
    h.run();
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::Tab, "Background").is_some()
}

fn tick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::CheckBox, name).click();
    h.run();
}

/// Type this in a field, in place of what is in it.
fn enter(h: &mut Harness<'_>, field: &str, text: &str) {
    h.get_by_role_and_label(Role::TextInput, field).focus();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    h.get_by_role_and_label(Role::TextInput, field).type_text(text);
    h.run();
}

/// What the Size tab's fields show: preset, width, height, unit, resolution and its unit.
fn fields(h: &Harness<'_>) -> [String; 6] {
    let typed = |name| {
        let field = h.get_by_role_and_label(Role::TextInput, name);
        field.accesskit_node().value().unwrap_or_default()
    };
    let list = |name: &str| {
        let lists = h.query_all_by_role(Role::ComboBox);
        let labels = lists.map(|one| one.accesskit_node().label().unwrap_or_default().to_string());
        let shown = labels.filter_map(|label| label.strip_prefix(name).map(str::to_string)).next();
        shown.unwrap_or_else(|| panic!("no list {name}"))
    };
    [
        list("Presets: "),
        typed("Width:"),
        typed("Height:"),
        list("Size units: "),
        typed("Resolution:"),
        list("Resolution units: "),
    ]
}

/// Pick this in a list.
fn choose(h: &mut Harness<'_>, list: &str, name: &str) {
    let is = |one: &egui_kittest::Node<'_>| {
        one.accesskit_node().label().is_some_and(|label| label.starts_with(list))
    };
    let lists: Vec<_> = h.query_all_by_role(Role::ComboBox).collect();
    lists.iter().find(|one| is(one)).unwrap_or_else(|| panic!("no list {list}")).click();
    drop(lists);
    h.run();
    h.query_all_by_label(name).last().unwrap_or_else(|| panic!("no {name}")).click();
    h.run();
}

fn shown(app: &RefCell<App>) -> Page {
    app.borrow().editor.page.clone()
}

fn undo(h: &mut Harness<'_>) {
    key(h, Modifiers::COMMAND, Key::Z);
}

/// Save, and check that the page is there again as it is shown.
fn saved(h: &mut Harness<'_>, app: &RefCell<App>, folder: &Folder) -> Document {
    key(h, Modifiers::COMMAND, Key::S);
    assert!(!app.borrow().editor.changed(), "saved");
    let mut again = Editor::open(&folder.book().join("Mine.sbm"), Extras::none()).unwrap();
    // The shadow's lengths are saved in pixels: they come back as good as the same.
    let (read, now) = (again.page.global_shadow, shown(app).global_shadow);
    assert!((read.distance - now.distance).abs() < 1e-12 && (read.blur - now.blur).abs() < 1e-12);
    again.page.global_shadow = now;
    assert_eq!(again.page, shown(app));
    folder.document()
}

/// A renderer, or `None` when this machine has no GPU. Set `OPENSCRAP_REQUIRE_GPU=1` to make that a
/// failure instead of a skip.
fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(gpu) => Some(gpu),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => panic!("no GPU: {e}"),
        Err(e) => {
            eprintln!("skipped: {e}");
            None
        }
    }
}

/// The page as it is drawn, at 25 pixels per inch; `None` with no GPU.
fn drawn(app: &RefCell<App>) -> Option<image::RgbaImage> {
    let mut images: Images = app.borrow().editor.images.clone();
    Some(render_page(&mut gpu()?, &shown(app), &mut images, 25.0).unwrap())
}

fn assert_colour(picture: &image::RgbaImage, at: (u32, u32), colour: [u8; 3]) {
    let p = picture.get_pixel(at.0, at.1).0;
    let near = (0..3).all(|i| p[i].abs_diff(colour[i]) < 6);
    assert!(near, "{at:?} is {p:?}, not {colour:?}");
}

/// Type this in the number beside a slider.
fn number(h: &mut Harness<'_>, name: &str, value: &str) {
    h.get_by_role_and_label(Role::SpinButton, name).click();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(value.to_string()));
    h.run();
    key(h, Modifiers::NONE, Key::Tab);
}

#[test]
fn the_colour_is_changed_drawn_undone_and_saved() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    settings(&mut h, &app);
    h.get_by_role(Role::ColorWell).click();
    h.run();
    for (part, value) in [("Red", "10"), ("Green", "120"), ("Blue", "200")] {
        number(&mut h, part, value);
    }
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(is_open(&h), "Escape closes only the colour picker");
    assert_eq!(shown(&app), blank(), "nothing changes before OK");
    press(&mut h, "OK");
    assert!(!is_open(&h));
    let blue = Rgba { r: 10, g: 120, b: 200, a: 255 };
    assert_eq!(shown(&app).background, Paper::Solid(blue));
    if let Some(picture) = drawn(&app) {
        assert_colour(&picture, (100, 100), [10, 120, 200]);
    }
    let document = saved(&mut h, &app, &folder);
    assert_eq!(document.pages[0].background.color.0, "0a78c8ff");
    undo(&mut h);
    assert_eq!(shown(&app), blank());
}

#[test]
fn a_gallery_picture_is_tiled_made_see_through_turned_off_and_on() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    settings(&mut h, &app);
    // There is none yet, so it is asked for.
    tick(&mut h, "Background image");
    assert!(!is_open(&h));
    press(&mut h, "Cancel");
    assert!(is_open(&h));
    press(&mut h, "Select...");
    h.get_by_role_and_label(Role::ListBoxOption, "halves").click();
    h.run();
    press(&mut h, "OK");
    press(&mut h, "OK");
    let halves = Paper::Image("AutoPlay\\Images\\halves.png".into());
    assert_eq!((shown(&app).background, shown(&app).background_tiled), (halves.clone(), false));
    if let Some(picture) = drawn(&app) {
        assert_colour(&picture, (50, 100), RED);
        assert_colour(&picture, (150, 100), GREEN);
    }
    let document = saved(&mut h, &app, &folder);
    let background = &document.pages[0].background;
    assert_eq!((background.show_image, background.tile_image), (true, false));
    assert_eq!(
        (background.image_file.as_str(), background.image_alpha),
        ("AutoPlay\\Images\\halves.png", 255.0)
    );
    assert!(folder.book().join("Resources/AutoPlay/Images/halves.png").is_file());

    settings(&mut h, &app);
    tick(&mut h, "Tile image");
    press(&mut h, "OK");
    // 200 pixels are an inch of the page: 25 pixels here, half of them red.
    if let Some(picture) = drawn(&app) {
        for tile in [0, 3, 7] {
            assert_colour(&picture, (tile * 25 + 6, 100), RED);
            assert_colour(&picture, (tile * 25 + 18, 100), GREEN);
        }
    }
    assert!(saved(&mut h, &app, &folder).pages[0].background.tile_image);

    settings(&mut h, &app);
    tick(&mut h, "Tile image");
    number(&mut h, "Transparency:", "50");
    press(&mut h, "OK");
    // Half of the white page shows through.
    if let Some(picture) = drawn(&app) {
        assert_colour(&picture, (50, 100), [228, 143, 143]);
    }
    let document = saved(&mut h, &app, &folder);
    assert_eq!(document.pages[0].background.image_alpha, 127.0);

    settings(&mut h, &app);
    tick(&mut h, "Background image");
    press(&mut h, "OK");
    assert_eq!(shown(&app).background, Paper::Solid(Rgba::WHITE));
    let background = saved(&mut h, &app, &folder).pages[0].background.clone();
    assert!(!background.show_image);
    let kept = (background.image_file.as_str(), background.image_alpha);
    assert_eq!(kept, ("AutoPlay\\Images\\halves.png", 127.0), "still named, as in the original");
    // It is on again with no question, as it was.
    settings(&mut h, &app);
    tick(&mut h, "Background image");
    press(&mut h, "OK");
    assert_eq!(shown(&app).background, halves);
    for _ in 0..5 {
        undo(&mut h);
    }
    assert_eq!(shown(&app), blank(), "each OK was one step");
}

#[test]
fn a_picture_from_a_file_is_copied_only_with_ok() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    let copied = folder.book().join("Resources/AutoPlay/Images/own.png");
    for button in ["Cancel", "OK"] {
        settings(&mut h, &app);
        press(&mut h, "Select...");
        press(&mut h, "Browse...");
        h.get_by_role_and_label(Role::ListBoxOption, "own.png").click();
        h.run();
        press(&mut h, "OK");
        assert!(is_open(&h));
        assert!(!copied.exists());
        press(&mut h, button);
        assert_eq!(copied.exists(), button == "OK");
    }
    assert_eq!(shown(&app).background, Paper::Image("AutoPlay\\Images\\own.png".into()));
    saved(&mut h, &app, &folder);
}

#[test]
fn each_preset_sets_the_size() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    assert_eq!(PRESETS.len() + 1, 15, "with Custom");
    size_tab(&mut h, &app);
    let first = ["Regular Scrapbook - Square (8 x 8)", "8", "8", "Inches", "200", "Pixels/Inch"];
    assert_eq!(fields(&h), first);
    // The first is 4K, and each after it is in inches at 200.
    for (at, (name, size)) in PRESETS.into_iter().enumerate() {
        choose(&mut h, "Presets:", name);
        let (width, height) = (size.width.to_string(), size.height.to_string());
        let (unit, resolution) = if at == 0 { ("Pixels", "400") } else { ("Inches", "200") };
        assert_eq!(fields(&h), [name, &width, &height, unit, resolution, "Pixels/Inch"]);
    }
    choose(&mut h, "Presets:", "Letter - Tall (8.5 x 11)");
    press(&mut h, "OK");
    assert!(!is_open(&h), "nothing on the page, nothing to ask");
    assert_eq!(shown(&app).size, Size::new(8.5, 11.0));
    if let Some(picture) = drawn(&app) {
        assert_eq!(picture.dimensions(), (213, 275));
    }
    let page = &saved(&mut h, &app, &folder).pages[0];
    assert_eq!((page.width, page.height), (1700.0, 2200.0));
    assert_eq!((page.size.width, page.size.height), (8.5, 11.0));
    undo(&mut h);
    assert_eq!(shown(&app), blank());
}

#[test]
fn a_page_is_made_4k_and_then_another_preset() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    let four_k = ["4K - Wide (3840 x 2160)", "3840", "2160", "Pixels", "400", "Pixels/Inch"];
    size_tab(&mut h, &app);
    choose(&mut h, "Presets:", four_k[0]);
    press(&mut h, "OK");
    let page = &saved(&mut h, &app, &folder).pages[0];
    assert_eq!((page.width, page.height), (3840.0, 2160.0));
    let size = &page.size;
    assert_eq!((size.width, size.height, size.resolution), (3840.0, 2160.0, 400.0));
    assert_eq!((size.resolution_unit, size.height_width_unit), (0, 0));

    // The page has the preset's name when it is read again, and another preset is in inches.
    size_tab(&mut h, &app);
    assert_eq!(fields(&h), four_k);
    choose(&mut h, "Presets:", "Letter - Wide (11 x 8.5)");
    let wide = ["Letter - Wide (11 x 8.5)", "11", "8.5", "Inches", "200", "Pixels/Inch"];
    assert_eq!(fields(&h), wide);
    press(&mut h, "OK");
    let page = &saved(&mut h, &app, &folder).pages[0];
    assert_eq!((page.width, page.height), (2200.0, 1700.0));
    assert_eq!((page.size.resolution, page.size.height_width_unit), (200.0, 1));
}

#[test]
fn letter_wide_has_its_name_at_400_too() {
    let folder = Folder::new();
    let mut page = Page::new(Size::new(11.0, 8.5));
    page.resolution = Resolution::per_inch(400.0);
    let app = folder.app(page);
    let mut h = harness(&app);
    size_tab(&mut h, &app);
    let wide = ["Letter - Wide (11 x 8.5)", "11", "8.5", "Inches", "400", "Pixels/Inch"];
    assert_eq!(fields(&h), wide);
    // No other size or resolution has.
    enter(&mut h, "Resolution:", "300");
    assert_eq!(fields(&h)[0], CUSTOM);
    choose(&mut h, "Presets:", "Letter - Tall (8.5 x 11)");
    enter(&mut h, "Resolution:", "400");
    assert_eq!(fields(&h)[0], CUSTOM);
}

#[test]
fn width_height_units_and_resolution_are_saved_as_the_original_does() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    size_tab(&mut h, &app);
    choose(&mut h, "Size units:", "Pixels");
    assert_eq!(fields(&h), [CUSTOM, "1600", "1600", "Pixels", "200", "Pixels/Inch"]);
    choose(&mut h, "Size units:", "Centimeters");
    assert_eq!(fields(&h)[1..3], ["20.32", "20.32"]);
    choose(&mut h, "Resolution units:", "Pixels/Centimeter");
    assert_eq!(fields(&h)[4..], ["78.74", "Pixels/Centimeter"]);
    enter(&mut h, "Width:", "30");
    enter(&mut h, "Height:", "20");
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(!is_open(&h), "Enter in a field is OK");
    let page = shown(&app);
    assert_eq!(page.size_unit, SizeUnit::Centimeters);
    assert_eq!(page.resolution, Resolution { pixels: 78.74, per_cm: true });
    assert!((page.size.width - 30.0 / 2.54).abs() < 0.003, "{:?} in inches", page.size);
    // The original's own page of this size: research/project-format.md, Units.
    let page = saved(&mut h, &app, &folder).pages[0].clone();
    assert_eq!((page.width, page.height), (2362.0, 1575.0));
    assert_eq!((page.size.width, page.size.height), (30.0, 20.0));
    assert_eq!((page.size.height_width_unit, page.size.resolution_unit), (2, 1));
    assert_eq!(page.size.resolution, 78.74);

    size_tab(&mut h, &app);
    assert_eq!(fields(&h), [CUSTOM, "30", "20", "Centimeters", "78.74", "Pixels/Centimeter"]);
    choose(&mut h, "Size units:", "Pixels");
    press(&mut h, "OK");
    let page = saved(&mut h, &app, &folder).pages[0].clone();
    assert_eq!((page.size.width, page.size.height), (2362.0, 1575.0));
    assert_eq!((page.size.height_width_unit, page.size.resolution_unit), (0, 1));

    size_tab(&mut h, &app);
    choose(&mut h, "Size units:", "Inches");
    choose(&mut h, "Resolution units:", "Pixels/Inch");
    enter(&mut h, "Width:", "4");
    enter(&mut h, "Height:", "3,5");
    enter(&mut h, "Resolution:", "300");
    press(&mut h, "OK");
    let page = saved(&mut h, &app, &folder).pages[0].clone();
    assert_eq!((page.width, page.height, page.size.resolution), (1200.0, 1050.0, 300.0));
    assert_eq!(shown(&app).size, Size::new(4.0, 3.5));
    if let Some(picture) = drawn(&app) {
        assert_eq!(picture.dimensions(), (100, 88));
    }
}

#[test]
fn a_tile_is_as_many_page_pixels_as_its_file_has() {
    let folder = Folder::new();
    // Larger than a picture is kept in memory: left half red, right half green.
    let wide =
        image::RgbImage::from_fn(6000, 10, |x, _| image::Rgb(if x < 3000 { RED } else { GREEN }));
    wide.save(folder.pictures().join("wide.png")).unwrap();
    let app = folder.app(Page::new(Size::new(40.0, 8.0)));
    app.borrow_mut()
        .editor
        .set_background_picture(&folder.pictures().join("wide.png"), true)
        .unwrap();
    let mut h = harness(&app);
    let halves = |half: u32| {
        let Some(picture) = drawn(&app) else { return };
        for (at, colour) in [(half / 2, RED), (half * 3 / 2, GREEN), (half * 5 / 2, RED)] {
            assert_colour(&picture, (at, 100), colour);
        }
    };
    halves(375);
    // At twice the resolution a tile is half as large.
    size_tab(&mut h, &app);
    enter(&mut h, "Resolution:", "400");
    press(&mut h, "OK");
    halves(187);
}

#[test]
fn a_page_over_the_limits_can_still_get_a_picture() {
    let folder = Folder::new();
    let page = Page::new(Size::new(200.0, 8.0));
    let app = folder.app(page.clone());
    let mut h = harness(&app);
    settings(&mut h, &app);
    press(&mut h, "Select...");
    h.get_by_role_and_label(Role::ListBoxOption, "plain").click();
    h.run();
    press(&mut h, "OK");
    press(&mut h, "OK");
    assert!(!is_open(&h));
    assert_eq!(shown(&app).size, page.size);
    assert!(matches!(shown(&app).background, Paper::Image(_)));
}

#[test]
fn a_size_that_cannot_be_is_said() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    size_tab(&mut h, &app);
    for (field, wrong, said) in [
        ("Width:", "0", "Enter a width"),
        ("Height:", "wide", "Enter a width"),
        ("Width:", "1000", "Enter a width"),
        ("Resolution:", "-5", "Enter a resolution"),
    ] {
        enter(&mut h, field, wrong);
        press(&mut h, "OK");
        assert!(h.query_by_label_contains(said).is_some(), "{field} {wrong}");
        press(&mut h, "OK");
        assert!(is_open(&h));
        choose(&mut h, "Presets:", PRESETS[1].0);
    }
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!is_open(&h));
    assert_eq!(shown(&app), blank());
}

/// A page of 8 by 8 inches with a mat over all of it, a title and a group with a shadow.
fn full_page() -> Page {
    let mut page = blank();
    let scrap = Paper::Image("AutoPlay\\Images\\mat.png".into());
    let mat = page.add(ItemKind::Paper { paper: scrap }, Placement::new(0.0, 0.0, 8.0, 8.0));
    page.set_locked(mat, true);
    let mut title = TextItem::new("Summer", "", 36.0);
    title.style.outline.visible = true;
    page.add(ItemKind::Text(title), Placement::new(1.0, 1.0, 3.0, 1.0));
    let photo = ItemKind::Photo { source: String::new() };
    let one = page.add(photo.clone(), Placement::new(2.0, 4.0, 1.5, 1.0).rotated(20.0));
    let other = page.add(photo, Placement::new(5.0, 4.0, 1.5, 1.0));
    let mut look = page.get(one).unwrap().look.clone();
    look.shadow.enabled = true;
    page.set_look(one, look).unwrap();
    page.group_objects(&[one, other]).unwrap();
    page
}

/// The corners and the letters' height of each object in a saved page, in pixels.
fn pixels(document: &Document) -> Vec<f64> {
    fn of(objects: &[openscrap::project::Object], out: &mut Vec<f64>) {
        for object in objects {
            let rectangle = match &object.body {
                ObjectBody::Picture(p) => {
                    out.extend([p.shadow.distance, p.shadow.blur_radius]);
                    &p.rectangle
                }
                ObjectBody::JournalText(j) => {
                    out.push(j.font.height);
                    &j.rectangle
                }
                ObjectBody::Group(g) => {
                    of(&g.objects, out);
                    &g.rectangle
                }
                other => panic!("{other:?}"),
            };
            out.extend(rectangle.points.iter().flat_map(|p| [p.x, p.y]));
        }
    }
    let mut out = Vec::new();
    of(&document.pages[0].objects, &mut out);
    out
}

#[test]
fn objects_keep_their_pixels_or_fit_the_new_page() {
    let folder = Folder::new();
    let app = folder.app(full_page());
    let mut h = harness(&app);
    let before = pixels(&folder.document());
    let page = shown(&app);
    let ask = |h: &mut Harness<'_>, resolution: &str, width: &str, answer: &str| {
        size_tab(h, &app);
        enter(h, "Resolution:", resolution);
        enter(h, "Width:", width);
        press(h, "OK");
        assert!(h.query_by_label_contains("change the layout of your objects").is_some());
        press(h, answer);
    };
    ask(&mut h, "300", "8", "Cancel");
    assert!(is_open(&h), "back to the settings");
    press(&mut h, "Cancel");
    assert_eq!(shown(&app), page);

    // No: they are as many pixels as they were, to the last digit.
    ask(&mut h, "300", "8", "No");
    assert_eq!(shown(&app).size, Size::new(8.0, 8.0));
    let document = {
        key(&mut h, Modifiers::COMMAND, Key::S);
        folder.document()
    };
    assert_eq!(document.pages[0].width, 2400.0);
    assert_eq!(pixels(&document), before);
    // And they are where they were on the page when it is read again.
    let again = Editor::open(&folder.book().join("Mine.sbm"), Extras::none()).unwrap().page;
    for (one, other) in again.items().iter().zip(shown(&app).items()) {
        for (a, b) in one.placement.corners().iter().zip(other.placement.corners()) {
            assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9, "{a:?} is not {b:?}");
        }
    }
    undo(&mut h);
    assert_eq!(shown(&app), page);
    key(&mut h, Modifiers::COMMAND, Key::S);
    assert_eq!(pixels(&folder.document()), before);

    // Yes at a finer resolution: each is as large on paper, so half as many pixels again.
    ask(&mut h, "300", "8", "Yes");
    assert_eq!(shown(&app).items(), page.items());
    key(&mut h, Modifiers::COMMAND, Key::S);
    let after = pixels(&folder.document());
    assert_eq!(after.len(), before.len());
    for (now, was) in after.iter().zip(&before) {
        assert!((now - was * 1.5).abs() < 1e-6, "{was} became {now}");
    }
    undo(&mut h);

    // Yes on a wider page: as high as it is, so they keep their size, in its middle.
    ask(&mut h, "200", "10", "Yes");
    let mat = shown(&app).items()[0].placement;
    assert_eq!((mat.x, mat.y, mat.size), (1.0, 0.0, Size::new(8.0, 8.0)));
    undo(&mut h);
    // On a narrower one all is half as large.
    ask(&mut h, "200", "4", "Yes");
    let now = shown(&app);
    let mat = now.items()[0].placement;
    assert_eq!((mat.x, mat.y, mat.size), (0.0, 2.0, Size::new(4.0, 4.0)));
    let ItemKind::Text(title) = &now.items()[1].kind else { panic!() };
    assert_eq!(title.point_size, 18.0);
    let (now, was) = (now.groups()[0].placement, page.groups()[0].placement);
    let half = Size::new(was.size.width / 2.0, was.size.height / 2.0);
    assert_eq!((now.x, now.y, now.size), (was.x / 2.0, was.y / 2.0 + 2.0, half));
}

#[test]
fn a_copy_keeps_its_pixels_on_a_page_whose_resolution_changed() {
    let folder = Folder::new();
    let app = folder.app(full_page());
    let mut h = harness(&app);
    let title = app.borrow().editor.page.ids()[1];
    size_tab(&mut h, &app);
    enter(&mut h, "Resolution:", "100");
    press(&mut h, "OK");
    press(&mut h, "No");
    app.borrow_mut().editor.select(vec![title]);
    key(&mut h, Modifiers::COMMAND, Key::S);
    let before = pixels(&folder.document());
    h.event(egui::Event::Copy);
    h.run();
    h.event(egui::Event::Paste(String::new()));
    h.run();
    assert_eq!(shown(&app).len(), 5);
    let place = |at: usize| shown(&app).items()[at].placement;
    assert_eq!(place(4).size, place(1).size);
    let page = shown(&app);
    key(&mut h, Modifiers::COMMAND, Key::S);
    let after = pixels(&folder.document());
    assert_eq!(after[..before.len()], before[..], "the others are as they were");
    // The copy is the last one: its letters and its size are the title's.
    let copy = &after[before.len()..];
    assert_eq!(copy[0], 100.0, "36 points at 200 pixels per inch");
    assert_eq!((copy[3] - copy[1]).round(), 600.0);
    let again = Editor::open(&folder.book().join("Mine.sbm"), Extras::none()).unwrap().page;
    let (a, b) = (again.items()[4].placement, page.items()[4].placement);
    assert!((a.x - b.x).abs() < 1e-9 && (a.size.width - b.size.width).abs() < 1e-9);
}

#[test]
fn a_new_page_has_the_units_of_the_largest() {
    let folder = Folder::new();
    let app = folder.app(blank());
    let mut h = harness(&app);
    size_tab(&mut h, &app);
    choose(&mut h, "Size units:", "Centimeters");
    choose(&mut h, "Resolution units:", "Pixels/Centimeter");
    press(&mut h, "OK");
    assert!(app.borrow_mut().editor.add_blank_page("Page 2"));
    h.run();
    assert_eq!(shown(&app).size_unit, SizeUnit::Centimeters);
    let pages = &saved_all(&mut h, &folder).pages;
    assert_eq!((pages[0].width, &pages[0].size), (pages[1].width, &pages[1].size));
}

fn saved_all(h: &mut Harness<'_>, folder: &Folder) -> Document {
    key(h, Modifiers::COMMAND, Key::S);
    folder.document()
}

/// A graphics card to draw the window with; `None` on a machine without one.
fn graphics() -> Option<eframe::egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            eframe::egui_wgpu::RendererOptions::PREDICTABLE,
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

/// Pictures to look at: `target/tmp/page-settings-shots`.
#[test]
fn the_tabs_are_drawn() {
    let Some(made) = graphics() else { return };
    let folder = Folder::new();
    let app = folder.app(full_page());
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-settings-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    settings(&mut h, &app);
    h.get_by_role(Role::ColorWell).click();
    h.run();
    h.render().unwrap().save(dir.join("colour.png")).unwrap();
    key(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, "Select...");
    h.get_by_role_and_label(Role::ListBoxOption, "halves").click();
    h.run();
    press(&mut h, "OK");
    tick(&mut h, "Tile image");
    // The small picture is there once it is read.
    let mut red = 0;
    for _ in 0..200 {
        h.run();
        let picture = h.render().unwrap();
        let near = |p: &&image::Rgba<u8>| (0..3).all(|i| p.0[i].abs_diff(RED[i]) < 12);
        red = picture.pixels().filter(near).count();
        picture.save(dir.join("background.png")).unwrap();
        if red > 5000 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(red > 5000, "half of the preview is red: {red} pixels");
    h.get_by_role_and_label(Role::Tab, "Size").click();
    h.run();
    h.render().unwrap().save(dir.join("size.png")).unwrap();
    let list = "Presets: Regular Scrapbook - Square (8 x 8)";
    h.get_by_role_and_label(Role::ComboBox, list).click();
    h.run();
    h.render().unwrap().save(dir.join("presets.png")).unwrap();
    key(&mut h, Modifiers::NONE, Key::Escape);
    choose(&mut h, "Presets:", PRESETS[1].0);
    press(&mut h, "OK");
    h.render().unwrap().save(dir.join("fit.png")).unwrap();
    press(&mut h, "Yes");
    h.render().unwrap().save(dir.join("page.png")).unwrap();
}

/// Other programs can hold a frame up, not in each of a few tries.
const TRIES: usize = if cfg!(debug_assertions) { 2 } else { 5 };

/// How long this thread has worked, without the times it waited; `None` where that is not told.
fn worked() -> Option<Duration> {
    let times = fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(Duration::from_nanos(times.split_whitespace().next()?.parse().ok()?))
}

/// How long this takes. In a debug build only this thread's own work counts, where that is known: a
/// frame can also wait for a graphics driver that draws on the processor. That says nothing about
/// reading the picture.
fn time_of(work: impl FnOnce()) -> Duration {
    let own = || if cfg!(debug_assertions) { worked() } else { None };
    let (from, before) = (Instant::now(), own());
    work();
    match (before, own()) {
        (Some(before), Some(after)) => after - before,
        _ => from.elapsed(),
    }
}

/// When OK is pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pressed {
    /// Once the preview shows the picture.
    Shown,
    /// In the first frames, while the picture is still being read.
    AtOnce,
    /// The same, with another page size: whether the objects are to fit it is asked first.
    AtOnceWithFit,
}

/// A green picture of this size. A little noise, so that its file is as long as a real one.
fn green_noise(width: u32, height: u32) -> image::RgbImage {
    image::RgbImage::from_fn(width, height, |x, y| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        let noise = (mixed.wrapping_mul(0x85eb_ca6b) >> 29) as u8;
        image::Rgb([GREEN[0] + noise, GREEN[1] + noise, GREEN[2] + noise])
    })
}

/// Pick this background of the gallery, and go on without waiting for it.
fn pick_soon(h: &mut Harness<'_>, name: &str) {
    press(h, "Select...");
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
    press_soon(h, "OK");
}

/// Press this button, and a few frames.
fn press_soon(h: &mut Harness<'_>, button: &str) {
    h.query_all_by_role_and_label(Role::Button, button).last().unwrap().click();
    for _ in 0..3 {
        h.step();
    }
}

/// Whether the window is green here.
fn is_green(h: &mut Harness<'_>, at: egui::Pos2) -> bool {
    let picture = h.render().unwrap();
    let [r, g, b, _] = picture.get_pixel(at.x as u32, at.y as u32).0;
    g > 130 && r < 80 && b < 110
}

/// From OK until the page shows its new background, no frame waits for the picture: its file is not
/// read again.
#[test]
fn ok_with_a_large_background_does_not_hold_the_window_up() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    // A debug build is many times slower: there no frame may take a quarter of what reading a
    // smaller one takes.
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    green_noise(width, height).save(&large).unwrap();
    let reading = time_of(|| drop(openscrap::page_render::read_picture(&large).unwrap()));
    let most = if cfg!(debug_assertions) { reading / 4 } else { Duration::from_millis(16) };
    let mut slow = Vec::new();
    for pressed in [Pressed::Shown, Pressed::AtOnce, Pressed::AtOnceWithFit] {
        let mut longest = Vec::new();
        for _ in 0..TRIES {
            let Some(made) = graphics() else { return };
            let folder = Folder::new();
            fs::copy(&large, folder.content().join("Gallery/Images/Backgrounds/Sky/large.jpg"))
                .unwrap();
            let fit = pressed == Pressed::AtOnceWithFit;
            let mut page = blank();
            if fit {
                let frame = ItemKind::Photo { source: String::new() };
                page.add(frame, Placement::new(4.0, 4.0, 1.0, 1.0));
            }
            let app = folder.app(page);
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            let mut h = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_max_steps(200)
                .with_step_dt(1.0 / 60.0)
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
                .build_ui(|ui| app.borrow_mut().ui(ui));
            h.run();
            if fit {
                size_tab(&mut h, &app);
                choose(&mut h, "Presets:", PRESETS[1].0);
                h.get_by_role_and_label(Role::Tab, "Background").click();
                h.run();
            } else {
                settings(&mut h, &app);
            }
            pick_soon(&mut h, "large");
            let until = Instant::now() + Duration::from_secs(120);
            let preview = h.get_by_label("Preview").rect().bottom() + 85.0;
            while pressed == Pressed::Shown && !is_green(&mut h, egui::pos2(500.0, preview)) {
                assert!(Instant::now() < until, "the preview never shows it");
                std::thread::sleep(Duration::from_millis(5));
                h.step();
            }
            if fit {
                press_soon(&mut h, "OK");
            }
            let last = if fit { "Yes" } else { "OK" };
            h.query_all_by_role_and_label(Role::Button, last).last().unwrap().click();
            let mut most_of_all = Duration::ZERO;
            loop {
                most_of_all = most_of_all.max(time_of(|| h.step()));
                if !is_open(&h) && matches!(shown(&app).background, Paper::Image(_)) {
                    // Near the page's corner, where none of its objects is.
                    let at = app.borrow().editor.to_screen((0.1, 0.1));
                    if is_green(&mut h, at) {
                        break;
                    }
                }
                assert!(Instant::now() < until, "{pressed:?}: the page never shows it");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);
            let named = Paper::Image("AutoPlay\\Images\\large.jpg".into());
            assert_eq!(shown(&app).background, named);
            if fit {
                assert_eq!(shown(&app).size, Size::new(12.0, 12.0));
            }
        }
        let best = *longest.iter().min().unwrap();
        println!("{pressed:?}: longest frame {best:?} of {longest:?}; reading {reading:?}");
        if best >= most {
            slow.push((pressed, best));
        }
    }
    assert!(slow.is_empty(), "longer than {most:?}: {slow:?}");
}

/// Another file took the picture's place before OK, and reading it takes long: the window waits as
/// it was and can be cancelled. When that file is broken it is told, and the window stays. What was
/// answered about the objects is kept while it waits.
#[cfg(unix)]
#[test]
fn a_background_that_changed_is_read_again_at_ok() {
    use std::os::unix::fs::FileTypeExt;

    let folder = Folder::new();
    let file = folder.content().join("Gallery/Images/Backgrounds/Sky/large.png");
    // Made elsewhere, then put in its place at once: the app may be reading the file still, and
    // never finds none, or half of one.
    let made = folder.0.join("made.png");
    let to_picture = |width: u32| {
        green_noise(width, 700).save(&made).unwrap();
        fs::rename(&made, &file).unwrap();
    };
    // A pipe: reading it waits until its other end is opened.
    let to_pipe = || {
        assert!(std::process::Command::new("mkfifo").arg(&made).status().unwrap().success());
        fs::rename(&made, &file).unwrap();
    };
    let step_until = |h: &mut Harness<'_>, done: &dyn Fn(&Harness<'_>) -> bool| {
        let until = Instant::now() + Duration::from_secs(60);
        while !done(h) {
            assert!(Instant::now() < until, "it waits for ever");
            std::thread::sleep(Duration::from_millis(5));
            h.step();
        }
    };
    // From now on whoever reads the pipe finds nothing in it, which is no picture. The small
    // preview's reader opens it too, before the one OK waits for or after it: so each is let go,
    // not only the first.
    let let_go = || {
        let pipe = file.clone();
        let is_pipe = |file: &Path| fs::metadata(file).is_ok_and(|it| it.file_type().is_fifo());
        std::thread::spawn(move || {
            while is_pipe(&pipe) {
                drop(fs::File::options().write(true).open(&pipe));
                std::thread::sleep(Duration::from_millis(1));
            }
        });
    };
    to_picture(900);
    let mut page = blank();
    let frame = ItemKind::Photo { source: String::new() };
    let frame = page.add(frame, Placement::new(4.0, 4.0, 1.0, 1.0));
    let app = folder.app(page);
    let before = shown(&app);
    let mut h = harness(&app);

    settings(&mut h, &app);
    pick_soon(&mut h, "large");
    to_pipe();
    press_soon(&mut h, "OK");
    // The pipe's other end stays closed: once both are open, the app sees at once that this is no
    // picture, and could tell so before Escape.
    assert!(is_open(&h), "it waits");
    h.key_press(Key::Escape);
    h.step();
    h.step();
    assert!(!is_open(&h), "it is cancelled");
    let_go();
    h.run();
    assert_eq!(shown(&app), before, "nothing after Cancel");

    to_picture(900);
    settings(&mut h, &app);
    pick_soon(&mut h, "large");
    to_pipe();
    press_soon(&mut h, "OK");
    let_go();
    let told = "The background image could not be used.";
    step_until(&mut h, &|h| h.query_by_label_contains(told).is_some());
    assert_eq!(shown(&app), before);
    press(&mut h, "OK");
    assert!(is_open(&h), "it stays");

    // The page is made larger, too, and its objects with it.
    to_picture(1000);
    h.get_by_role_and_label(Role::Tab, "Size").click();
    h.run();
    choose(&mut h, "Presets:", PRESETS[1].0);
    press(&mut h, "OK");
    press_soon(&mut h, "Yes");
    step_until(&mut h, &|h| !is_open(h));
    let after = shown(&app);
    assert_eq!(after.background, Paper::Image("AutoPlay\\Images\\large.png".into()));
    assert_eq!(after.get(frame).unwrap().placement.size, Size::new(1.5, 1.5));
    let read = app.borrow_mut().editor.images.get("AutoPlay\\Images\\large.png").unwrap();
    assert_eq!(read.own_size, (1000, 700));
    undo(&mut h);
    assert_eq!(shown(&app), before, "one step");
}
