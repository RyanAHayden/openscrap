//! Photo, Embellishment and Paper Scrap Properties driven in the app's window: each field of both
//! tabs and of Shadow Settings, then OK, Undo, Cancel, and what a save keeps. The rules are in
//! research/picture-properties.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::recent::Recent;
use openscrap::app::{App, object, save};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{
    AdjustColour, Crop, Item, ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, Shadow,
    ShadowStyle, Size, TextItem,
};
use openscrap::project::{Document, Image, ObjectBody, PictureKind};

const RED: [u8; 3] = [200, 30, 30];
const GREEN: [u8; 3] = [30, 160, 60];
const BLUE: [u8; 3] = [40, 60, 200];
/// Where the photo of most tests is.
const PLACE: Placement = Placement::new(1.0, 1.0, 3.0, 2.0);

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With a gallery of the user's own, and a folder of their pictures.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-properties-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        let gallery = folder.content().join("Gallery/Images");
        for (file, (width, height), colour) in [
            ("Embellishments/Buttons/button.png", (60, 40), RED),
            ("Paper Scraps/Brick/brick.png", (100, 100), GREEN),
        ] {
            let to = gallery.join(file);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            image::RgbImage::from_pixel(width, height, image::Rgb(colour)).save(to).unwrap();
        }
        // Its left half is kept.
        let shapes = gallery.join("Shapes/Plain");
        fs::create_dir_all(&shapes).unwrap();
        let half = |x: u32, _: u32| image::Luma([if x < 40 { 255 } else { 0 }]);
        image::GrayImage::from_fn(80, 50, half).save(shapes.join("half.png")).unwrap();
        fs::create_dir_all(folder.pictures()).unwrap();
        // Left half red, right half blue.
        let halves = |x: u32, _: u32| image::Rgb(if x < 150 { RED } else { BLUE });
        let beach = image::RgbImage::from_fn(300, 200, halves);
        beach.save(folder.pictures().join("beach.png")).unwrap();
        let tall = image::RgbImage::from_pixel(100, 400, image::Rgb(GREEN));
        tall.save(folder.pictures().join("tall.png")).unwrap();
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

    fn beach(&self) -> String {
        self.pictures().join("beach.png").to_str().unwrap().to_string()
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

    /// The app on a page with the photo, selected.
    fn photo(&self) -> RefCell<App> {
        self.of(PictureKind::Photo)
    }

    /// The same with an item of this kind. Its picture is in the scrapbook, as the app puts it.
    fn of(&self, kind: PictureKind) -> RefCell<App> {
        let app = self.app(Page::new(Size::new(8.0, 8.0)));
        let id = app.borrow_mut().editor.add_picture(kind, Path::new(&self.beach()), None).unwrap();
        app.borrow_mut().editor.page.resize(id, PLACE.size).unwrap();
        app.borrow_mut().editor.page.move_to(id, PLACE.x, PLACE.y).unwrap();
        let mut h = harness(&app);
        key(&mut h, Modifiers::COMMAND, Key::S);
        drop(h);
        self.reopen(&app);
        app
    }

    /// Show the scrapbook on the disk, with its item selected.
    fn reopen(&self, app: &RefCell<App>) {
        let again = Editor::open(&self.book().join("Mine.sbm"), Extras::none()).unwrap();
        let editor = &mut app.borrow_mut().editor;
        editor.show_instead(again);
        let id = editor.page.ids()[0];
        editor.select(vec![id]);
    }

    /// The picture objects of the scrapbook on the disk.
    fn saved(&self) -> Vec<Image> {
        let document = Document::read(&self.book().join("Mine.sbm")).unwrap();
        let objects = document.pages.into_iter().flat_map(|page| page.objects);
        let images = objects.filter_map(|object| match object.body {
            ObjectBody::Picture(picture) => Some(picture.image),
            _ => None,
        });
        images.collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn page(kind: ItemKind) -> Page {
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.add(kind, PLACE);
    page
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

fn tab(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::Tab, name).click();
    h.run();
}

fn tick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::CheckBox, name).click();
    h.run();
}

/// Whether there is such a checkbox that can be ticked, and is.
fn ticked(h: &Harness<'_>, name: &str) -> Option<bool> {
    let found = h.query_by_role_and_label(Role::CheckBox, name)?;
    let node = found.accesskit_node();
    (!node.is_disabled()).then_some(node.toggled() == Some(Toggled::True))
}

