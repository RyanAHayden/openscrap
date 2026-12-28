//! A gallery pack brought in with Import Template: its sets are in the picture window at once,
//! beside those of the built-in gallery. What a pack is, is in research/templates.md.

use std::cell::RefCell;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};

use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Role, TouchPhase, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::file::IMPORT_TEMPLATE;
use openscrap::app::open::Browsing;
use openscrap::app::recent::Recent;
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::features::Extras;
use openscrap::model::ItemKind;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

thread_local! {
    /// The way to answer the file window this test opened last.
    static BROWSER: RefCell<Option<Sender<Option<PathBuf>>>> = const { RefCell::new(None) };
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-gallery-packs-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    /// `openscrap` in the user's documents. It is not there before the first import.
    fn own(&self) -> PathBuf {
        self.0.join("Documents/openscrap")
    }

    /// The app with the real built-in content and this user's own.
    fn app(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.own().join("Projects"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.pictures.pictures = None;
        app.pictures.documents = Some(self.0.join("Documents"));
        app.templates.browse = |_, _| {
            let (tell, answer) = channel();
            BROWSER.set(Some(tell));
            Browsing::new(answer)
        };
        let builtin = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        app.use_content(Content {
            builtin: Some(ContentRoot::new(builtin)),
            user: Some(ContentRoot::new(self.own())),
        });
        RefCell::new(app)
    }

    /// A pack with an embellishment, a paper scrap and a photo.
    fn pack(&self) -> PathBuf {
        let list = b"[Information]\r\nFormat=1\r\n[GalleryFiles]\r\n\
            Embellishments\\*.*=#GALLERY#\\Images\\Embellishments\\Zz Sea\r\n\
            Scraps\\*.*=#GALLERY#\\Images\\Paper Scraps\\Zz Sand\r\n\
            Photos\\*.*=#GALLERY#\\Images\\Photos\r\n";
        let png = png();
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in [
            ("install.ini", &list[..]),
            ("Embellishments/shell.png", &png),
            ("Scraps/dune.png", &png),
            ("Photos/harbour.png", &png),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        let file = self.0.join("Sea.smb");
        fs::write(&file, zip.finish().unwrap().into_inner()).unwrap();
        file
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn png() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let picture = image::RgbImage::from_pixel(60, 40, image::Rgb([30, 90, 200]));
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn window(app: &RefCell<App>) -> Harness<'_> {
    // It draws again for each small picture that was read.
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn ctrl(h: &mut Harness<'_>, key: Key) {
    h.key_press_modifiers(Modifiers::COMMAND, key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

fn pick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
}

fn listed(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption);
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

fn lists(h: &Harness<'_>, name: &str) -> bool {
    listed(h).iter().any(|one| one == name)
}

/// Scroll the sets by this many points: only those in sight are listed. The user's own come last.
fn scroll_sets(h: &mut Harness<'_>, by: f32) {
    // The sets are in the left column; the window is in the middle of the screen.
    let options = h.query_all_by_role(Role::ListBoxOption);
    let left = options.map(|one| one.rect().center().x).reduce(f32::min).expect("a set");
    h.hover_at(pos2(left, h.ctx.content_rect().center().y));
    h.run();
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, by),
        source: MouseWheelSource::Unknown,
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    // The scrolling is spread over some frames.
    h.run_steps(20);
    h.run();
}

/// Import this file, picked in the file window, and close the box that says it is done.
fn import(app: &RefCell<App>, h: &mut Harness<'_>, file: &Path) {
    assert!(IMPORT_TEMPLATE.run(&mut app.borrow_mut()));
    h.step();
    let browser = BROWSER.take().expect("the file window is open");
    browser.send(Some(file.to_path_buf())).unwrap();
    h.run();
    assert!(h.query_by_label_contains("3 file(s) were added.").is_some());
    h.key_press(Key::Enter);
    h.run();
}

#[test]
fn an_imported_packs_sets_are_in_the_picture_window_beside_the_built_in_ones() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    let kinds = [
        (Key::Num2, "Botanicals & Frames", "Tape & Fasteners", "Zz Sea", "shell"),
        (Key::Num3, "Canvas", "Woodgrain", "Zz Sand", "dune"),
    ];
    for (key, _, last, set, _) in kinds {
        ctrl(&mut h, key);
        scroll_sets(&mut h, -10_000.0);
        assert!(lists(&h, last) && !lists(&h, set), "only the built-in sets before the import");
        press(&mut h, "Cancel");
    }

    import(&app, &mut h, &folder.pack());

    for (key, first, last, set, file) in kinds {
        ctrl(&mut h, key);
        scroll_sets(&mut h, 10_000.0);
        assert!(lists(&h, first), "the built-in sets are still there");
        scroll_sets(&mut h, -10_000.0);
        assert!(lists(&h, last), "the built-in sets are still there");
        pick(&mut h, set);
        pick(&mut h, file);
        press(&mut h, "OK");
        // Its properties come first.
        press(&mut h, "OK");
    }
    let app = app.borrow();
    let [shell, dune] = app.editor.page.items() else { panic!("one of each was added") };
    assert!(matches!(&shell.kind, ItemKind::Embellishment { source } if source.contains("shell")));
    assert!(matches!(&dune.kind, ItemKind::Paper { .. }));
}

#[test]
fn an_imported_packs_photos_are_behind_the_gallery_shortcut() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = window(&app);
    import(&app, &mut h, &folder.pack());
    fs::create_dir_all(folder.own().join("Gallery/Images/Photos/Summer")).unwrap();
    ctrl(&mut h, Key::Num1);
    press(&mut h, "Gallery");
    assert_eq!(listed(&h), ["Built-in Gallery", "My Gallery", "Summer", "harbour.png"]);
    pick(&mut h, "harbour.png");
    press(&mut h, "OK");
    press(&mut h, "OK");
    let app = app.borrow();
    assert!(matches!(
        app.editor.page.items(),
        [one] if matches!(&one.kind, ItemKind::Photo { source } if source.contains("harbour"))
    ));
}

#[test]
fn the_gallery_shortcut_reaches_both_galleries_without_photos() {
    let folder = Folder::new();
    let own = folder.own().join("Gallery/Images/Embellishments/Mine");
    fs::create_dir_all(&own).unwrap();
    fs::write(own.join("star.png"), png()).unwrap();
    let app = folder.app();
    let mut h = window(&app);
    for (gallery, set, file) in [
        ("Built-in Gallery", "Botanicals & Frames", "Autumn Leaf.png"),
        ("My Gallery", "Mine", "star.png"),
    ] {
        ctrl(&mut h, Key::Num1);
        press(&mut h, "Gallery");
        assert_eq!(listed(&h), ["Built-in Gallery", "My Gallery"]);
        for name in [gallery, "Embellishments", set] {
            pick(&mut h, name);
            press(&mut h, "OK");
        }
        pick(&mut h, file);
        press(&mut h, "OK");
        press(&mut h, "OK");
    }
    assert_eq!(app.borrow().editor.page.items().len(), 2, "one from each");
}

#[test]
fn up_from_a_gallery_goes_back_to_both() {
    let folder = Folder::new();
    fs::create_dir_all(folder.own().join("Gallery/Images/Embellishments")).unwrap();
    let app = folder.app();
    let mut h = window(&app);
    ctrl(&mut h, Key::Num1);
    press(&mut h, "Gallery");
    for gallery in ["Built-in Gallery", "My Gallery"] {
        pick(&mut h, gallery);
        press(&mut h, "OK");
        assert!(h.query_by_label(&format!("Look in: {gallery}")).is_some());
        pick(&mut h, "Embellishments");
        press(&mut h, "OK");
        assert!(h.query_by_label("Look in: Embellishments").is_some());
        press(&mut h, "Up One Level");
        assert!(h.query_by_label(&format!("Look in: {gallery}")).is_some());
        press(&mut h, "Up One Level");
        assert!(h.query_by_label("Look in: Gallery").is_some());
        assert_eq!(listed(&h), ["Built-in Gallery", "My Gallery"]);
    }
}
