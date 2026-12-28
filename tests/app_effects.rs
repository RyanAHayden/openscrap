//! The Effects menu and the Image Effects window, driven in the app's window: when each item is
//! lit, what it does to the page and to the picture files, and what a save keeps. The rules are in
//! research/effects.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use image::{ColorType, Rgba, RgbaImage};
use openscrap::app::commands::Command;
use openscrap::app::image_effects::Effects;
use openscrap::app::{App, effects};
use openscrap::editor::Editor;
use openscrap::effects::basic;
use openscrap::features::Extras;
use openscrap::model::{
    AdjustColour, Crop, Item, ItemKind, Page, Paper, PictureLook, Placement, Rgba as Colour, Size,
    TextItem,
};

const WORKING: &str = "Processing image...";
const REFUSED: &str = "This effect cannot be applied to images containing transparency.";
const NO_SETTINGS: &str = "There are no settings for this effect.";

/// The menu's items that work, but for Advanced.
const DIRECT: [&Command; 15] = [
    &effects::REMOVE_SCRATCHES,
    &effects::FLIP_HORIZONTAL,
    &effects::FLIP_VERTICAL,
    &effects::ADJUST_COLOR,
    &effects::GRAYSCALE,
    &effects::SEPIA,
    &effects::BLUR,
    &effects::SHARPEN,
    &effects::CRACKLE,
    &effects::EMBOSS,
    &effects::GAUZE,
    &effects::MOSAIC,
    &effects::OIL_PAINTING,
    &effects::SOLARIZE,
    &effects::WATERCOLOR,
];

/// Every effect of the window with its settings at first: a number, yes or no for a checkbox, the
/// word a list shows, or a colour (research/ui-inventory.md section 5).
const WINDOW: [(&str, &str); 31] = [
    ("Blur", "Filter size=8, Intensity=57"),
    ("Brightness/Contrast", "Brightness=0, Contrast=0"),
    ("Crackle", "Depth=50, Mode=2"),
    ("Edge Detector", "Detail=3, Low=50, High=80"),
    ("Elliptical", "X Radius=100, Y Radius=100, X Offset=0, Y Offset=0, Mode=Horizontal"),
    ("Emboss", "Light angle=45, Light height=35, Depth=7"),
    ("Gaussian Noise", "Intensity=2000, Monochromatic=yes"),
    ("Gauze", "Blur=50, Sharpen=60, Clarity=50, Mode=Full Color"),
    ("Grayscale", ""),
    ("Halftone", "Dot size=3, Smooth dots=yes"),
    ("Lens", "Max radius=100, X Center offset=0, Y Center offset=0"),
    ("Mosaic", "Square size=15"),
    ("Motion Blur", "Style=Linear, Angle=45, Distance=5, Blur steps=5"),
    ("Negative Noise", "Intensity=1000, Monochromatic=yes"),
    ("Offset", "X Offset=50, Y Offset=50, Mode=Wrap Both"),
    ("Oil Painting", "Brush size=5, Density=128, Blend edges=yes"),
    ("Perlin", "Amount=10, X Scale=15, Y Scale=15"),
    ("Pinch", "Max radius=100, Intensity=10, X Center offset=0, Y Center offset=0"),
    ("Random", "Amount=5"),
    ("Remove Scratches", "Filter size=7, Detail=50, Blend percent=100"),
    ("Scribble", "Mode=0, Line darkness=90, Filter first=no"),
    ("Sepia", "Tint color=colour"),
    ("Sharpen", "Filter size=3, Intensity=20"),
    ("Solarize", ""),
    ("Spin", "Max radius=150, Angle offset=45, X Center offset=0, Y Center offset=0"),
    ("Spin Wave", "Max radius=350, Angle offset=45, Waves=3, X Center offset=0, Y Center offset=0"),
    ("Stipple", "Spot size=50, Filter=0, Noise first=yes"),
    ("Tint", "Tint=0"),
    ("Uniform Noise", "Intensity=500, Monochromatic=yes"),
    ("Watercolor", "Blur=50, Increase contrast=no, Lighten image=no"),
    ("Wow", "Style=Wow, Max radius=500"),
];

