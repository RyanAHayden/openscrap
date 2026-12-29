//! The spell checker driven in the app's window: the Spelling window, checking as you type, the
//! right-click menu, and the Spell Checker page in Preferences. The rules are in
//! research/spelling.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use egui::accesskit::Toggled;
use egui::{Color32, Key, Modifiers, PointerButton, Pos2, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::open::Browsing;
use openscrap::app::preferences::{self, Preferences};
use openscrap::app::{App, edit, object, settings};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Size};
use took::Took;

mod took;

const RULES: &str = "SET UTF-8\nTRY esianrtolcdugmphbyfvkwz\n\nSFX S Y 1\nSFX S 0 s .\n";
const WORDS: &str = "14\nsummer/S\nday/S\nthe\nat\nour\nlake/S\nand\nphoto/S\nwe\nswam\nthis\n\
                     don't\nin\n";
/// The wave under a wrong word.
const RED: Color32 = Color32::from_rgb(214, 30, 30);

/// A renderer, or `None` when this machine has no GPU. Set `OPENSCRAP_REQUIRE_GPU=1` to make that a
/// failure instead of a skip.
fn renderer() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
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

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// With an English dictionary, and a German one in the encoding of old ones.
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-spelling-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(path.join("hunspell/dict-de")).unwrap();
        let folder = Folder(path.canonicalize().unwrap());
        fs::write(folder.english(), WORDS).unwrap();
        fs::write(folder.english().with_extension("aff"), RULES).unwrap();
        fs::write(folder.german(), b"2\nsch\xf6n\ntag\n").unwrap();
        fs::write(folder.german().with_extension("aff"), "SET ISO8859-1\n").unwrap();
        // Hyphenation is no dictionary: it has no rules beside it.
        fs::write(folder.0.join("hunspell/hyph_en_US.dic"), "UTF-8\n").unwrap();
        folder
    }

    fn english(&self) -> PathBuf {
        self.0.join("hunspell/en_US.dic")
    }

    fn german(&self) -> PathBuf {
        self.0.join("hunspell/dict-de/de_DE_frami.dic")
    }

    fn custom(&self) -> PathBuf {
        self.0.join("config/Custom.dic")
    }

    fn start_in(&self, language: &str) -> RefCell<App> {
        let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
        app.settings = Some(self.0.join("config/settings"));
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        app.spelling.folders = vec![self.0.join("hunspell"), self.0.join("not there")];
        app.spelling.language = Some(language.to_string());
        RefCell::new(app)
    }

    fn start(&self) -> RefCell<App> {
        self.start_in("en-US")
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

fn has(h: &Harness<'_>, role: Role, name: &str) -> bool {
    h.query_by_role_and_label(role, name).is_some()
}

fn says(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn value(h: &Harness<'_>, field: &str) -> String {
    h.get_by_role_and_label(Role::TextInput, field).value().unwrap_or_default()
}

/// The text in the box of the text's window.
fn words(h: &Harness<'_>) -> String {
    let boxes = h.query_all(
        egui_kittest::kittest::by()
            .label("Text")
            .predicate(|node| matches!(node.role(), Role::TextInput | Role::MultilineTextInput)),
    );
    boxes.last().expect("no text box").value().unwrap_or_default()
}

/// A new text of this kind, with its window open and nothing in the box.
fn new_text(h: &mut Harness<'_>, app: &RefCell<App>, kind: &openscrap::app::commands::Command) {
    assert!(kind.run(&mut app.borrow_mut()));
    h.run();
    wait_for_dictionaries(h, app);
    key(h, Modifiers::COMMAND, Key::A);
    key(h, Modifiers::NONE, Key::Backspace);
    assert_eq!(words(h), "");
}

/// The main dictionaries are read beside the window: wait until it has them.
fn wait_for_dictionaries(h: &mut Harness<'_>, app: &RefCell<App>) {
    let from = Instant::now();
    while app.borrow().spelling.is_reading() {
        assert!(from.elapsed() < Duration::from_secs(60), "the dictionaries never came");
        std::thread::sleep(Duration::from_millis(2));
        h.step();
    }
    h.run();
}

/// Type as on a keyboard, a letter at a time.
fn write(h: &mut Harness<'_>, text: &str) {
    for letter in text.chars() {
        if letter == '\n' {
            h.key_press(Key::Enter);
        } else {
            h.event(egui::Event::Text(letter.to_string()));
        }
        h.run();
    }
}

fn right_click(h: &mut Harness<'_>, at: Pos2) {
    h.hover_at(at);
    h.run();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.run();
    }
}

/// The rows of the open menu, top to bottom.
fn rows(h: &Harness<'_>) -> Vec<String> {
    let rows = h.query_all_by_role(Role::MenuItem);
    let mut rows: Vec<_> = rows
        .map(|row| (row.rect().top(), row.accesskit_node().label().unwrap_or_default().to_string()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, name)| name).collect()
}

fn pick(h: &mut Harness<'_>, row: &str) {
    h.get_by_role_and_label(Role::MenuItem, row).click();
    h.run();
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

fn text(app: &RefCell<App>) -> String {
    let app = app.borrow();
    let page = &app.editor.page;
    let last = page.get(*page.ids().last().expect("nothing on the page")).unwrap();
    let ItemKind::Text(text) = &last.kind else { panic!("not a text") };
    text.text.clone()
}

/// Open Preferences on the Spell Checker page.
fn page(h: &mut Harness<'_>, app: &RefCell<App>) {
    assert!(edit::PREFERENCES.run(&mut app.borrow_mut()));
    h.run();
    h.get_by_role_and_label(Role::ListBoxOption, "Spell Checker").click();
    h.run();
}

fn tick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::CheckBox, name).click();
    h.run();
}