fn pick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
}

/// Type this in the number beside a slider: of the window on top, when two have such a one.
fn number(h: &mut Harness<'_>, name: &str, value: &str) {
    let fields = h.query_all_by_role_and_label(Role::SpinButton, name);
    fields.last().unwrap_or_else(|| panic!("no number {name}")).click();
    h.run();
    key(h, Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(value.to_string()));
    h.run();
    key(h, Modifiers::NONE, Key::Tab);
}

fn undo(h: &mut Harness<'_>) {
    key(h, Modifiers::COMMAND, Key::Z);
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::Tab, "Advanced").is_some()
}

/// Object > Properties, with its shortcut.
fn open(h: &mut Harness<'_>) {
    key(h, Modifiers::COMMAND, Key::Enter);
    assert!(is_open(h));
}

fn shown(app: &RefCell<App>) -> Page {
    app.borrow().editor.page.clone()
}

fn item(app: &RefCell<App>) -> Item {
    app.borrow().editor.page.items().last().unwrap().clone()
}

/// Save, and check that the item is there again as it is shown.
fn save_and_reopen(h: &mut Harness<'_>, app: &RefCell<App>, folder: &Folder) {
    key(h, Modifiers::COMMAND, Key::S);
    assert!(!app.borrow().editor.changed(), "saved");
    let again = Editor::open(&folder.book().join("Mine.sbm"), Extras::none()).unwrap();
    let (back, now) = (again.page.items().last().unwrap().clone(), item(app));
    assert_eq!(back.kind, now.kind);
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} is not {b}: {back:?}, {now:?}");
    let (a, b) = (&back.look, &now.look);
    for (a, b) in [
        (back.placement.x, now.placement.x),
        (back.placement.y, now.placement.y),
        (back.placement.size.width, now.placement.size.width),
        (back.placement.size.height, now.placement.size.height),
        (a.crop.x, b.crop.x),
        (a.crop.y, b.crop.y),
        (a.crop.width, b.crop.width),
        (a.crop.height, b.crop.height),
        (a.opacity, b.opacity),
        (a.shadow.style.angle, b.shadow.style.angle),
        (a.shadow.style.distance, b.shadow.style.distance),
        (a.shadow.style.blur, b.shadow.style.blur),
        (a.adjust.hue, b.adjust.hue),
        (a.adjust.saturation, b.adjust.saturation),
        (a.adjust.lightness, b.adjust.lightness),
    ] {
        near(a, b);
    }
    let rest = |look: &PictureLook| {
        let shadow = (look.shadow.enabled, look.shadow.global, look.shadow.style.colour);
        let adjust = look.adjust;
        let adjust = (adjust.enabled, adjust.hue_relative, adjust.saturation_relative);
        (shadow, adjust, look.shape.clone(), look.eraser.clone(), look.flip_x, look.flip_y)
    };
    assert_eq!(rest(a), rest(b));
}

fn drag(h: &mut Harness<'_>, from: Pos2, to: Pos2, modifiers: Modifiers) {
    h.event_modifiers(egui::Event::PointerMoved(from), modifiers);
    h.run();
    for (pressed, at) in [(true, from), (false, to)] {
        h.event_modifiers(egui::Event::PointerMoved(at), modifiers);
        h.run();
        h.event_modifiers(
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers,
            },
            modifiers,
        );
        h.run();
    }
}

/// Where the whole beach is in the preview: it is under its name, 214 high with 16 of room.
fn beach_in_preview(h: &Harness<'_>) -> Rect {
    let top = h.get_by_label("Preview").rect().bottom();
    let below = h.get_by_role_and_label(Role::Button, "Crop").rect().top();
    let middle = egui::pos2(500.0, (top + below) / 2.0);
    Rect::from_center_size(middle, vec2(182.0 * 1.5, 182.0))
}

fn about(a: f64, b: f64) {
    assert!((a - b).abs() < 0.02, "{a} is not about {b}");
}