/// A scrapbook's folder with two pictures, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-app-effects-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(folder.pictures()).unwrap();
        solid().save(folder.pictures().join("beach.png")).unwrap();
        faded().save(folder.pictures().join("charm.png")).unwrap();
        folder
    }

    fn pictures(&self) -> PathBuf {
        self.0.join("Resources/AutoPlay/Images")
    }

    fn file(&self) -> PathBuf {
        self.0.join("Mine.sbm")
    }

    /// The app on a saved scrapbook with this page, its last item selected.
    fn app(&self, page: Page) -> RefCell<App> {
        let editor = Editor::new(page, Extras::none());
        let bytes = editor.as_project().save_in(&self.0).unwrap().to_bytes();
        fs::write(self.file(), bytes).unwrap();
        let mut app = App::new(self.open());
        let id = *app.editor.page.ids().last().unwrap();
        app.editor.select(vec![id]);
        RefCell::new(app)
    }

    /// The scrapbook on the disk.
    fn open(&self) -> Editor {
        Editor::open(&self.file(), Extras::none()).unwrap()
    }

    fn photo(&self) -> RefCell<App> {
        self.app(page(photo()))
    }

    fn read(&self, name: &str) -> RgbaImage {
        image::open(self.pictures().join(name)).unwrap().into_rgba8()
    }

    /// The names of the pictures, in order.
    fn names(&self) -> Vec<String> {
        let there = fs::read_dir(self.pictures()).unwrap().flatten();
        let mut names: Vec<_> = there.map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A picture with something in it for every effect to change.
fn solid() -> RgbaImage {
    RgbaImage::from_fn(60, 40, |x, y| {
        let square = if (x / 6 + y / 6) % 2 == 0 { 90 } else { 0 };
        Rgba([(x * 4) as u8, (y * 4) as u8 + square, 200 - (x + y) as u8, 255])
    })
}

/// The same, see-through at the left.
fn faded() -> RgbaImage {
    let mut picture = solid();
    for (x, _, p) in picture.enumerate_pixels_mut() {
        p[3] = (x * 8).min(255) as u8;
    }
    picture
}

fn photo() -> ItemKind {
    ItemKind::Photo { source: "AutoPlay\\Images\\beach.png".into() }
}

fn charm() -> ItemKind {
    ItemKind::Embellishment { source: "AutoPlay\\Images\\charm.png".into() }
}

fn page(kind: ItemKind) -> Page {
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.add(kind, Placement::new(1.0, 1.0, 3.0, 2.0));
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

fn press(h: &mut Harness<'_>, button: &str) {
    top(h, button).click();
    h.run();
    wait(h);
}

/// The button that is on top: the toolbar has an Undo too.
fn top<'a>(h: &'a Harness<'_>, button: &'a str) -> egui_kittest::Node<'a> {
    let named = h.query_all_by_role_and_label(Role::Button, button).last();
    named.unwrap_or_else(|| panic!("no button {button}"))
}

fn can_press(h: &Harness<'_>, button: &str) -> bool {
    !top(h, button).accesskit_node().is_disabled()
}

/// Wait until the picture is worked out.
fn wait(h: &mut Harness<'_>) {
    let until = Instant::now() + Duration::from_secs(120);
    while h.query_by_label(WORKING).is_some() {
        assert!(Instant::now() < until, "never done");
        std::thread::sleep(Duration::from_millis(2));
        h.run();
    }
}

fn pick(h: &mut Harness<'_>, effect: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, effect).scroll_to_me();
    h.run();
    h.get_by_role_and_label(Role::ListBoxOption, effect).click();
    h.run();
}

