//! File > Open's window with the scrapbooks, Delete in it, and the File menu's recent projects,
//! driven in the app's window. What the original does is in research/opening.md.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use eframe::egui_wgpu::wgpu::rwh::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle, XlibWindowHandle,
};
use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::open::{Browsing, original_folders, scrapbooks};
use openscrap::app::recent::{MOST, Recent, shortened};
use openscrap::app::thumbnails;
use openscrap::editor::Editor;
use openscrap::features::Extras;

thread_local! {
    /// The test's end of the system's file window, once Browse opened it.
    static BROWSER: Cell<Option<Sender<Option<PathBuf>>>> = const { Cell::new(None) };
    /// Where this test's trash is.
    static TRASH: RefCell<PathBuf> = const { RefCell::new(PathBuf::new()) };
    /// What the last file window was made from.
    static FILE_WINDOW: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The trash's answer when it does not take a file, with no reason the app knows.
fn refused(why: impl ToString) -> trash::Error {
    trash::Error::Unknown { description: why.to_string() }
}

/// Stands for the app's window, which a test has none of.
struct AppWindow;

impl HasWindowHandle for AppWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // Safety: it is a number that nothing here looks up.
        Ok(unsafe { WindowHandle::borrow_raw(XlibWindowHandle::new(7741).into()) })
    }
}

impl HasDisplayHandle for AppWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Err(HandleError::Unavailable)
    }
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-open-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(path.join("trash")).unwrap();
        TRASH.set(path.join("trash"));
        Folder(path)
    }

    fn scrapbooks(&self) -> PathBuf {
        self.0.join("scrapbooks")
    }

    /// A project file from this fixture, at this place in the scrapbooks folder.
    fn project(&self, place: &str, fixture: &str) -> PathBuf {
        let file = self.scrapbooks().join(place);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project");
        fs::copy(from.join(fixture), &file).unwrap();
        file
    }

    /// Two scrapbooks, one with a thumbnail.
    fn two(&self) -> [PathBuf; 2] {
        let beach = self.project("Beach/Beach.sbm", "photo.sbm");
        let picture = image::RgbImage::from_pixel(136, 136, image::Rgb([200, 30, 30]));
        let thumbnail = beach.with_file_name("thumbnail.dat");
        picture.save_with_format(thumbnail, image::ImageFormat::Jpeg).unwrap();
        [beach, self.project("Wedding/Wedding.sbm", "text.sbm")]
    }

    /// The app, just started: it reads its recent projects from this folder.
    fn app(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.scrapbooks());
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        // However busy the machine is, a project file is open at once.
        app.open.at_once = Duration::from_secs(60);
        app.open.trash = |path| {
            let to = TRASH.with_borrow(|trash| trash.join(path.file_name().unwrap()));
            fs::rename(path, to).map_err(refused)
        };
        app.open.browse = |dialog, _| {
            FILE_WINDOW.set(format!("{dialog:?}"));
            let (tell, answer) = channel();
            BROWSER.set(Some(tell));
            Browsing::new(answer)
        };
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 640.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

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

fn open_window<'a>(app: &'a RefCell<App>) -> Harness<'a> {
    let mut h = harness(app);
    ctrl_o(&mut h);
    h
}

fn ctrl_o(h: &mut Harness<'_>) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::O);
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

fn pick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, name).click();
    h.run();
}

/// Right-click this scrapbook and pick Delete.
fn delete(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, name).click_secondary();
    h.run();
    h.get_by_role_and_label(Role::MenuItem, "Delete").click();
    h.run();
}

/// The scrapbooks listed, first to last.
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

/// The recent projects in the File menu, top to bottom, which is opened for it.
fn recent_rows(h: &mut Harness<'_>) -> Vec<String> {
    press(h, "File");
    let rows = h.query_all_by_role(Role::MenuItem);
    let names = rows.map(|row| row.accesskit_node().label().unwrap_or_default().to_string());
    names.filter(|name| name.starts_with(|c: char| c.is_ascii_digit())).collect()
}

