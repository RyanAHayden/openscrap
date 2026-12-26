//! The welcome screen, the Create New Scrapbook window and the search for the user's install, driven
//! in the app's window. What the original does is in research/new-scrapbook.md.

use std::cell::{Cell, RefCell};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, ViewportCommand, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::open::Browsing;
use openscrap::app::recent::Recent;
use openscrap::app::{App, new_scrapbook, welcome};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::install::{self, Found, Install};
use openscrap::project::Document;
use openscrap::template::{Template, TemplateError, themes, windows_path};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

thread_local! {
    /// The test's end of the system's folder window, once Find It opened it.
    static BROWSER: Cell<Option<Sender<Option<PathBuf>>>> = const { Cell::new(None) };

    /// Where this test's trash is.
    static TRASH: RefCell<PathBuf> = const { RefCell::new(PathBuf::new()) };
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-new-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(path.join("trash")).unwrap();
        TRASH.set(path.join("trash"));
        Folder(path)
    }

    fn scrapbooks(&self) -> PathBuf {
        self.0.join("scrapbooks")
    }

    fn settings(&self) -> PathBuf {
        self.0.join("config/settings")
    }

    /// An install of the original in a Wine prefix, with Blank Scrapbook and the theme Garden.
    fn install(&self) -> Install {
        let root = self.0.join("prefix/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
        fs::create_dir_all(root.join("Gallery")).unwrap();
        fs::create_dir_all(root.join("Templates")).unwrap();
        let theme = |name: &str, files: &[(&str, &[u8])]| {
            fs::write(root.join("Templates").join(name), zipped(files)).unwrap();
        };
        let blank = fixture("blank.sbm");
        theme("Blank Scrapbook.sm2t", &[("_sbm_template.sbm", &blank)]);
        let green = picture([20, 160, 60]);
        theme(
            "Garden.sm2t",
            &[
                ("Resources/AutoPlay/Images/leaf.png", &green),
                ("Resources/AutoPlay/Audio/birds.ogg", b"OggS"),
                ("thumbnail.dat", &green),
                ("_sbm_template.sbm", &fixture("template.sbm")),
            ],
        );
        Install::open(&root, Found::Configured).unwrap()
    }

    /// The app with no install found.
    fn app(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.scrapbooks());
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        app.new.settings = Some(self.settings());
        app.open.trash = |path| {
            let to = TRASH.with_borrow(|trash| trash.join(path.file_name().unwrap()));
            fs::rename(path, to).map_err(|e| e.to_string())
        };
        app.new.browse = || {
            let (tell, answer) = channel();
            BROWSER.set(Some(tell));
            Browsing::new(answer)
        };
        RefCell::new(app)
    }

    /// The app with the themes of [`Folder::install`].
    fn app_with_themes(&self) -> RefCell<App> {
        let app = self.app();
        app.borrow_mut().use_install(&self.install());
        app
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project").join(name))
        .unwrap()
}

fn picture(colour: [u8; 3]) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    let picture = image::RgbImage::from_pixel(136, 136, image::Rgb(colour));
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(1000.0, 720.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// The app's window with Create New Scrapbook open.
fn new_window(app: &RefCell<App>) -> Harness<'_> {
    let mut h = harness(app);
    ctrl(&mut h, Key::N);
    h
}

fn ctrl(h: &mut Harness<'_>, key: Key) {
    h.key_press_modifiers(Modifiers::COMMAND, key);
    h.run();
}