fn picked(h: &Harness<'_>) -> String {
    let mut rows = h.query_all_by_role(Role::ListBoxOption);
    let row = rows.find(|row| row.accesskit_node().toggled() == Some(Toggled::True));
    row.unwrap().accesskit_node().label().unwrap()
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

/// Run a menu item, and wait for what it does.
fn run(h: &mut Harness<'_>, app: &RefCell<App>, command: &Command) {
    assert!(command.run(&mut app.borrow_mut()), "{} is lit", command.name);
    h.run();
    wait(h);
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::Button, "Apply").is_some()
}

fn item(app: &RefCell<App>) -> Item {
    app.borrow().editor.page.items().last().unwrap().clone()
}

fn source(item: &Item) -> String {
    match &item.kind {
        ItemKind::Photo { source } | ItemKind::Embellishment { source } => source.clone(),
        _ => panic!("no picture"),
    }
}

/// Save with the shortcut; the item that is there when it is opened again.
fn saved(h: &mut Harness<'_>, app: &RefCell<App>, folder: &Folder) -> Item {
    key(h, Modifiers::COMMAND, Key::S);
    assert!(!app.borrow().editor.changed(), "saved");
    folder.open().page.items().last().unwrap().clone()
}

#[test]
fn the_items_are_lit_for_a_photo_and_an_embellishment_only() {
    let folder = Folder::new();
    let lit = |app: &RefCell<App>| {
        let app = app.borrow();
        let lit = DIRECT.iter().chain([&&effects::ADVANCED]).filter(|c| c.enabled(&app)).count();
        assert!(lit == 0 || lit == 16, "all or none");
        lit > 0
    };
    assert!(lit(&folder.photo()));
    assert!(lit(&folder.app(page(charm()))));
    let red = Colour { r: 255, g: 0, b: 0, a: 255 };
    let scrap = Paper::Image("AutoPlay\\Images\\beach.png".into());
    for kind in [
        ItemKind::Text(TextItem::caption("Summer")),
        ItemKind::Paper { paper: scrap },
        ItemKind::Paper { paper: Paper::Solid(red) },
        ItemKind::Photo { source: String::new() },
    ] {
        let mut app = App::new(Editor::new(page(kind.clone()), Extras::none()));
        let id = app.editor.page.ids()[0];
        app.editor.select(vec![id]);
        assert!(!lit(&RefCell::new(app)), "{kind:?}");
    }
    let app = folder.photo();
    let id = item(&app).id;
    app.borrow_mut().editor.page.set_locked(id, true);
    assert!(!lit(&app), "locked");
    app.borrow_mut().editor.page.set_locked(id, false);
    app.borrow_mut().editor.select(vec![]);
    assert!(!lit(&app), "nothing selected");
}

#[test]
fn flips_and_colours_change_the_look_and_no_file() {
    let folder = Folder::new();
    let app = folder.photo();
    let id = item(&app).id;
    let crop = Crop { x: 0.125, y: 0.25, width: 0.5, height: 0.5 };
    let look = PictureLook { crop, ..PictureLook::default() };
    app.borrow_mut().editor.page.set_look(id, look.clone()).unwrap();
    let mut h = harness(&app);
    let grey = AdjustColour { enabled: true, saturation_relative: false, ..Default::default() };
    let sepia = AdjustColour {
        enabled: true,
        hue: 0.1027777777777778,
        hue_relative: false,
        saturation: 0.25,
        saturation_relative: false,
        lightness: -0.1,
    };
    let looks = [
        (&effects::FLIP_HORIZONTAL, {
            let crop = Crop { x: 0.375, ..crop };
            PictureLook { flip_x: true, crop, ..look.clone() }
        }),
        (&effects::FLIP_VERTICAL, PictureLook { flip_y: true, ..look.clone() }),
        (&effects::GRAYSCALE, PictureLook { adjust: grey, ..look.clone() }),
        (&effects::SEPIA, PictureLook { adjust: sepia, ..look.clone() }),
    ];
    for (command, expected) in looks {
        run(&mut h, &app, command);
        assert_eq!(item(&app).look, expected, "{}", command.name);
        assert_eq!(saved(&mut h, &app, &folder).look, expected, "{} is saved", command.name);
        key(&mut h, Modifiers::COMMAND, Key::Z);
        assert_eq!(item(&app).look, look, "{} is undone in one step", command.name);
    }
    for command in [&effects::FLIP_VERTICAL, &effects::FLIP_VERTICAL] {
        run(&mut h, &app, command);
    }
    assert_eq!(item(&app).look, look, "twice is as before");
    assert_eq!(folder.names(), ["beach.png", "charm.png"]);
}