#[test]
fn two_scrapbooks_are_listed_one_opens_and_is_recent_after_a_restart() {
    let folder = Folder::new();
    let [_, wedding] = folder.two();
    {
        let app = folder.app();
        let mut h = open_window(&app);
        assert_eq!(listed(&h), ["Beach", "Wedding"]);
        assert_eq!(picked(&h).as_deref(), Some("Beach"), "the first is picked at first");
        pick(&mut h, "Wedding");
        assert_eq!(opened(&app), None, "one click only picks");
        press(&mut h, "OK");
        assert_eq!(opened(&app), Some(wedding.clone()));
        assert!(listed(&h).is_empty(), "the window is closed");
    }

    let app = folder.app();
    let mut h = harness(&app);
    let rows = recent_rows(&mut h);
    assert_eq!(rows, [format!("1 {}", shortened(&wedding))]);
    h.get_by_role_and_label(Role::MenuItem, &rows[0]).click();
    h.run();
    assert_eq!(opened(&app), Some(wedding));
}

#[test]
fn the_window_works_with_the_keyboard_and_a_double_click() {
    let folder = Folder::new();
    let [beach, wedding] = folder.two();
    let app = folder.app();
    let mut h = open_window(&app);
    key(&mut h, Key::ArrowLeft);
    assert_eq!(picked(&h).as_deref(), Some("Beach"), "nothing is before the first");
    key(&mut h, Key::ArrowRight);
    key(&mut h, Key::ArrowRight);
    key(&mut h, Key::Enter);
    assert_eq!(opened(&app), Some(wedding.clone()));

    ctrl_o(&mut h);
    key(&mut h, Key::Escape);
    assert!(listed(&h).is_empty());
    ctrl_o(&mut h);
    press(&mut h, "Cancel");
    assert!(listed(&h).is_empty());
    assert_eq!(opened(&app), Some(wedding));

    drop(h);
    // Frames short enough for two clicks to be a double click.
    let mut h = Harness::builder()
        .with_size(vec2(900.0, 640.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    ctrl_o(&mut h);
    for _ in 0..2 {
        h.get_by_role_and_label(Role::ListBoxOption, "Beach").click();
    }
    h.run();
    assert_eq!(opened(&app), Some(beach));
}

/// Two clicks on Beach: the first in a frame of its own, then a frame at each of these times after
/// it, in seconds, with the second click in the last one. Gives back what opened.
fn click_twice(frames: impl IntoIterator<Item = f64>) -> (Option<PathBuf>, [PathBuf; 2]) {
    let folder = Folder::new();
    let both = folder.two();
    let app = folder.app();
    let mut h = open_window(&app);
    let pos = h.get_by_role_and_label(Role::ListBoxOption, "Beach").rect().center();
    let click = |h: &mut Harness<'_>| {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        h.input_mut().events.extend([egui::Event::PointerMoved(pos), button(true), button(false)]);
    };
    let first = h.ctx.input(|input| input.time) + 1.0;
    h.input_mut().time = Some(first);
    click(&mut h);
    h.step();
    assert_eq!(picked(&h).as_deref(), Some("Beach"));
    let mut frames = frames.into_iter().peekable();
    while let Some(after) = frames.next() {
        h.input_mut().time = Some(first + after);
        if frames.peek().is_none() {
            click(&mut h);
        }
        h.step();
    }
    // The clock runs by itself again.
    h.input_mut().time = None;
    h.run();
    (opened(&app), both)
}

#[test]
fn a_double_click_with_a_slow_frame_between_its_clicks_opens() {
    // The second click waited for the first one's frame to be drawn.
    let (opened, [beach, _]) = click_twice([0.4]);
    assert_eq!(opened, Some(beach));
    // It waited for a later frame.
    let (opened, [beach, _]) = click_twice([0.05, 0.1, 0.6]);
    assert_eq!(opened, Some(beach));
}

#[test]
fn space_twice_on_a_scrapbook_only_picks_it() {
    let folder = Folder::new();
    folder.two();
    let app = folder.app();
    let mut h = open_window(&app);
    h.get_by_role_and_label(Role::ListBoxOption, "Wedding").focus();
    h.run();
    for _ in 0..2 {
        h.key_press(Key::Space);
        h.step();
    }
    h.run();
    assert_eq!(picked(&h).as_deref(), Some("Wedding"));
    assert_eq!(opened(&app), None);
}

#[test]
fn two_slow_clicks_on_a_scrapbook_only_pick_it() {
    let (opened, _) = click_twice((1..=30).map(|frame| f64::from(frame) / 60.0));
    assert_eq!(opened, None);
}

#[test]
fn scrapbooks_are_found_in_every_folder_by_their_files_name() {
    let folder = Folder::new();
    folder.two();
    folder.project("Zoo/apes.sbm", "blank.sbm");
    folder.project("Zoo/Birds.SBM", "blank.sbm");
    folder.project("loose.sbm", "blank.sbm");
    folder.project("2025/Summer/Lake.sbm", "blank.sbm");
    folder.project(".Beach.saving/Beach.sbm", "blank.sbm");
    folder.project("Beach/Resources/old.sbm", "blank.sbm");
    #[cfg(unix)]
    std::os::unix::fs::symlink(folder.scrapbooks(), folder.scrapbooks().join("again")).unwrap();
    let found = scrapbooks(&[folder.scrapbooks(), folder.scrapbooks(), "/nowhere".into()]);
    let names: Vec<&str> = found.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["apes", "Beach", "Birds", "Lake", "loose", "Wedding"]);
}