#[test]
fn the_spelling_window_changes_ignores_and_adds() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    new_text(&mut h, &app, &object::JOURNAL_TEXT);
    write(&mut h, "Sumer days at Kaylee's laek, sumer Rycroft laek zzyzx sumer");
    press(&mut h, "Spelling");
    // The first wrong word, with the best suggestion ready.
    assert!(says(&h, "Not in dictionary:"));
    assert_eq!(value(&h, "Change to:"), "Summer");
    press(&mut h, "Change");
    assert!(words(&h).starts_with("Summer days at Kaylee's"));

    // Added to the custom dictionary, on the disk too.
    press(&mut h, "Add");
    assert_eq!(fs::read_to_string(folder.custom()).unwrap(), "Kaylee's\n");

    // A suggestion from the list, for this and all the same after it.
    let suggestion = h.get_by_role_and_label(Role::ListBoxOption, "lake");
    suggestion.click();
    h.run();
    assert_eq!(value(&h, "Change to:"), "lake");
    press(&mut h, "Change All");
    assert!(words(&h).contains("lake, sumer Rycroft lake"), "{}", words(&h));
    press(&mut h, "Ignore All");
    press(&mut h, "Ignore");
    // What is typed there counts.
    key(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "photos");
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(says(&h, "The spelling check is complete."));
    press(&mut h, "OK");
    let all = "Summer days at Kaylee's lake, sumer Rycroft lake photos sumer";
    assert_eq!(words(&h), all, "Ignore All goes for the last one too");
    press(&mut h, "OK");
    assert_eq!(text(&app), all);

    // It is all known the next time, and after a start only the added word.
    new_text(&mut h, &app, &object::JOURNAL_TEXT);
    write(&mut h, "Kaylee's sumer ");
    assert_eq!(waves(&h), 0);
    drop(h);
    let again = folder.start();
    let mut h = harness(&again);
    new_text(&mut h, &again, &object::JOURNAL_TEXT);
    write(&mut h, "Kaylee's sumer ");
    assert_eq!(waves(&h), 1);
}

#[test]
fn every_text_window_has_it_and_cancel_drops_what_was_changed() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    for kind in [&object::CAPTION, &object::RIBBON_TEXT, &object::JOURNAL_TEXT] {
        new_text(&mut h, &app, kind);
        write(&mut h, "sumer");
        press(&mut h, "Spelling");
        press(&mut h, "Change");
        assert!(says(&h, "The spelling check is complete."));
        key(&mut h, Modifiers::NONE, Key::Enter);
        assert_eq!(words(&h), "summer");
        press(&mut h, "Spelling");
        assert!(says(&h, "The spelling check is complete."), "nothing is wrong now");
        press(&mut h, "OK");
        // Escape closes the Spelling window only.
        write(&mut h, " laek");
        press(&mut h, "Spelling");
        key(&mut h, Modifiers::NONE, Key::Escape);
        assert!(!says(&h, "Not in dictionary:"));
        assert_eq!(words(&h), "summer laek");
        press(&mut h, "Cancel");
        assert!(app.borrow().editor.page.ids().is_empty());
    }
}

