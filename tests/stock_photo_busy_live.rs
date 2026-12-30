//! The Stock Photos window against the real services while they are busy. Nothing here makes them
//! busy: Wikimedia Commons often is by itself. These tests use the internet, so they only run when
//! asked for, one at a time:
//!
//! `cargo test --test stock_photo_busy_live -- --ignored --nocapture --test-threads 1`
//!
//! When Commons is not busy a test fails and says so, so that it is never taken for one that
//! passed. Openverse takes 10 searches a day without an account; the first test may use one.
//! Pictures to look at: `target/tmp/stock-photo-busy-shots`.

use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Key as Press, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::stock_photo_search::StockPhotos;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};
use openscrap::online_search::Http;
use openscrap::online_search::photos::Services;

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn says(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

/// Search for "beach" in the window with the app's own pauses, and see it show photos, and before
/// that say that it tries again if that takes more than 5 s.
fn waits_and_then_shows_photos(name: &str, services: Services) {
    let folder = format!("openscrap-busy-live-{name}-{}", std::process::id());
    let folder = Folder(std::env::temp_dir().join(folder));
    fs::create_dir_all(&folder.0).unwrap();
    let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stock-photo-busy-shots");
    fs::create_dir_all(&shots).unwrap();

    let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
    app.save.folder = Some(folder.0.join("Projects"));
    app.recent = openscrap::app::recent::Recent::kept_in(folder.0.join("recent"));
    app.pictures.pictures = None;
    app.pictures.documents = Some(folder.0.clone());
    app.pictures.photos = StockPhotos::new(Http::default(), services, folder.0.join("downloads"));
    let app = RefCell::new(app);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Press::Num1);
    h.run();
    h.get_by_role_and_label(Role::Tab, "Stock Photos").click();
    h.run();
    h.get_by_role(Role::TextInput).type_text("beach");
    h.run();
    h.key_press(Press::Enter);

    let start = Instant::now();
    let mut waited = None;
    loop {
        h.run();
        if waited.is_none() && says(&h, "is busy.\nTrying again") {
            waited = Some(start.elapsed());
            println!("{name}: says that it tries again after {:.1?}", start.elapsed());
            h.render().unwrap().save(shots.join(format!("{name}-busy.png"))).unwrap();
        }
        if says(&h, " found") {
            break;
        }
        assert!(!says(&h, "Wait a moment"), "still busy after {:.1?}", start.elapsed());
        assert!(start.elapsed() < Duration::from_secs(120), "no answer");
        std::thread::sleep(Duration::from_millis(20));
    }
    let took = start.elapsed();
    println!("{name}: shows photos after {took:.1?}");
    // The small pictures come after the answer.
    let end = Instant::now() + Duration::from_secs(15);
    while Instant::now() < end {
        h.run();
        std::thread::sleep(Duration::from_millis(50));
    }
    h.render().unwrap().save(shots.join(format!("{name}-found.png"))).unwrap();
    // The first pause is 2 s.
    let busy = waited.is_some() || took > Duration::from_secs(2);
    assert!(busy, "Commons was not busy, so nothing was checked: run it again later");
}

#[test]
#[ignore = "needs the internet, a graphics card, and Wikimedia Commons to be busy"]
fn a_busy_commons_is_waited_for_and_then_photos_are_shown() {
    waits_and_then_shows_photos("both", Services::default());
}

/// As when Openverse's searches of the day are used up: only Commons is left to wait for. Openverse
/// is played by this computer here, so that its searches need not be used up.
#[test]
#[ignore = "needs the internet, a graphics card, and Wikimedia Commons to be busy"]
fn a_busy_commons_is_waited_for_when_openverse_is_used_up() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let openverse = format!("http://{}/", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            // Read first: closing before that would cut the answer off.
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let _ = lines.map_while(Result::ok).take_while(|line| !line.is_empty()).count();
            let _ = stream.write_all(
                b"HTTP/1.1 429 Busy\r\nRetry-After: 49509\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });
    waits_and_then_shows_photos("commons", Services { openverse, ..Services::default() });
}
