//! The first text window of a run opens at once: the fonts are found before it, beside the app's
//! window. Alone in this file, as only a process's first text window can show it.

use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use egui::{Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::{App, object};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};
use parley::fontique::Collection;

/// Set in the processes this test starts, each to open its first text window.
const ONE: &str = "OPENSCRAP_TEST_FIRST_TEXT_WINDOW";
/// What such a process writes before the microseconds each thing took.
const TOOK: &str = "took: ";

/// What one new process measured.
#[derive(Debug)]
struct Took {
    first: Duration,
    /// A second window, of a new app in the same process.
    second: Duration,
    /// Listing the system's fonts, once.
    listing: Duration,
}

#[test]
fn the_first_text_window_opens_at_once() {
    if std::env::var_os(ONE).is_some() {
        let (first, second) = (open_one(), open_one());
        let from = Instant::now();
        std::hint::black_box(Collection::default());
        let all = [first, second, from.elapsed()].map(|one| one.as_micros().to_string());
        println!("\n{TOOK}{}", all.join(" "));
        return;
    }
    // Other programs can hold one process up, not the quickest of a few.
    let tries: Vec<Took> = (0..5).map(|_| in_a_new_process()).collect();
    println!("{tries:#?}");
    if cfg!(debug_assertions) {
        // Many times slower, so held to this machine's own speed: what the first window takes more
        // than a later one is less than listing the fonts. With few fonts that is too little to tell.
        let least = Duration::from_millis(50);
        let listed = |one: &Took| one.first.saturating_sub(one.second) >= one.listing.max(least);
        assert!(!tries.iter().all(listed), "the first window lists the system's fonts");
    } else {
        let quickest = tries.iter().map(|one| one.first).min().unwrap();
        assert!(quickest < Duration::from_millis(16), "the first window took {quickest:?}");
    }
}

fn in_a_new_process() -> Took {
    let made = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_first_text_window_opens_at_once", "--nocapture"])
        .env(ONE, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&made.stdout);
    let problem = String::from_utf8_lossy(&made.stderr);
    assert!(made.status.success(), "{said}{problem}");
    let took = said.lines().find_map(|line| line.strip_prefix(TOOK)).expect("no times");
    let mut took = took.split(' ').map(|one| Duration::from_micros(one.parse().unwrap()));
    let mut next = || took.next().expect("a time is missing");
    Took { first: next(), second: next(), listing: next() }
}

/// How long a new app's first text window takes to show, or a frame just after if that is longer.
fn open_one() -> Duration {
    let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    app.use_content(Content { builtin: Some(ContentRoot::new(assets)), user: None });
    let app = RefCell::new(app);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    // Less than a person takes to get to a text window.
    std::thread::sleep(Duration::from_millis(500));
    let from = Instant::now();
    assert!(object::CAPTION.run(&mut app.borrow_mut()));
    // The window is measured in its first frame and shown in the next.
    h.step();
    h.step();
    let mut longest = from.elapsed();
    assert!(h.query_by_role_and_label(Role::Button, "Cancel").is_some(), "no window yet");
    // Nor is it held up just after.
    for _ in 0..3 {
        let from = Instant::now();
        h.step();
        longest = longest.max(from.elapsed());
    }
    longest
}
