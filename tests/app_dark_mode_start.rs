//! Dark Mode in the page editor and the first screens: the stage, the scroll bars, the page tabs,
//! the Welcome screen, Create a New Scrapbook, Select A Scrapbook and Save Scrapbook As. Dark, every
//! word is easy to read on what is behind it, and the page is as it is in light. Light, the colours
//! are the ones from before there was a Dark Mode. What was decided is in research/ui-colours.md,
//! "Dark mode".

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::epaint::TextShape;
use egui::{Color32, Key, Pos2, Rect, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use image::RgbaImage;
use openscrap::app::colours::{first_screens, page_editor};
use openscrap::app::recent::Recent;
use openscrap::app::{App, file, preferences, welcome};
use openscrap::editor::{Editor, STAGE};
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};

const DARK: &str = "dark mode = yes\n";
const PICKED_STAGE: &str = "stage color = 100, 110, 120\n";

/// A folder with the settings file and two scrapbooks, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-dark-start-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        for (name, from) in [("Beach", "photo.sbm"), ("Wedding", "text.sbm")] {
            let to = folder.scrapbooks().join(name);
            fs::create_dir_all(&to).unwrap();
            fs::copy(fixture(from), to.join(format!("{name}.sbm"))).unwrap();
        }
        let red = image::RgbImage::from_pixel(136, 136, image::Rgb([200, 30, 30]));
        let thumbnail = folder.scrapbooks().join("Beach/thumbnail.dat");
        red.save_with_format(thumbnail, image::ImageFormat::Jpeg).unwrap();
        folder
    }

    fn scrapbooks(&self) -> PathBuf {
        self.0.join("scrapbooks")
    }

    /// The app as it starts with these lines in the settings file, and two pages open.
    fn start(&self, lines: &str) -> RefCell<App> {
        let settings = self.0.join("settings");
        fs::write(&settings, format!("extras = dark-mode\n{lines}")).unwrap();
        let extras = Extras::from_file_and_env(Some(&settings), None);
        let mut app = App::new(two_pages(extras));
        app.settings = Some(settings);
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        app.save.folder = Some(self.scrapbooks());
        app.recent = Recent::kept_in(self.0.join("recent"));
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project").join(name)
}

/// A page with a red paper and a caption on cream, and one more.
fn two_pages(extras: Extras) -> Editor {
    let mut pages = ProjectPages::load(&Document::read(&fixture("blank.sbm")).unwrap());
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.background = Paper::Solid(Rgba { r: 250, g: 240, b: 200, a: 255 });
    let red = Paper::Solid(Rgba { r: 200, g: 30, b: 30, a: 255 });
    page.add(ItemKind::Paper { paper: red }, Placement::new(3.0, 3.5, 1.5, 1.0));
    let text = ItemKind::Text(TextItem::new("Summer", "Ubuntu", 36.0));
    page.add(text, Placement::new(1.0, 1.0, 4.0, 1.0));
    pages.pages = vec![
        LoadedPage::new("Page 1", page),
        LoadedPage::new("Page 2", Page::new(Size::new(8.0, 8.0))),
    ];
    Editor::from_project(pages, None, extras).unwrap()
}

fn builder() -> egui_kittest::HarnessBuilder<()> {
    Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200)
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

/// The screens, in the order [`each_screen`] shows them, each with its title.
const SCREENS: [(&str, &str); 5] = [
    ("save-as", "Save Scrapbook As"),
    ("welcome", "Welcome to openscrap"),
    ("new", "Create New Scrapbook"),
    ("open", "Open Scrapbook"),
    ("open-empty", "Open Scrapbook"),
];

/// Go from screen to screen, and have a look at each: `look` gets its name and its title.
fn each_screen(
    folder: &Folder,
    h: &mut Harness<'_>,
    app: &RefCell<App>,
    mut look: impl FnMut(&mut Harness<'_>, &str, &str),
) {
    let mut screens = SCREENS.into_iter();
    let mut next = |h: &mut Harness<'_>| {
        h.remove_cursor();
        h.run();
        let (name, title) = screens.next().unwrap();
        look(h, name, title);
    };
    assert!(file::SAVE_AS.run(&mut app.borrow_mut()));
    h.run();
    next(h);
    press(h, "Cancel");
    welcome::start(&mut app.borrow_mut());
    h.run();
    next(h);
    press(h, "Create a New Scrapbook");
    next(h);
    press(h, "Cancel");
    press(h, "Open a Saved Scrapbook");
    h.get_by_role_and_label(Role::ListBoxOption, "Wedding").click();
    h.run();
    next(h);
    press(h, "Cancel");
    app.borrow_mut().save.folder = Some(folder.0.join("none here"));
    press(h, "Open a Saved Scrapbook");
    next(h);
    assert!(screens.next().is_none());
}

