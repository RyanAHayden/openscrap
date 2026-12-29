//! Caption, Ribbon Text and Journal Text Properties driven in the app's window: each field of both
//! tabs, then OK, Undo, Cancel, and what a save keeps. The rules are in research/text-properties.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Pos2, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::Command;
use openscrap::app::{App, edit, object, save};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::{
    CAPTION_WORDS, Editor, JOURNAL_WORDS, RIBBON_WORDS, new_caption_box, new_ribbon_box,
};
use openscrap::features::Extras;
use openscrap::model::{
    CaptionLines, Item, ItemKind, OverlapMode, Page, Placement, Rgba, Size, TextAlign, TextFill,
    TextItem, TextKind, TextOutline, TextStyle,
};
use openscrap::page_render::{letters_height, text_fits};
use openscrap::project::{Document, ObjectBody};

const GREEN: [u8; 3] = [30, 160, 60];
/// The original's outline, in openscrap's fields: 5 pixels of pink.
const PINK: Rgba = Rgba { r: 255, g: 153, b: 204, a: 255 };

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With a paper of the user's own.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-text-properties-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        let brick = folder.0.join("content/Gallery/Images/Paper Scraps/Brick/brick.png");
        fs::create_dir_all(brick.parent().unwrap()).unwrap();
        image::RgbImage::from_pixel(100, 60, image::Rgb(GREEN)).save(brick).unwrap();
        folder
    }

    fn book(&self) -> PathBuf {
        self.0.join("scrapbooks/Mine")
    }

    /// The app on an empty page of a scrapbook saved as `Mine`, with the built-in fonts.
    fn app(&self) -> RefCell<App> {
        let page = Page::new(Size::new(8.0, 8.0));
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.settings = Some(self.0.join("settings"));
        app.pictures.pictures = Some(self.0.clone());
        app.pictures.documents = Some(self.0.clone());
        // The fonts of the one, and the gallery of the other.
        let fonts = self.0.join("builtin/Fonts");
        fs::create_dir_all(&fonts).unwrap();
        for file in ["Pacifico-Regular.ttf", "Lato-Regular.ttf", "Lato-Bold.ttf"] {
            fs::copy(assets().join("Fonts").join(file), fonts.join(file)).unwrap();
        }
        let builtin = Some(ContentRoot::new(self.0.join("builtin")));
        let user = Some(ContentRoot::new(self.0.join("content")));
        app.use_content(Content { builtin, user });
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

    /// The text objects of the scrapbook on the disk.
    fn saved(&self) -> Vec<ObjectBody> {
        let document = Document::read(&self.book().join("Mine.sbm")).unwrap();
        document.pages.into_iter().flat_map(|page| page.objects).map(|one| one.body).collect()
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

fn has(h: &Harness<'_>, role: Role, name: &str) -> bool {
    h.query_by_role_and_label(role, name).is_some()
}

fn greyed(h: &Harness<'_>, role: Role, name: &str) -> bool {
    h.get_by_role_and_label(role, name).accesskit_node().is_disabled()
}

fn ticked(h: &Harness<'_>, name: &str) -> bool {
    let node = h.get_by_role_and_label(Role::CheckBox, name).accesskit_node();
    node.toggled() == Some(Toggled::True)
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

/// Set a colour by its red, green and blue.
fn colour(h: &mut Harness<'_>, name: &str, rgb: [u8; 3]) {
    h.get_by_role_and_label(Role::ColorWell, name).click();
    h.run();
    for (part, value) in ["Red", "Green", "Blue"].into_iter().zip(rgb) {
        number(h, part, &value.to_string());
    }
    key(h, Modifiers::NONE, Key::Escape);
}

/// Pick from a list that shows `now`.
fn choose(h: &mut Harness<'_>, list: &str, now: &str, to: &str) {
    h.get_by_role_and_label(Role::ComboBox, &format!("{list} {now}")).click();
    h.run();
    let row = h.query_all_by_role_and_label(Role::Button, to).last();
    row.unwrap_or_else(|| panic!("no {to} in {list}")).click();
    h.run();
}

/// Type over the words: a new window has them selected.
fn write(h: &mut Harness<'_>, words: &str) {
    h.event(egui::Event::Text(words.to_string()));
    h.run();
}

/// Open the font list, go to this font by its letters, and pick it.
fn font(h: &mut Harness<'_>, now: &str, to: &str) {
    h.get_by_role_and_label(Role::ComboBox, &format!("Font: {now}")).click();
    h.run();
    // The list shows only some rows: letters go through those that start with them.
    for _ in 0..200 {
        if has(h, Role::ComboBox, &format!("Font: {to}")) {
            break;
        }
        h.event(egui::Event::Text(to[..1].to_string()));
        h.run();
    }
    h.get_by_role_and_label(Role::ListBoxOption, to).click();
    h.run();
    assert!(has(h, Role::ComboBox, &format!("Font: {to}")), "the field shows {to}");
}

fn run(h: &mut Harness<'_>, app: &RefCell<App>, command: &Command) {
    assert!(command.run(&mut app.borrow_mut()), "{} is greyed", command.name);
    h.run();
}

fn is_open(h: &Harness<'_>) -> bool {
    has(h, Role::Tab, "Advanced")
}

fn shown(app: &RefCell<App>) -> Page {
    app.borrow().editor.page.clone()
}

fn item(app: &RefCell<App>) -> Item {
    app.borrow().editor.page.items().last().unwrap().clone()
}

fn text(app: &RefCell<App>) -> TextItem {
    match item(app).kind {
        ItemKind::Text(text) => text,
        other => panic!("{other:?}"),
    }
}

fn fits(app: &RefCell<App>) -> bool {
    text_fits(&text(app), item(app).placement.size, &app.borrow().editor.images)
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} is not {b}");
}

/// Save, and check that the text is there again as it is shown.
fn save_and_reopen(h: &mut Harness<'_>, app: &RefCell<App>, folder: &Folder) {
    key(h, Modifiers::COMMAND, Key::S);
    assert!(!app.borrow().editor.changed(), "saved");
    let again = Editor::open(&folder.book().join("Mine.sbm"), Extras::none()).unwrap();
    let (back, now) = (again.page.items().last().unwrap().clone(), item(app));
    let (ItemKind::Text(mut a), ItemKind::Text(b)) = (back.kind, now.kind) else { panic!() };
    // A ribbon that never was bent is saved with the points of its arch.
    let arch = [(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)];
    let points = |line: &[(f64, f64)], own: &[(f64, f64)]| {
        assert_eq!(line.len(), own.len());
        for (a, b) in line.iter().zip(own) {
            near(a.0, b.0);
            near(a.1, b.1);
        }
    };
    points(
        &a.curve,
        if a.kind == TextKind::Ribbon && b.curve.is_empty() { &arch } else { &b.curve },
    );
    points(&a.lines.top, &b.lines.top);
    points(&a.lines.bottom, &b.lines.bottom);
    (a.curve, a.lines) = (b.curve.clone(), b.lines.clone());
    near(a.point_size, b.point_size);
    near(a.style.outline.thickness, b.style.outline.thickness);
    near(a.style.below_curve, b.style.below_curve);
    a.style.fill_place.iter().zip(b.style.fill_place).for_each(|(a, b)| near(*a, b));
    a.point_size = b.point_size;
    a.style.outline.thickness = b.style.outline.thickness;
    a.style.below_curve = b.style.below_curve;
    a.style.fill_place = b.style.fill_place;
    assert_eq!(a, b);
    let (a, b) = (back.placement, now.placement);
    for (a, b) in
        [(a.x, b.x), (a.y, b.y), (a.size.width, b.size.width), (a.size.height, b.size.height)]
    {
        near(a, b);
    }
    let (a, b) = (back.look.shadow, now.look.shadow);
    assert_eq!((a.enabled, a.global, a.style.colour), (b.enabled, b.global, b.style.colour));
    near(a.style.distance, b.style.distance);
}

#[test]
fn a_new_text_of_each_kind_opens_its_window_first() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    let journal = TextItem::new(JOURNAL_WORDS, "", 12.0);
    for (number, defaults) in [
        (Key::Num4, TextItem::caption(CAPTION_WORDS)),
        (Key::Num5, TextItem::ribbon(RIBBON_WORDS)),
        (Key::Num6, journal),
    ] {
        let before = shown(&app);
        for leave in ["Cancel", "Escape"] {
            key(&mut h, Modifiers::COMMAND, number);
            assert!(is_open(&h));
            assert_eq!(shown(&app), before, "not on the page before OK");
            if leave == "Escape" {
                key(&mut h, Modifiers::NONE, Key::Escape);
            } else {
                press(&mut h, leave);
            }
            assert!(!is_open(&h));
            assert_eq!(shown(&app), before);
        }
        key(&mut h, Modifiers::COMMAND, number);
        press(&mut h, "OK");
        assert!(!is_open(&h));
        assert_eq!(shown(&app).len(), before.len() + 1);
        assert_eq!(text(&app), defaults);
        assert_eq!(app.borrow().editor.selected, Some(item(&app).id), "it is selected");
        assert!(fits(&app));
        match defaults.kind {
            TextKind::Caption => assert_eq!(item(&app).placement, new_caption_box()),
            TextKind::Ribbon => assert_eq!(item(&app).placement, new_ribbon_box()),
            TextKind::Journal => {
                let Placement { x, y, size, .. } = item(&app).placement;
                assert_eq!((x, y, size.width), (0.0, 0.0, 579.0 / 200.0));
                assert!(size.height > 0.1 && size.height < 0.3, "one line: {size:?}");
            }
        }
        save_and_reopen(&mut h, &app, &folder);
    }
    let before = shown(&app);
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(shown(&app).len(), 2, "one step to undo");
    key(&mut h, Modifiers::COMMAND, Key::Y);
    assert_eq!(shown(&app).items(), before.items());
}

#[test]
fn every_field_of_a_caption() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    run(&mut h, &app, &object::CAPTION);
    // The words are selected: typing replaces them. Enter is OK.
    write(&mut h, "Summer");
    key(&mut h, Modifiers::NONE, Key::Enter);
    let plain = item(&app);
    assert_eq!(text(&app).text, "Summer");
    assert!(plain.placement.size.width < new_caption_box().size.width, "as wide as its words");

    // It has no size and no lines to space or align.
    run(&mut h, &app, &object::PROPERTIES);
    assert!(!has(&h, Role::SpinButton, "Size:") && !has(&h, Role::Button, "Align text left"));
    assert!(!greyed(&h, Role::Button, "Spelling"));
    press(&mut h, "Cancel");
    let before = shown(&app);
    for leave in ["Cancel", "OK"] {
        run(&mut h, &app, &object::PROPERTIES);
        write(&mut h, "Summer days");
        font(&mut h, "Default", "Lato");
        for style in ["Bold", "Italic", "Underline", "Strikethrough"] {
            press(&mut h, style);
        }
        tick(&mut h, "Shadow");
        assert!(greyed(&h, Role::ColorWell, "Second fill color"));
        assert!(greyed(&h, Role::Button, "Select Image..."));
        choose(&mut h, "Style:", "Solid Color", "Color Blend");
        colour(&mut h, "Fill color", [200, 10, 20]);
        colour(&mut h, "Second fill color", [1, 2, 3]);
        number(&mut h, "Transparency:", "30");
        tab(&mut h, "Advanced");
        assert!(greyed(&h, Role::ColorWell, "Outline color"));
        assert!(greyed(&h, Role::SpinButton, "Smoothness:"));
        tick(&mut h, "Show outline");
        colour(&mut h, "Outline color", [9, 8, 7]);
        number(&mut h, "Thickness:", "3.5");
        number(&mut h, "Transparency:", "50");
        number(&mut h, "Character:", "1.5");
        assert!(!has(&h, Role::SpinButton, "Line:"));
        choose(&mut h, "Script:", "Default", "Greek");
        tick(&mut h, "Bendable");
        number(&mut h, "Smoothness:", "0.5");
        tab(&mut h, "Settings");
        assert!(ticked(&h, "Bendable"), "both tabs have it");
        assert_eq!(shown(&app), before, "nothing changes before OK");
        press(&mut h, leave);
        assert!(!is_open(&h));
        if leave == "Cancel" {
            assert_eq!(shown(&app), before);
        }
    }
    let line = |y: f64| vec![(0.0, y), (0.5, y), (1.0, y)];
    let expected = TextItem {
        text: "Summer days".into(),
        font: "Lato".into(),
        colour: Rgba { r: 200, g: 10, b: 20, a: 178 },
        bendable: true,
        lines: CaptionLines { top: line(0.0), bottom: line(1.0), bottom_smoothness: None },
        style: TextStyle {
            fill: TextFill::Blend,
            colour_two: Rgba { r: 1, g: 2, b: 3, a: 255 },
            outline: TextOutline {
                visible: true,
                colour: Rgba { r: 9, g: 8, b: 7, a: 127 },
                thickness: 3.5 / 200.0,
            },
            italic: true,
            underline: true,
            strikethrough: true,
            script: 161,
            character_spacing: 1.5,
            smoothness: 0.5,
            ..TextStyle::default()
        },
        ..TextItem::caption("")
    };
    assert_eq!(text(&app), expected);
    let now = item(&app);
    assert!(now.look.shadow.enabled);
    let (was, now) = (plain.placement, now.placement);
    assert!(now.size.width > was.size.width, "longer words are wider");
    near(now.size.height, was.size.height);
    near(now.x, was.x);
    save_and_reopen(&mut h, &app, &folder);
    let ObjectBody::Caption(saved) = folder.saved().remove(0) else { panic!() };
    assert_eq!((saved.font.charset, saved.rectangle_mode), (Some(161), 0));

    // OK with nothing changed is no step.
    run(&mut h, &app, &object::PROPERTIES);
    press(&mut h, "OK");
    run(&mut h, &app, &edit::UNDO);
    assert_eq!(shown(&app).items(), before.items(), "the OK was one step");
}