#[test]
fn every_field_of_a_photo_is_changed_in_one_step() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    let before = shown(&app);
    for button in ["Cancel", "OK"] {
        open(&mut h);
        assert!(ticked(&h, "Invert shape").is_none(), "greyed without a shape");
        number(&mut h, "Transparency:", "30");
        // There is no shape yet, so it is asked for.
        tick(&mut h, "Custom shape");
        assert!(!is_open(&h));
        press(&mut h, "Cancel");
        assert_eq!(ticked(&h, "Custom shape"), Some(false));
        press(&mut h, "Select...");
        pick(&mut h, "half");
        press(&mut h, "OK");
        assert_eq!(ticked(&h, "Custom shape"), Some(true));
        tick(&mut h, "Invert shape");
        tick(&mut h, "Shadow");
        press(&mut h, "Settings...");
        for (name, value) in
            [("Angle:", "90"), ("Distance:", "20"), ("Transparency:", "50"), ("Blur:", "4")]
        {
            number(&mut h, name, value);
        }
        tick(&mut h, "Global");
        press(&mut h, "OK");
        tab(&mut h, "Advanced");
        tick(&mut h, "Adjust color");
        for (name, value) in [("Hue:", "20"), ("Saturation:", "10"), ("Lightness:", "5")] {
            number(&mut h, name, value);
        }
        assert_eq!(shown(&app), before, "nothing changes before OK");
        let copied = folder.book().join("Resources/AutoPlay/Images/half.png");
        assert!(!copied.exists());
        press(&mut h, button);
        assert!(!is_open(&h));
        assert_eq!(copied.exists(), button == "OK");
        if button == "Cancel" {
            assert_eq!(shown(&app), before);
            assert!(!app.borrow().editor.can_undo());
        }
    }
    let style = ShadowStyle {
        angle: 90.0,
        distance: 0.1,
        blur: 0.02,
        colour: Rgba { a: 127, ..Rgba::BLACK },
    };
    let expected = PictureLook {
        opacity: 178.0 / 255.0,
        shape: Some(Mask { source: "AutoPlay\\Images\\half.png".into(), invert: true }),
        shadow: Shadow { enabled: true, global: false, style },
        adjust: AdjustColour {
            enabled: true,
            hue: 20.0 / 360.0,
            saturation: 0.1,
            lightness: 0.05,
            ..AdjustColour::default()
        },
        ..PictureLook::default()
    };
    assert_eq!(item(&app).look, expected);
    assert_eq!(item(&app).placement, PLACE);
    save_and_reopen(&mut h, &app, &folder);
    let image = &folder.saved()[0];
    assert_eq!((image.apply_shape, image.invert_shape), (true, true));
    assert_eq!((image.shape_file.as_str(), image.alpha), ("AutoPlay\\Images\\half.png", 178.0));
    let size = image.shape_transforms.as_ref().map(|t| (t.source_width, t.source_height));
    assert_eq!(size, Some((Some(80.0), Some(50.0))), "the shape picture's size");

    open(&mut h);
    tick(&mut h, "Custom shape");
    press(&mut h, "OK");
    assert_eq!(item(&app).look.shape, None);
    save_and_reopen(&mut h, &app, &folder);
    assert!(!folder.saved()[0].apply_shape);

    // OK with nothing changed is no step.
    open(&mut h);
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(!is_open(&h), "Enter is OK");
    undo(&mut h);
    assert_eq!(item(&app).look, expected);
    undo(&mut h);
    assert_eq!(shown(&app), before, "each OK was one step");
}