/// All that is drawn, from the back to the front, each with the place it is cut to.
fn drawn(h: &Harness<'_>) -> Vec<(Rect, Shape)> {
    fn add(clip: Rect, shape: &Shape, all: &mut Vec<(Rect, Shape)>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|one| add(clip, one, all)),
            one => all.push((clip, one.clone())),
        }
    }
    let mut all = Vec::new();
    for one in &h.output().shapes {
        add(one.clip_rect, &one.shape, &mut all);
    }
    all
}

/// The colour behind this place, of what is drawn before the shape `at`.
fn behind(all: &[(Rect, Shape)], at: usize, place: Pos2) -> Color32 {
    let faces = all[..at].iter().rev().filter(|(clip, _)| clip.contains(place));
    let mut faces = faces.filter_map(|(_, shape)| match shape {
        Shape::Rect(one) if one.rect.contains(place) => Some(one.fill),
        Shape::Circle(one) if one.center.distance(place) < one.radius => Some(one.fill),
        // Tabs, notes and slanted buttons: the middle of their words is well inside them.
        Shape::Path(one) if one.closed && shape.visual_bounding_rect().contains(place) => {
            Some(one.fill)
        }
        _ => None,
    });
    faces.find(|fill| fill.is_opaque()).expect("nothing is behind it")
}

/// The colours the letters are drawn in, each once. The colours asked for are not it, as egui fades
/// the letters themselves where words cannot be used now: these are see-through then.
fn inks(text: &TextShape) -> Vec<Color32> {
    let mut found = Vec::new();
    for row in &text.galley.rows {
        let looks = &row.visuals;
        for letter in &looks.mesh.vertices[looks.glyph_vertex_range.clone()] {
            let own = letter.color;
            let own = if own == Color32::PLACEHOLDER { text.fallback_color } else { own };
            let ink = text.override_text_color.unwrap_or(own);
            let ink = ink.gamma_multiply(text.opacity_factor);
            if !found.contains(&ink) {
                found.push(ink);
            }
        }
    }
    found
}

/// A word, its colour, and the one behind it.
type Word = (String, Color32, Color32);

/// The words from this one on: a window's title is drawn before all else in it.
fn words_from(h: &Harness<'_>, first: &str) -> Vec<Word> {
    let all = drawn(h);
    let is_first = |shape: &Shape| matches!(shape, Shape::Text(one) if one.galley.text() == first);
    let from = all.iter().rposition(|(_, shape)| is_first(shape));
    let from = from.unwrap_or_else(|| panic!("{first} is not shown"));
    let mut found = Vec::new();
    for (at, (clip, shape)) in all.iter().enumerate().skip(from) {
        let Shape::Text(text) = shape else { continue };
        let middle = shape.visual_bounding_rect().center();
        if !clip.contains(middle) || text.galley.text().is_empty() {
            continue;
        }
        for ink in inks(text) {
            found.push((text.galley.text().to_string(), ink, behind(&all, at, middle)));
        }
    }
    found
}