#[test]
fn the_originals_folder_is_found_in_the_documents() {
    let folder = Folder::new();
    let own = "Scrapbook MAX! 2.0/Projects";
    let documents = folder.0.join("Documents");
    assert!(original_folders(Some(&documents)).is_empty());
    fs::create_dir_all(documents.join(own)).unwrap();
    assert_eq!(original_folders(Some(&documents)), [documents.join(own)]);
    assert!(original_folders(None).is_empty());
}

#[test]
fn the_originals_scrapbooks_are_listed_with_openscraps() {
    let folder = Folder::new();
    folder.two();
    let theirs = folder.0.join("theirs");
    fs::create_dir_all(theirs.join("Cats")).unwrap();
    fs::copy(folder.project("x/x.sbm", "blank.sbm"), theirs.join("Cats/Cats.sbm")).unwrap();
    let app = folder.app();
    app.borrow_mut().open.originals = vec![theirs];
    let h = open_window(&app);
    assert_eq!(listed(&h), ["Beach", "Cats", "Wedding", "x"]);
}

#[test]
fn delete_asks_and_puts_the_scrapbooks_folder_in_the_trash() {
    let folder = Folder::new();
    let [beach, wedding] = folder.two();
    let app = folder.app();
    app.borrow_mut().recent.add(&beach);
    let mut h = open_window(&app);
    delete(&mut h, "Beach");
    assert!(shows(&h, "Send project \"Beach\" to the"));
    // The Open window's own Cancel is behind.
    key(&mut h, Key::Escape);
    assert!(beach.exists());
    assert_eq!(listed(&h), ["Beach", "Wedding"], "the window is back");

    delete(&mut h, "Beach");
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h), ["Wedding"]);
    assert!(!beach.parent().unwrap().exists());
    assert!(folder.0.join("trash/Beach/thumbnail.dat").exists(), "all of it can be got back");
    assert!(wedding.exists());
    assert!(app.borrow().recent.projects().is_empty(), "it is no recent project");

    // None is picked now, so OK has none to open.
    assert_eq!(picked(&h), None);
    press(&mut h, "OK");
    assert!(shows(&h, "Please select a scrapbook."));
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h), ["Wedding"]);
}

#[test]
fn delete_never_takes_another_scrapbook_along() {
    let folder = Folder::new();
    folder.two();
    let loose = folder.project("loose.sbm", "blank.sbm");
    let one = folder.project("Zoo/apes.sbm", "blank.sbm");
    let other = folder.project("Zoo/more/birds.sbm", "blank.sbm");
    let app = folder.app();
    let mut h = open_window(&app);
    for name in ["loose", "apes"] {
        delete(&mut h, name);
        key(&mut h, Key::Enter);
    }
    assert!(!loose.exists() && !one.exists());
    assert!(other.exists());
    assert_eq!(listed(&h), ["Beach", "birds", "Wedding"]);
}