#[test]
fn adjust_color_opens_the_colours_of_properties() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    run(&mut h, &app, &effects::ADJUST_COLOR);
    let tab = h.get_by_role_and_label(Role::Tab, "Advanced");
    assert_eq!(tab.accesskit_node().toggled(), Some(Toggled::True));
    assert!(h.query_by_role_and_label(Role::CheckBox, "Adjust color").is_some());
}

#[test]
fn the_other_items_make_a_new_picture_file() {
    use basic::*;
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    let own = solid();
    let made: [(&Command, RgbaImage); 10] = [
        (&effects::REMOVE_SCRATCHES, remove_scratches(&own, Default::default())),
        (&effects::BLUR, blur(&own, Blur { filter_size: 21, intensity: 75 })),
        (&effects::SHARPEN, sharpen(&own, Default::default())),
        (&effects::CRACKLE, crackle(&own, Default::default())),
        (&effects::EMBOSS, emboss(&own, Default::default())),
        (&effects::GAUZE, gauze(&own, Default::default())),
        (&effects::MOSAIC, mosaic(&own, Default::default())),
        (&effects::OIL_PAINTING, oil_painting(&own, Default::default())),
        (&effects::SOLARIZE, solarize(&own)),
        (&effects::WATERCOLOR, watercolor(&own, Default::default())),
    ];
    let before = item(&app);
    for (at, (command, expected)) in made.iter().enumerate() {
        run(&mut h, &app, command);
        // The numbers go on after an undo.
        let name = format!("beach_{}.png", at + 1);
        assert_eq!(source(&item(&app)), format!("AutoPlay\\Images\\{name}"), "{}", command.name);
        assert!(folder.read(&name) == *expected, "{}", command.name);
        assert_eq!(image::open(folder.pictures().join(&name)).unwrap().color(), ColorType::Rgb8);
        let back = saved(&mut h, &app, &folder);
        assert_eq!((back.kind, back.look), (item(&app).kind, before.look.clone()));
        key(&mut h, Modifiers::COMMAND, Key::Z);
        assert_eq!(item(&app), before, "{} is undone in one step", command.name);
    }
    assert!(folder.read("beach.png") == own, "the picture itself stays");
}

#[test]
fn an_effect_on_one_keeps_what_was_set() {
    let folder = Folder::new();
    let app = folder.app(page(charm()));
    let mut h = harness(&app);
    run(&mut h, &app, &effects::SEPIA);
    run(&mut h, &app, &effects::FLIP_HORIZONTAL);
    let look = item(&app).look;
    run(&mut h, &app, &effects::MOSAIC);
    assert_eq!(source(&item(&app)), "AutoPlay\\Images\\charm_1.png");
    let file = folder.pictures().join("charm_1.png");
    assert_eq!(image::open(file).unwrap().color(), ColorType::Rgba8);
    run(&mut h, &app, &effects::SOLARIZE);
    assert_eq!(source(&item(&app)), "AutoPlay\\Images\\charm_1_1.png");
    assert_eq!(item(&app).look, look);
}