#[test]
fn every_field_of_ribbon_text() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    run(&mut h, &app, &object::RIBBON_TEXT);
    press(&mut h, "OK");
    let before = shown(&app);
    run(&mut h, &app, &object::PROPERTIES);
    assert!(!has(&h, Role::CheckBox, "Bendable"));
    font(&mut h, "Default", "Pacifico");
    number(&mut h, "Size:", "30.5");
    tab(&mut h, "Advanced");
    assert!(!has(&h, Role::SpinButton, "Line:") && !has(&h, Role::CheckBox, "Bendable"));
    number(&mut h, "Character:", "1.2");
    number(&mut h, "Smoothness:", "0.75");
    tick(&mut h, "Connect endpoints");
    let mode = "Mode: Between adjacent characters (Default)";
    assert!(greyed(&h, Role::ComboBox, mode));
    tick(&mut h, "Prevent overlapping characters");
    choose(&mut h, "Mode:", "Between adjacent characters (Default)", "Within each word");
    press(&mut h, "OK");
    let expected = TextItem {
        font: "Pacifico".into(),
        point_size: 30.5,
        style: TextStyle {
            character_spacing: 1.2,
            smoothness: 0.75,
            closed: true,
            prevent_overlapping: true,
            overlap_mode: OverlapMode::WithinWords,
            ..TextStyle::default()
        },
        ..TextItem::ribbon(RIBBON_WORDS)
    };
    assert_eq!(text(&app), expected);
    assert!(fits(&app), "the curve is long enough for all words");
    save_and_reopen(&mut h, &app, &folder);
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(shown(&app).items(), before.items());

    // Many more words make the curve longer in the same shape. Fewer leave it.
    let was = item(&app).placement;
    run(&mut h, &app, &object::PROPERTIES);
    write(&mut h, "This is a good deal more than was there before");
    press(&mut h, "OK");
    let now = item(&app).placement;
    assert!(fits(&app) && now.size.width > 1.5 * was.size.width);
    near(now.size.width / now.size.height, was.size.width / was.size.height);
    near(now.x, was.x);
    near(now.y, was.y);
    run(&mut h, &app, &object::PROPERTIES);
    write(&mut h, "Less");
    press(&mut h, "OK");
    assert_eq!(item(&app).placement, now);
    save_and_reopen(&mut h, &app, &folder);
}