#[test]
fn wrong_words_are_marked_while_typing() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    new_text(&mut h, &app, &object::CAPTION);
    write(&mut h, "summer sumer");
    assert_eq!(waves(&h), 0, "it is not finished yet");
    write(&mut h, " laek");
    assert_eq!(waves(&h), 1);
    write(&mut h, " ");
    assert_eq!(waves(&h), 2);
    // These are left alone: capitals, numbers, addresses, initials.
    write(&mut h, "NASA 4th www.sumer.com me@sumer.org laek.jpg C:\\laek J K ");
    assert_eq!(waves(&h), 2);
    write(&mut h, "don\u{2019}t days-photos \"lakes\" ");
    assert_eq!(waves(&h), 2);
}

/// A text window does not wait for a large dictionary that is not read yet; its waves come after.
/// The first window of a process also lists the system's fonts, which is not measured here.
#[test]
fn a_large_dictionary_is_read_beside_the_window() {
    let folder = Folder::new();
    let parts = ["ba", "de", "fi", "go", "lu", "mar", "nes", "pol", "rit", "sun"];
    // A release build reads many in the time a busy machine can hold a frame up: more of them there.
    let count: usize = if cfg!(debug_assertions) { 60_000 } else { 300_000 };
    let made = (0..count).map(|at| {
        let digits = [at / 100_000, at / 10_000, at / 1000, at / 100, at / 10, at];
        digits.map(|digit| parts[digit % 10]).concat() + "/S\n"
    });
    let words_there = format!("{}\nsummer/S\n{}", count + 1, made.collect::<String>());
    fs::write(folder.english(), &words_there).unwrap();
    let reading = Took::time_of(|| {
        std::hint::black_box(spellbook::Dictionary::new(RULES, &words_there).unwrap());
    });
    // Less than an eighth of the reading. A debug build's frames are many times slower: there less
    // than all of it.
    let part = if cfg!(debug_assertions) { 1 } else { 8 };
    // Other programs can hold one frame up, not the quickest of a few.
    let took: Vec<Took> = (0..5)
        .map(|_| {
            // Each app has read nothing yet.
            let app = folder.start();
            let mut h = harness(&app);
            let first = Took::time_of(|| {
                assert!(object::CAPTION.run(&mut app.borrow_mut()));
                h.step();
            });
            // The window is measured in its first frame, and shown in the next.
            let took = first.longer(Took::time_of(|| h.step()));
            assert!(has(&h, Role::Button, "Cancel"), "no window yet");
            h.run();
            key(&mut h, Modifiers::COMMAND, Key::A);
            // Typed at once, and marked in the end with nothing more typed.
            h.event(egui::Event::Text("summer sumer badefigolumar ".to_string()));
            h.run();
            wait_for_dictionaries(&mut h, &app);
            assert_eq!((words(&h).as_str(), waves(&h)), ("summer sumer badefigolumar ", 1));
            took
        })
        .collect();
    let quickest = took.iter().copied().reduce(Took::shorter).unwrap();
    println!("opened in {quickest:?} at best of {took:?}; read in {reading:?}");
    assert!(!quickest.reaches(reading, part), "the window took {quickest:?}, reading {reading:?}");
}

/// The Spelling button pressed before the dictionary is read waits for it.
#[test]
fn the_spelling_button_waits_for_the_dictionary() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    assert!(object::CAPTION.run(&mut app.borrow_mut()));
    h.step();
    key(&mut h, Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("summer sumer".to_string()));
    h.step();
    press(&mut h, "Spelling");
    assert!(says(&h, "Not in dictionary:"));
    assert_eq!(value(&h, "Change to:"), "summer");
}