#[test]
fn crop_keeps_what_is_in_the_box() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    open(&mut h);
    assert!(ticked(&h, "Keep aspect").is_none());
    press(&mut h, "Crop");
    assert_eq!(ticked(&h, "Keep aspect"), Some(true));
    let transparency = h.get_by_role_and_label(Role::SpinButton, "Transparency:");
    assert!(transparency.accesskit_node().is_disabled());
    let picture = beach_in_preview(&h);
    // The top handle, down a quarter: the right side comes along.
    let top = picture.center_top();
    drag(&mut h, top, top + vec2(0.0, picture.height() / 4.0), Modifiers::NONE);
    press(&mut h, "OK");
    let Crop { x, y, width, height } = item(&app).look.crop;
    about(x, 0.0);
    about(y, 0.25);
    about(width, 0.75);
    assert!((width - height).abs() < 1e-9 && (y + height - 1.0).abs() < 1e-9);
    assert_eq!(item(&app).placement, PLACE, "the frame stays");
    save_and_reopen(&mut h, &app, &folder);

    // Ctrl moves the box from anywhere, and its wheel makes it smaller about its middle.
    open(&mut h);
    press(&mut h, "Crop");
    let corner = picture.right_top() + vec2(-4.0, 4.0);
    drag(&mut h, corner, corner + vec2(picture.width() / 8.0, 0.0), Modifiers::COMMAND);
    h.hover_at(picture.center());
    h.run();
    h.event_modifiers(
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: vec2(0.0, -2.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::COMMAND,
        },
        Modifiers::COMMAND,
    );
    h.run();
    press(&mut h, "OK");
    let smaller = item(&app).look.crop;
    about(smaller.width, 0.75 / 1.05 / 1.05);
    about(smaller.x + smaller.width / 2.0, 0.375 + 0.125);

    // Without Keep aspect one side moves alone. The frame takes the box's shape, inside the old.
    undo(&mut h);
    undo(&mut h);
    open(&mut h);
    press(&mut h, "Crop");
    tick(&mut h, "Keep aspect");
    let right = picture.right_center();
    drag(&mut h, right, right - vec2(picture.width() / 2.0, 0.0), Modifiers::NONE);
    press(&mut h, "OK");
    let now = item(&app);
    about(now.look.crop.width, 0.5);
    assert_eq!((now.look.crop.x, now.look.crop.height), (0.0, 1.0));
    let Size { width, height } = now.placement.size;
    assert!((width - 3.0 * now.look.crop.width).abs() < 1e-9 && height == 2.0);
    let (a, b) = (now.placement.centre(), PLACE.centre());
    assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9);
    save_and_reopen(&mut h, &app, &folder);
}

#[test]
fn another_picture_fills_the_frame() {
    let folder = Folder::new();
    let app = folder.photo();
    let id = app.borrow().editor.page.ids()[0];
    let mut look = item(&app).look;
    look.eraser = Some(Mask { source: "none.png".into(), invert: false });
    app.borrow_mut().editor.page.set_look(id, look).unwrap();
    let mut h = harness(&app);
    open(&mut h);
    press(&mut h, "Change Picture...");
    press(&mut h, "Cancel");
    assert!(is_open(&h));
    press(&mut h, "Change Picture...");
    pick(&mut h, "tall.png");
    press(&mut h, "OK");
    let before = shown(&app);
    press(&mut h, "OK");
    let now = item(&app);
    assert_eq!(now.kind, ItemKind::Photo { source: "AutoPlay\\Images\\tall.png".into() });
    assert_eq!((now.placement, now.look.eraser), (PLACE, None));
    let crop = now.look.crop;
    assert!((crop.height - 1.0 / 6.0).abs() < 1e-9 && crop.width == 1.0, "{crop:?}");
    save_and_reopen(&mut h, &app, &folder);
    undo(&mut h);
    assert_eq!(shown(&app), before);
}

#[test]
fn global_shadows_share_their_settings() {
    let folder = Folder::new();
    let mut two = page(ItemKind::Photo { source: folder.beach() });
    let other = two.add(ItemKind::Photo { source: folder.beach() }, PLACE);
    let app = folder.app(two);
    let first = app.borrow().editor.page.ids()[0];
    app.borrow_mut().editor.select(vec![first]);
    let mut h = harness(&app);
    let before = shown(&app);
    open(&mut h);
    press(&mut h, "Settings...");
    number(&mut h, "Distance:", "30");
    h.get_by_role(Role::ColorWell).click();
    h.run();
    number(&mut h, "Red", "200");
    key(&mut h, Modifiers::NONE, Key::Escape);
    // The dial: light from the left is 270.
    let dial = h.get_by_role_and_label(Role::Slider, "Angle dial").rect();
    drag(&mut h, dial.center(), dial.left_center() + vec2(3.0, 0.0), Modifiers::NONE);
    press(&mut h, "OK");
    // Opened again before the OK of Properties, it still has them.
    press(&mut h, "Settings...");
    press(&mut h, "OK");
    press(&mut h, "OK");
    let now = shown(&app);
    let style = now.global_shadow;
    assert_eq!((style.angle, style.distance), (270.0, 0.15));
    assert_eq!(style.colour, Rgba { r: 200, g: 0, b: 0, a: 191 });
    for id in [first, other] {
        let shadow = now.get(id).unwrap().look.shadow;
        assert_eq!(shadow, Shadow { enabled: false, global: true, style });
    }
    // Cancel there leaves the shadow as it was.
    open(&mut h);
    press(&mut h, "Settings...");
    number(&mut h, "Blur:", "20");
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(is_open(&h));
    press(&mut h, "OK");
    assert_eq!(shown(&app), now);
    undo(&mut h);
    assert_eq!(shown(&app), before);
}

