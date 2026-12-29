//! The first text window of a run opens at once: the fonts are found before it, beside the app's
//! window. Alone in this file, as only a process's first text window can show it.

use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use egui::{Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::{App, object};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};
use parley::fontique::Collection;
use took::Took;

mod took;

/// Set in the processes this test starts, each to open its first text window.
const ONE: &str = "OPENSCRAP_TEST_FIRST_TEXT_WINDOW";
/// What such a process writes before the microseconds each thing took: in real time, then of the
/// thread's own work, or [`UNKNOWN`].
const TOOK: &str = "took: ";
const UNKNOWN: &str = "-";

/// What one new process measured. A busy machine makes all three longer, so they are compared with
/// each other and not with a fixed time.
#[derive(Debug)]
struct Opened {
    first: Took,
    /// A second window, of a new app in the same process.
    second: Took,
    /// Listing the system's fonts, once.
    listing: Took,
}

impl Opened {
    /// Whether the first window listed the fonts, or waited for that: what it takes more than a later
    /// one is then as long as listing them. Half of that is enough for the thread's own work, which
    /// has no waits for other programs in it.
    ///
    /// With few fonts, listing them is too short to tell from other things only a first window does.
    /// So less than the times here never counts.
    fn listed(&self) -> bool {
        let least_work = Duration::from_millis(if cfg!(debug_assertions) { 50 } else { 10 });
        let least_wait = Duration::from_millis(50);
        let more = |first: Duration, second: Duration| first.saturating_sub(second);
        let own = self.first.own.zip(self.second.own).zip(self.listing.own);
        let worked = own.is_some_and(|((first, second), listing)| {
            more(first, second) >= (listing / 2).max(least_work)
        });
        let waited = more(self.first.real, self.second.real) >= self.listing.real.max(least_wait);
        worked || waited
    }
}

#[test]
fn the_first_text_window_opens_at_once() {
    if std::env::var_os(ONE).is_some() {
        let (first, second) = (open_one(), open_one());
        let listing = Took::time_of(|| {
            std::hint::black_box(Collection::default());
        });
        let all = [first, second, listing].map(|one| {
            let own = one.own.map_or(UNKNOWN.to_string(), |own| own.as_micros().to_string());
            format!("{} {own}", one.real.as_micros())
        });
        println!("\n{TOOK}{}", all.join(" "));
        return;
    }
    // Other programs can hold one process up, not each of a few.
    let tries: Vec<Opened> = (0..5).map(|_| in_a_new_process()).collect();
    println!("{tries:?}");
    assert!(!tries.iter().all(Opened::listed), "the first window lists the system's fonts");
}

fn in_a_new_process() -> Opened {
    let made = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_first_text_window_opens_at_once", "--nocapture"])
        .env(ONE, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&made.stdout);
    let problem = String::from_utf8_lossy(&made.stderr);
    assert!(made.status.success(), "{said}{problem}");
    let took = said.lines().find_map(|line| line.strip_prefix(TOOK)).expect("no times");
    let mut took = took.split(' ');
    let micros = |one: &str| Duration::from_micros(one.parse().unwrap());
    let mut next = || {
        let (real, own) = (took.next().unwrap(), took.next().expect("a time is missing"));
        Took { real: micros(real), own: (own != UNKNOWN).then(|| micros(own)) }
    };
    Opened { first: next(), second: next(), listing: next() }
}

/// How long a new app's first text window takes to show, or a frame just after if that is longer.
fn open_one() -> Took {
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
    let mut longest = Took::time_of(|| {
        assert!(object::CAPTION.run(&mut app.borrow_mut()));
        // The window is measured in its first frame and shown in the next.
        h.step();
        h.step();
    });
    assert!(h.query_by_role_and_label(Role::Button, "Cancel").is_some(), "no window yet");
    // Nor is it held up just after.
    for _ in 0..3 {
        longest = longest.longer(Took::time_of(|| h.step()));
    }
    longest
}
