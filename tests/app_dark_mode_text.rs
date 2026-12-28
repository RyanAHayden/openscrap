//! Dark Mode in what is there to be read: openscrap Help, the About box and the marks under wrong
//! words. Dark, every word is easy to read on what is behind it; light, the colours are the ones
//! from before there was a Dark Mode. What was decided is in research/ui-colours.md, "Dark mode".

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::epaint::ColorMode;
use egui::{Color32, Key, Rect, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::{App, colours, object, preferences};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};

/// A folder with the settings file and a small dictionary, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-dark-text-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        fs::write(folder.0.join("en_US.dic"), "2\nsummer\nday\n").unwrap();
        fs::write(folder.0.join("en_US.aff"), "SET UTF-8\n").unwrap();
        folder
    }

    fn start(&self, dark: bool) -> RefCell<App> {
        let settings = self.0.join("settings");
        let choice = if dark { "dark mode = yes\n" } else { "" };
        fs::write(&settings, format!("extras = dark-mode\n{choice}")).unwrap();
        let extras = Extras::from_file_and_env(Some(&settings), None);
        let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), extras));
        app.settings = Some(settings);
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        app.spelling.folders = vec![self.0.clone()];
        app.spelling.language = Some("en-US".to_string());
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn builder() -> egui_kittest::HarnessBuilder<()> {
    Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200)
}

fn press(h: &mut Harness<'_>, key: Key) {
    h.key_press(key);
    h.run();
}

fn topic(h: &mut Harness<'_>, title: &str) {
    h.query_all_by_label(title).next().unwrap().scroll_to_me();
    h.run();
    h.query_all_by_label(title).next().unwrap().click();
    h.run();
}