/// The colour of this word, and the one behind it.
fn colours_of(words: &[Word], known: &str) -> (Color32, Color32) {
    let found = words.iter().find(|(word, ..)| word == known);
    let (_, ink, face) = found.unwrap_or_else(|| panic!("{known} is not in {words:?}"));
    (*ink, *face)
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let light = |c: Color32| {
        let [r, g, b, _] = egui::Rgba::from(c).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    let (one, other) = (light(one), light(other));
    one.max(other) / one.min(other)
}

fn easy_to_read(words: &[Word]) {
    let notes = [first_screens::DARK.create_note, first_screens::DARK.open_note];
    for (word, ink, face) in words {
        let much = contrast(face.blend(*ink), *face);
        // What cannot be used now is fainter on purpose.
        let least = if ink.is_opaque() { 4.5 } else { 3.0 };
        assert!(much >= least, "{word:?}: {ink:?} on {face:?} is {much}");
        // The two notes are coloured paper in dark too.
        let is_dark = face.r() < 128 || notes.contains(face);
        assert!(is_dark || word.len() == 1, "{word:?} is on {face:?}, which is not dark");
    }
}

/// The fill of the stage, as drawn.
fn stage_of(h: &Harness<'_>, app: &RefCell<App>) -> Color32 {
    let stage = app.borrow().editor.stage();
    let found = drawn(h).into_iter().find_map(|(_, shape)| match shape {
        Shape::Rect(one) if one.rect == stage => Some(one.fill),
        _ => None,
    });
    found.expect("the stage is drawn")
}

/// The fills of what is drawn in this place, from the back to the front.
fn fills_in(h: &Harness<'_>, place: Rect) -> Vec<Color32> {
    let place = place.expand(0.5);
    let fills = drawn(h).into_iter().filter_map(|(_, shape)| match shape {
        Shape::Rect(one) if place.contains_rect(one.rect) => Some(one.fill),
        _ => None,
    });
    fills.collect()
}

#[test]
fn the_first_screens_are_easy_to_read_in_dark() {
    let folder = Folder::new();
    let app = folder.start(DARK);
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    each_screen(&folder, &mut h, &app, |h, name, title| {
        let shown = words_from(h, title);
        let known: &[&str] = match name {
            "welcome" => &["What would you like to do?", "Create a\nNew\nScrapbook"],
            "new" => &["Select a Theme:", "Blank Scrapbook", "OK", "CANCEL"],
            "open" => &["Select A Scrapbook:", "Beach", "Wedding", "BROWSE..."],
            "open-empty" => &["No saved scrapbooks yet. Browse opens one from another folder."],
            _ => &["New scrapbook name:", "OK", "Cancel"],
        };
        for word in known {
            colours_of(&shown, word);
        }
        easy_to_read(&shown);
    });
}

#[test]
fn a_boxs_question_and_warning_are_easy_to_read_in_dark() {
    let folder = Folder::new();
    let app = folder.start(DARK);
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    welcome::start(&mut app.borrow_mut());
    h.run();
    h.key_press(Key::Escape);
    h.run();
    let shown = words_from(&h, "Do you really want to close this program?");
    easy_to_read(&shown);
    let all = words_from(&h, "?");
    assert_eq!(colours_of(&all, "?").1, first_screens::DARK.sign);
    press(&mut h, "No");
    // With no scrapbook to pick, OK gives a warning.
    app.borrow_mut().save.folder = Some(folder.0.join("none here"));
    press(&mut h, "Open a Saved Scrapbook");
    press(&mut h, "OK");
    let shown = words_from(&h, "!");
    colours_of(&shown, "Please select a scrapbook.");
    easy_to_read(&shown);
}

#[test]
fn the_page_editor_is_dark() {
    let folder = Folder::new();
    let app = folder.start(DARK);
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let dark = &page_editor::DARK;
    assert_eq!(stage_of(&h, &app), dark.stage);
    let shown = words_from(&h, "Page 1");
    let tabs: Vec<Word> =
        shown.into_iter().filter(|(word, ..)| word.starts_with("Page ")).take(2).collect();
    assert_eq!(colours_of(&tabs, "Page 1"), (dark.tab_words, dark.shown_tab));
    assert_eq!(colours_of(&tabs, "Page 2"), (dark.tab_words, dark.strip));
    easy_to_read(&tabs);

    app.borrow_mut().editor.zoom_to(200.0);
    h.run();
    for name in ["Vertical scroll bar", "Horizontal scroll bar"] {
        let bar = h.get_by_role_and_label(Role::ScrollBar, name).rect();
        assert_eq!(fills_in(&h, bar), [dark.track, dark.thumb, dark.thumb, dark.thumb], "{name}");
    }
    assert!(contrast(dark.arrow, dark.thumb) >= 4.5);
}

#[test]
fn a_picked_stage_colour_is_kept() {
    let folder = Folder::new();
    for look in ["", DARK] {
        let app = folder.start(&format!("{PICKED_STAGE}{look}"));
        let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        assert_eq!(stage_of(&h, &app), Color32::from_rgb(100, 110, 120));
        // The usual one again.
        let mut usual = app.borrow().preferences().clone();
        usual.editor.stage = STAGE;
        app.borrow_mut().use_preferences(usual);
        h.run();
        let set = if look == DARK { &page_editor::DARK } else { &page_editor::LIGHT };
        assert_eq!(stage_of(&h, &app), set.stage);
    }
}

/// The numbers are written out here: they are the look from before Dark Mode.
#[test]
fn light_is_as_it_was() {
    let grey = Color32::from_gray;
    let (black, white) = (Color32::BLACK, Color32::WHITE);
    let lilac_words = Color32::from_rgb(134, 66, 184);
    let folder = Folder::new();
    let app = folder.start("");
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    assert_eq!(stage_of(&h, &app), grey(220));
    let tint = Color32::from_rgba_unmultiplied(48, 150, 250, 130);
    assert_eq!(first_screens::LIGHT.picked_tint, tint);
    let shown = words_from(&h, "Page 1");
    assert_eq!(colours_of(&shown, "Page 1"), (black, white));
    assert_eq!(colours_of(&shown, "Page 2"), (black, grey(245)));
    app.borrow_mut().editor.zoom_to(200.0);
    h.run();
    let bar = h.get_by_role_and_label(Role::ScrollBar, "Vertical scroll bar").rect();
    assert_eq!(fills_in(&h, bar), [grey(240), white, white, white]);

    each_screen(&folder, &mut h, &app, |h, name, title| {
        let shown = words_from(h, title);
        assert_eq!(colours_of(&shown, title), (black, grey(225)), "{name}");
        let known = match name {
            "welcome" => vec![
                ("What would you like to do?", black, white),
                ("Create a\nNew\nScrapbook", black, Color32::from_rgb(246, 176, 66)),
                ("Open a\nSaved\nScrapbook", black, Color32::from_rgb(255, 225, 77)),
            ],
            "new" => vec![
                ("Select a Theme:", lilac_words, white),
                ("Blank Scrapbook", white, Color32::from_rgb(48, 150, 250)),
                ("OK", lilac_words, Color32::from_rgb(248, 243, 252)),
            ],
            "open" => vec![
                ("Select A Scrapbook:", lilac_words, white),
                ("Beach", black, white),
                ("Wedding", white, Color32::from_rgb(48, 150, 250)),
                ("CANCEL", lilac_words, Color32::from_rgb(248, 243, 252)),
            ],
            "open-empty" => vec![(
                "No saved scrapbooks yet. Browse opens one from another folder.",
                black,
                white,
            )],
            _ => vec![("New scrapbook name:", black, grey(245))],
        };
        for (word, ink, face) in known {
            assert_eq!(colours_of(&shown, word), (ink, face), "{name}: {word}");
        }
    });
}

/// `None` when this machine has no GPU. Each window needs one of its own.
fn gpu() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let Ok(made) = made else {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter on this machine");
        return None;
    };
    Some(made)
}