#[test]
fn the_right_click_menu_changes_a_word() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    new_text(&mut h, &app, &object::CAPTION);
    write(&mut h, "laek Rycroft sumer ");
    assert_eq!(waves(&h), 3);
    let own = ["Ignore All", "Add to Dictionary", "Check Spelling..."];
    // On the first letters of the box.
    let field = h.get_by_role_and_label(Role::TextInput, "Text").rect();
    let at = field.left_center() + vec2(12.0, 0.0);
    right_click(&mut h, at);
    let shown = rows(&h);
    assert!(shown.len() <= 5 + own.len(), "{shown:?}");
    assert!(shown.contains(&"lake".to_string()), "{shown:?}");
    assert_eq!(shown[shown.len() - own.len()..], own);
    // Escape closes the menu, not the window.
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(rows(&h).is_empty());
    assert_eq!(words(&h), "laek Rycroft sumer ");

    // With the menu open on another word, a right-click moves it to this one.
    right_click(&mut h, at + vec2(40.0, 0.0));
    assert!(!rows(&h).is_empty() && !rows(&h).contains(&"lake".to_string()), "{:?}", rows(&h));
    right_click(&mut h, at);
    pick(&mut h, "lake");
    assert!(rows(&h).is_empty(), "a pick closes the menu");
    assert_eq!(words(&h), "lake Rycroft sumer ");
    assert_eq!(waves(&h), 2);
    // The caret is after the word, and undo takes the change back.
    write(&mut h, "s");
    assert_eq!(words(&h), "lakes Rycroft sumer ");
    key(&mut h, Modifiers::NONE, Key::Backspace);
    right_click(&mut h, at);
    assert!(rows(&h).is_empty(), "a right word has no menu");
    right_click(&mut h, at + vec2(300.0, 0.0));
    assert!(rows(&h).is_empty(), "nor has the empty part of the box");
    key(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "laek ");
    right_click(&mut h, at);
    pick(&mut h, "lake");
    assert_eq!(words(&h), "lake ");
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(words(&h), "laek ");

    for (word, picked) in [("Rycroft", "Add to Dictionary"), ("sumer", "Ignore All")] {
        key(&mut h, Modifiers::COMMAND, Key::A);
        write(&mut h, &format!("{word} "));
        assert_eq!(waves(&h), 1);
        right_click(&mut h, at);
        pick(&mut h, picked);
        assert_eq!(waves(&h), 0, "{picked}");
        assert_eq!(words(&h), format!("{word} "));
    }
    assert_eq!(fs::read_to_string(folder.custom()).unwrap(), "Rycroft\n");

    // The last one opens the Spelling window. A word with nothing near it has no suggestions.
    key(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "zzyzxqqj ");
    right_click(&mut h, at);
    assert_eq!(rows(&h)[0], "(no suggestions)");
    // Typing on while the menu is open changes the word: the menu goes.
    write(&mut h, "k");
    assert!(rows(&h).is_empty());
    right_click(&mut h, at);
    pick(&mut h, "Check Spelling...");
    assert!(says(&h, "Not in dictionary:"));
    press(&mut h, "Close");
    press(&mut h, "Cancel");
    assert!(app.borrow().editor.page.ids().is_empty());
}

#[test]
fn slips_are_put_right_and_undo_takes_that_back() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    new_text(&mut h, &app, &object::JOURNAL_TEXT);
    for (typed, right) in [
        ("teh ", "the "),
        ("Teh,", "The,"),
        ("dont!", "don't!"),
        ("THis ", "This "),
        ("adn\n", "and\n"),
        // Not a sure slip, no word after all, and one that is not ended.
        ("sumer ", "sumer "),
        ("ZZyzx ", "ZZyzx "),
        ("teh", "teh"),
        // Its right word is not in this dictionary.
        ("freind ", "freind "),
        ("www.teh ", "www.teh "),
    ] {
        key(&mut h, Modifiers::COMMAND, Key::A);
        write(&mut h, typed);
        assert_eq!(words(&h), right, "{typed:?}");
    }
    key(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "at teh ");
    assert_eq!(words(&h), "at the ");
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!(words(&h), "at teh ");
    write(&mut h, "lake ");
    assert_eq!(words(&h), "at teh lake ", "it stays taken back");
}