#[test]
fn two_effects_are_refused_for_a_see_through_picture() {
    let folder = Folder::new();
    let app = folder.app(page(charm()));
    let mut h = harness(&app);
    let before = item(&app);
    for command in [&effects::OIL_PAINTING, &effects::WATERCOLOR] {
        run(&mut h, &app, command);
        assert!(h.query_by_label(REFUSED).is_some(), "{}", command.name);
        press(&mut h, "OK");
    }
    assert_eq!(item(&app), before);
    assert_eq!(folder.names(), ["beach.png", "charm.png"]);
    run(&mut h, &app, &effects::ADVANCED);
    for (name, _) in WINDOW {
        pick(&mut h, name);
        let refused = ["Oil Painting", "Watercolor"].contains(&name);
        assert_eq!(h.query_by_label(REFUSED).is_some(), refused, "{name}");
        assert_eq!(can_press(&h, "Apply"), !refused, "{name}");
    }
}

#[test]
fn the_window_has_every_effect_with_its_settings() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    run(&mut h, &app, &effects::ADVANCED);
    let rows = h.query_all_by_role(Role::ListBoxOption);
    let names: Vec<_> = rows.map(|row| row.accesskit_node().label().unwrap()).collect();
    assert_eq!(names, WINDOW.map(|(name, _)| name));
    for (at, (name, settings)) in WINDOW.into_iter().enumerate() {
        assert_eq!(picked(&h), name);
        let mut found = Vec::new();
        for one in settings.split(", ").filter(|one| !one.is_empty()) {
            let (setting, _) = one.split_once('=').unwrap();
            let label = format!("{setting}:");
            let value = if let Some(tick) = h.query_by_role_and_label(Role::CheckBox, setting) {
                let on = tick.accesskit_node().toggled() == Some(Toggled::True);
                if on { "yes" } else { "no" }.to_string()
            } else if h.query_by_role_and_label(Role::ColorWell, setting).is_some() {
                "colour".to_string()
            } else if let Some(field) = h.query_by_role_and_label(Role::SpinButton, &label) {
                field.accesskit_node().numeric_value().unwrap().to_string()
            } else {
                let list = h.query_by_role(Role::ComboBox);
                let list = list.unwrap_or_else(|| panic!("{name} has no {setting}"));
                list.accesskit_node().value().unwrap()
            };
            found.push(format!("{setting}={value}"));
        }
        assert_eq!(found.join(", "), settings, "{name}");
        assert_eq!(h.query_by_label(NO_SETTINGS).is_some(), settings.is_empty(), "{name}");
        assert_eq!(can_press(&h, "Default"), !settings.is_empty(), "{name}");
        // Every one of them runs.
        press(&mut h, "Apply");
        assert!(is_open(&h) && can_press(&h, "Undo"), "{name}");
        // Some leave see-through parts, which not every effect takes.
        press(&mut h, "Undo");
        assert!(!can_press(&h, "Undo"), "{name}");
        if at + 1 < WINDOW.len() {
            key(&mut h, Modifiers::NONE, Key::ArrowDown);
        }
    }
}

#[test]
fn two_effects_are_applied_and_one_is_undone() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    let before = item(&app);
    run(&mut h, &app, &effects::ADVANCED);
    assert!(!can_press(&h, "Undo"));
    pick(&mut h, "Mosaic");
    number(&mut h, "Square size:", "7");
    press(&mut h, "Apply");
    pick(&mut h, "Solarize");
    press(&mut h, "Apply");
    assert_eq!(item(&app), before, "the page waits for OK");
    assert_eq!(folder.names(), ["beach.png", "charm.png"]);
    // Both undone, and both done again, but for the last.
    press(&mut h, "Undo");
    press(&mut h, "Undo");
    assert!(!can_press(&h, "Undo"));
    pick(&mut h, "Mosaic");
    press(&mut h, "Apply");
    pick(&mut h, "Solarize");
    press(&mut h, "Apply");
    pick(&mut h, "Emboss");
    press(&mut h, "Apply");
    press(&mut h, "Undo");
    press(&mut h, "OK");
    assert!(!is_open(&h));
    let mosaic = basic::mosaic(&solid(), basic::Mosaic { square_size: 7 });
    assert!(folder.read("beach_1.png") == basic::solarize(&mosaic));
    assert_eq!(source(&item(&app)), "AutoPlay\\Images\\beach_1.png");
    assert_eq!(saved(&mut h, &app, &folder).kind, item(&app).kind);
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(item(&app), before, "one step takes both back");
    key(&mut h, Modifiers::COMMAND, Key::Y);
    assert_eq!(source(&item(&app)), "AutoPlay\\Images\\beach_1.png");
}