/// Pictures to look at: `target/tmp/dark-mode-start-shots`.
#[test]
fn the_page_is_the_same_in_both_looks() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-start-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut pages: Vec<RgbaImage> = Vec::new();
    let looks = [("light", ""), ("dark", DARK), ("dark-picked-stage", PICKED_STAGE)];
    for (look, lines) in looks {
        let folder = Folder::new();
        let lines =
            if look == "dark-picked-stage" { format!("{lines}{DARK}") } else { lines.into() };
        let app = folder.start(&lines);
        let Some(made) = gpu() else { return };
        app.borrow_mut().editor.attach_gpu(&made).unwrap();
        let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made);
        let mut h = builder().renderer(renderer).build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        let shot = |h: &mut Harness<'_>, name: &str| {
            let picture = h.render().unwrap();
            picture.save(dir.join(format!("{name}-{look}.png"))).unwrap();
            picture
        };
        let picture = shot(&mut h, "editor");
        let (from, to) = {
            let editor = &app.borrow().editor;
            (editor.to_screen((0.0, 0.0)), editor.to_screen((8.0, 8.0)))
        };
        let (left, top) = (from.x.ceil() as u32, from.y.ceil() as u32);
        let (width, height) = (to.x as u32 - left, to.y as u32 - top);
        assert!(width > 300, "the page is in view");
        // Beside the page.
        let stage = picture.get_pixel(left - 4, top + height / 2).0;
        let wanted = match look {
            "light" => [220, 220, 220, 255],
            "dark" => page_editor::DARK.stage.to_array(),
            _ => [100, 110, 120, 255],
        };
        assert_eq!(stage, wanted, "{look}");
        pages.push(image::imageops::crop_imm(&picture, left, top, width, height).to_image());
        app.borrow_mut().editor.zoom_to(200.0);
        h.run();
        shot(&mut h, "scrolled");
        if look != "dark-picked-stage" {
            each_screen(&folder, &mut h, &app, |h, name, _| drop(shot(h, name)));
        }
    }
    assert!(pages[0] == pages[1], "the page changes with the look");
    assert!(pages[0] == pages[2]);
}
