//! No tile of Clipart Search is blank: not one whose small picture is still loading, not one whose
//! picture failed, and not one with a white drawing. The pictures come from a server of the test's
//! own; nothing here uses the internet.

use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use image::{Rgba, RgbaImage};
use openscrap::app::App;
use openscrap::app::clipart_search::Clipart;
use openscrap::app::preferences;
use openscrap::features::Extras;
use openscrap::online_search::Http;
use openscrap::online_search::clipart::Services;

/// What the search finds, in this order.
const FOUND: [&str; 7] = ["Plain", "Slow", "Broken", "Shy", "White", "Black", "Busy"];

#[derive(Default)]
struct Served {
    asked: Vec<String>,
    /// Whether the slow picture may come now.
    released: bool,
}

/// A server on this computer that knows these pictures.
struct Internet(String, Arc<Mutex<Served>>);

impl Internet {
    fn new() -> Internet {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let internet = Internet(address.clone(), Arc::default());
        let served = internet.1.clone();
        // It goes on until the test's process ends.
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (served, address) = (served.clone(), address.clone());
                std::thread::spawn(move || answer(stream, &served, &address));
            }
        });
        internet
    }

    fn asked(&self, name: &str) -> usize {
        self.1.lock().unwrap().asked.iter().filter(|one| one.contains(name)).count()
    }
}

fn answer(mut stream: TcpStream, served: &Mutex<Served>, address: &str) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
    let Some(first) = lines.next() else { return };
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    let path = first.split(' ').nth(1).unwrap_or_default().to_string();
    let times = {
        let mut served = served.lock().unwrap();
        served.asked.push(path.clone());
        served.asked.iter().filter(|one| **one == path).count()
    };
    let clear = Rgba([0, 0, 0, 0]);
    let body = if path.starts_with("/commons") {
        list(address)
    } else if path.contains("Broken") || (path.contains("Shy") && times <= 2) {
        b"no picture".to_vec()
    } else if path.contains("White") {
        ring(Rgba([250, 250, 250, 255]), clear)
    } else if path.contains("Black") {
        ring(Rgba([12, 12, 12, 255]), clear)
    } else {
        let end = Instant::now() + Duration::from_secs(60);
        while path.contains("Slow") && !served.lock().unwrap().released && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(2));
        }
        ring(Rgba([220, 30, 40, 255]), clear)
    };
    let status = if path.contains("Busy") { "503 Service Unavailable" } else { "200 OK" };
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n", body.len());
    let _ = stream.write_all(format!("{head}Connection: close\r\n\r\n").as_bytes());
    let _ = stream.write_all(&body);
}

/// A square ring on a ground.
fn ring(ink: Rgba<u8>, ground: Rgba<u8>) -> Vec<u8> {
    let picture = RgbaImage::from_fn(250, 250, |x, y| {
        let from_edge = x.min(y).min(249 - x).min(249 - y);
        if (30..80).contains(&from_edge) { ink } else { ground }
    });
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn list(address: &str) -> Vec<u8> {
    let page = |(at, name): (usize, &&str)| {
        format!(
            r#"{{"title":"File:{name}.svg","index":{at},"imageinfo":[{{
            "url":"{address}/full/{name}.svg","thumburl":"{address}/small/250px-{name}.png",
            "mime":"image/svg+xml","extmetadata":{{"License":{{"value":"cc0"}}}}}}]}}"#
        )
    };
    let pages: Vec<String> = FOUND.iter().enumerate().map(page).collect();
    format!(r#"{{"query":{{"pages":[{}]}}}}"#, pages.join(",")).into_bytes()
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The window with what was found, on a graphics card.
struct Window<'a> {
    h: Harness<'a>,
    shots: PathBuf,
}