#[test]
fn every_field_of_journal_text() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    run(&mut h, &app, &object::JOURNAL_TEXT);
    write(&mut h, "One");
    // Enter starts a new line here.
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(is_open(&h));
    write(&mut h, "two");
    press(&mut h, "OK");
    assert_eq!(text(&app).text, "One\ntwo");
    assert!(fits(&app));
    save_and_reopen(&mut h, &app, &folder);
    let before = shown(&app);

    run(&mut h, &app, &object::PROPERTIES);
    write(&mut h, "Many words that go on for a good while, so that they need more lines");
    press(&mut h, "Center text");
    number(&mut h, "Size:", "18");
    press(&mut h, "Bold");
    tab(&mut h, "Advanced");
    assert!(!has(&h, Role::SpinButton, "Smoothness:"));
    number(&mut h, "Line:", "1.5");
    number(&mut h, "Character:", "1.1");
    tick(&mut h, "Show outline");
    press(&mut h, "OK");
    let expected = TextItem {
        point_size: 18.0,
        style: TextStyle {
            bold: true,
            align: TextAlign::Centre,
            line_spacing: 1.5,
            character_spacing: 1.1,
            outline: TextOutline { visible: true, colour: PINK, thickness: 0.025 },
            ..TextStyle::default()
        },
        ..TextItem::new(
            "Many words that go on for a good while, so that they need more lines",
            "",
            12.0,
        )
    };
    assert_eq!(text(&app), expected);
    let (was, now) = (before.items()[0].placement, item(&app).placement);
    assert_eq!((now.x, now.y, now.size.width), (was.x, was.y, was.size.width));
    assert!(now.size.height > 3.0 * was.size.height, "the box grew down: {now:?}");
    assert!(fits(&app));
    save_and_reopen(&mut h, &app, &folder);
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(shown(&app).items(), before.items());
}