fn key(h: &mut Harness<'_>, key: Key) {
    h.key_press(key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

/// Press a button that opens the system's folder window. While the app waits for that it asks for a
/// frame now and then, so it never settles: single steps.
fn find(h: &mut Harness<'_>, answer: Option<&Path>) {
    h.get_by_role_and_label(Role::Button, "Find It...").click();
    h.run_steps(3);
    let tell = BROWSER.take().expect("the folder window was asked for");
    tell.send(answer.map(Path::to_path_buf)).unwrap();
    h.run_steps(3);
}

fn pick(h: &mut Harness<'_>, theme: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, theme).click();
    h.run();
}

/// Put this in the name box, which has the focus and its text selected.
fn name(h: &mut Harness<'_>, text: &str) {
    h.get_by_role(Role::TextInput).focus();
    h.run();
    ctrl(h, Key::A);
    h.get_by_role(Role::TextInput).type_text(text);
    h.run();
}

fn listed(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption);
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

fn picked(h: &Harness<'_>) -> Option<String> {
    let mut options = h.query_all_by_role(Role::ListBoxOption);
    let one = options.find(|one| {
        let node = one.accesskit_node();
        node.is_selected() == Some(true) || node.toggled() == Some(Toggled::True)
    })?;
    one.accesskit_node().label().map(|label| label.to_string())
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn opened(app: &RefCell<App>) -> Option<PathBuf> {
    app.borrow().editor.file().map(Path::to_path_buf)
}

#[test]
fn a_blank_scrapbook_is_made_saved_and_opened_again() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    let mut h = new_window(&app);
    assert_eq!(listed(&h), ["Blank Scrapbook", "Garden"]);
    assert_eq!(picked(&h).as_deref(), Some("Blank Scrapbook"));
    press(&mut h, "OK");
    let file = folder.scrapbooks().join("My Scrapbook/My Scrapbook.sbm");
    assert_eq!(opened(&app), Some(file.clone()), "made on the disk at once");
    assert!(listed(&h).is_empty(), "the window is closed");
    assert!(!app.borrow().editor.changed());
    assert_eq!(app.borrow().recent.projects(), std::slice::from_ref(&file));

    app.borrow_mut().editor.add_caption();
    h.run();
    ctrl(&mut h, Key::S);
    let again = Editor::open(&file, Extras::none()).unwrap();
    assert_eq!((again.page_count(), again.page.len()), (1, 1));
    assert_eq!((again.page.size.width, again.page.size.height), (8.0, 8.0));
}

#[test]
fn a_theme_gives_its_pages_pictures_and_fonts() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    let mut h = new_window(&app);
    pick(&mut h, "Garden");
    name(&mut h, "  Our garden ");
    press(&mut h, "OK");
    let place = folder.scrapbooks().join("Our garden");
    let file = place.join("Our garden.sbm");
    assert_eq!(opened(&app), Some(file.clone()));
    let images = place.join("Resources/AutoPlay/Images");
    assert_eq!(fs::read(images.join("leaf.png")).unwrap(), picture([20, 160, 60]));
    assert_eq!(fs::read(place.join("Resources/AutoPlay/Audio/birds.ogg")).unwrap(), b"OggS");
    assert!(images.join("Resized").is_dir(), "the original's own folders are there");
    assert!(place.join("thumbnail.dat").exists());

    // The pages are the template's, in the form a project has.
    let made = Document::read(&file).unwrap();
    let theirs = Document::parse(&fixture("template.sbm")).unwrap();
    assert_eq!(made.product_version, "2.0.7.0");
    assert!(made.publish_locations.is_some() && made.master_pipeline_settings.is_some());
    assert_eq!(
        made.project_info.template_name,
        r"C:\Program Files (x86)\Scrapbook MAX! 2.0\Templates\Garden.sm2t"
    );
    assert_eq!(made.project_info.tags, theirs.project_info.tags);
    assert_eq!(made.pages.len(), theirs.pages.len());
    let faces = |document: &Document| -> Vec<String> {
        let text = document.to_xml();
        text.split("Typeface=\"").skip(1).map(|t| t.split('"').next().unwrap().into()).collect()
    };
    assert_eq!(faces(&made), faces(&theirs));

    app.borrow_mut().editor.add_caption();
    h.run();
    ctrl(&mut h, Key::S);
    let again = Editor::open(&file, Extras::none()).unwrap();
    assert_eq!(again.page_count(), theirs.pages.len());
    let now = app.borrow().editor.page.clone();
    assert_eq!(again.page.len(), now.len());
}

#[test]
fn a_taken_name_asks_and_no_goes_back() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    let taken = folder.scrapbooks().join("Trip");
    fs::create_dir_all(&taken).unwrap();
    fs::write(taken.join("Trip.sbm"), b"another scrapbook").unwrap();
    fs::write(taken.join("cow.jpg"), b"the only copy").unwrap();
    let mut h = new_window(&app);
    pick(&mut h, "Garden");
    name(&mut h, "Trip");
    key(&mut h, Key::Enter);
    assert!(shows(&h, "A scrapbook called \"Trip\" already exists."));
    assert!(shows(&h, "Do you want to overwrite the existing scrapbook?"));
    press(&mut h, "No");
    assert_eq!(fs::read(taken.join("Trip.sbm")).unwrap(), b"another scrapbook");
    assert_eq!(picked(&h).as_deref(), Some("Garden"), "the window is as it was");
    key(&mut h, Key::Enter);
    press(&mut h, "Yes");
    assert_eq!(opened(&app), Some(taken.join("Trip.sbm")));
    assert!(taken.join("Resources/AutoPlay/Images/leaf.png").exists());
    let old = folder.0.join("trash/Trip (replaced)");
    assert_eq!(fs::read(old.join("Trip.sbm")).unwrap(), b"another scrapbook");
    assert_eq!(fs::read(old.join("cow.jpg")).unwrap(), b"the only copy");
}