impl Window<'_> {
    /// The small picture of this one as drawn, without its edge and its badge.
    fn tile(&mut self, name: &str) -> RgbaImage {
        self.h.run();
        let at = self.h.get_by_role_and_label(Role::Button, &format!("{name}, CC0")).rect();
        let picture = self.h.render().unwrap();
        let (left, top) = (at.left() as u32 + 3, at.top() as u32 + 3);
        image::imageops::crop_imm(&picture, left, top, 90, 74).to_image()
    }

    /// How many of its pixels are not as its corner is.
    fn drawn(&mut self, name: &str) -> usize {
        let tile = self.tile(name);
        let corner = *tile.get_pixel(0, 0);
        let other = |p: &&Rgba<u8>| (0..3).any(|i| p.0[i].abs_diff(corner.0[i]) > 24);
        tile.pixels().filter(other).count()
    }

    fn until(&mut self, what: &str, so: impl Fn(&mut Self) -> bool) {
        let end = Instant::now() + Duration::from_secs(60);
        while !so(self) {
            assert!(Instant::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn shot(&mut self, name: &str) {
        self.h.run();
        self.h.render().unwrap().save(self.shots.join(format!("{name}.png"))).unwrap();
    }
}

/// Search in the app's window and do this with it. Pictures of it go to
/// `target/tmp/clipart-search-tiles`. Skipped without a graphics card.
fn searched(name: &str, dark: bool, then: impl FnOnce(&mut Window<'_>, &Internet)) {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let Ok(made) = made else {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no graphics card");
        return;
    };
    let folder =
        std::env::temp_dir().join(format!("openscrap-tiles-{name}-{}", std::process::id()));
    let folder = Folder(folder);
    fs::create_dir_all(&folder.0).unwrap();
    let internet = Internet::new();
    let at = |path: &str| format!("{}/{path}", internet.0);
    let services = Services { commons: at("commons"), openverse: at("openverse") };
    let mut http = Http::default();
    http.pause = Duration::from_millis(50);
    let settings = folder.0.join("settings");
    fs::write(&settings, "extras = dark-mode\ndark mode = yes\n").unwrap();
    let extras = Extras::from_file_and_env(dark.then_some(settings.as_path()), None);
    let mut app = App::blank(extras);
    if dark {
        app.settings = Some(settings);
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        app.settings = None;
    }
    app.save.folder = Some(folder.0.join("Projects"));
    app.recent = openscrap::app::recent::Recent::kept_in(folder.0.join("recent"));
    app.pictures.pictures = None;
    app.pictures.documents = Some(folder.0.clone());
    app.pictures.clipart = Clipart::new(http, services, folder.0.join("downloads"));
    app.editor.attach_gpu(&made).unwrap();
    let app = RefCell::new(app);
    let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("clipart-search-tiles");
    fs::create_dir_all(&shots).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num2);
    h.run();
    h.get_by_role_and_label(Role::Tab, "Clipart Search").click();
    h.run();
    h.get_by_role(Role::TextInput).type_text("computer");
    h.run();
    h.key_press(Key::Enter);
    let mut window = Window { h, shots };
    window.until("found", |w| {
        w.h.run();
        w.h.query_by_label_contains("7 found").is_some()
    });
    window.until("a picture", |w| w.drawn("Plain") > 1000);
    then(&mut window, &internet);
}

#[test]
fn a_picture_that_is_still_loading_looks_like_it() {
    searched("slow", false, |window, internet| {
        window.until("asked for", |_| internet.asked("Slow") == 1);
        window.shot("loading");
        let drawn = window.drawn("Slow");
        assert!(drawn > 50, "a blank tile while it loads: {drawn} pixels");
        assert!(drawn < 1000, "not the picture yet");
        internet.1.lock().unwrap().released = true;
        window.until("the picture", |w| w.drawn("Slow") > 1000);
    });
}

#[test]
fn a_picture_that_failed_is_tried_again_and_else_shows_that_it_is_missing() {
    searched("failed", false, |window, internet| {
        window.until("the second time it failed is made good", |w| w.drawn("Shy") > 1000);
        assert_eq!(internet.asked("Shy"), 3);
        window.until("given up", |w| {
            w.h.run();
            w.h.query_by_label_contains("Broken, CC0, no preview").is_some()
        });
        assert_eq!(internet.asked("Broken"), 4, "not for ever");
        window.until("the busy one is given up", |w| {
            w.h.run();
            w.h.query_by_label_contains("Busy, CC0, no preview").is_some()
        });
        window.shot("missing");
        assert_eq!(internet.asked("Busy"), 5, "a busy server is not asked even more");
    });
}

#[test]
fn a_white_drawing_can_be_seen() {
    searched("white", false, |window, _| {
        window.until("the black one", |w| w.drawn("Black") > 1000);
        window.until("the white one", |w| w.drawn("White") > 1000);
        window.shot("white");
        let corner = |tile: RgbaImage| *tile.get_pixel(1, 1);
        let (black, white) = (corner(window.tile("Black")), corner(window.tile("White")));
        assert_eq!(black.0, [255; 4], "one that is seen anyway stays on white");
        assert!(white.0[0] < 230, "{white:?}");
    });
}

#[test]
fn a_black_drawing_can_be_seen_in_dark_mode() {
    searched("dark", true, |window, _| {
        window.until("the white one", |w| w.drawn("White") > 1000);
        window.until("the black one", |w| w.drawn("Black") > 1000);
        window.shot("dark");
        assert!(window.tile("White").get_pixel(1, 1).0[0] < 60, "it stays on the dark ground");
    });
}