/// Open a caption's window and type a word that is right and one that is wrong.
fn misspell(h: &mut Harness<'_>, app: &RefCell<App>) {
    assert!(object::CAPTION.run(&mut app.borrow_mut()));
    h.run();
    let from = Instant::now();
    while app.borrow().spelling.is_reading() {
        assert!(from.elapsed() < Duration::from_secs(60), "the dictionary never came");
        std::thread::sleep(Duration::from_millis(2));
        h.step();
    }
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    h.run();
    h.event(egui::Event::Text("summer sumer day".to_string()));
    h.run();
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
fn behind(all: &[(Rect, Shape)], at: usize, place: egui::Pos2) -> Color32 {
    let faces = all[..at].iter().rev().filter_map(|(clip, shape)| match shape {
        Shape::Rect(one) if one.fill.is_opaque() => {
            (one.rect.contains(place) && clip.contains(place)).then_some(one.fill)
        }
        _ => None,
    });
    faces.into_iter().next().expect("nothing is behind it")
}

/// The words in the front window with this one in it: each with its colour and the one behind it.
fn words(h: &Harness<'_>, known: &str) -> Vec<(String, Color32, Color32)> {
    let all = drawn(h);
    let is_known = |shape: &Shape| matches!(shape, Shape::Text(one) if one.galley.text() == known);
    let at = all.iter().rposition(|(_, shape)| is_known(shape)).expect("it is not shown");
    let place = all[at].1.visual_bounding_rect().center();
    let window = all[..at].iter().enumerate().rev().find_map(|(at, (_, shape))| match shape {
        Shape::Rect(one) if one.fill.is_opaque() && one.rect.contains(place) => {
            (one.rect.width() > 300.0 && one.rect.height() > 100.0).then_some((at, one.rect))
        }
        _ => None,
    });
    let (from, window) = window.expect("it is in no window");
    let mut found = Vec::new();
    for (at, (clip, shape)) in all.iter().enumerate().skip(from) {
        let Shape::Text(text) = shape else { continue };
        let middle = shape.visual_bounding_rect().center();
        if !window.contains(middle) || !clip.contains(middle) || text.galley.text().is_empty() {
            continue;
        }
        for section in &text.galley.job.sections {
            let own = section.format.color;
            let own = if own == Color32::PLACEHOLDER { text.fallback_color } else { own };
            let ink = text.override_text_color.unwrap_or(own);
            found.push((text.galley.text().to_string(), ink, behind(&all, at, middle)));
        }
    }
    found
}

/// The waves under wrong words: the colour of each and the one behind it.
fn waves(h: &Harness<'_>, wanted: Color32) -> Vec<(Color32, Color32)> {
    let all = drawn(h);
    let paths = all.iter().enumerate().filter_map(|(at, (_, shape))| match shape {
        Shape::Path(path) if path.stroke.color == ColorMode::Solid(wanted) => {
            Some((wanted, behind(&all, at, shape.visual_bounding_rect().center())))
        }
        _ => None,
    });
    paths.collect()
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let light = |c: Color32| {
        let [r, g, b, _] = egui::Rgba::from(c).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    let (one, other) = (light(one), light(other));
    one.max(other) / one.min(other)
}

fn easy_to_read(words: &[(String, Color32, Color32)]) {
    for (word, ink, face) in words {
        let much = contrast(*ink, *face);
        assert!(much >= 4.5, "{word:?}: {ink:?} on {face:?} is {much}");
        assert!(face.r() < 128, "{word:?} is on {face:?}, which is not dark");
    }
}

/// The colour of these words, and the one behind them.
fn colours_of(words: &[(String, Color32, Color32)], known: &str) -> (Color32, Color32) {
    let found = words.iter().find(|(word, ..)| word == known);
    let (_, ink, face) = found.unwrap_or_else(|| panic!("{known} is not shown"));
    (*ink, *face)
}

const ABOUT: &str = "An open-source digital scrapbooking app";
const NOTE: &str = "openscrap is an independent project with content of its own.";

#[test]
fn help_is_easy_to_read_in_dark() {
    let folder = Folder::new();
    let app = folder.start(true);
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    press(&mut h, Key::F1);
    for title in ["Getting started", "Templates", "File menu", "View menu"] {
        topic(&mut h, title);
        let shown = words(&h, title);
        assert!(shown.len() > 10, "{title}: {shown:?}");
        easy_to_read(&shown);
    }
}

#[test]
fn about_is_easy_to_read_in_dark() {
    let folder = Folder::new();
    let app = folder.start(true);
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    press(&mut h, Key::F12);
    let shown = words(&h, ABOUT);
    assert_eq!(shown.len(), 4, "{shown:?}");
    easy_to_read(&shown);
}

#[test]
fn a_wrong_words_wave_is_easy_to_see_in_dark() {
    let folder = Folder::new();
    let app = folder.start(true);
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    misspell(&mut h, &app);
    let shown = waves(&h, colours::text::DARK.wrong_word);
    assert_eq!(shown.len(), 1);
    for (ink, face) in shown {
        assert!(contrast(ink, face) >= 4.5, "{ink:?} on {face:?}");
        assert!(face.r() < 128, "the box is {face:?}");
    }
}

/// The numbers are written out here: they are the look from before Dark Mode.
#[test]
fn light_is_as_it_was() {
    let grey = Color32::from_gray;
    let folder = Folder::new();
    let app = folder.start(false);
    let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    press(&mut h, Key::F1);
    topic(&mut h, "File menu");
    let shown = words(&h, "File menu");
    let help = openscrap::app::file::NEW.help;
    assert_eq!(colours_of(&shown, openscrap::app::file::NEW.name).0, grey(30));
    assert_eq!(colours_of(&shown, help).0, grey(95));
    app.borrow_mut().help.page = None;
    press(&mut h, Key::F12);
    let shown = words(&h, ABOUT);
    assert_eq!(colours_of(&shown, openscrap::NAME), (grey(20), Color32::WHITE));
    let version = format!("Version {}", openscrap::VERSION);
    assert_eq!(colours_of(&shown, &version), (grey(60), Color32::WHITE));
    assert_eq!(colours_of(&shown, ABOUT), (grey(30), Color32::WHITE));
    assert_eq!(colours_of(&shown, NOTE), (grey(95), Color32::WHITE));
    press(&mut h, Key::Escape);
    misspell(&mut h, &app);
    assert_eq!(waves(&h, Color32::from_rgb(214, 30, 30)).len(), 1);
}

/// `None` when this machine has no GPU. Each window needs one of its own.
fn renderer() -> Option<egui_kittest::wgpu::WgpuTestRenderer> {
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
    Some(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
}

/// Pictures to look at: `target/tmp/dark-mode-text-shots`.
#[test]
fn they_are_drawn() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-text-shots");
    fs::create_dir_all(&dir).unwrap();
    let mut pictures = Vec::new();
    for (dark, look) in [(false, "light"), (true, "dark")] {
        let folder = Folder::new();
        let app = folder.start(dark);
        let Some(renderer) = renderer() else { return };
        let mut h = builder().renderer(renderer).build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        let mut shot = |h: &mut Harness<'_>, name: &str| {
            let picture = h.render().unwrap();
            picture.save(dir.join(format!("{name}-{look}.png"))).unwrap();
            pictures.push(picture);
        };
        press(&mut h, Key::F1);
        shot(&mut h, "help");
        topic(&mut h, "View menu");
        shot(&mut h, "help-menu");
        app.borrow_mut().help.page = None;
        press(&mut h, Key::F12);
        shot(&mut h, "about");
        press(&mut h, Key::Escape);
        misspell(&mut h, &app);
        assert!(h.query_by_role_and_label(Role::Button, "OK").is_some());
        shot(&mut h, "wave");
    }
    let (light, dark) = pictures.split_at(4);
    for (one, other) in light.iter().zip(dark) {
        assert_ne!(one, other);
    }
}