#[test]
fn the_open_scrapbook_can_be_replaced_by_a_new_one() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    let mut h = new_window(&app);
    press(&mut h, "OK");
    app.borrow_mut().editor.add_caption();
    h.run();
    ctrl(&mut h, Key::S);
    ctrl(&mut h, Key::N);
    press(&mut h, "OK");
    press(&mut h, "Yes");
    assert_eq!(app.borrow().editor.page.len(), 0);
    assert!(!app.borrow().editor.can_undo(), "nothing of the old one is left");
}

#[test]
fn a_wrong_name_is_told_and_nothing_is_made() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    let mut h = new_window(&app);
    for (typed, told) in [
        (" ", "You must enter a scrapbook name."),
        ("..", "You must enter a scrapbook name."),
        ("a/b", "Scrapbook names cannot contain"),
    ] {
        name(&mut h, typed);
        press(&mut h, "OK");
        assert!(shows(&h, told), "{typed:?}");
        key(&mut h, Key::Enter);
        assert_eq!(listed(&h).len(), 2, "the window is back");
    }
    assert!(!folder.scrapbooks().exists());
}

#[test]
fn cancel_keeps_the_open_scrapbook_with_its_changes() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    app.borrow_mut().editor.add_caption();
    let mut h = new_window(&app);
    assert!(shows(&h, "Save changes to My Scrapbook.sbm?"));
    press(&mut h, "No");
    key(&mut h, Key::Escape);
    assert!(listed(&h).is_empty());
    assert_eq!(app.borrow().editor.page.len(), 1);
    assert!(app.borrow().editor.changed());
}

#[test]
fn the_keyboard_picks_a_theme_once_one_has_the_focus() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    let mut h = new_window(&app);
    key(&mut h, Key::ArrowRight);
    assert_eq!(picked(&h).as_deref(), Some("Blank Scrapbook"), "the name has the arrows");
    pick(&mut h, "Blank Scrapbook");
    key(&mut h, Key::ArrowRight);
    assert_eq!(picked(&h).as_deref(), Some("Garden"));
    key(&mut h, Key::ArrowRight);
    assert_eq!(picked(&h).as_deref(), Some("Garden"), "nothing is after the last");
}

#[test]
fn a_theme_that_cannot_be_read_says_so_and_leaves_nothing() {
    let folder = Folder::new();
    let install = folder.install();
    let bad = install.root.join("Templates/Bad.sm2t");
    fs::write(&bad, b"no zip").unwrap();
    let sly = zipped(&[
        ("_sbm_template.sbm", &fixture("template.sbm")),
        ("Resources/AutoPlay/../../../../out.png", b"x"),
    ]);
    fs::write(install.root.join("Templates/Sly.sm2t"), &sly).unwrap();
    let mut template = Template::from_bytes(&sly).unwrap();
    let unpacked = template.unpack(&folder.0.join("a/b"));
    assert!(matches!(unpacked, Err(TemplateError::BadName(_))));

    let app = folder.app();
    app.borrow_mut().use_install(&install);
    let mut h = new_window(&app);
    for theme in ["Bad", "Sly"] {
        pick(&mut h, theme);
        press(&mut h, "OK");
        assert!(shows(&h, "The scrapbook could not be made."), "{theme}");
        key(&mut h, Key::Enter);
    }
    assert_eq!(opened(&app), None);
    let left = fs::read_dir(folder.scrapbooks()).into_iter().flatten().count();
    assert_eq!(left, 0);
}