#[test]
fn cancel_and_an_ok_with_nothing_applied_change_nothing() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    let before = item(&app);
    for (applied, button) in [(true, "Cancel"), (false, "OK")] {
        run(&mut h, &app, &effects::ADVANCED);
        press(&mut h, "Apply");
        if !applied {
            press(&mut h, "Undo");
        }
        press(&mut h, button);
        assert!(!is_open(&h));
    }
    run(&mut h, &app, &effects::ADVANCED);
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!is_open(&h));
    assert_eq!(item(&app), before);
    assert!(!app.borrow().editor.can_undo());
    assert_eq!(folder.names(), ["beach.png", "charm.png"]);
}

#[test]
fn settings_stay_from_the_last_use_and_default_brings_them_back() {
    let folder = Folder::new();
    let app = folder.photo();
    let kept = folder.0.join("config/effects");
    app.borrow_mut().effects = Effects::kept_in(kept.clone());
    let value = |h: &Harness<'_>, name: &str| {
        let field = h.get_by_role_and_label(Role::SpinButton, name);
        field.accesskit_node().numeric_value().unwrap()
    };
    let mut h = harness(&app);
    run(&mut h, &app, &effects::ADVANCED);
    number(&mut h, "Filter size:", "31");
    press(&mut h, "Apply");
    pick(&mut h, "Spin");
    number(&mut h, "X Center offset:", "12");
    number(&mut h, "Y Center offset:", "13");
    press(&mut h, "Apply");
    pick(&mut h, "Mosaic");
    number(&mut h, "Square size:", "9");
    press(&mut h, "Cancel");
    // As after a restart.
    app.borrow_mut().effects = Effects::kept_in(kept);
    run(&mut h, &app, &effects::ADVANCED);
    assert_eq!(value(&h, "Filter size:"), 31.0);
    press(&mut h, "Default");
    assert_eq!(value(&h, "Filter size:"), 8.0);
    pick(&mut h, "Spin");
    assert_eq!(value(&h, "X Center offset:"), 0.0, "all but this one");
    assert_eq!(value(&h, "Y Center offset:"), 13.0);
    pick(&mut h, "Mosaic");
    assert_eq!(value(&h, "Square size:"), 15.0, "it was not used");
    press(&mut h, "Cancel");
    // The menu's items have their own.
    run(&mut h, &app, &effects::BLUR);
    let menu = basic::blur(&solid(), basic::Blur { filter_size: 21, intensity: 75 });
    assert!(folder.read("beach_1.png") == menu);
}

#[test]
fn the_window_goes_on_while_a_picture_is_worked_on() {
    let folder = Folder::new();
    let big = image::imageops::resize(&solid(), 1500, 1000, image::imageops::FilterType::Nearest);
    big.save(folder.pictures().join("beach.png")).unwrap();
    let app = folder.photo();
    let mut h = harness(&app);
    let before = item(&app);
    run(&mut h, &app, &effects::ADVANCED);
    pick(&mut h, "Watercolor");
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run();
    assert!(h.query_by_label(WORKING).is_some());
    for button in ["Apply", "Undo", "OK"] {
        assert!(!can_press(&h, button), "{button} waits");
    }
    pick(&mut h, "Tint");
    assert_eq!(picked(&h), "Tint", "the list does not wait");
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    assert!(!is_open(&h));
    // The same from the menu.
    assert!(effects::WATERCOLOR.run(&mut app.borrow_mut()));
    h.run();
    assert!(h.query_by_label(WORKING).is_some());
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(h.query_by_label(WORKING).is_none());
    assert_eq!(item(&app), before);
}