#[test]
fn a_picture_fills_the_letters_and_the_mouse_moves_it() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    run(&mut h, &app, &object::CAPTION);
    // There is none yet, so it is asked for. Cancel leaves the plain colour.
    choose(&mut h, "Style:", "Solid Color", "Image/Pattern");
    assert!(!is_open(&h));
    press(&mut h, "Cancel");
    assert!(has(&h, Role::ComboBox, "Style: Solid Color"));
    choose(&mut h, "Style:", "Solid Color", "Image/Pattern");
    h.get_by_role_and_label(Role::ListBoxOption, "brick").click();
    h.run();
    press(&mut h, "OK");
    assert!(has(&h, Role::ComboBox, "Style: Image/Pattern"));
    press(&mut h, "Select Image...");
    press(&mut h, "Cancel");
    let copied = folder.book().join("Resources/AutoPlay/Images/brick.png");
    assert!(!copied.exists());
    let at = preview(&h).center();
    drag(&mut h, at, at + vec2(30.0, 10.0), Modifiers::COMMAND);
    press(&mut h, "OK");
    assert!(copied.exists());
    let style = text(&app).style;
    assert_eq!((style.fill, style.fill_image.as_str()), (TextFill::Image, IMAGE));
    let [a, b, c, d, x, y] = style.fill_place;
    assert_eq!([a, b, c, d], [1.0, 0.0, 0.0, 1.0]);
    // The caption is 954 pixels wide, and 32 less than the preview in points. Its letters may reach
    // a little over its frame's edge, which makes it smaller.
    let pixels = 954.0 / f64::from(preview_width() - 32.0);
    assert!((x / (30.0 * pixels) - 1.0).abs() < 0.03, "{x}, {y}");
    near(x, 3.0 * y);
    save_and_reopen(&mut h, &app, &folder);
    let ObjectBody::Caption(saved) = folder.saved().remove(0) else { panic!() };
    let transforms = &saved.fill.transforms;
    assert_eq!((transforms.source_width, transforms.source_height), (Some(100.0), Some(60.0)));

    // Ctrl and the wheel make it larger about the middle; Alt and a drag turn it.
    run(&mut h, &app, &object::PROPERTIES);
    h.hover_at(at);
    h.run();
    h.event_modifiers(
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: vec2(0.0, 2.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::COMMAND,
        },
        Modifiers::COMMAND,
    );
    h.run();
    press(&mut h, "OK");
    let larger = text(&app).style.fill_place;
    near(larger[0], 1.05 * 1.05);
    near(larger[3], 1.05 * 1.05);
    run(&mut h, &app, &object::PROPERTIES);
    drag(&mut h, at + vec2(50.0, 0.0), at + vec2(0.0, 50.0), Modifiers::ALT);
    press(&mut h, "OK");
    let [a, b, c, d, ..] = text(&app).style.fill_place;
    // The middle dragged about is that of the preview, a point or so from the caption's.
    assert!(a.abs() < 0.05 && d.abs() < 0.05 && (b - 1.1025).abs() < 0.01, "{a} {b} {c} {d}");
    save_and_reopen(&mut h, &app, &folder);

    // Back to a colour, the picture is still there to go back to.
    run(&mut h, &app, &object::PROPERTIES);
    choose(&mut h, "Style:", "Image/Pattern", "Solid Color");
    choose(&mut h, "Style:", "Solid Color", "Image/Pattern");
    assert!(is_open(&h));
}