#[test]
fn the_welcome_screen_leads_to_both_windows_and_comes_back() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    welcome::start(&mut app.borrow_mut());
    let mut h = harness(&app);
    assert!(!shows(&h, "was not found"), "the install is there");
    press(&mut h, "Create a New Scrapbook");
    assert_eq!(listed(&h), ["Blank Scrapbook", "Garden"]);
    press(&mut h, "Cancel");
    press(&mut h, "Open a Saved Scrapbook");
    assert!(shows(&h, "No saved scrapbooks yet."));
    press(&mut h, "Cancel");

    // The keyboard starts on Create.
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h).len(), 2);
    key(&mut h, Key::Enter);
    assert!(opened(&app).is_some());
    assert!(!shows(&h, "Create a New Scrapbook"));

    // Once a scrapbook is open, Cancel leads back to it.
    ctrl(&mut h, Key::N);
    press(&mut h, "Cancel");
    assert!(!shows(&h, "Create a New Scrapbook"));
}

#[test]
fn closing_the_welcome_screen_asks_to_close_the_app() {
    let folder = Folder::new();
    let app = folder.app_with_themes();
    welcome::start(&mut app.borrow_mut());
    let mut h = harness(&app);
    key(&mut h, Key::Escape);
    assert!(shows(&h, "Do you really want to close this program?"));
    press(&mut h, "No");
    press(&mut h, "Close");
    assert!(shows(&h, "Do you really want to close this program?"));
    h.key_down(Key::Y);
    h.step();
    let told = h
        .output()
        .viewport_output
        .values()
        .any(|out| out.commands.contains(&ViewportCommand::Close));
    assert!(told, "Yes closes the app");
}

#[test]
fn without_an_install_the_app_says_so_and_keeps_the_folder_it_is_shown() {
    let folder = Folder::new();
    let root = folder.install().root;
    let app = folder.app();
    fs::create_dir_all(folder.settings().parent().unwrap()).unwrap();
    fs::write(folder.settings(), "# mine\nextras = editor-readout # and more\n").unwrap();
    welcome::start(&mut app.borrow_mut());
    let mut h = harness(&app);
    assert!(shows(&h, "Scrapbook MAX! 2 was not found on this computer."));
    press(&mut h, "Create a New Scrapbook");
    assert!(shows(&h, "Scrapbook MAX! 2 was not found on this computer."));
    assert_eq!(listed(&h), ["Blank Scrapbook"], "an empty page can still be made");
    name(&mut h, "Mine");

    find(&mut h, None);
    assert_eq!(listed(&h), ["Blank Scrapbook"], "Cancel there changes nothing");
    find(&mut h, Some(&folder.0.join("config")));
    assert!(shows(&h, "Scrapbook MAX! 2 is not in this folder:"));
    key(&mut h, Key::Enter);
    // A Wine prefix will do.
    find(&mut h, Some(&folder.0.join("prefix")));
    assert_eq!(listed(&h), ["Blank Scrapbook", "Garden"]);
    assert!(!shows(&h, "was not found"));

    let kept = fs::read_to_string(folder.settings()).unwrap();
    assert!(kept.starts_with("# mine\nextras = editor-readout # and more\n"), "{kept}");
    assert_eq!(install::kept_install(&folder.settings()), Some(root));
    press(&mut h, "OK");
    assert_eq!(opened(&app), Some(folder.scrapbooks().join("Mine/Mine.sbm")), "the name stayed");
}

#[test]
fn a_blank_scrapbook_needs_no_install() {
    let folder = Folder::new();
    let file = new_scrapbook::make(None, &folder.0.join("Plain"), |_| Ok(())).unwrap();
    let editor = Editor::open(&file, Extras::none()).unwrap();
    assert_eq!((editor.page_count(), editor.page.len()), (1, 0));
    assert_eq!(editor.page.size.width, 8.0);
}