#[test]
fn absolute_hue_and_saturation() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    open(&mut h);
    tab(&mut h, "Advanced");
    assert!(ticked(&h, "Relative hue").is_none(), "greyed until Adjust color is ticked");
    tick(&mut h, "Adjust color");
    number(&mut h, "Hue:", "-90");
    number(&mut h, "Saturation:", "-40");
    tick(&mut h, "Relative hue");
    tick(&mut h, "Relative saturation");
    press(&mut h, "OK");
    let expected = AdjustColour {
        enabled: true,
        hue: 0.75,
        hue_relative: false,
        saturation: 0.0,
        saturation_relative: false,
        lightness: 0.0,
    };
    assert_eq!(item(&app).look.adjust, expected);
    save_and_reopen(&mut h, &app, &folder);
}

#[test]
fn an_embellishment_and_a_paper_scrap_have_what_the_original_gives_them() {
    let folder = Folder::new();
    for (kind, title, crop, shape) in [
        (PictureKind::Embellishment, "Embellishment Properties", true, false),
        (PictureKind::PaperScrap, "Paper Scrap Properties", false, true),
    ] {
        let app = folder.of(kind);
        let mut h = harness(&app);
        open(&mut h);
        assert_eq!(h.query_by_role_and_label(Role::Button, "Crop").is_some(), crop, "{title}");
        for name in ["Custom shape", "Invert shape"] {
            assert_eq!(h.query_by_role_and_label(Role::CheckBox, name).is_some(), shape);
        }
        number(&mut h, "Transparency:", "50");
        tick(&mut h, "Shadow");
        if shape {
            tick(&mut h, "Custom shape");
            pick(&mut h, "half");
            press(&mut h, "OK");
        }
        tab(&mut h, "Advanced");
        tick(&mut h, "Adjust color");
        press(&mut h, "OK");
        let look = item(&app).look;
        assert_eq!((look.opacity, look.shadow.enabled), (127.0 / 255.0, true));
        assert_eq!((look.adjust.enabled, look.shape.is_some()), (true, shape));
        save_and_reopen(&mut h, &app, &folder);
        if shape {
            // A shape that is turned off is still named in the file.
            folder.reopen(&app);
            h.run();
            open(&mut h);
            tick(&mut h, "Custom shape");
            press(&mut h, "OK");
            save_and_reopen(&mut h, &app, &folder);
            let image = &folder.saved()[0];
            assert_eq!((image.apply_shape, image.shape_file.is_empty()), (false, false));
        }
        fs::remove_dir_all(folder.book()).unwrap();
    }
}

#[test]
fn a_new_picture_shows_its_properties_first() {
    let folder = Folder::new();
    let app = folder.app(Page::new(Size::new(8.0, 8.0)));
    let mut h = harness(&app);
    for button in ["Cancel", "OK"] {
        assert!(object::PHOTO.run(&mut app.borrow_mut()));
        h.run();
        pick(&mut h, "beach.png");
        press(&mut h, "OK");
        assert!(is_open(&h));
        assert!(shown(&app).is_empty(), "not on the page before OK");
        number(&mut h, "Transparency:", "50");
        tick(&mut h, "Shadow");
        press(&mut h, button);
        assert_eq!(shown(&app).len(), usize::from(button == "OK"));
    }
    let added = item(&app);
    assert_eq!(added.kind, ItemKind::Photo { source: "AutoPlay\\Images\\beach.png".into() });
    assert_eq!(added.placement, Placement::new(0.0, 0.0, 1.5, 1.0));
    assert_eq!((added.look.opacity, added.look.shadow.enabled), (127.0 / 255.0, true));
    assert_eq!(app.borrow().editor.selected, Some(added.id));
    save_and_reopen(&mut h, &app, &folder);
    undo(&mut h);
    assert!(shown(&app).is_empty(), "one step");
}