const IMAGE: &str = "AutoPlay\\Images\\brick.png";

/// How wide the preview is: the window less its edges.
fn preview_width() -> f32 {
    540.0 - 22.0
}

/// Where the preview is: under its name, 150 high.
fn preview(h: &Harness<'_>) -> Rect {
    let name = h.get_by_label("Preview").rect();
    let gap = 3.0;
    Rect::from_min_size(name.left_bottom() + vec2(0.0, gap), vec2(preview_width(), 150.0))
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

#[test]
fn shadow_settings_and_words_that_are_missing() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    run(&mut h, &app, &object::CAPTION);
    press(&mut h, "Settings...");
    number(&mut h, "Distance:", "20");
    press(&mut h, "OK");
    tick(&mut h, "Shadow");
    press(&mut h, "OK");
    let shadow = item(&app).look.shadow;
    assert!(shadow.enabled && shadow.global);
    assert_eq!((shadow.style.distance, shown(&app).global_shadow.distance), (0.1, 0.1));
    save_and_reopen(&mut h, &app, &folder);

    // A text with no words could not be seen or picked again.
    let before = shown(&app);
    run(&mut h, &app, &object::PROPERTIES);
    key(&mut h, Modifiers::NONE, Key::Backspace);
    press(&mut h, "OK");
    assert!(h.query_by_label("Please enter some text.").is_some());
    press(&mut h, "OK");
    assert!(is_open(&h));
    press(&mut h, "Cancel");
    assert_eq!(shown(&app), before);
}

#[test]
fn properties_opens_by_a_double_click_and_not_for_a_locked_text() {
    let folder = Folder::new();
    let app = folder.app();
    let id = app.borrow_mut().editor.add_caption();
    let mut h = harness(&app);
    let handles = app.borrow().editor.handles();
    let middle = handles.iter().fold(vec2(0.0, 0.0), |sum, (_, at)| sum + at.to_vec2());
    let middle = (middle / handles.len() as f32).to_pos2();
    for _ in 0..2 {
        h.drag_at(middle);
        h.drop_at(middle);
    }
    h.run();
    assert!(is_open(&h));
    press(&mut h, "Cancel");
    app.borrow_mut().editor.select(vec![id]);
    run(&mut h, &app, &edit::LOCK);
    assert!(!object::PROPERTIES.enabled(&app.borrow()));
}

#[test]
fn cancel_leaves_ribbon_and_journal_text_as_they_were() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    for command in [&object::RIBBON_TEXT, &object::JOURNAL_TEXT] {
        run(&mut h, &app, command);
        press(&mut h, "OK");
        let before = shown(&app);
        run(&mut h, &app, &object::PROPERTIES);
        write(&mut h, "Other words, and many more of them than there were");
        number(&mut h, "Size:", "40");
        tab(&mut h, "Advanced");
        tick(&mut h, "Show outline");
        press(&mut h, "Cancel");
        assert_eq!(shown(&app), before);
    }
}