#[test]
fn a_scrapbook_with_no_folder_takes_the_picture_when_it_is_saved() {
    let folder = Folder::new();
    let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
    app.save.folder = Some(folder.0.join("scrapbooks"));
    let kind = openscrap::project::PictureKind::Photo;
    app.editor.add_picture(kind, &folder.pictures().join("beach.png"), None).unwrap();
    let app = RefCell::new(app);
    let mut h = harness(&app);
    run(&mut h, &app, &effects::SOLARIZE);
    let shown = item(&app);
    let waits = app.borrow().editor.picture_file(shown.id).unwrap();
    assert_eq!(folder.names(), ["beach.png", "charm.png"], "not beside the photo");
    key(&mut h, Modifiers::COMMAND, Key::S);
    press(&mut h, "OK");
    let book = folder.0.join("scrapbooks/My Scrapbook");
    let name = source(&shown).rsplit('\\').next().unwrap().to_string();
    let file = book.join("Resources/AutoPlay/Images").join(name);
    assert!(image::open(file).unwrap().into_rgba8() == basic::solarize(&solid()));
    fs::remove_file(waits).unwrap();
}

#[test]
fn a_picture_that_is_gone_is_told() {
    let folder = Folder::new();
    let app = folder.photo();
    fs::remove_file(folder.pictures().join("beach.png")).unwrap();
    let mut h = harness(&app);
    for command in [&effects::MOSAIC, &effects::ADVANCED] {
        run(&mut h, &app, command);
        assert!(h.query_by_label("The object's picture is not found.").is_some());
        press(&mut h, "OK");
    }
}

#[test]
fn help_and_f1_open_the_topic_of_the_window() {
    let folder = Folder::new();
    let app = folder.photo();
    let mut h = harness(&app);
    run(&mut h, &app, &effects::ADVANCED);
    let all_topics = h.query_all_by_label("Image Effects").count();
    assert_eq!(all_topics, 0, "the help is closed");
    press(&mut h, "Help");
    assert!(h.query_all_by_label("Image Effects").count() > 0);
    app.borrow_mut().help = Default::default();
    h.run();
    key(&mut h, Modifiers::NONE, Key::F1);
    assert!(h.query_all_by_label("Image Effects").count() > 0);
    assert!(is_open(&h));
}

/// Pictures to look at: `target/tmp/image-effects-shots`.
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
    let app = folder.app(page(charm()));
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    app.borrow_mut().editor.flip_horizontal();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("image-effects-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    run(&mut h, &app, &effects::ADVANCED);
    for (name, shot) in [
        ("Elliptical", "elliptical"),
        ("Tint", "tint"),
        ("Sepia", "sepia"),
        ("Grayscale", "grayscale"),
        ("Oil Painting", "refused"),
    ] {
        pick(&mut h, name);
        if name == "Tint" {
            number(&mut h, "Tint:", "120");
            press(&mut h, "Apply");
        }
        h.render().unwrap().save(dir.join(format!("{shot}.png"))).unwrap();
    }
    // The corner makes it larger, on both sides.
    let corner = h.get_by_label("Resize").rect().center();
    h.drag_at(corner);
    h.run();
    h.hover_at(corner + vec2(60.0, 40.0));
    h.run();
    h.drop_at(corner + vec2(60.0, 40.0));
    h.run();
    let moved = h.get_by_label("Resize").rect().center() - corner;
    assert!((moved - vec2(60.0, 40.0)).length() < 3.0, "{moved}");
    h.render().unwrap().save(dir.join("larger.png")).unwrap();
}
