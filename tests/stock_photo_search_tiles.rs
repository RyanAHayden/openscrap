//! No tile of Stock Photo Search is blank: not one whose small photo is still loading, not one
//! whose photo failed, and not one with a white drawing. The photos come from a server of the
//! test's own; nothing here uses the internet.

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
use openscrap::app::stock_photo_search::StockPhotos;
use openscrap::features::Extras;
use openscrap::online_search::Http;
use openscrap::online_search::photos::Services;

/// What the search finds, in this order.
const FOUND: [&str; 6] = ["Plain", "Slow", "Broken", "Shy", "White", "Busy"];

#[derive(Default)]
struct Served {
    asked: Vec<String>,
    /// Whether the slow photo may come now.
    released: bool,
}

/// A server on this computer that knows these photos.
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
    let body = if path.starts_with("/commons") {
        list(address)
    } else if path.contains("Broken") || (path.contains("Shy") && times <= 2) {
        b"no photo".to_vec()
    } else if path.contains("White") {
        white_drawing()
    } else {
        let end = Instant::now() + Duration::from_secs(60);
        while path.contains("Slow") && !served.lock().unwrap().released && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(2));
        }
        photo()
    };
    let status = if path.contains("Busy") { "503 Service Unavailable" } else { "200 OK" };
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n", body.len());
    let _ = stream.write_all(format!("{head}Connection: close\r\n\r\n").as_bytes());
    let _ = stream.write_all(&body);
}

fn png(picture: &RgbaImage) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

/// The sea under the sky.
fn photo() -> Vec<u8> {
    let (sky, sea) = (Rgba([150, 200, 240, 255]), Rgba([20, 70, 130, 255]));
    png(&RgbaImage::from_fn(250, 250, |_, y| if y < 110 { sky } else { sea }))
}

/// A white square ring on nothing: some of what is found as a photo is one.
fn white_drawing() -> Vec<u8> {
    png(&RgbaImage::from_fn(250, 250, |x, y| {
        let from_edge = x.min(y).min(249 - x).min(249 - y);
        Rgba(if (30..80).contains(&from_edge) { [250, 250, 250, 255] } else { [0; 4] })
    }))
}

fn list(address: &str) -> Vec<u8> {
    let page = |(at, name): (usize, &&str)| {
        format!(
            r#"{{"title":"File:{name}.jpg","index":{at},"imageinfo":[{{"width":3000,"height":3000,
            "url":"{address}/full/{name}.jpg","thumburl":"{address}/small/250px-{name}.jpg",
            "mime":"image/jpeg","extmetadata":{{"License":{{"value":"cc0"}}}}}}]}}"#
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
    /// The small photo of this one as drawn, without its edge and its badge.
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

    fn until_no_preview(&mut self, name: &str) {
        self.until(&format!("{name} is given up"), |w| {
            w.h.run();
            w.h.query_by_label_contains(&format!("{name}, CC0, no preview")).is_some()
        });
    }

    fn shot(&mut self, name: &str) {
        self.h.run();
        self.h.render().unwrap().save(self.shots.join(format!("{name}.png"))).unwrap();
    }
}

/// Search in the app's window and do this with it. Pictures of it go to
/// `target/tmp/stock-photo-search-tiles`. Skipped without a graphics card.
fn searched(name: &str, then: impl FnOnce(&mut Window<'_>, &Internet)) {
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
        std::env::temp_dir().join(format!("openscrap-photo-tiles-{name}-{}", std::process::id()));
    let folder = Folder(folder);
    fs::create_dir_all(&folder.0).unwrap();
    let internet = Internet::new();
    let at = |path: &str| format!("{}/{path}", internet.0);
    let services =
        Services { commons: at("commons"), openverse: at("openverse"), ..Services::default() };
    let mut http = Http::default();
    http.pause = Duration::from_millis(50);
    let mut app = App::blank(Extras::from_file_and_env(None, None));
    app.save.folder = Some(folder.0.join("Projects"));
    app.recent = openscrap::app::recent::Recent::kept_in(folder.0.join("recent"));
    app.pictures.pictures = None;
    app.pictures.documents = Some(folder.0.clone());
    app.pictures.photos = StockPhotos::new(http, services, folder.0.join("downloads"));
    app.editor.attach_gpu(&made).unwrap();
    let app = RefCell::new(app);
    let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stock-photo-search-tiles");
    fs::create_dir_all(&shots).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
    h.run();
    h.get_by_role_and_label(Role::Tab, "Stock Photos").click();
    h.run();
    h.get_by_role(Role::TextInput).type_text("beach");
    h.run();
    h.key_press(Key::Enter);
    let mut window = Window { h, shots };
    window.until("found", |w| {
        w.h.run();
        w.h.query_by_label_contains("6 found").is_some()
    });
    window.until("a photo", |w| w.drawn("Plain") > 1000);
    then(&mut window, &internet);
}

#[test]
fn a_photo_that_is_still_loading_looks_like_it() {
    searched("slow", |window, internet| {
        window.until("asked for", |_| internet.asked("Slow") == 1);
        window.shot("loading");
        let drawn = window.drawn("Slow");
        assert!(drawn > 50, "a blank tile while it loads: {drawn} pixels");
        assert!(drawn < 1000, "not the photo yet");
        internet.1.lock().unwrap().released = true;
        window.until("the photo", |w| w.drawn("Slow") > 1000);
    });
}

#[test]
fn a_photo_that_failed_is_tried_again_and_else_shows_that_it_is_missing() {
    searched("failed", |window, internet| {
        window.until("the second time it failed is made good", |w| w.drawn("Shy") > 1000);
        assert_eq!(internet.asked("Shy"), 3);
        window.until_no_preview("Broken");
        assert_eq!(internet.asked("Broken"), 4, "not for ever");
        window.until_no_preview("Busy");
        window.shot("missing");
        assert_eq!(internet.asked("Busy"), 5, "a busy server is not asked even more");
    });
}

#[test]
fn a_white_drawing_can_be_seen() {
    searched("white", |window, _| {
        window.until("the white one", |w| w.drawn("White") > 1000);
    });
}