#[test]
fn a_double_click_opens_it_and_a_text_or_a_locked_picture_has_none() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    let at = app.borrow().editor.to_screen((2.0, 2.0));
    for _ in 0..2 {
        h.hover_at(at);
        h.drag_at(at);
        h.drop_at(at);
        h.step();
    }
    h.run();
    assert!(is_open(&h));
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!is_open(&h), "Escape is Cancel");

    let photo = app.borrow().editor.page.ids()[0];
    let editor = &mut app.borrow_mut().editor;
    assert_eq!(editor.picture_selected(), Some(photo));
    editor.page.set_locked(photo, true);
    assert_eq!(editor.picture_selected(), None);
    let text = editor.page.add(ItemKind::Text(TextItem::caption("Summer")), PLACE);
    let plain = editor.page.add(ItemKind::Paper { paper: Paper::Solid(Rgba::BLACK) }, PLACE);
    for id in [text, plain] {
        editor.select(vec![id]);
        assert_eq!(editor.picture_selected(), None);
    }
    editor.deselect();
    assert_eq!(editor.picture_selected(), None);
}

#[test]
fn a_file_that_is_gone_is_told_and_changes_nothing() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    let before = shown(&app);
    open(&mut h);
    press(&mut h, "Change Picture...");
    pick(&mut h, "tall.png");
    press(&mut h, "OK");
    fs::remove_file(folder.pictures().join("tall.png")).unwrap();
    press(&mut h, "OK");
    assert!(h.query_by_label_contains("The picture could not be changed.").is_some());
    press(&mut h, "OK");
    assert!(is_open(&h));
    press(&mut h, "Cancel");
    assert_eq!(shown(&app), before);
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

/// Pictures to look at: `target/tmp/picture-properties-shots`. The preview is checked in them.
#[test]
fn the_windows_are_drawn() {
    let Some(made) = graphics() else { return };
    let folder = Folder::new();
    let app = folder.photo();
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("picture-properties-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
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
    open(&mut h);
    let place = beach_in_preview(&h);
    let (left, right) = (place.left_center() + vec2(40.0, 0.0), place.right_center());
    let right = right - vec2(40.0, 0.0);
    let plain = shot(&mut h, "photo");
    near(&plain, left, RED);
    near(&plain, right, BLUE);
    tick(&mut h, "Shadow");
    number(&mut h, "Transparency:", "50");
    shot(&mut h, "shadow");
    number(&mut h, "Transparency:", "0");
    press(&mut h, "Select...");
    shot(&mut h, "select-shape");
    pick(&mut h, "half");
    press(&mut h, "OK");
    // The shape is read beside the window.
    let until = Instant::now() + Duration::from_secs(60);
    let shaped = loop {
        let shaped = shot(&mut h, "shape");
        let cut = shaped.get_pixel(right.x as u32, right.y as u32).0;
        if cut[0] == cut[1] && cut[1] == cut[2] {
            break shaped;
        }
        assert!(Instant::now() < until, "the checkers never show: {cut:?}");
        std::thread::sleep(Duration::from_millis(5));
        h.run();
    };
    near(&shaped, left, RED);
    press(&mut h, "Settings...");
    shot(&mut h, "shadow-settings");
    press(&mut h, "Cancel");
    tick(&mut h, "Custom shape");
    press(&mut h, "Crop");
    let corner = place.right_bottom();
    drag(&mut h, corner, corner - vec2(80.0, 60.0), Modifiers::NONE);
    shot(&mut h, "crop");
    tab(&mut h, "Advanced");
    tick(&mut h, "Adjust color");
    number(&mut h, "Hue:", "120");
    let green = shot(&mut h, "advanced").get_pixel(left.x as u32, left.y as u32).0;
    assert!(green[1] > 150 && green[0] < 80, "red is green now: {green:?}");
}

/// Other programs can hold a frame up, not in each of a few tries.
const TRIES: usize = if cfg!(debug_assertions) { 2 } else { 5 };

/// How long this thread has worked, without the times it waited; `None` where that is not told.
fn worked() -> Option<Duration> {
    let times = fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(Duration::from_nanos(times.split_whitespace().next()?.parse().ok()?))
}

/// How long this takes. In a debug build only this thread's own work counts, where that is known: a
/// frame can also wait for the preview's first drawing with a new renderer, and a graphics driver
/// that draws on the processor needs long for that. It says nothing about reading the shape.
fn time_of(work: impl FnOnce()) -> Duration {
    let own = || if cfg!(debug_assertions) { worked() } else { None };
    let (from, before) = (Instant::now(), own());
    work();
    match (before, own()) {
        (Some(before), Some(after)) => after - before,
        _ => from.elapsed(),
    }
}

/// The Properties window a shape is picked in.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shaping {
    Photo,
    PaperScrap,
    NewPhoto,
}