#[test]
fn each_option_does_what_it_says() {
    let folder = Folder::new();
    let app = folder.start();
    let set = |change: &dyn Fn(&mut Preferences)| {
        let mut preferences = Preferences::default();
        change(&mut preferences);
        app.borrow_mut().use_preferences(preferences);
    };
    let mut h = harness(&app);
    let mut marked = |typed: &str| {
        new_text(&mut h, &app, &object::JOURNAL_TEXT);
        write(&mut h, typed);
        let marked = (words(&h), waves(&h));
        press(&mut h, "Cancel");
        marked
    };
    let is = |text: &str, waves: usize| (text.to_string(), waves);
    set(&|all| all.spelling.as_you_type = false);
    assert_eq!(marked("sumer "), is("sumer ", 0));
    set(&|all| all.spelling.auto_correct = false);
    assert_eq!(marked("teh THis "), is("teh This ", 1));
    set(&|all| all.spelling.two_capitals = false);
    assert_eq!(marked("teh THis "), is("the THis ", 1));
    set(&|all| all.spelling.ignore_uppercase = false);
    assert_eq!(marked("NASA DAYS "), is("NASA DAYS ", 1));
    set(&|all| all.spelling.ignore_numbers = false);
    assert_eq!(marked("sumer2 2026 "), is("sumer2 2026 ", 1));
    set(&|all| all.spelling.ignore_addresses = false);
    assert_eq!(marked("sumer.com "), is("sumer.com ", 2));
    set(&|all| all.spelling.capitalize_sentences = true);
    let typed = "we swam. a day at the lake! \"the photos\" and\nour days... and\n\nour ";
    let right = "We swam. A day at the lake! \"The photos\" and\nour days... and\n\nOur ";
    assert_eq!(marked(typed), is(right, 0));

    // Suggestions only when asked, and none from the custom dictionary.
    fs::create_dir_all(folder.custom().parent().unwrap()).unwrap();
    fs::write(folder.custom(), "Rycroft\n").unwrap();
    for (main_only, there) in [(false, true), (true, false)] {
        set(&|all| {
            all.spelling.always_suggest = false;
            all.spelling.main_only = main_only;
        });
        new_text(&mut h, &app, &object::JOURNAL_TEXT);
        write(&mut h, "Rycrofft");
        press(&mut h, "Spelling");
        assert!(!has(&h, Role::ListBoxOption, "Rycroft"));
        assert_eq!(value(&h, "Change to:"), "Rycrofft");
        press(&mut h, "Suggest");
        assert_eq!(has(&h, Role::ListBoxOption, "Rycroft"), there);
        press(&mut h, "Close");
        press(&mut h, "Cancel");
    }
}

/// The dictionaries openscrap brings.
fn brought() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Dictionaries")
}

/// An app as on a computer with no dictionary, with openscrap's own content.
fn start_with_none(folder: &Folder, language: Option<&str>) -> RefCell<App> {
    let app = folder.start();
    {
        let mut app = app.borrow_mut();
        app.spelling.folders = vec![folder.0.join("not there")];
        app.spelling.language = language.map(str::to_string);
        let ours = ContentRoot::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"));
        app.use_content(Content { builtin: Some(ours), user: None });
    }
    app
}

#[test]
fn with_no_system_dictionary_the_english_one_it_brings_is_used() {
    for language in [Some("en-US"), Some("en_GB.UTF-8"), Some("C"), None] {
        let folder = Folder::new();
        let app = start_with_none(&folder, language);
        let mut h = harness(&app);
        page(&mut h, &app);
        assert!(has(&h, Role::ListBoxOption, "en_US"), "{language:?}");
        assert!(!says(&h, "No dictionary was found"));
        // Otherwise teh is put right as it is typed.
        tick(&mut h, "Auto-correct text as you type");
        press(&mut h, "OK");
        assert_eq!(app.borrow().preferences().spelling.main, None, "it is not named");
        new_text(&mut h, &app, &object::CAPTION);
        write(&mut h, "the ");
        assert_eq!(waves(&h), 0, "{language:?}");
        write(&mut h, "teh ");
        assert_eq!((words(&h).as_str(), waves(&h)), ("the teh ", 1), "{language:?}");
        write(&mut h, "grandma\u{2019}s birthday can't scrapbook photos ");
        assert_eq!(waves(&h), 1, "{language:?}");
        press(&mut h, "Spelling");
        assert_eq!(value(&h, "Change to:"), "the");
    }

    // It is no use for another language, but can be added.
    let folder = Folder::new();
    let app = start_with_none(&folder, Some("fr-FR"));
    let mut h = harness(&app);
    page(&mut h, &app);
    assert!(says(&h, "No dictionary was found for your language."));
    press(&mut h, "Add");
    press(&mut h, "en_US");
    press(&mut h, "OK");
    let main = app.borrow().preferences().spelling.main.clone();
    assert_eq!(main, Some(vec![brought().join("en_US.dic")]));
}