#[test]
fn a_ribbons_picture_turns_about_the_middle() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    run(&mut h, &app, &object::RIBBON_TEXT);
    choose(&mut h, "Style:", "Solid Color", "Image/Pattern");
    h.get_by_role_and_label(Role::ListBoxOption, "brick").click();
    h.run();
    press(&mut h, "OK");
    let at = preview(&h).center();
    drag(&mut h, at + vec2(50.0, 0.0), at + vec2(-50.0, 0.0), Modifiers::ALT);
    press(&mut h, "OK");
    // The frame's middle, from the picture's start: a letter's height above the curve's left end.
    let (words, size) = (text(&app), item(&app).placement.size);
    let height = letters_height(&words, &app.borrow().editor.images);
    let (mx, my) = (size.width * 100.0, (height - size.height / 2.0) * 200.0);
    let [a, b, c, d, x, y] = words.style.fill_place;
    assert!(a < 0.0, "it was turned: {a}");
    // To a hundredth of a pixel: the screen's places are less exact than the page's.
    let still = [a * mx + c * my + x - mx, b * mx + d * my + y - my];
    assert!(still.iter().all(|moved| moved.abs() < 0.01), "the middle moved by {still:?}");
}

#[test]
fn a_pinned_text_keeps_its_frame() {
    let folder = Folder::new();
    let app = folder.app();
    app.borrow_mut().editor.add_caption();
    let mut h = harness(&app);
    run(&mut h, &app, &edit::PIN);
    let was = item(&app).placement;
    run(&mut h, &app, &object::PROPERTIES);
    write(&mut h, "Short");
    press(&mut h, "OK");
    assert_eq!((text(&app).text.as_str(), item(&app).placement), ("Short", was));
}

/// The fonts the open list shows.
fn listed(h: &Harness<'_>) -> Vec<String> {
    let rows = h.query_all_by_role(Role::ListBoxOption);
    rows.filter_map(|row| row.accesskit_node().label()).collect()
}

#[test]
fn only_template_safe_fonts_are_listed_when_that_is_set() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    run(&mut h, &app, &edit::PREFERENCES);
    h.get_by_role_and_label(Role::ListBoxOption, "Content").click();
    h.run();
    assert!(!ticked(&h, "Show only template-safe fonts"));
    tick(&mut h, "Show only template-safe fonts");
    press(&mut h, "OK");
    let kept = fs::read_to_string(folder.0.join("settings")).unwrap();
    assert_eq!(kept, "only template-safe fonts = yes\n");
    run(&mut h, &app, &object::CAPTION);
    h.get_by_role_and_label(Role::ComboBox, "Font: Default").click();
    h.run();
    assert_eq!(listed(&h), ["Default", "Lato", "Pacifico"]);
    // The arrows change the font, and Escape closes only the list.
    key(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert!(has(&h, Role::ComboBox, "Font: Lato"));
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(is_open(&h) && listed(&h).is_empty());
    press(&mut h, "OK");
    assert_eq!(text(&app).font, "Lato");
}

/// Pictures to look at: `target/tmp/text-properties-shots`. The preview is checked in them.
#[test]
fn the_windows_are_drawn() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("text-properties-shots");
    fs::create_dir_all(&dir).unwrap();
    for gpu in [true, false] {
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
        if gpu {
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
        }
        let mut h = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_max_steps(200)
            .with_step_dt(1.0 / 60.0)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
            .build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        let shot = |h: &mut Harness<'_>, name: &str| {
            let picture = h.render().unwrap();
            let end = if gpu { "" } else { "-no-gpu" };
            picture.save(dir.join(format!("{name}{end}.png"))).unwrap();
            picture
        };
        // How many of the preview's pixels are this colour.
        let count = |h: &Harness<'_>, picture: &image::RgbaImage, colour: [u8; 3]| {
            let at = preview(h).shrink(2.0);
            let mut count = 0;
            for y in at.top() as u32..at.bottom() as u32 {
                for x in at.left() as u32..at.right() as u32 {
                    let p = picture.get_pixel(x, y).0;
                    count += u32::from((0..3).all(|i| p[i].abs_diff(colour[i]) < 8));
                }
            }
            count
        };
        for (command, name) in [
            (&object::CAPTION, "caption"),
            (&object::RIBBON_TEXT, "ribbon"),
            (&object::JOURNAL_TEXT, "journal"),
        ] {
            run(&mut h, &app, command);
            let picture = shot(&mut h, name);
            assert!(count(&h, &picture, [0, 0, 0]) > 200, "{name}: the words show");
            colour(&mut h, "Fill color", [200, 10, 20]);
            let picture = shot(&mut h, &format!("{name}-red"));
            assert!(count(&h, &picture, [200, 10, 20]) > 200, "{name}: they follow the colour");
            assert_eq!(count(&h, &picture, [0, 0, 0]), 0);
            tab(&mut h, "Advanced");
            shot(&mut h, &format!("{name}-advanced"));
            press(&mut h, "Cancel");
        }
        run(&mut h, &app, &object::CAPTION);
        choose(&mut h, "Style:", "Solid Color", "Image/Pattern");
        h.get_by_role_and_label(Role::ListBoxOption, "brick").click();
        h.run();
        press(&mut h, "OK");
        // The picture is read beside the window.
        let until = Instant::now() + Duration::from_secs(60);
        let mut picture = shot(&mut h, "caption-image");
        while gpu && count(&h, &picture, GREEN) <= 200 {
            assert!(Instant::now() < until, "the letters never show the picture");
            std::thread::sleep(Duration::from_millis(5));
            h.run();
            picture = shot(&mut h, "caption-image");
        }
        assert_eq!(count(&h, &picture, GREEN) > 200, gpu, "the letters show the picture");
        h.get_by_role_and_label(Role::ComboBox, "Font: Default").click();
        h.run();
        h.event(egui::Event::Text("p".to_string()));
        h.run();
        shot(&mut h, "fonts");
    }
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
/// that draws on the processor needs long for that. It says nothing about reading the picture.
fn time_of(work: impl FnOnce()) -> Duration {
    let own = || if cfg!(debug_assertions) { worked() } else { None };
    let (from, before) = (Instant::now(), own());
    work();
    match (before, own()) {
        (Some(before), Some(after)) => after - before,
        _ => from.elapsed(),
    }
}

