//! Words of the craft, such as scrapbooking, count as right with any English main dictionary. The
//! rules are in research/spelling.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Color32, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::{App, object};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};

/// The wave under a wrong word.
const RED: Color32 = Color32::from_rgb(214, 30, 30);

/// An app as on a computer with no dictionary, with openscrap's own content.
fn start() -> RefCell<App> {
    let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
    app.spelling.folders = Vec::new();
    app.spelling.language = Some("en-US".to_string());
    let ours = ContentRoot::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"));
    app.use_content(Content { builtin: Some(ours), user: None });
    RefCell::new(app)
}

/// An app whose system has this one small dictionary, and the folder it is in.
fn start_with(name: &str, language: &str) -> (RefCell<App>, PathBuf) {
    let folder = format!("openscrap-craft-words-{}-{name}", std::process::id());
    let folder = std::env::temp_dir().join(folder);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(name).with_extension("dic"), "1\nsummer\n").unwrap();
    fs::write(folder.join(name).with_extension("aff"), "SET UTF-8\n").unwrap();
    let app = start();
    app.borrow_mut().spelling.folders = vec![folder.clone()];
    app.borrow_mut().spelling.language = Some(language.to_string());
    (app, folder)
}

/// A new caption with its window open, once the dictionary is read.
fn caption(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    assert!(object::CAPTION.run(&mut app.borrow_mut()));
    h.run();
    let from = Instant::now();
    while app.borrow().spelling.is_reading() {
        assert!(from.elapsed() < Duration::from_secs(60), "the dictionary never came");
        std::thread::sleep(Duration::from_millis(2));
        h.step();
    }
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run();
    h.key_press(egui::Key::Backspace);
    h.run();
    h
}

/// Type as on a keyboard, a letter at a time.
fn write(h: &mut Harness<'_>, text: &str) {
    for letter in text.chars() {
        h.event(egui::Event::Text(letter.to_string()));
        h.run();
    }
}

/// How many words have a wave under them.
fn waves(h: &Harness<'_>) -> usize {
    fn count(shape: &Shape) -> usize {
        match shape {
            Shape::Vec(all) => all.iter().map(count).sum(),
            Shape::Path(path) => {
                usize::from(path.stroke.color == egui::epaint::ColorMode::Solid(RED))
            }
            _ => 0,
        }
    }
    h.output().shapes.iter().map(|one| count(&one.shape)).sum()
}

#[test]
fn scrapbooking_has_no_wave_with_the_bundled_dictionary() {
    let app = start();
    let mut h = caption(&app);
    write(&mut h, "scrapbooking ");
    assert_eq!(waves(&h), 0);
    write(&mut h, "Scrapbookers love the scrapbooker\u{2019}s cardstock ");
    assert_eq!(waves(&h), 0);
    // The dictionary is at work, and suggests the craft's words.
    write(&mut h, "scrapboking ");
    assert_eq!(waves(&h), 1);
    h.get_by_role_and_label(Role::Button, "Spelling").click();
    h.run();
    let change_to = h.get_by_role_and_label(Role::TextInput, "Change to:");
    assert_eq!(change_to.accesskit_node().value().as_deref(), Some("scrapbooking"));
}

#[test]
fn only_english_dictionaries_get_the_words() {
    for (name, language, marked) in [("en_GB", "en-GB", 1), ("fr_FR", "fr-FR", 2)] {
        let (app, folder) = start_with(name, language);
        let mut h = caption(&app);
        write(&mut h, "summer scrapbooking sumer ");
        let found = waves(&h);
        drop(h);
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found, marked, "{name}");
    }
}