/// The system's dictionary for the language goes before the one openscrap brings, also when only
/// another country's is there.
#[test]
fn a_system_dictionary_comes_before_the_one_it_brings() {
    let folder = Folder::new();
    for name in ["en_US", "en_ZA"] {
        let file = folder.0.join("hunspell").join(name).with_extension("dic");
        if name != "en_US" {
            for ending in ["dic", "aff"] {
                let from = folder.english().with_extension(ending);
                fs::rename(from, file.with_extension(ending)).unwrap();
            }
        }
        let app = start_with_none(&folder, Some("en-US"));
        app.borrow_mut().spelling.folders = vec![folder.0.join("hunspell")];
        let mut h = harness(&app);
        page(&mut h, &app);
        assert!(has(&h, Role::ListBoxOption, name), "{name}");
        press(&mut h, "OK");
        new_text(&mut h, &app, &object::CAPTION);
        // A word that only the one openscrap brings has.
        write(&mut h, "summer window ");
        assert_eq!(waves(&h), 1, "{name}");
    }
}

/// Its licence asks for the notices to go with it, and its source is written down.
#[test]
fn the_dictionary_it_brings_has_its_licence() {
    let notes = fs::read_to_string(brought().join("README_en_US.txt")).unwrap();
    assert!(notes.contains("by Kevin Atkinson") && notes.contains("Geoff Kuenning"));
    let list = brought().parent().unwrap().join("LICENSES.md");
    let list = fs::read_to_string(list).unwrap();
    assert!(list.contains("Dictionaries/en_US.dic") && list.contains("README_en_US.txt"));
}

#[test]
fn without_a_dictionary_it_says_what_to_do() {
    let folder = Folder::new();
    // There is none for French, and an English one is no use then.
    let app = folder.start_in("fr-FR");
    let mut h = harness(&app);
    new_text(&mut h, &app, &object::CAPTION);
    write(&mut h, "sumer teh ");
    assert_eq!((words(&h).as_str(), waves(&h)), ("sumer teh ", 0));
    press(&mut h, "Spelling");
    assert!(says(&h, "Install a Hunspell dictionary"));
    press(&mut h, "OK");
    assert_eq!(words(&h), "sumer teh ");
}

#[test]
fn the_page_has_its_defaults_and_is_kept() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    page(&mut h, &app);
    let boxes: Vec<(String, bool)> = h
        .query_all_by_role(Role::CheckBox)
        .map(|one| {
            let node = one.accesskit_node();
            (node.label().unwrap_or_default(), node.toggled() == Some(Toggled::True))
        })
        .collect();
    let named: Vec<(&str, bool)> = boxes.iter().map(|(name, on)| (name.as_str(), *on)).collect();
    let all = [
        ("Check spelling as you type", true),
        ("Auto-correct text as you type", true),
        ("Always suggest corrections", true),
        ("Ignore words in UPPERCASE", true),
        ("Ignore words with numbers", true),
        ("Ignore Internet and file addresses", true),
        ("Correct two initial capitals", true),
        ("Suggest from main dictionaries only", false),
        ("Capitalize sentences", false),
    ];
    assert_eq!(named, all);
    assert_eq!(Path::new(&value(&h, "Custom dictionary:")), folder.custom());
    assert!(has(&h, Role::ListBoxOption, "en_US"));
    // OK with nothing changed names no dictionary.
    press(&mut h, "OK");
    assert_eq!(*app.borrow().preferences(), Preferences::default());
    assert!(!folder.0.join("config/settings").exists());

    page(&mut h, &app);
    for (name, _) in all {
        tick(&mut h, name);
    }
    // One from the list of those found, put first.
    press(&mut h, "Add");
    assert!(!has(&h, Role::Button, "hyph_en_US"));
    press(&mut h, "de_DE_frami");
    press(&mut h, "Move Up");
    // A custom dictionary with a letter that starts a comment in the settings file.
    let mine = folder.0.join("my #1 words.dic");
    fs::write(&mine, "2\nRycroft/M\nsumer\n").unwrap();
    app.borrow_mut().spelling.browse = |_, _, folder| {
        let (tell, answer) = channel();
        let folder = folder.unwrap().parent().unwrap();
        tell.send(Some(folder.join("my #1 words.dic"))).unwrap();
        Browsing::new(answer)
    };
    press(&mut h, "Browse...");
    assert_eq!(Path::new(&value(&h, "Custom dictionary:")), mine);
    press(&mut h, "OK");
    let set = app.borrow().preferences().spelling.clone();
    assert_eq!(set.main, Some(vec![folder.german(), folder.english()]));
    assert_eq!(set.custom, Some(mine));
    assert!(!set.as_you_type && set.main_only && set.capitalize_sentences);
    let (kept, problems) = settings::read(&folder.0.join("config/settings"));
    assert_eq!((&kept.spelling, problems), (&set, Vec::new()));

    // Both dictionaries and the custom one count.
    drop(h);
    let app = folder.start();
    let mut h = harness(&app);
    page(&mut h, &app);
    tick(&mut h, "Check spelling as you type");
    press(&mut h, "OK");
    new_text(&mut h, &app, &object::JOURNAL_TEXT);
    write(&mut h, "sch\u{f6}n days sumer Rycroft's laek ");
    assert_eq!(waves(&h), 1);
    press(&mut h, "Cancel");

    // With all taken out there is none, and that is kept too.
    page(&mut h, &app);
    press(&mut h, "Delete");
    press(&mut h, "Delete");
    press(&mut h, "OK");
    let (kept, problems) = settings::read(&folder.0.join("config/settings"));
    assert_eq!((kept.spelling.main, problems), (Some(Vec::new()), Vec::new()));
}