#[test]
fn the_open_scrapbook_and_one_the_trash_refuses_are_not_deleted() {
    let folder = Folder::new();
    let [beach, wedding] = folder.two();
    let app = folder.app();
    app.borrow_mut().editor = Editor::open(&beach, Extras::none()).unwrap();
    let mut h = open_window(&app);
    delete(&mut h, "Beach");
    key(&mut h, Key::Enter);
    assert!(shows(&h, "That scrapbook is open."));
    key(&mut h, Key::Enter);
    assert!(beach.exists());

    app.borrow_mut().open.trash = |_| Err(refused("the trash is gone"));
    delete(&mut h, "Wedding");
    key(&mut h, Key::Enter);
    assert!(shows(&h, "because the system refused it."));
    key(&mut h, Key::Enter);
    assert!(wedding.exists());
    assert_eq!(listed(&h), ["Beach", "Wedding"]);
}

#[test]
fn a_refused_delete_says_why_in_plain_words() {
    let folder = Folder::new();
    let [_, wedding] = folder.two();
    let app = folder.app();
    // What Windows answers for a scrapbook that another program has open [seen T39].
    app.borrow_mut().open.trash = |_| {
        let description =
            "windows error: the destination is in use by another process (0x80270028)".to_string();
        Err(trash::Error::Os { code: -2144927704, description })
    };
    let mut h = open_window(&app);
    delete(&mut h, "Wedding");
    key(&mut h, Key::Enter);
    assert!(shows(&h, "because another program is using it."));
    for raw in ["Error", "Os {", "code", "windows error", "0x8027"] {
        assert!(!shows(&h, raw), "the Notice shows {raw}");
    }
    key(&mut h, Key::Enter);
    assert!(wedding.exists());
    assert_eq!(listed(&h), ["Beach", "Wedding"]);
}

#[test]
fn browse_opens_a_file_from_elsewhere() {
    let folder = Folder::new();
    let [_, wedding] = folder.two();
    let away = folder.0.join("away.sbm");
    fs::copy(&wedding, &away).unwrap();
    let app = folder.app();
    let mut h = open_window(&app);
    let answer = |file: Option<&Path>| {
        BROWSER.take().expect("Browse was asked").send(file.map(Path::to_path_buf)).unwrap();
    };
    // While it waits it asks for a frame now and then, so it never settles: single steps.
    h.get_by_role_and_label(Role::Button, "Browse...").click();
    h.run_steps(3);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(opened(&app), None, "OK waits for the file window");
    answer(None);
    h.run_steps(3);
    assert_eq!(listed(&h), ["Beach", "Wedding"], "Cancel there leaves this window open");

    h.get_by_role_and_label(Role::Button, "Browse...").click();
    h.run_steps(3);
    answer(Some(&away));
    h.step();
    // Drawn at once, without waiting for the mouse.
    let next = h.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert_eq!(next, Duration::ZERO);
    h.run_steps(2);
    assert_eq!(opened(&app), Some(away));
    assert!(listed(&h).is_empty());
}

#[test]
fn the_file_window_of_browse_belongs_to_the_apps_window() {
    let folder = Folder::new();
    let app = folder.app();
    app.borrow_mut().own_file_windows(&AppWindow);
    let mut h = open_window(&app);
    h.get_by_role_and_label(Role::Button, "Browse...").click();
    h.run_steps(3);
    let made_from = FILE_WINDOW.take();
    assert!(made_from.contains("7741"), "{made_from}");
}

#[test]
fn an_empty_list_says_so() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = open_window(&app);
    assert!(shows(&h, "No saved scrapbooks yet."));
    press(&mut h, "OK");
    assert!(shows(&h, "Please select a scrapbook."));
}

#[test]
fn the_recent_list_holds_ten_the_last_one_first() {
    let folder = Folder::new();
    let kept = folder.0.join("config/recent");
    let mut recent = Recent::kept_in(kept.clone());
    for n in 0..12 {
        recent.add(&folder.0.join(format!("{n}.sbm")));
    }
    recent.add(&folder.0.join("5.sbm"));
    let names = |recent: &Recent| -> Vec<String> {
        let stems = recent.projects().iter().map(|one| one.file_stem().unwrap());
        stems.map(|stem| stem.to_string_lossy().into_owned()).collect()
    };
    let want = ["5", "11", "10", "9", "8", "7", "6", "4", "3", "2"];
    assert_eq!(want.len(), MOST);
    assert_eq!(names(&recent), want);
    assert_eq!(names(&Recent::kept_in(kept.clone())), want);

    // What another window added stays.
    let mut second = Recent::kept_in(kept.clone());
    second.add(&folder.0.join("second.sbm"));
    recent.add(&folder.0.join("first.sbm"));
    assert_eq!(names(&Recent::kept_in(kept))[..3], ["first", "second", "5"]);
}

