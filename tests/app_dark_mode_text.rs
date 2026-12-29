//! Dark Mode in what is there to be read: openscrap Help, the About box, the marks under wrong
//! words, the Spelling window and its page in Preferences, Clipart Search, Stock Photos, and the
//! windows of Export and Import Template. Dark, every word is easy to read on what is behind it; light, the colours are the ones
//! from before there was a Dark Mode. What was decided is in research/ui-colours.md, "Dark mode".

use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::epaint::{ColorMode, TextShape};
use egui::{Color32, Key, Rect, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::clipart_search::Clipart;
use openscrap::app::open::Browsing;
use openscrap::app::stock_photo_search::StockPhotos;
use openscrap::app::{App, colours, edit, file, object, preferences};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};
use openscrap::online_search::{Http, clipart, photos};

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
        for ink in inks(text) {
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
        let much = contrast(face.blend(*ink), *face);
        // What cannot be used now is fainter on purpose.
        let least = if ink.is_opaque() { 4.5 } else { 3.0 };
        assert!(much >= least, "{word:?}: {ink:?} on {face:?} is {much}");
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

/// Services on this computer that find two pictures of a flower, and nothing else.
fn internet() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let own = address.clone();
    // It ends with the tests.
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let own = own.clone();
            std::thread::spawn(move || answer(stream, &own));
        }
    });
    address
}

fn answer(mut stream: TcpStream, own: &str) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
    let Some(first) = lines.next() else { return };
    // The rest is read too: closing before that would cut the answer off.
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    let body = if first.contains("/small/") {
        let mut bytes = Cursor::new(Vec::new());
        let picture = image::RgbImage::from_pixel(250, 125, image::Rgb([220, 30, 40]));
        picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    } else if first.contains("gsrsearch=flower") {
        let page = |n: u32| {
            format!(
                r#"{{"title":"File:Flower {n}.png","index":{n},"imageinfo":[{{"width":3000,
                "height":2000,"url":"{own}/full/{n}.png","thumburl":"{own}/small/250px-{n}.png",
                "mime":"image/{}","extmetadata":{{"License":{{"value":"cc0"}}}}}}]}}"#,
                // Clipart is a drawing and a photo is not.
                if first.contains("/clipart") { "png" } else { "jpeg" }
            )
        };
        format!(r#"{{"query":{{"pages":[{},{}]}}}}"#, page(1), page(2)).into_bytes()
    } else {
        br#"{"batchcomplete":true}"#.to_vec()
    };
    let size = body.len();
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n");
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
}

/// The searches ask this address.
fn ask(app: &RefCell<App>, folder: &Folder, address: &str) {
    let mut http = Http::default();
    http.pause = Duration::from_millis(5);
    let downloads = folder.0.join("downloads");
    let (commons, openverse) = (format!("{address}/clipart"), format!("{address}/openverse"));
    let services = clipart::Services { commons, openverse: openverse.clone() };
    let pictures = &mut app.borrow_mut().pictures;
    pictures.clipart = Clipart::new(http.clone(), services, downloads.clone());
    let commons = format!("{address}/photos");
    let services = photos::Services { commons, openverse, ..Default::default() };
    pictures.photos = StockPhotos::new(http, services, downloads);
}

/// One look of the app on its way through the windows.
struct Tour<'a> {
    h: Harness<'a>,
    dark: bool,
    /// Where pictures go, if they can be drawn here.
    shots: Option<PathBuf>,
}

impl Tour<'_> {
    fn click(&mut self, role: Role, name: &str) {
        self.h.get_by_role_and_label(role, name).click();
        self.h.run();
    }

    fn escape(&mut self, times: usize) {
        for _ in 0..times {
            press(&mut self.h, Key::Escape);
        }
    }

    fn until(&mut self, text: &str) {
        let from = Instant::now();
        while self.h.query_by_label_contains(text).is_none() {
            assert!(from.elapsed() < Duration::from_secs(60), "never: {text}");
            std::thread::sleep(Duration::from_millis(5));
            self.h.run();
        }
    }

    /// Take a picture. Dark, all words in the window with `known` in it are easy to read; light,
    /// these have these colours.
    fn see(&mut self, name: &str, known: &str, wanted: &[(&str, Color32, Color32)]) {
        self.h.remove_cursor();
        self.h.run();
        if let Some(shots) = &self.shots {
            let look = if self.dark { "dark" } else { "light" };
            let picture = self.h.render().unwrap();
            picture.save(shots.join(format!("{name}-{look}.png"))).unwrap();
        }
        let shown = words(&self.h, known);
        if self.dark {
            easy_to_read(&shown);
        }
        for (text, ink, face) in wanted {
            // The wrong word is one of the parts of its text.
            let mut same = shown.iter().filter(|(word, ..)| word == text).peekable();
            assert!(same.peek().is_some(), "{name}: {text:?} is not in {shown:?}");
            if !self.dark {
                let right = same.any(|(_, i, f)| (i, f) == (ink, face));
                assert!(right, "{name}: {text:?} in {shown:?}");
            }
        }
    }
}

thread_local! {
    /// What the file window of Import Template gives.
    static PACK: RefCell<PathBuf> = RefCell::default();
}

/// A gallery pack with one picture.
fn pack(folder: &Path) -> PathBuf {
    let file = folder.join("Sea.smb");
    let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
    let list = "[Information]\r\nFormat=1\r\n[GalleryFiles]\r\n\
        Embellishments\\Sea\\*.* = #GALLERY#\\Images\\Embellishments\\Sea\r\n";
    for (name, bytes) in [("install.ini", list), ("Embellishments/Sea/shell.png", "shell")] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    file
}