#[test]
fn the_settings_keep_one_install_whatever_its_name() {
    let folder = Folder::new();
    let settings = folder.settings();
    assert_eq!(install::kept_install(&settings), None);
    install::keep_install(&settings, Path::new("/old")).unwrap();
    install::keep_install(&settings, Path::new("/my #1 = apps/Max")).unwrap();
    assert_eq!(install::kept_install(&settings), Some(PathBuf::from("/my #1 = apps/Max")));
    assert_eq!(fs::read_to_string(&settings).unwrap().lines().count(), 1);
    assert!(install::keep_install(&settings, Path::new("/two\nlines")).is_err());
}

#[test]
fn themes_are_listed_blank_first() {
    let folder = Folder::new();
    for name in ["zebra.sm2t", "Blank Scrapbook.sm2t", "Apples.SM2T", "notes.txt"] {
        fs::write(folder.0.join(name), b"").unwrap();
    }
    let names: Vec<String> = themes(&folder.0).into_iter().map(|one| one.name).collect();
    assert_eq!(names, ["Blank Scrapbook", "Apples", "zebra"]);
    assert_eq!(windows_path(Path::new("/x/drive_c/A b/c.sm2t")), r"C:\A b\c.sm2t");
}

/// The real themes, when this machine has the original (`OPENSCRAP_INSTALL`, or the shared
/// `context/`); otherwise passes. Every picture the pages name must be in the new scrapbook.
#[test]
fn the_shipped_themes_make_whole_scrapbooks() {
    let root = std::env::var_os("OPENSCRAP_INSTALL").map(PathBuf::from).unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0")
    });
    let folder = Folder::new();
    for theme in themes(&root.join("Templates")) {
        let file = new_scrapbook::make(Some(&theme.file), &folder.0.join(&theme.name), |_| Ok(()))
            .unwrap();
        let mut editor = Editor::open(&file, Extras::none()).unwrap();
        let blank = theme.name == "Blank Scrapbook";
        assert_eq!(editor.page_count(), if blank { 1 } else { 5 }, "{}", theme.name);
        // The scrapbook the original itself made from Crafty Charm, where it was kept.
        let kept = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f39/Charm1.sbm");
        if theme.name == "Crafty Charm" && kept.exists() {
            let (ours, theirs) = (Document::read(&file).unwrap(), Document::read(&kept).unwrap());
            assert!(ours == theirs, "not as the original makes it");
        }
        loop {
            let page = editor.page.clone();
            assert_eq!(editor.images.missing(&page), [""; 0], "{}", theme.name);
            if !editor.next_page() {
                break;
            }
        }
    }
}

/// Pictures to look at: `target/tmp/new-shots`.
#[test]
fn the_windows_are_drawn() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let made = match made {
        Ok(made) => made,
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => return eprintln!("skipped: no wgpu adapter on this machine"),
    };
    let folder = Folder::new();
    let install = folder.install();
    let app = folder.app();
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    welcome::start(&mut app.borrow_mut());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("new-shots");
    fs::create_dir_all(&dir).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .renderer(renderer)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let shot = |h: &mut Harness<'_>, name: &str| {
        let picture = h.render().unwrap();
        picture.save(dir.join(format!("{name}.png"))).unwrap();
        picture
    };
    shot(&mut h, "welcome-no-install");
    press(&mut h, "Create a New Scrapbook");
    shot(&mut h, "new-no-install");
    h.set_size(vec2(560.0, 420.0));
    h.run();
    shot(&mut h, "new-small");
    press(&mut h, "Cancel");
    shot(&mut h, "welcome-small");
    h.set_size(vec2(1000.0, 720.0));
    app.borrow_mut().use_install(&install);
    h.run();
    shot(&mut h, "welcome");
    press(&mut h, "Create a New Scrapbook");
    pick(&mut h, "Garden");
    pick(&mut h, "Blank Scrapbook");
    let picture = shot(&mut h, "new");
    let green = picture.pixels().filter(|p| p.0[..3] == [20, 160, 60]).count();
    assert!(green > 136 * 130, "the theme's picture is drawn: {green} green pixels");
    fs::create_dir_all(folder.scrapbooks().join("My Scrapbook")).unwrap();
    press(&mut h, "OK");
    shot(&mut h, "overwrite");
    press(&mut h, "Yes");
    let thumbnail = folder.scrapbooks().join("My Scrapbook/thumbnail.dat");
    assert!(thumbnail.exists(), "the new scrapbook has a picture");
}