#[test]
fn a_recent_project_that_is_gone_says_so_and_leaves_the_list() {
    let folder = Folder::new();
    let [beach, wedding] = folder.two();
    let app = folder.app();
    app.borrow_mut().editor = Editor::open(&beach, Extras::none()).unwrap();
    app.borrow_mut().recent.add(&beach);
    app.borrow_mut().recent.add(&wedding);
    fs::remove_file(&wedding).unwrap();
    let mut h = harness(&app);
    let rows = recent_rows(&mut h);
    assert_eq!(rows.len(), 2);
    h.get_by_role_and_label(Role::MenuItem, &rows[0]).click();
    h.run();
    assert!(shows(&h, "The scrapbook could not be opened."));
    assert_eq!(app.borrow().recent.projects(), std::slice::from_ref(&beach));
    assert_eq!(opened(&app), Some(beach), "the open one stays open");
}

#[test]
fn saving_puts_a_scrapbook_in_the_recent_list() {
    let folder = Folder::new();
    let app = folder.app();
    let mut h = harness(&app);
    assert!(recent_rows(&mut h).is_empty());
    key(&mut h, Key::Escape);
    app.borrow_mut().editor.add_caption();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::S);
    h.run();
    press(&mut h, "OK");
    let saved = folder.scrapbooks().join("My Scrapbook/My Scrapbook.sbm");
    assert_eq!(app.borrow().recent.projects(), [saved]);
}

#[cfg(unix)]
#[test]
fn a_long_path_is_shown_with_its_middle_left_out() {
    let short = |path: &str| shortened(Path::new(path));
    assert_eq!(short("/home/sam/a.sbm"), "/home/sam/a.sbm");
    assert_eq!(short("/home/sam/Documents/openscrap/A8/A8.sbm"), "/home/.../openscrap/A8/A8.sbm");
    let long = "/home/sam/Documents/Our wedding in Vermont/Our wedding in Vermont.sbm";
    assert_eq!(short(long), "/home/.../Our wedding in Vermont.sbm");
    assert_eq!(short("/a-very-long-name-for-one-file-alone.sbm").len(), 40);
}

#[test]
fn a_saved_scrapbook_gets_a_picture_of_its_first_page() {
    let Some(made) = renderer() else { return };
    let folder = Folder::new();
    let wide = folder.project("Wide/Wide.sbm", "blank.sbm");
    let mut editor = Editor::open(&wide, Extras::none()).unwrap();
    editor.page.size = openscrap::model::Size::new(8.0, 4.0);
    editor.page.background =
        openscrap::model::Paper::Solid(openscrap::model::Rgba { r: 200, g: 30, b: 30, a: 255 });
    // Without a page renderer there is none to make.
    thumbnails::write(&mut editor, &wide).unwrap();
    assert!(thumbnails::read(&wide).is_none());

    editor.attach_gpu(&made).unwrap();
    thumbnails::write(&mut editor, &wide).unwrap();
    let picture = thumbnails::read(&wide).unwrap();
    assert_eq!(picture.dimensions(), (136, 136));
    let near = |at: (u32, u32), want: [u8; 3]| {
        let got = picture.get_pixel(at.0, at.1).0;
        assert!((0..3).all(|c| got[c].abs_diff(want[c]) < 12), "{got:?} at {at:?}");
    };
    near((68, 68), [200, 30, 30]);
    near((4, 68), [200, 30, 30]);
    near((68, 10), [255, 255, 255]);
    near((68, 125), [255, 255, 255]);
}

#[test]
fn a_thumbnail_that_is_no_picture_is_passed_over() {
    let folder = Folder::new();
    let [_, wedding] = folder.two();
    fs::write(wedding.with_file_name("thumbnail.dat"), b"not a picture").unwrap();
    assert!(thumbnails::read(&wedding).is_none());
    let h = folder.app();
    assert_eq!(listed(&open_window(&h)), ["Beach", "Wedding"]);
}