/// When OK is pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pressed {
    /// Once the preview is cut by the shape.
    Shown,
    /// In the first frames, while the shape is still being read.
    AtOnce,
}

/// Open that window on the beach.
fn open_for(h: &mut Harness<'_>, app: &RefCell<App>, window: Shaping) {
    if window == Shaping::NewPhoto {
        assert!(object::PHOTO.run(&mut app.borrow_mut()));
        h.run();
        pick(h, "beach.png");
        press(h, "OK");
        assert!(is_open(h));
    } else {
        open(h);
    }
}

/// Pick this shape, and go on without waiting for it.
fn pick_shape(h: &mut Harness<'_>, name: &str) {
    press(h, "Select...");
    pick(h, name);
    press_soon(h);
}

/// OK, and a few frames.
fn press_soon(h: &mut Harness<'_>) {
    h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
    for _ in 0..3 {
        h.step();
    }
}

/// Whether the beach in this place shows only its red left, or with `invert` only its blue right.
fn is_cut(h: &mut Harness<'_>, place: Rect, invert: bool) -> bool {
    let picture = h.render().unwrap();
    let at = |share: f32| {
        let at = place.left_center() + vec2(place.width() * share, 0.0);
        picture.get_pixel(at.x as u32, at.y as u32).0
    };
    let (left, right) = (at(0.15), at(0.87));
    let gone = |[r, g, b, _]: [u8; 4]| r.min(g).min(b) > 200;
    if invert {
        gone(left) && right[2] > 150 && right[0] < 80
    } else {
        gone(right) && left[0] > 150 && left[1] < 80
    }
}

/// From OK until the page shows the picture cut by its new shape, no frame waits for the shape: its
/// file is not read again.
#[test]
fn ok_with_a_large_shape_does_not_hold_the_window_up() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    // A debug build is many times slower: there no frame may take a quarter of what reading a
    // smaller one takes.
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    // Its left half is kept. A little noise, so that the file is as long as a real one.
    let grain = |x: u32, y: u32| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        let noise = (mixed.wrapping_mul(0x85eb_ca6b) >> 29) as u8;
        image::Luma([if x < width / 2 { 255 - noise } else { noise }])
    };
    image::GrayImage::from_fn(width, height, grain).save(&large).unwrap();
    let reading = time_of(|| drop(openscrap::page_render::read_mask(&large, false).unwrap()));
    let most = if cfg!(debug_assertions) { reading / 4 } else { Duration::from_millis(16) };
    let mut slow = Vec::new();
    for (window, pressed, invert) in [
        (Shaping::Photo, Pressed::Shown, false),
        (Shaping::Photo, Pressed::AtOnce, true),
        (Shaping::PaperScrap, Pressed::Shown, true),
        (Shaping::PaperScrap, Pressed::AtOnce, false),
        (Shaping::NewPhoto, Pressed::Shown, false),
        (Shaping::NewPhoto, Pressed::AtOnce, false),
    ] {
        let mut longest = Vec::new();
        for _ in 0..TRIES {
            let Some(made) = graphics() else { return };
            let folder = Folder::new();
            fs::copy(&large, folder.content().join("Gallery/Images/Shapes/Plain/large.jpg"))
                .unwrap();
            let app = match window {
                Shaping::Photo => folder.photo(),
                Shaping::PaperScrap => folder.of(PictureKind::PaperScrap),
                Shaping::NewPhoto => folder.app(Page::new(Size::new(8.0, 8.0))),
            };
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            let mut h = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_max_steps(200)
                .with_step_dt(1.0 / 60.0)
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
                .build_ui(|ui| app.borrow_mut().ui(ui));
            h.run();
            open_for(&mut h, &app, window);
            pick_shape(&mut h, "large");
            if invert {
                h.get_by_role_and_label(Role::CheckBox, "Invert shape").click();
                h.step();
            }
            let until = Instant::now() + Duration::from_secs(120);
            let preview = {
                let top = h.get_by_label("Preview").rect().bottom();
                let below = h.get_by_role_and_label(Role::Button, "Change Picture...").rect().top();
                let middle = egui::pos2(500.0, (top + below) / 2.0);
                Rect::from_center_size(middle, vec2(182.0 * 1.5, 182.0))
            };
            while pressed == Pressed::Shown && !is_cut(&mut h, preview, invert) {
                assert!(Instant::now() < until, "{window:?}: the preview is never cut");
                std::thread::sleep(Duration::from_millis(5));
                h.step();
            }
            h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
            let mut most_of_all = Duration::ZERO;
            loop {
                most_of_all = most_of_all.max(time_of(|| h.step()));
                if !is_open(&h) {
                    let Placement { x, y, size, .. } = item(&app).placement;
                    let editor = &app.borrow().editor;
                    let corners = [(x, y), (x + size.width, y + size.height)];
                    let [from, to] = corners.map(|at| editor.to_screen(at));
                    if is_cut(&mut h, Rect::from_min_max(from, to), invert) {
                        break;
                    }
                }
                assert!(Instant::now() < until, "{window:?}: the page never shows the shape");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);
            let shape = Mask { source: "AutoPlay\\Images\\large.jpg".into(), invert };
            assert_eq!(item(&app).look.shape, Some(shape));
        }
        let best = *longest.iter().min().unwrap();
        println!(
            "{window:?} {pressed:?}: longest frame {best:?} of {longest:?}; reading {reading:?}"
        );
        if best >= most {
            slow.push((window, pressed, best));
        }
    }
    assert!(slow.is_empty(), "longer than {most:?}: {slow:?}");
}

