//! Opening a scrapbook whose project file is slow to read, as an online-only one is: the window goes
//! on, says what it is doing, and the person can cancel. See research/opening.md.
#![cfg(unix)]

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, ViewportEvent, ViewportId, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::recent::Recent;
use openscrap::app::{App, welcome};
use openscrap::editor::Editor;
use openscrap::features::Extras;

const OPENING: &str = "Opening \"Slow\"...";

/// How long the slow project file takes when nobody lets it go on: a window that waits for it is
/// held up this long, not for ever.
const DOWNLOAD: Duration = Duration::from_secs(6);

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-open-slow-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(path.join("scrapbooks/Slow")).unwrap();
        Folder(path)
    }

    fn slow(&self) -> PathBuf {
        self.0.join("scrapbooks/Slow/Slow.sbm")
    }

    /// The app with a scrapbook open, and the slow one in its list.
    fn app(&self) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.0.join("scrapbooks"));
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

/// A project file that is being downloaded.
struct Download {
    let_go: Sender<()>,
    came: Arc<AtomicBool>,
    writer: JoinHandle<()>,
}

impl Download {
    /// Reading `file` gives these bytes, but only once the download is let go.
    fn new(file: &Path, bytes: Vec<u8>) -> Download {
        // A pipe: reading it waits until something is written and its other end is closed.
        assert!(Command::new("mkfifo").arg(file).status().unwrap().success());
        let (let_go, go) = channel();
        let came = Arc::new(AtomicBool::new(false));
        let (file, coming) = (file.to_path_buf(), came.clone());
        let writer = std::thread::spawn(move || {
            let _ = go.recv_timeout(DOWNLOAD);
            coming.store(true, Ordering::SeqCst);
            // The reader can be gone before all is written.
            let _ = fs::write(file, bytes);
        });
        Download { let_go, came, writer }
    }

    fn has_come(&self) -> bool {
        self.came.load(Ordering::SeqCst)
    }

    /// The download is done, and what was read is in the reader's hands.
    fn finish(self) {
        self.let_go.send(()).unwrap();
        self.writer.join().unwrap();
    }
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 640.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// Pick the slow scrapbook in File > Open. While it opens, frames are asked for now and then, so
/// single steps.
fn open_slow(h: &mut Harness<'_>) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::O);
    h.run();
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run_steps(3);
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn opened(app: &RefCell<App>) -> Option<PathBuf> {
    app.borrow().editor.file().map(Path::to_path_buf)
}

fn step_until(h: &mut Harness<'_>, what: &str, done: impl Fn(&Harness<'_>) -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    while !done(h) {
        assert!(Instant::now() < until, "never: {what}");
        std::thread::sleep(Duration::from_millis(5));
        h.step();
    }
}

#[test]
fn the_window_answers_while_a_slow_project_file_is_read() {
    let folder = Folder::new();
    let app = folder.app();
    let download = Download::new(&folder.slow(), fs::read(fixture("text.sbm")).unwrap());
    let mut h = harness(&app);
    let asked = Instant::now();
    open_slow(&mut h);
    let held = asked.elapsed();
    assert!(!download.has_come(), "the window gave no answer for {held:?}");
    assert!(shows(&h, OPENING));
    assert_eq!(opened(&app), None);
    let words = h.get_by_label_contains(OPENING).rect();
    let cancel = h.get_by_role_and_label(Role::Button, "Cancel").rect();
    assert!(cancel.top() - words.bottom() < 40.0, "a small box: {words:?} {cancel:?}");
    // The keys are not for the page under the box, and Enter is no Cancel.
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert!(shows(&h, OPENING));

    download.finish();
    step_until(&mut h, "it is open", |_| opened(&app).is_some());
    h.run();
    assert_eq!(opened(&app), Some(folder.slow()));
    assert!(!shows(&h, OPENING));
    assert_eq!(app.borrow().recent.projects(), [folder.slow()]);
}

#[test]
fn a_slow_scrapbook_can_be_cancelled_and_does_not_open_later() {
    for escape in [false, true] {
        let folder = Folder::new();
        let app = folder.app();
        let other = folder.0.join("other.sbm");
        fs::copy(fixture("photo.sbm"), &other).unwrap();
        app.borrow_mut().editor = Editor::open(&other, Extras::none()).unwrap();
        let download = Download::new(&folder.slow(), fs::read(fixture("text.sbm")).unwrap());
        let mut h = harness(&app);
        open_slow(&mut h);
        assert!(shows(&h, OPENING));
        if escape {
            h.key_press(Key::Escape);
        } else {
            h.get_by_role_and_label(Role::Button, "Cancel").click();
        }
        h.run_steps(3);
        assert!(!shows(&h, OPENING), "escape: {escape}");
        assert!(!download.has_come(), "Cancel waited for the file");

        download.finish();
        std::thread::sleep(Duration::from_millis(100));
        h.run();
        assert_eq!(opened(&app), Some(other), "escape: {escape}");
        assert!(app.borrow().recent.projects().is_empty());
    }
}

#[test]
fn cancel_goes_back_to_the_welcome_screen_it_came_from() {
    let folder = Folder::new();
    let app = folder.app();
    welcome::start(&mut app.borrow_mut());
    let download = Download::new(&folder.slow(), Vec::new());
    let mut h = harness(&app);
    h.get_by_role_and_label(Role::Button, "Open a Saved Scrapbook").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run_steps(3);
    assert!(shows(&h, OPENING));
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(shows(&h, "Open a Saved Scrapbook"));
    download.finish();
}

#[test]
fn a_slow_project_file_that_cannot_be_read_says_so() {
    let folder = Folder::new();
    let app = folder.app();
    let download = Download::new(&folder.slow(), b"no scrapbook".to_vec());
    let mut h = harness(&app);
    open_slow(&mut h);
    assert!(shows(&h, OPENING));
    download.finish();
    step_until(&mut h, "it is told", |h| shows(h, "The scrapbook could not be opened."));
    assert!(!shows(&h, OPENING));
    assert_eq!(opened(&app), None);
}

#[test]
fn changes_not_saved_are_still_there_after_cancel() {
    let folder = Folder::new();
    let app = folder.app();
    app.borrow_mut().editor.add_caption();
    let download = Download::new(&folder.slow(), Vec::new());
    let mut h = harness(&app);
    open_slow(&mut h);
    h.get_by_role_and_label(Role::Button, "No").click();
    h.run_steps(3);
    assert!(shows(&h, OPENING));
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(!shows(&h, OPENING));
    assert_eq!(app.borrow().editor.page.len(), 1);
    assert!(app.borrow().editor.changed());
    download.finish();
}

#[test]
fn a_close_that_is_cancelled_does_not_stop_the_opening() {
    let folder = Folder::new();
    let app = folder.app();
    app.borrow_mut().editor.add_caption();
    let download = Download::new(&folder.slow(), fs::read(fixture("text.sbm")).unwrap());
    let mut h = harness(&app);
    open_slow(&mut h);
    h.get_by_role_and_label(Role::Button, "No").click();
    h.run_steps(3);
    assert!(shows(&h, OPENING));
    let window = h.input_mut().viewports.get_mut(&ViewportId::ROOT).unwrap();
    window.events.push(ViewportEvent::Close);
    h.step();
    // It is pressed once.
    h.input_mut().viewports.get_mut(&ViewportId::ROOT).unwrap().events.clear();
    h.run_steps(3);
    assert!(shows(&h, "Save changes to"));
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(3);
    assert!(shows(&h, OPENING), "it still opens");
    download.finish();
    step_until(&mut h, "it is open", |_| opened(&app).is_some());
}