#[test]
fn what_is_no_dictionary_is_refused() {
    let folder = Folder::new();
    let app = folder.start();
    let mut h = harness(&app);
    page(&mut h, &app);
    app.borrow_mut().spelling.browse = |_, _, folder| {
        let (tell, answer) = channel();
        tell.send(Some(folder.unwrap().join("hyph_en_US.dic"))).unwrap();
        Browsing::new(answer)
    };
    press(&mut h, "Add");
    press(&mut h, "From a file...");
    assert!(says(&h, "The dictionary could not be added."));
    press(&mut h, "OK");
    assert!(has(&h, Role::ListBoxOption, "en_US") && !has(&h, Role::ListBoxOption, "hyph_en_US"));

    h.get_by_role_and_label(Role::TextInput, "Custom dictionary:").focus();
    h.run();
    key(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "words.dic");
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert!(says(&h, "whole path"));
    press(&mut h, "OK");
    press(&mut h, "Cancel");

    // One that is gone by the time of OK is told.
    page(&mut h, &app);
    press(&mut h, "Add");
    press(&mut h, "de_DE_frami");
    fs::remove_file(folder.german()).unwrap();
    press(&mut h, "OK");
    assert!(says(&h, "not every dictionary can be used"));
    press(&mut h, "OK");

    // A custom dictionary that cannot be read is not written over.
    fs::create_dir_all(folder.custom().parent().unwrap()).unwrap();
    fs::write(folder.custom(), b"sch\xf6n\n").unwrap();
    new_text(&mut h, &app, &object::CAPTION);
    write(&mut h, "Rycroft");
    press(&mut h, "Spelling");
    press(&mut h, "Add");
    assert!(says(&h, "could not be added to the custom dictionary"));
    assert_eq!(fs::read(folder.custom()).unwrap(), b"sch\xf6n\n");
    press(&mut h, "OK");
    assert!(says(&h, "Not in dictionary:"), "the window is still there");
}

/// Pictures to look at: `target/tmp/spelling-shots`.
#[test]
fn the_windows_are_drawn() {
    let Some(made) = renderer() else { return };
    let folder = Folder::new();
    let app = folder.start();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("spelling-shots");
    fs::create_dir_all(&dir).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .renderer(renderer)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        let red = |pixel: &&image::Rgba<u8>| pixel[0] > 180 && pixel[1] < 90 && pixel[2] < 90;
        picture.pixels().filter(red).count()
    };
    new_text(&mut h, &app, &object::JOURNAL_TEXT);
    write(&mut h, "summer days");
    let before = shot(&mut h, "right");
    write(&mut h, " at the laek\nand our sumer photoes ");
    assert!(shot(&mut h, "marked") > before + 20, "a red wave under each wrong word");
    let at = h.get_by_role_and_label(Role::TextInput, "Text").rect();
    right_click(&mut h, at.left_top() + vec2(135.0, 10.0));
    assert!(has(&h, Role::MenuItem, "Add to Dictionary"));
    shot(&mut h, "menu");
    key(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, "Spelling");
    shot(&mut h, "window");
    press(&mut h, "Close");
    press(&mut h, "Cancel");
    page(&mut h, &app);
    shot(&mut h, "page");
    press(&mut h, "Add");
    shot(&mut h, "page-add");
}