/// Pictures to look at: `target/tmp/open-shots`.
#[test]
fn the_window_and_the_recent_list_are_drawn() {
    let Some(made) = renderer() else { return };
    let folder = Folder::new();
    let [beach, wedding] = folder.two();
    for n in 1..8 {
        folder.project(&format!("Trip {n}/Trip {n}.sbm"), "blank.sbm");
    }
    folder.project(
        "A name far too long for one row/A name far too long for one row.sbm",
        "blank.sbm",
    );
    let app = folder.app();
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    app.borrow_mut().recent.add(&beach);
    app.borrow_mut().recent.add(&wedding);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("open-shots");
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
        picture
    };
    assert_eq!(recent_rows(&mut h).len(), 2);
    shot(&mut h, "recent");
    key(&mut h, Key::Escape);
    ctrl_o(&mut h);
    pick(&mut h, "Trip 1");
    let picture = shot(&mut h, "open");
    let red = picture.pixels().filter(|p| p.0[0] > 180 && p.0[1] < 60 && p.0[2] < 60).count();
    assert!(red > 136 * 130, "the thumbnail is drawn: {red} red pixels");
    let before = shot(&mut h, "open");
    for _ in 0..3 {
        key(&mut h, Key::Tab);
    }
    assert!(shot(&mut h, "focus") != before, "where the keyboard is shows");
    h.get_by_role_and_label(Role::ListBoxOption, "Beach").click_secondary();
    h.run();
    shot(&mut h, "right-click");
    h.get_by_role_and_label(Role::MenuItem, "Delete").click();
    h.run();
    shot(&mut h, "delete");
}

#[test]
fn tab_reaches_the_buttons_and_enter_there_is_theirs() {
    let folder = Folder::new();
    folder.two();
    let app = folder.app();
    let mut h = open_window(&app);
    for _ in 0..3 {
        key(&mut h, Key::Tab);
    }
    assert!(h.get_by_role_and_label(Role::Button, "Cancel").is_focused());
    key(&mut h, Key::Enter);
    assert!(listed(&h).is_empty());
    assert_eq!(opened(&app), None, "Cancel, not OK");
}

#[test]
fn delete_leaves_what_is_not_the_scrapbooks_own() {
    let folder = Folder::new();
    let [beach, _] = folder.two();
    let place = beach.parent().unwrap();
    for other in ["Originals", "Resources"] {
        fs::create_dir_all(place.join(other)).unwrap();
        fs::write(place.join(other).join("day.jpg"), b"a photo").unwrap();
    }
    let app = folder.app();
    let mut h = open_window(&app);
    delete(&mut h, "Beach");
    key(&mut h, Key::Enter);
    assert_eq!(listed(&h), ["Wedding"]);
    let left: Vec<_> = fs::read_dir(place).unwrap().map(|one| one.unwrap().file_name()).collect();
    assert_eq!(left, ["Originals"]);
    assert!(place.join("Originals/day.jpg").exists());
}

#[test]
fn two_scrapbooks_in_one_folder_do_not_show_each_others_thumbnail() {
    let folder = Folder::new();
    let [beach, _] = folder.two();
    assert!(thumbnails::read(&beach).is_some());
    let second = folder.project("Beach/Second.sbm", "blank.sbm");
    assert!(thumbnails::read(&beach).is_none() && thumbnails::read(&second).is_none());
}

/// The second click brings the window to the front, over the menu that is open already.
#[test]
fn a_second_right_click_beside_the_open_menu_leaves_it_in_front() {
    let folder = Folder::new();
    folder.two();
    let app = folder.app();
    let mut h = open_window(&app);
    let beach = h.get_by_role_and_label(Role::ListBoxOption, "Beach").rect();
    // The menu opens right and down of the first click, so the second one is not on it.
    for at in [beach.center(), beach.center() - vec2(30.0, 30.0)] {
        h.hover_at(at);
        h.run();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            h.run();
        }
    }
    h.get_by_role_and_label(Role::MenuItem, "Delete").click();
    h.run();
    assert!(shows(&h, "Send project \"Beach\" to the"));
}
