//! What openscrap says when it crashes, on made-up crashes: the file with the error, the text, and
//! the window the text is in.

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::autosave::AutoSave;
use openscrap::app::crash_message::{self, Crash};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("openscrap-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    /// Auto-saves in this folder, with these copies there.
    fn autosave(&self, copies: &[&str]) -> AutoSave {
        let folder = self.0.join("Auto-Save");
        for copy in copies {
            fs::create_dir_all(folder.join(copy)).unwrap();
            fs::write(folder.join(copy).join(format!("{copy}.sbm")), "").unwrap();
        }
        let mut autosave = AutoSave::default();
        autosave.folder = Some(folder);
        autosave
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn made_up() -> Crash {
    crash_message::watch::<()>(|| panic!("a made-up crash of page {}", 7)).unwrap_err()
}

#[test]
fn a_crash_is_written_to_a_file_and_the_text_names_the_file_and_the_copy() {
    let folder = Folder::new("crash");
    let file = folder.0.join("config/openscrap/crash.txt");
    made_up().write(&file).unwrap();

    let written = fs::read_to_string(&file).unwrap();
    assert!(written.starts_with(&openscrap::version_line()), "{written}");
    assert!(written.contains("a made-up crash of page 7"), "{written}");
    assert!(written.contains("app_crash_message.rs:"), "where it was: {written}");

    let autosave = folder.autosave(&["Trip - auto-save 9", "Trip - auto-save 10"]);
    let text = crash_message::text(Some(&file), &autosave);
    let newest = folder.0.join("Auto-Save").join("Trip - auto-save 10");
    assert!(text.contains("openscrap has crashed"), "{text}");
    assert!(text.contains(&newest.display().to_string()), "{text}");
    assert!(text.contains(&file.display().to_string()), "{text}");
}

#[test]
fn the_text_says_what_is_not_there() {
    let folder = Folder::new("crash-nothing");
    let text = crash_message::text(None, &folder.autosave(&[]));
    assert!(text.contains("There is no auto-saved copy."), "{text}");
    assert!(text.contains("The error could not be written to a file."), "{text}");
}

#[test]
fn a_file_that_cannot_be_written_is_said() {
    let folder = Folder::new("crash-unwritable");
    let in_the_way = folder.0.join("file");
    fs::write(&in_the_way, "").unwrap();
    let why = made_up().write(&in_the_way.join("crash.txt")).unwrap_err();
    assert!(why.contains("crash.txt"), "{why}");
}

#[test]
fn an_app_that_ends_well_is_no_crash() {
    assert_eq!(crash_message::watch(|| 5), Ok(5));
}

/// The error told is the one that ended the app, not one it got over before.
#[test]
fn the_last_error_is_the_one_told() {
    let crash = crash_message::watch::<()>(|| {
        let _ = std::panic::catch_unwind::<_, ()>(|| panic!("one it got over"));
        panic!("the one that ended it")
    });
    let error = crash.unwrap_err().error;
    assert!(error.contains("the one that ended it"), "{error}");
    assert!(!error.contains("one it got over"), "{error}");
}

#[test]
fn the_window_shows_the_text_and_ok_closes_it() {
    let folder = Folder::new("crash-window");
    let text = crash_message::text(None, &folder.autosave(&["Trip - auto-save 1"]));
    let done = Cell::new(false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(520.0, 300.0))
        .build_ui(|ui| done.set(done.get() | crash_message::ui(ui, &text)));
    h.run_steps(4);
    h.get_by_label(&text);
    assert!(!done.get());
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run_steps(4);
    assert!(done.get());
}