/// The text that is filled.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Filling {
    NewCaption,
    /// A caption the page has.
    Caption,
    NewJournal,
}

/// When OK is pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pressed {
    /// Once the preview shows the picture.
    Shown,
    /// In the first frames, while the picture is still being read.
    AtOnce,
}

/// OK, and a few frames.
fn press_soon(h: &mut Harness<'_>) {
    h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
    for _ in 0..3 {
        h.step();
    }
}

/// Fill the letters with this picture, and go on without waiting for it.
fn pick_fill(h: &mut Harness<'_>, name: &str) {
    choose(h, "Style:", "Solid Color", "Image/Pattern");
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
    press_soon(h);
}

/// Frames until this is so.
fn wait(h: &mut Harness<'_>, what: &str, mut done: impl FnMut(&mut Harness<'_>) -> bool) {
    let until = Instant::now() + Duration::from_secs(120);
    while !done(h) {
        assert!(Instant::now() < until, "never: {what}");
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
}

/// Grey-green with a little noise, so that its file is as long as a real one.
fn noisy(width: u32, height: u32) -> image::RgbImage {
    image::RgbImage::from_fn(width, height, |x, y| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        let noise = (mixed.wrapping_mul(0x85eb_ca6b) >> 28) as u8;
        image::Rgb([GREEN[0] + noise, GREEN[1] + noise, GREEN[2] + noise])
    })
}

/// Whether letters filled with [`noisy`] show here.
fn is_filled(h: &mut Harness<'_>, place: Rect) -> bool {
    let picture = h.render().unwrap();
    let mut count = 0;
    for y in place.top() as u32..(place.bottom() as u32).min(picture.height()) {
        for x in place.left() as u32..(place.right() as u32).min(picture.width()) {
            let [r, g, b, _] = picture.get_pixel(x, y).0;
            // Small letters are mixed with the white round them.
            count += u32::from(g > r.saturating_add(40) && g > b.saturating_add(30));
        }
    }
    count > 20
}