fn tour(dark: bool) {
    let (black, white) = (Color32::BLACK, Color32::WHITE);
    let (face, blue) = (Color32::from_gray(245), Color32::from_rgb(48, 150, 250));
    let red = Color32::from_rgb(200, 20, 20);
    let folder = Folder::new();
    let app = folder.start(dark);
    ask(&app, &folder, &internet());
    {
        let mut app = app.borrow_mut();
        app.save.folder = Some(folder.0.join("documents/Projects"));
        app.pictures.pictures = None;
        app.pictures.documents = Some(folder.0.clone());
        app.help.open_file = |_| Ok(());
    }
    let (mut builder, mut shots) = (builder(), None);
    if let Some(renderer) = renderer() {
        builder = builder.renderer(renderer);
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-text-shots");
        fs::create_dir_all(&dir).unwrap();
        shots = Some(dir);
    }
    let h = builder.build_ui(|ui| app.borrow_mut().ui(ui));
    let mut t = Tour { h, dark, shots };
    t.h.run();

    // The Spelling window: a wrong word with a suggestion, and one with none.
    misspell(&mut t.h, &app);
    t.click(Role::Button, "Spelling");
    let known = "Not in dictionary:";
    let text = "summer sumer day";
    let wanted = [
        (known, black, face),
        (text, black, white),
        (text, red, white),
        ("summer", white, blue),
        ("Suggestions:", black, face),
    ];
    t.see("spelling", known, &wanted);
    t.escape(2);
    misspell(&mut t.h, &app);
    t.h.event(egui::Event::Text(" qqqqqqqqqq ".to_string()));
    t.h.run();
    t.click(Role::Button, "Spelling");
    t.click(Role::Button, "Ignore");
    t.see("spelling-none", known, &[("(no suggestions)", black, white)]);
    t.escape(2);

    // Its page in Preferences, with a dictionary and with none.
    assert!(edit::PREFERENCES.run(&mut app.borrow_mut()));
    t.h.run();
    t.click(Role::ListBoxOption, "Spell Checker");
    let known = "Main Dictionaries";
    let wanted =
        [(known, black, face), ("en_US", white, blue), ("Capitalize sentences", black, face)];
    t.see("spell-checker", known, &wanted);
    t.click(Role::Button, "Delete");
    let none = "No dictionary was found for your language. Add one.";
    t.see("spell-checker-none", known, &[(none, black, white)]);
    t.escape(1);

    // The searches: before one, with nothing found, and with pictures.
    for (command, tab, name) in [
        (&object::EMBELLISHMENT, "Clipart Search", "clipart-search"),
        (&object::PHOTO, "Stock Photos", "stock-photos"),
    ] {
        assert!(command.run(&mut app.borrow_mut()));
        t.h.run();
        t.click(Role::Tab, tab);
        t.see(name, tab, &[]);
        t.h.get_by_role(Role::TextInput).type_text("xyzzy");
        t.h.run();
        press(&mut t.h, Key::Enter);
        t.until("Nothing was found");
        let nothing = "Nothing was found for \"xyzzy\".\nTry another word, in English.";
        t.see(&format!("{name}-nothing"), tab, &[(nothing, black, white)]);
        t.h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        t.h.get_by_role(Role::TextInput).type_text("flower");
        t.h.run();
        press(&mut t.h, Key::Enter);
        t.until("2 found");
        // The small pictures come from another thread.
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(10));
            t.h.run();
        }
        let badge = ("CC0", white, Color32::from_rgb(40, 110, 60));
        t.see(&format!("{name}-found"), tab, &[("Flower 1", black, white), badge]);
        t.escape(1);
    }

    // Export Template, and what it says and asks.
    let details = "Optional Details";
    for again in [false, true] {
        assert!(file::EXPORT_TEMPLATE.run(&mut app.borrow_mut()));
        t.h.run();
        if !again {
            let wanted = [("Template name:", black, face), (details, black, face)];
            t.see("export-template", details, &wanted);
        }
        t.click(Role::Button, "OK");
        if again {
            let asks = "The template \"My Scrapbook\" already exists. Do you want to overwrite it?";
            t.see("export-template-again", asks, &[(asks, black, face)]);
            t.escape(2);
        } else {
            let folder = "Open templates folder";
            t.see("export-template-done", folder, &[(folder, black, face)]);
            t.click(Role::Button, "OK");
        }
    }

    // Import Template: what came of it, and its details.
    app.borrow_mut().templates.browse = |_, _| {
        let (tell, answer) = std::sync::mpsc::channel();
        tell.send(Some(PACK.with_borrow(Clone::clone))).unwrap();
        Browsing::new(answer)
    };
    PACK.set(pack(&folder.0));
    assert!(file::IMPORT_TEMPLATE.run(&mut app.borrow_mut()));
    t.h.run();
    let says = "1 file(s) were added. Details shows where each is.";
    t.see("import-template", says, &[(says, black, face)]);
    t.click(Role::Button, "Details...");
    let shell = t.h.query_by_label_contains("shell.png");
    assert!(shell.is_some(), "the details are shown");
    t.see("import-template-details", "Import Details", &[]);
}

#[test]
fn the_text_windows_are_easy_to_read_in_dark() {
    tour(true);
}

#[test]
fn the_text_windows_are_as_they_were_in_light() {
    tour(false);
}