/// A large shape whose end is missing looks like a picture until it is read. OK tells it, whether it
/// was read by then or not. The window stays and the page is as it was.
#[test]
fn a_large_broken_shape_is_told_at_ok() {
    let folder = Folder::new();
    let broken = folder.content().join("Gallery/Images/Shapes/Plain/broken.png");
    let noise = |x: u32, y: u32| {
        let mixed = (x ^ (y << 11)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        image::Luma([(mixed.wrapping_mul(0x85eb_ca6b) >> 24) as u8])
    };
    image::GrayImage::from_fn(1200, 800, noise).save(&broken).unwrap();
    let bytes = fs::read(&broken).unwrap();
    fs::write(&broken, &bytes[..bytes.len() / 2]).unwrap();
    let app = folder.photo();
    let mut h = harness(&app);
    let before = shown(&app);
    open(&mut h);
    pick_shape(&mut h, "broken");
    // The second time it was read before.
    for _ in 0..2 {
        press_soon(&mut h);
        let until = Instant::now() + Duration::from_secs(60);
        while h.query_by_label_contains("The picture could not be changed.").is_none() {
            assert!(Instant::now() < until, "it is never told");
            std::thread::sleep(Duration::from_millis(5));
            h.step();
        }
        press(&mut h, "OK");
        assert!(is_open(&h));
        assert_eq!(shown(&app), before);
    }
    // Without the shape there is nothing to wait for.
    tick(&mut h, "Custom shape");
    press(&mut h, "OK");
    assert!(!is_open(&h));
}

/// Another shape took the file's place after it was read: OK reads it again. A photo that is its own
/// shape is kept, too.
#[test]
fn a_shape_that_changed_is_read_again_at_ok() {
    let folder = Folder::new();
    let file = folder.content().join("Gallery/Images/Shapes/Plain/own.png");
    fs::copy(folder.beach(), &file).unwrap();
    let app = folder.photo();
    let mut h = harness(&app);
    open(&mut h);
    pick_shape(&mut h, "own");
    fs::remove_file(&file).unwrap();
    image::GrayImage::from_pixel(900, 700, image::Luma([255])).save(&file).unwrap();
    press_soon(&mut h);
    let until = Instant::now() + Duration::from_secs(60);
    while is_open(&h) {
        assert!(Instant::now() < until, "it waits for ever");
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
    let shape = item(&app).look.shape.unwrap();
    let read = app.borrow_mut().editor.images.mask(&shape).unwrap();
    assert_eq!((read.width, read.height), (900, 700));

    // The photo's own file as its shape: the scrapbook has it once, and both are there.
    fs::copy(folder.beach(), &file).unwrap();
    open(&mut h);
    pick_shape(&mut h, "own");
    press(&mut h, "OK");
    let look = item(&app).look;
    let ItemKind::Photo { source } = item(&app).kind else { panic!() };
    let editor = &mut app.borrow_mut().editor;
    let (photo, mask) = (editor.images.get(&source), editor.images.mask(&look.shape.unwrap()));
    assert_eq!(photo.unwrap().data.data.data()[..3], RED);
    let [r, g, b, _] = mask.unwrap().data.data.data()[..4] else { panic!() };
    assert!(r == g && g == b);
}