/// From OK until the page shows the letters filled with a new picture, no frame waits for the
/// picture: its file is not read again.
#[test]
fn ok_with_a_large_fill_does_not_hold_the_window_up() {
    let kept = Folder::new();
    let large = kept.0.join("large.jpg");
    // A debug build is many times slower: there no frame may take a quarter of what reading a
    // smaller one takes.
    let (width, height) = if cfg!(debug_assertions) { (2400, 1600) } else { (6000, 4000) };
    noisy(width, height).save(&large).unwrap();
    let reading = time_of(|| drop(openscrap::page_render::read_picture(&large).unwrap()));
    let most = if cfg!(debug_assertions) { reading / 4 } else { Duration::from_millis(16) };
    let mut slow = Vec::new();
    for (filling, pressed) in [
        (Filling::NewCaption, Pressed::Shown),
        (Filling::NewCaption, Pressed::AtOnce),
        (Filling::Caption, Pressed::Shown),
        (Filling::Caption, Pressed::AtOnce),
        (Filling::NewJournal, Pressed::Shown),
        (Filling::NewJournal, Pressed::AtOnce),
    ] {
        let mut longest = Vec::new();
        for _ in 0..TRIES {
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
            let set = folder.0.join("content/Gallery/Images/Paper Scraps/Brick");
            fs::copy(&large, set.join("large.jpg")).unwrap();
            let app = folder.app();
            app.borrow_mut().editor.attach_gpu(&made).unwrap();
            let mut h = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_max_steps(200)
                .with_step_dt(1.0 / 60.0)
                .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
                .build_ui(|ui| app.borrow_mut().ui(ui));
            h.run();
            let command = match filling {
                Filling::NewJournal => &object::JOURNAL_TEXT,
                Filling::NewCaption | Filling::Caption => &object::CAPTION,
            };
            run(&mut h, &app, command);
            if filling == Filling::Caption {
                press(&mut h, "OK");
                run(&mut h, &app, &object::PROPERTIES);
            }
            pick_fill(&mut h, "large");
            if pressed == Pressed::Shown {
                let at = preview(&h).shrink(2.0);
                wait(&mut h, "the preview shows the picture", |h| is_filled(h, at));
            }
            h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
            let mut most_of_all = Duration::ZERO;
            let until = Instant::now() + Duration::from_secs(120);
            loop {
                most_of_all = most_of_all.max(time_of(|| h.step()));
                if !is_open(&h) {
                    let Placement { x, y, size, .. } = item(&app).placement;
                    let corners = [(x, y), (x + size.width, y + size.height)];
                    let [from, to] = corners.map(|at| app.borrow().editor.to_screen(at));
                    if is_filled(&mut h, Rect::from_min_max(from, to)) {
                        break;
                    }
                }
                assert!(Instant::now() < until, "{filling:?}: the page never shows the picture");
                std::thread::sleep(Duration::from_millis(2));
            }
            longest.push(most_of_all);
            assert_eq!(text(&app).style.fill_image, "AutoPlay\\Images\\large.jpg");
        }
        let best = *longest.iter().min().unwrap();
        println!(
            "{filling:?} {pressed:?}: longest frame {best:?} of {longest:?}; reading {reading:?}"
        );
        if best >= most {
            slow.push((filling, pressed, best));
        }
    }
    assert!(slow.is_empty(), "longer than {most:?}: {slow:?}");
}

/// A large picture whose end is missing looks like one until it is read. OK tells it, whether it was
/// read by then or not. The window stays and the page is as it was.
#[test]
fn a_large_broken_fill_is_told_at_ok() {
    let folder = Folder::new();
    let broken = folder.0.join("content/Gallery/Images/Paper Scraps/Brick/broken.png");
    noisy(1200, 800).save(&broken).unwrap();
    let bytes = fs::read(&broken).unwrap();
    fs::write(&broken, &bytes[..bytes.len() / 2]).unwrap();
    let app = folder.app();
    let mut h = harness(&app);
    let before = shown(&app);
    run(&mut h, &app, &object::CAPTION);
    pick_fill(&mut h, "broken");
    // The second time it was read before.
    for _ in 0..2 {
        press_soon(&mut h);
        wait(&mut h, "it is told", |h| {
            h.query_by_label_contains("The text could not be added.").is_some()
        });
        press(&mut h, "OK");
        assert!(is_open(&h));
        assert_eq!(shown(&app), before);
    }
    // Another one can be picked instead.
    press(&mut h, "Select Image...");
    h.get_by_role_and_label(Role::ListBoxOption, "brick").click();
    h.run();
    press(&mut h, "OK");
    press(&mut h, "OK");
    assert!(!is_open(&h));
    assert_eq!(text(&app).style.fill_image, IMAGE);
}

/// Another file took the picture's place before OK, and reading it takes long: the window waits as it
/// was and can be cancelled. When it is there, the letters get what is in the file now.
#[cfg(unix)]
#[test]
fn a_fill_that_changed_is_read_again_at_ok() {
    let folder = Folder::new();
    let file = folder.0.join("content/Gallery/Images/Paper Scraps/Brick/own.png");
    // A pipe: reading it waits until something is written.
    let to_pipe = || {
        fs::remove_file(&file).unwrap();
        assert!(std::process::Command::new("mkfifo").arg(&file).status().unwrap().success());
    };
    noisy(300, 200).save(&file).unwrap();
    let app = folder.app();
    let mut h = harness(&app);
    let before = shown(&app);
    run(&mut h, &app, &object::CAPTION);
    pick_fill(&mut h, "own");
    to_pipe();
    press_soon(&mut h);
    assert!(is_open(&h), "it waits");
    // What is typed or pressed now changes nothing.
    h.key_press(Key::Enter);
    h.step();
    assert!(is_open(&h), "it still waits");
    h.key_press(Key::Escape);
    h.step();
    h.step();
    assert!(!is_open(&h), "it is cancelled");
    // The reader can be gone before it is written: it has seen then that this is no picture.
    drop(fs::write(&file, "no picture"));
    h.run();
    assert_eq!(shown(&app), before, "nothing after Cancel");

    fs::remove_file(&file).unwrap();
    noisy(300, 200).save(&file).unwrap();
    run(&mut h, &app, &object::CAPTION);
    pick_fill(&mut h, "own");
    noisy(900, 700).save(&file).unwrap();
    press_soon(&mut h);
    wait(&mut h, "the window closes", |h| !is_open(h));
    let source = text(&app).style.fill_image;
    let read = app.borrow_mut().editor.images.get(&source).unwrap();
    assert_eq!((read.width, read.height), (900, 700));
}
