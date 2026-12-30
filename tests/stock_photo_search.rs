//! The Stock Photos tab of Select Photo, for a new photo and for an empty photo frame, against a
//! server of the test's own: nothing here uses the internet. What the services answer is in
//! research/online-search.md.

use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{Key as Press, Modifiers, PointerButton, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::settings;
use openscrap::app::stock_photo_search::StockPhotos;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size};
use openscrap::online_search::photos::{
    Key, Keys, More, Orientation, Part, Question, Service, Services, download, search, search_while,
};
use openscrap::online_search::{Http, License, SearchError};

const BLUE: [u8; 3] = [30, 90, 200];
/// A title with letters that the app's own font does not have.
const JAPANESE: &str = "ひまわり畑の-01";

/// The internet of one test: a server on this computer that knows some photos.
struct Internet {
    address: String,
    state: Arc<Mutex<Served>>,
    over: Arc<AtomicBool>,
}

#[derive(Default)]
struct Served {
    /// What was asked for, in turn, and the key sent with it.
    asked: Vec<(String, String)>,
    /// What the services in this list say now, in place of an answer.
    refuses: Vec<(&'static str, u16)>,
    /// How many times Commons still says inside its answer that it is busy.
    busy: u32,
    /// How many seconds Openverse says it is to be left alone, when it refuses to answer.
    openverse_after: Option<u32>,
    /// How many searches Openverse says are left today, when it answers.
    left: Option<u32>,
    /// Whether that answer is an old one that something on the way kept.
    old: bool,
    /// Whether Openverse holds its answer back until this changes.
    openverse_stuck: bool,
    /// Whether Openverse finds nothing.
    openverse_empty: bool,
    /// How many questions Commons answers. It holds the others back until this changes.
    commons_answers: Option<usize>,
    /// Commons is busy for questions with this in them. It answers the first, and holds the others
    /// back until this changes.
    stuck: Option<&'static str>,
    /// Whether nothing works.
    down: bool,
    /// Whether Commons has more photos than anyone looks through.
    endless: bool,
    /// How long a photo for the page takes to come.
    slow: Duration,
}

impl Internet {
    fn new() -> Internet {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (state, over) = (Arc::<Mutex<Served>>::default(), Arc::<AtomicBool>::default());
        let internet = Internet { address: address.clone(), state: state.clone(), over };
        let over = internet.over.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if over.load(Ordering::Relaxed) {
                    return;
                }
                let (state, address) = (state.clone(), address.clone());
                std::thread::spawn(move || answer(stream, &state, &address));
            }
        });
        internet
    }

    fn set(&self, change: impl FnOnce(&mut Served)) {
        change(&mut self.state.lock().unwrap());
    }

    /// What was asked for that has this in it, and the key sent with it.
    fn asked(&self, part: &str) -> Vec<(String, String)> {
        let state = self.state.lock().unwrap();
        state.asked.iter().filter(|(path, _)| path.contains(part)).cloned().collect()
    }

    fn services(&self) -> Services {
        let at = |path: &str| format!("{}/{path}", self.address);
        Services {
            commons: at("commons"),
            openverse: at("openverse"),
            pexels: at("pexels"),
            unsplash: at("unsplash"),
            keys: Keys::default(),
        }
    }
}

impl Drop for Internet {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
        // Wakes it up, to see that.
        let _ = TcpStream::connect(self.address.trim_start_matches("http://"));
    }
}

/// Answer one request, and close.
fn answer(mut stream: TcpStream, shared: &Mutex<Served>, address: &str) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
    let Some(first) = lines.next() else { return };
    // The rest is read too: closing before that would cut the answer off.
    let mut key = String::new();
    for line in lines.take_while(|line| !line.is_empty()) {
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("authorization")
        {
            key = value.trim().to_string();
        }
    }
    let path = first.split(' ').nth(1).unwrap_or_default().to_string();
    let mut about = String::new();
    let (refused, busy, after, down, slow, last, empty) = {
        let mut state = shared.lock().unwrap();
        state.asked.push((path.clone(), key));
        let stuck = state.stuck.filter(|it| path.starts_with("/commons") && path.contains(it));
        if let Some(stuck) = stuck {
            let first = state.asked.iter().filter(|one| one.0.contains(stuck)).count() == 1;
            while !first && state.stuck == Some(stuck) {
                drop(state);
                std::thread::sleep(Duration::from_millis(1));
                state = shared.lock().unwrap();
            }
        }
        if path.starts_with("/commons") {
            let number = state.asked.iter().filter(|one| one.0.starts_with("/commons")).count();
            while state.commons_answers.is_some_and(|answers| number > answers) {
                drop(state);
                std::thread::sleep(Duration::from_millis(1));
                state = shared.lock().unwrap();
            }
        }
        if path.starts_with("/openverse") {
            while state.openverse_stuck {
                drop(state);
                std::thread::sleep(Duration::from_millis(1));
                state = shared.lock().unwrap();
            }
            if let Some(left) = state.left {
                about = format!("x-ratelimit-available-anon_search: {left}\r\n");
            }
            if state.old {
                about += "Age: 2019\r\n";
            }
        }
        let refuses = state.refuses.iter();
        let refused = refuses.clone().find(|(service, _)| path[1..].starts_with(service));
        let refused = refused.map(|(_, status)| *status);
        let counted = refused.is_none() && path.starts_with("/commons") && state.busy > 0;
        state.busy -= u32::from(counted);
        let busy = counted || stuck.is_some();
        let after = if path.starts_with("/large/original") {
            Some(600)
        } else {
            state.openverse_after.filter(|_| path.starts_with("/openverse"))
        };
        (
            refused,
            busy,
            after.filter(|_| refused.is_some()),
            state.down,
            state.slow,
            if state.endless { 9999 } else { 130 },
            state.openverse_empty,
        )
    };
    if down {
        return;
    }
    let body = match path[1..].split(['?', '/']).next().unwrap_or_default() {
        _ if refused.is_some() => Vec::new(),
        "commons" if busy => {
            br#"{"error":{"code":"cirrussearch-too-busy-error","info":"Busy."}}"#.to_vec()
        }
        "commons" => commons(&path, address, last).into_bytes(),
        "openverse" if empty => br#"{"page_count":0,"results":[]}"#.to_vec(),
        "openverse" => openverse(&path, address).into_bytes(),
        "pexels" => pexels(&path, address).into_bytes(),
        "unsplash" => unsplash(address).into_bytes(),
        "small" => {
            // A copy for the page, not the one that is shown in the list.
            if path.contains("px-") && !path.contains("/250px-") {
                std::thread::sleep(slow);
            }
            jpeg(250, 125)
        }
        "large" => {
            std::thread::sleep(slow);
            jpeg(1920, 960)
        }
        _ => b"no photo".to_vec(),
    };
    let after = after.map(|seconds| format!("Retry-After: {seconds}\r\n")).unwrap_or_default();
    let head = format!(
        "HTTP/1.1 {} OK\r\n{about}{after}Content-Length: {}\r\nConnection: close\r\n\r\n",
        refused.unwrap_or(200),
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
}

fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let picture = image::RgbImage::from_pixel(width, height, image::Rgb(BLUE));
    picture.write_to(&mut bytes, image::ImageFormat::Jpeg).unwrap();
    bytes.into_inner()
}

/// The number an address has for this.
fn number(path: &str, name: &str) -> u64 {
    let pairs = path.split(['?', '&']).filter_map(|pair| pair.split_once('='));
    pairs.into_iter().find(|(one, _)| *one == name).map_or(0, |(_, value)| value.parse().unwrap())
}

/// Beaches, `last` of them. Every third may not be used freely; of the rest every tenth is tall, every tenth
/// after it square. The same of cliffs, but none is square. Nothing for other words.
fn commons(path: &str, address: &str, last: u64) -> String {
    if path.contains("gsrsearch=sunflower") {
        return format!(
            r#"{{"query":{{"pages":[{{"title":"File:{JAPANESE}.jpg","index":1,"imageinfo":[{{
            "width":3000,"height":2000,"url":"{address}/large/s.jpg",
            "thumburl":"{address}/small/250px-s.jpg","mime":"image/jpeg","extmetadata":{{
            "License":{{"value":"cc0"}},"Artist":{{"value":"花子"}}}}}}]}}]}}}}"#
        );
    }
    let cliffs = path.contains("gsrsearch=cliff");
    if !cliffs && !path.contains("gsrsearch=beach") {
        return r#"{"batchcomplete":true}"#.to_string();
    }
    let (from, count) = (number(path, "gsroffset"), number(path, "gsrlimit"));
    let to = (from + count).min(last);
    // The answer's pages are in no order.
    let pages: Vec<String> = (from + 1..=to)
        .rev()
        .map(|n| {
            let (code, short) = match n % 3 {
                0 => ("cc-by-4.0", "CC BY 4.0"),
                1 => ("cc0", "CC0"),
                _ => ("pd", "Public domain"),
            };
            let (width, height) = match n % 10 {
                4 => (2000, 3000),
                5 if !cliffs => (2100, 2000),
                _ => (3000, 2000),
            };
            // Some are smaller than the largest copy that Commons makes.
            let (width, height) = match n {
                1 => (1500, 1000),
                7 => (960, 640),
                8 => (200, 100),
                _ => (width, height),
            };
            // Commons makes no copy of a photo that is smaller than the copy.
            let small = if width > 250 {
                format!("small/{n}/250px-{n}.jpg")
            } else {
                format!("large/original-{n}.jpg")
            };
            format!(
                r#"{{"title":"File:Beach {n:03}.jpg","index":{n},"imageinfo":[{{
                "width":{width},"height":{height},
                "url":"{address}/large/original-{n}.jpg?utm=1",
                "thumburl":"{address}/{small}?utm=1",
                "mime":"image/jpeg","extmetadata":{{"License":{{"value":"{code}"}},
                "LicenseShortName":{{"value":"{short}"}},
                "Artist":{{"value":"<a href='x'>Ann</a>"}}}}}}]}}"#
            )
        })
        .collect();
    let more =
        if to < last { format!(r#""continue":{{"gsroffset":{to}}},"#) } else { String::new() };
    format!(r#"{{{more}"query":{{"pages":[{}]}}}}"#, pages.join(","))
}

fn openverse(path: &str, address: &str) -> String {
    let page = number(path, "page");
    format!(
        r#"{{"page_count":2,"results":[
        {{"title":"Dune {page}","creator":"Bo","license":"pdm",
        "url":"{address}/large/dune.jpg","thumbnail":"{address}/small/dune"}},
        {{"title":null,"creator":null,"license":"cc0","url":"{address}/large/sea.jpg"}},
        {{"title":"Not free","license":"by","url":"{address}/large/no.jpg"}}]}}"#
    )
}

fn pexels(path: &str, address: &str) -> String {
    let page = number(path, "page");
    let next = if page == 1 { r#","next_page":"https://example.org/2""# } else { "" };
    format!(
        r#"{{"photos":[{{"alt":"Waves {page}","photographer":"Cy","width":3,"height":2,
        "src":{{"medium":"{address}/small/w","large2x":"{address}/large/w",
        "original":"{address}/no"}}}}]{next}}}"#
    )
}

fn unsplash(address: &str) -> String {
    format!(
        r#"{{"total_pages":1,"results":[{{"description":null,"alt_description":"a pier",
        "user":{{"name":"Di"}},"links":{{"download_location":"{address}/used/7?id=1"}},
        "urls":{{"raw":"{address}/large/pier?id=1","small":"{address}/small/pier"}}}}]}}"#
    )
}

fn http() -> Http {
    let mut http = Http::default();
    http.pause = Duration::from_millis(5);
    http
}

/// Services on a port where nothing listens.
fn nowhere() -> Services {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let at = format!("http://127.0.0.1:{port}/");
    Services { commons: at.clone(), openverse: at, ..Services::default() }
}

fn asks(words: &str, orientation: Orientation) -> Question {
    Question { words: words.to_string(), orientation }
}

fn beach() -> Question {
    asks("beach", Orientation::All)
}

fn titles(part: &Part) -> Vec<&str> {
    part.photos.iter().map(|one| one.found.title.as_str()).collect()
}

fn key(text: &str) -> Option<Key> {
    Some(Key(text.to_string()))
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-photos-test-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    /// The app on a page with one empty photo frame, or on an empty one, with this for its
    /// internet.
    fn app(&self, services: Services, frame: bool) -> RefCell<App> {
        let mut page = Page::new(Size::new(8.0, 8.0));
        if frame {
            let empty = ItemKind::Photo { source: String::new() };
            page.add(empty, Placement::new(1.0, 1.0, 3.0, 3.0));
        }
        let mut app = App::new(Editor::new(page, Extras::none()));
        app.save.folder = Some(self.0.join("Projects"));
        app.recent = openscrap::app::recent::Recent::kept_in(self.0.join("recent"));
        app.pictures.pictures = None;
        app.pictures.documents = Some(self.0.clone());
        app.pictures.photos = StockPhotos::new(http(), services, self.0.join("downloads"));
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn window(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// Draw until this is so: the answers come from other threads.
fn until(h: &mut Harness<'_>, what: &str, so: impl Fn(&Harness<'_>) -> bool) {
    let end = Instant::now() + Duration::from_secs(60);
    loop {
        h.run();
        if so(h) {
            return;
        }
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn says(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

fn stock_tab(h: &mut Harness<'_>) {
    h.get_by_role_and_label(Role::Tab, "Stock Photos").click();
    h.run();
}

/// Open Object > Photo on its Stock Photos tab.
fn open(h: &mut Harness<'_>) {
    h.key_press_modifiers(Modifiers::COMMAND, Press::Num1);
    h.run();
    stock_tab(h);
}

/// Type these words, which have the keyboard, and press Enter.
fn find(h: &mut Harness<'_>, words: &str) {
    h.get_by_role(Role::TextInput).type_text(words);
    h.run();
    h.key_press(Press::Enter);
    h.run();
}

fn double_click(h: &mut Harness<'_>, at: egui::Pos2) {
    h.hover_at(at);
    h.run();
    for pressed in [true, false, true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        h.step();
    }
    h.run();
}

fn source(app: &RefCell<App>, at: usize) -> String {
    match &app.borrow().editor.page.items()[at].kind {
        ItemKind::Photo { source } => source.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_search_finds_only_photos_that_are_free_to_use_part_by_part() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    let first = search(&http, &services, &beach(), None).unwrap();
    assert_eq!(first.photos.len(), 14, "every third is not free, and left out");
    assert_eq!(titles(&first)[..3], ["Beach 001", "Beach 002", "Beach 004"], "the best first");
    let [one, two] = [0, 1].map(|at| &first.photos[at].found);
    assert_eq!((one.license, two.license), (License::Cc0, License::PublicDomain));
    assert_eq!((one.creator.as_deref(), one.source), (Some("Ann"), "Wikimedia Commons"));
    assert!(one.file.contains("/small/1/1280px-1.jpg"), "{}", one.file);
    assert!(two.file.contains("/small/2/1920px-2.jpg"), "{}", two.file);
    assert_eq!(first.more, Some(More { service: Service::Commons, from: 20 }));

    let next = search(&http, &services, &beach(), first.more).unwrap();
    assert_eq!(titles(&next)[0], "Beach 022");
    let last = More { service: Service::Commons, from: 120 };
    let last = search(&http, &services, &beach(), Some(last)).unwrap();
    assert_eq!((last.photos.len(), last.more), (7, None));

    let none = search(&http, &services, &asks("xyzzy", Orientation::All), None).unwrap();
    assert!(none.photos.is_empty() && none.more.is_none());
}

#[test]
fn a_photo_is_added_while_commons_refuses_to_send_originals() {
    let internet = Internet::new();
    let folder = Folder::new();
    let (http, services) = (http(), internet.services());
    internet.set(|served| served.refuses = vec![("large/original", 429)]);
    let part = search(&http, &services, &beach(), None).unwrap();
    let named = |title: &str| {
        part.photos.iter().find(|one| one.found.title == title).expect("it was found")
    };
    // 1500, 960 and 3000 pixels wide.
    for title in ["Beach 001", "Beach 007", "Beach 002"] {
        let file = download(&http, &services, named(title), &folder.0);
        assert!(file.as_ref().is_ok_and(|file| file.is_file()), "{title}: {file:?}");
    }
    assert!(internet.asked("/large/original").is_empty());
    assert_eq!(internet.asked("/960px-7.jpg").len(), 1, "as wide as the photo is");

    // Only the original is there of a photo smaller than any copy.
    let tiny = named("Beach 008");
    assert!(tiny.found.file.contains("/large/original-8.jpg"), "{}", tiny.found.file);
    assert_eq!(download(&http, &services, tiny, &folder.0), Err(SearchError::Busy));
}

#[test]
fn only_photos_of_the_orientation_wanted_are_found() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    let found = |orientation| search(&http, &services, &asks("beach", orientation), None).unwrap();
    // 4, 14, 34 and so on; Commons is asked again until there are some to show.
    let tall = found(Orientation::Portrait);
    assert_eq!(titles(&tall)[..3], ["Beach 004", "Beach 014", "Beach 034"]);
    assert_eq!((tall.photos.len(), tall.more), (9, None));
    assert_eq!(internet.asked("/commons").len(), 3);
    let square = found(Orientation::Square);
    assert_eq!(titles(&square)[..3], ["Beach 005", "Beach 025", "Beach 035"]);
    let wide = found(Orientation::Landscape);
    assert_eq!(titles(&wide)[..3], ["Beach 001", "Beach 002", "Beach 007"]);
    assert_eq!(wide.more, Some(More { service: Service::Commons, from: 50 }));

    // The others look for it themselves.
    internet.set(|served| served.refuses = vec![("commons", 503)]);
    for (orientation, word) in [
        (Orientation::Landscape, Some("wide")),
        (Orientation::Portrait, Some("tall")),
        (Orientation::Square, Some("square")),
        (Orientation::All, None),
    ] {
        found(orientation);
        let (path, _) = internet.asked("/openverse").pop().unwrap();
        assert_eq!(path.split("aspect_ratio=").nth(1), word, "{path}");
    }
}

#[test]
fn a_shape_commons_has_none_of_is_looked_for_in_openverse() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    let cliff = asks("cliff", Orientation::Square);
    // All 130 are looked through: that is the end, and Openverse is left alone.
    let part = search(&http, &services, &cliff, None).unwrap();
    assert_eq!((part.photos.len(), part.more), (0, None));
    assert!(internet.asked("/openverse").is_empty());

    // With more after those looked through, Openverse is asked.
    internet.set(|served| served.endless = true);
    let part = search(&http, &services, &cliff, None).unwrap();
    assert_eq!(titles(&part), ["Dune 1", "Photo"]);
    assert_eq!(part.more, Some(More { service: Service::Openverse, from: 2 }));
    assert!(internet.asked("/openverse")[0].0.contains("aspect_ratio=square"));

    // When that cannot help, Load More goes on where Commons was.
    internet.set(|served| served.refuses = vec![("openverse", 429)]);
    let part = search(&http, &services, &cliff, None).unwrap();
    let more = Some(More { service: Service::Commons, from: 200 });
    assert_eq!((part.photos.len(), part.more), (0, more));
}

#[test]
fn a_busy_service_makes_way_for_the_next_one() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    internet.set(|served| served.refuses = vec![("commons", 429)]);
    let first = search(&http, &services, &beach(), None).unwrap();
    assert_eq!(titles(&first), ["Dune 1", "Photo"], "only what is free to use");
    assert!(first.photos[1].found.small.ends_with("/large/sea.jpg"), "it has no small one");
    let rest = search(&http, &services, &beach(), first.more).unwrap();
    assert_eq!((titles(&rest)[0], rest.more), ("Dune 2", None));
    internet.set(|served| served.refuses.push(("openverse", 429)));
    assert_eq!(search(&http, &services, &beach(), None), Err(SearchError::Busy));
}

#[test]
fn when_all_are_busy_commons_is_waited_for_and_a_used_up_openverse_is_left_alone() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    let found = |question: &Question, from| search(&http, &services, question, from);
    internet.set(|served| {
        served.busy = 8;
        served.refuses = vec![("openverse", 429)];
        served.openverse_after = Some(49509);
    });
    let part = found(&beach(), None).unwrap();
    let more = Some(More { service: Service::Commons, from: 20 });
    assert_eq!((titles(&part)[0], part.more), ("Beach 001", more));
    assert_eq!(internet.asked("/commons").len(), 9);

    internet.set(|served| served.busy = 8);
    assert_eq!(found(&beach(), None).unwrap(), part);
    assert_eq!(internet.asked("/openverse").len(), 1, "once over two searches");

    // Load More waits too. Nothing waits for ever.
    internet.set(|served| served.busy = 8);
    assert_eq!(titles(&found(&beach(), part.more).unwrap())[0], "Beach 022");
    internet.set(|served| served.busy = 1000);
    assert_eq!(found(&beach(), None), Err(SearchError::Busy));
}

#[test]
fn a_shape_is_looked_for_in_openverse_also_after_a_long_wait_for_commons() {
    let internet = Internet::new();
    internet.set(|served| {
        (served.busy, served.endless) = (8, true);
        served.refuses = vec![("openverse", 503)];
    });
    // Openverse is free again by the time that Commons is.
    let answers = |_| {
        if internet.asked("/commons").len() == 8 {
            internet.set(|served| served.refuses.clear());
        }
        true
    };
    let cliff = asks("cliff", Orientation::Square);
    let part = search_while(&http(), &internet.services(), &cliff, None, &answers).unwrap();
    assert_eq!(titles(&part), ["Dune 1", "Photo"]);
}

#[test]
fn openverse_is_waited_for_when_commons_does_not_work() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    internet.set(|served| served.refuses = vec![("commons", 500), ("openverse", 503)]);
    let answers = |_| {
        if internet.asked("/openverse").len() == 8 {
            internet.set(|served| served.refuses = vec![("commons", 500)]);
        }
        true
    };
    let part = search_while(&http, &services, &beach(), None, &answers).unwrap();
    assert_eq!(titles(&part), ["Dune 1", "Photo"]);
    assert_eq!((internet.asked("/commons").len(), internet.asked("/openverse").len()), (1, 9));
}

#[test]
fn photos_of_a_shape_that_are_there_are_not_held_back_for_long() {
    let internet = Internet::new();
    let tall = asks("beach", Orientation::Portrait);
    // Commons is busy once it gave its first part.
    let busy = |_| {
        if internet.asked("/commons").len() == 1 {
            internet.set(|served| served.busy = 1000);
        }
        true
    };
    let from = Some(More { service: Service::Commons, from: 0 });
    let part = search_while(&http(), &internet.services(), &tall, from, &busy).unwrap();
    assert_eq!(titles(&part), ["Beach 004", "Beach 014", "Beach 034", "Beach 044"]);
    assert_eq!(part.more, Some(More { service: Service::Commons, from: 50 }));
    assert_eq!(internet.asked("/commons").len(), 6);
}

#[test]
fn a_search_that_is_not_wanted_any_more_asks_nothing_else() {
    let internet = Internet::new();
    internet.set(|served| served.busy = 1000);
    let search = |question: &Question, asks: usize| {
        let before = internet.asked("/commons").len();
        let wanted = |_| internet.asked("/commons").len() < before + asks;
        let answer = search_while(&http(), &internet.services(), question, None, &wanted);
        assert_eq!(internet.asked("/commons").len(), before + asks);
        answer
    };
    assert_eq!(search(&beach(), 1), Err(SearchError::Busy));
    // Also when it was time for the next service, or for the next part of a shape.
    assert_eq!(search(&beach(), 2), Err(SearchError::Busy));
    internet.set(|served| served.busy = 0);
    let _ = search(&asks("cliff", Orientation::Square), 1);
    assert!(internet.asked("/openverse").is_empty());
}

/// How often Commons was asked before Openverse was, if it was.
fn before_openverse(internet: &Internet) -> Option<usize> {
    let asked = internet.asked("");
    let openverse = asked.iter().position(|one| one.0.starts_with("/openverse"))?;
    Some(asked[..openverse].iter().filter(|one| one.0.starts_with("/commons")).count())
}

fn from(service: Service, from: u64) -> Option<More> {
    Some(More { service, from })
}

/// With the app's own pauses: this is what the person waits for.
#[test]
fn openverse_is_asked_as_soon_as_commons_is_busy_twice() {
    let internet = Internet::new();
    internet.set(|served| served.busy = 5);
    let part = search(&Http::default(), &internet.services(), &beach(), None).unwrap();
    assert_eq!(before_openverse(&internet), Some(2), "after one pause");
    assert_eq!((titles(&part)[0], part.more), ("Dune 1", from(Service::Openverse, 2)));
    assert_eq!(internet.asked("/openverse").len(), 1);
}

#[test]
fn openverse_is_asked_as_soon_when_the_next_part_of_a_shape_is_busy() {
    let internet = Internet::new();
    internet.set(|served| served.endless = true);
    // Commons is busy once it gave its first part, which has none of the shape.
    let busy = |_| {
        if internet.asked("/commons").len() == 1 {
            internet.set(|served| served.busy = 1000);
        }
        true
    };
    let cliff = asks("cliff", Orientation::Square);
    let part = search_while(&http(), &internet.services(), &cliff, None, &busy).unwrap();
    assert_eq!(titles(&part), ["Dune 1", "Photo"]);
    assert!(before_openverse(&internet).is_some_and(|asked| asked < 5), "not after 4 pauses");
    assert_eq!(internet.asked("/openverse").len(), 1);
}

#[test]
fn commons_is_asked_on_while_openverse_thinks_and_the_first_answer_is_shown() {
    let internet = Internet::new();
    internet.set(|served| (served.busy, served.openverse_stuck) = (5, true));
    let services = internet.services();
    let searching = std::thread::spawn(move || search(&http(), &services, &beach(), None));
    let end = Instant::now() + Duration::from_secs(20);
    while !searching.is_finished() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(1));
    }
    let first = searching.is_finished();
    internet.set(|served| served.openverse_stuck = false);
    assert!(first, "Openverse is waited for");
    assert_eq!(searching.join().unwrap().unwrap().more, from(Service::Commons, 20));
    assert_eq!(internet.asked("/commons").len(), 6);
}

#[test]
fn an_answer_of_openverse_is_shown_while_commons_does_not_answer() {
    let internet = Internet::new();
    // Openverse answers only once Commons holds its third question back.
    internet.set(|served| {
        served.busy = 1000;
        served.openverse_stuck = true;
        served.commons_answers = Some(2);
    });
    let services = internet.services();
    let searching = std::thread::spawn(move || search(&http(), &services, &beach(), None));
    let end = Instant::now() + Duration::from_secs(20);
    while internet.asked("/commons").len() < 3 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(1));
    }
    internet.set(|served| served.openverse_stuck = false);
    // Gives up on Commons only after 60 s.
    while !searching.is_finished() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(1));
    }
    let shown = searching.is_finished();
    internet.set(|served| served.commons_answers = None);
    assert!(shown, "Commons is waited for");
    assert_eq!(searching.join().unwrap().unwrap().more, from(Service::Openverse, 2));
}

#[test]
fn the_last_searches_of_openverse_are_kept_for_a_commons_that_stays_busy() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    let ask = |busy| {
        internet.set(|served| {
            served.asked.clear();
            served.busy = busy;
        });
        search(&http, &services, &beach(), None).unwrap().more
    };
    // An answer that was kept on the way says nothing of what is left now.
    internet.set(|served| (served.left, served.old) = (Some(0), true));
    assert_eq!(ask(1000), from(Service::Openverse, 2));
    internet.set(|served| (served.left, served.old) = (Some(3), false));
    assert_eq!(ask(1000), from(Service::Openverse, 2));
    assert!(before_openverse(&internet).is_some_and(|asked| asked < 5), "not known to be few");

    assert_eq!(ask(4), from(Service::Commons, 20));
    assert_eq!(before_openverse(&internet), None, "Commons was not busy for long");
    assert_eq!(ask(1000), from(Service::Openverse, 2));
    assert!(before_openverse(&internet).is_some_and(|asked| asked >= 5));
}

#[test]
fn when_openverse_finds_nothing_commons_still_gets_its_time() {
    let internet = Internet::new();
    internet.set(|served| (served.busy, served.openverse_empty) = (4, true));
    let part = search(&http(), &internet.services(), &beach(), None).unwrap();
    assert_eq!(part.more, from(Service::Commons, 20));
    internet.set(|served| served.busy = 1000);
    let part = search(&http(), &internet.services(), &beach(), None).unwrap();
    assert!(part.photos.is_empty() && part.more.is_none());
}

#[test]
fn an_openverse_that_failed_beside_a_busy_commons_is_not_asked_again() {
    let internet = Internet::new();
    internet.set(|served| (served.busy, served.refuses) = (1000, vec![("openverse", 500)]));
    // Then Commons does not work either.
    let breaks = |_| {
        if internet.asked("/commons").len() == 8 {
            internet.set(|served| served.refuses.push(("commons", 500)));
        }
        true
    };
    let answer = search_while(&http(), &internet.services(), &beach(), None, &breaks);
    assert!(matches!(answer, Err(SearchError::Broken(_))), "{answer:?}");
    assert_eq!(internet.asked("/openverse").len(), 1);
}

#[test]
fn busy_services_with_a_key_keep_their_place_before_commons_and_openverse() {
    let internet = Internet::new();
    let mut services = internet.services();
    services.keys = Keys { pexels: key("p-key"), unsplash: key("u-key") };
    internet.set(|served| {
        served.busy = 1000;
        served.refuses = vec![("pexels", 429), ("unsplash", 429)];
    });
    let part = search(&http(), &services, &beach(), None).unwrap();
    assert_eq!(part.more, from(Service::Openverse, 2));
    let asked = internet.asked("");
    let mut order: Vec<&str> =
        asked.iter().map(|one| one.0[1..].split('?').next().unwrap()).collect();
    assert_eq!(order.iter().filter(|one| **one == "pexels").count(), 5);
    order.dedup();
    assert_eq!(order[..4], ["pexels", "unsplash", "commons", "openverse"]);
    assert_eq!(before_openverse(&internet), Some(2), "Commons gets its second try");
}

#[test]
fn with_a_key_pexels_and_unsplash_are_asked_first() {
    let internet = Internet::new();
    let http = http();
    let mut services = internet.services();
    services.keys = Keys { pexels: key("p-key"), unsplash: key("u-key") };
    let tall = asks("beach", Orientation::Portrait);
    let part = search(&http, &services, &tall, None).unwrap();
    let one = &part.photos[0].found;
    assert_eq!((one.title.as_str(), one.license), ("Waves 1", License::Pexels));
    assert_eq!(one.creator.as_deref(), Some("Cy"));
    let asked = internet.asked("/pexels").remove(0);
    assert_eq!(asked.1, "p-key");
    assert!(asked.0.contains("orientation=portrait"), "{}", asked.0);
    let rest = search(&http, &services, &tall, part.more).unwrap();
    assert_eq!((titles(&rest), rest.more), (vec!["Waves 2"], None));

    // Busy: the next one is asked. It is told when its photo is used.
    internet.set(|served| served.refuses = vec![("pexels", 429)]);
    let part = search(&http, &services, &asks("beach", Orientation::Square), None).unwrap();
    assert_eq!((titles(&part), part.more), (vec!["a pier"], None));
    let asked = internet.asked("/unsplash").remove(0);
    assert_eq!(asked.1, "Client-ID u-key");
    assert!(asked.0.contains("orientation=squarish"), "{}", asked.0);
    assert!(internet.asked("/used").is_empty());
    let folder = Folder::new();
    let file = download(&http, &services, &part.photos[0], &folder.0).unwrap();
    assert_eq!(file.file_name().unwrap(), "a pier.jpg");
    assert_eq!(internet.asked("/used/7?id=1")[0].1, "Client-ID u-key");
    let (path, sent) = internet.asked("/large/pier").remove(0);
    assert!(path.contains("?id=1&fm=jpg"), "{path}");
    assert_eq!(sent, "", "the key goes to the service only");

    // A key that is refused is said.
    internet.set(|served| served.refuses = vec![("pexels", 401)]);
    let Err(SearchError::Broken(why)) = search(&http, &services, &tall, None) else { panic!() };
    assert!(why.starts_with("Pexels") && why.contains("key"), "{why}");
}

#[test]
fn the_keys_are_read_from_the_settings_file_and_stay_there() {
    let text = "# mine\npexels key = abc123\nunsplash key = Xy-9_z\n";
    let (set, problems) = settings::from_text(text);
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!(set.photo_keys, Keys { pexels: key("abc123"), unsplash: key("Xy-9_z") });
    assert_eq!(settings::with_preferences(text, &set), text);
    assert_eq!(settings::from_text("pexels key =\n").0.photo_keys, Keys::default());

    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services(), false);
    app.borrow_mut().use_preferences(set);
    let mut h = window(&app);
    open(&mut h);
    assert!(says(&h, "The words are sent to Pexels"));
    find(&mut h, "beach");
    until(&mut h, "found", |h| says(h, "1 found"));
    assert_eq!(internet.asked("/pexels")[0].1, "abc123");
}

#[test]
fn without_the_internet_the_search_says_so() {
    assert_eq!(search(&http(), &nowhere(), &beach(), None), Err(SearchError::Offline));
    let folder = Folder::new();
    let app = folder.app(nowhere(), false);
    let mut h = window(&app);
    open(&mut h);
    find(&mut h, "beach");
    until(&mut h, "it says so", |h| says(h, "Check the internet connection"));
    press(&mut h, "Try Again");
    until(&mut h, "it says so again", |h| says(h, "Check the internet connection"));
    h.get_by_role_and_label(Role::Tab, "Folders").click();
    h.run();
    assert!(h.query_by_role(Role::ComboBox).is_some(), "the folders still work");
    press(&mut h, "Cancel");
    assert!(app.borrow().editor.page.items().is_empty());
}

#[test]
fn a_clicked_photo_is_put_on_the_page_and_in_the_scrapbook() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services(), false);
    let mut h = window(&app);
    open(&mut h);
    find(&mut h, "xyzzy");
    until(&mut h, "nothing", |h| says(h, "Nothing was found for \"xyzzy\""));
    h.key_press_modifiers(Modifiers::COMMAND, Press::A);
    find(&mut h, "beach");
    until(&mut h, "the first part", |h| says(h, "14 found. Click one to add it to the page."));
    until(&mut h, "small photos", |_| !internet.asked("/250px-2.jpg").is_empty());
    press(&mut h, "Load More");
    until(&mut h, "more", |h| says(h, "27 found"));

    // Who made it, and why it is free, is told under the pointer.
    h.get_by_role_and_label(Role::Button, "Beach 002, PD").hover();
    until(&mut h, "who made it", |h| says(h, "Photo by Ann\nPublic domain"));

    // Another orientation is searched for at once.
    h.get_by_role_and_label(Role::RadioButton, "Portrait").click();
    h.run();
    until(&mut h, "the tall ones", |h| says(h, "9 found"));
    assert!(h.query_by_role_and_label(Role::Button, "Beach 002, PD").is_none());
    let more = h.get_by_role_and_label(Role::Button, "Load More");
    assert!(more.accesskit_node().is_disabled(), "there is no more");
    press(&mut h, "Beach 004, CC0");
    until(&mut h, "its properties", |h| h.query_by_role_and_label(Role::Tab, "Advanced").is_some());
    press(&mut h, "OK");
    // A large one may still be being read.
    until(&mut h, "it is placed", |h| h.query_by_role_and_label(Role::Tab, "Advanced").is_none());
    assert_eq!(app.borrow().editor.page.items().len(), 1);
    assert!(h.query_by_role(Role::Tab).is_none(), "the window is closed");
    assert_eq!(source(&app, 0), "AutoPlay\\Images\\Beach 004.jpg");

    // The first save gives the project its folder.
    h.key_press_modifiers(Modifiers::COMMAND, Press::S);
    h.run();
    press(&mut h, "OK");
    drop(h);
    let file = app.borrow().editor.file().unwrap().to_path_buf();

    // Without the internet and the downloads, the scrapbook still has it.
    drop(internet);
    fs::remove_dir_all(folder.0.join("downloads")).unwrap();
    let kept = file.parent().unwrap().join("Resources/AutoPlay/Images/Beach 004.jpg");
    assert_eq!(image::image_dimensions(kept).unwrap(), (250, 125));
    let mut again = Editor::open(&file, Extras::none()).unwrap();
    let page = again.page.clone();
    assert_eq!(page.items().len(), 1);
    assert_eq!(again.images.missing(&page), Vec::<String>::new());
}

#[test]
fn a_clicked_photo_fills_the_empty_photo_frame() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services(), true);
    let mut h = window(&app);
    let before = app.borrow().editor.page.items()[0].placement;
    let at = app.borrow().editor.to_screen((2.0, 2.0));
    double_click(&mut h, at);
    stock_tab(&mut h);
    find(&mut h, "beach");
    until(&mut h, "found", |h| says(h, "Click one to put it in the photo frame."));

    // A download that fails can be tried again.
    internet.set(|served| served.down = true);
    press(&mut h, "Beach 001, CC0");
    until(&mut h, "it says so", |h| says(h, "Check the internet connection"));
    assert_eq!(source(&app, 0), "");
    internet.set(|served| served.down = false);
    press(&mut h, "Try Again");
    until(&mut h, "which part is asked", |h| says(h, "select the area"));
    assert_eq!(source(&app, 0), "");
    press(&mut h, "OK");
    // A large one may still be being read.
    until(&mut h, "it is placed", |h| !says(h, "select the area"));

    assert!(h.query_by_role(Role::Tab).is_none(), "the window is closed");
    assert_eq!(source(&app, 0), "AutoPlay\\Images\\Beach 001.jpg");
    {
        let app = app.borrow();
        let [item] = app.editor.page.items() else { panic!("the frame, and nothing new") };
        assert_eq!(item.placement, before);
        let crop = item.look.crop;
        assert!((crop.x - 0.25).abs() < 1e-9 && (crop.width - 0.5).abs() < 1e-9, "{crop:?}");
    }
    h.key_press_modifiers(Modifiers::COMMAND, Press::Z);
    h.run();
    assert_eq!(source(&app, 0), "", "one step to undo");
}

#[test]
fn the_window_says_that_it_tries_again_until_a_new_search_or_until_it_is_closed() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services(), false);
    let mut h = window(&app);
    let waits = |h: &Harness<'_>| says(h, "is busy.\nTrying again");
    // The search is stopped while its second question is held back, so that none is on its way
    // unseen.
    let stuck = |words| internet.set(|served| served.stuck = Some(words));
    let held = |words| internet.asked(words).len() == 2;
    // Then Commons says once more that it is busy. A search that goes on asks again in 5 ms.
    let stopped = |words| {
        internet.set(|served| served.stuck = None);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(internet.asked(words).len(), 2, "{words} is still asked for");
    };
    stuck("xyzzy");
    open(&mut h);
    find(&mut h, "xyzzy");
    until(&mut h, "it says so", |h| waits(h) && held("xyzzy"));
    assert!(h.query_by_role_and_label(Role::Button, "Try Again").is_none(), "it does so itself");

    // A new search takes its place.
    h.key_press_modifiers(Modifiers::COMMAND, Press::A);
    find(&mut h, "beach");
    until(&mut h, "found", |h| says(h, "14 found"));
    stopped("xyzzy");

    // Load More says so too. Closing the window stops it, and it can be asked again.
    stuck("gsroffset=20");
    press(&mut h, "Load More");
    let waits_below = |h: &Harness<'_>| says(h, "is busy. Trying again");
    until(&mut h, "it says so", |h| waits_below(h) && held("gsroffset=20"));
    press(&mut h, "Cancel");
    stopped("gsroffset=20");
    open(&mut h);
    assert!(says(&h, "14 found"));
    let more = h.get_by_role_and_label(Role::Button, "Load More");
    assert!(!more.accesskit_node().is_disabled());

    // A search that was stopped found nothing, but does not say that there is nothing.
    stuck("pot");
    find(&mut h, " pot");
    until(&mut h, "it says so", |h| waits(h) && held("pot"));
    press(&mut h, "Cancel");
    stopped("pot");
    open(&mut h);
    assert!(says(&h, "Type what you are looking for"));
}

#[test]
fn the_window_says_that_the_search_is_busy_only_after_a_while() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services(), false);
    let mut slower = http();
    slower.pause = Duration::from_millis(400);
    // 5 s with the app's pause of 2 s.
    let quiet = slower.pause * 5 / 2;
    let photos = StockPhotos::new(slower, internet.services(), folder.0.join("downloads"));
    app.borrow_mut().pictures.photos = photos;
    internet.set(|served| {
        (served.busy, served.openverse_after) = (1000, Some(49509));
        served.refuses = vec![("openverse", 429)];
    });
    let mut h = window(&app);
    open(&mut h);
    let start = Instant::now();
    find(&mut h, "beach");
    let end = start + Duration::from_secs(60);
    loop {
        h.run();
        let busy = says(&h, "is busy.\nTrying again");
        if start.elapsed() < quiet {
            assert!(!busy, "it says so after {:?}", start.elapsed());
            assert!(says(&h, "Searching for \"beach\"..."));
        } else if busy {
            break;
        }
        assert!(Instant::now() < end, "it never says so");
        std::thread::sleep(Duration::from_millis(5));
    }
    press(&mut h, "Cancel");
}

#[test]
fn a_photo_on_its_way_is_not_added_after_cancel() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services(), false);
    let mut h = window(&app);
    open(&mut h);
    find(&mut h, "beach");
    until(&mut h, "found", |h| says(h, "14 found"));
    internet.set(|served| served.slow = Duration::from_millis(300));
    press(&mut h, "Beach 001, CC0");
    assert!(says(&h, "Adding \"Beach 001\"..."));
    press(&mut h, "Cancel");
    std::thread::sleep(Duration::from_millis(600));
    open(&mut h);
    assert!(says(&h, "14 found"), "what was found is still there");
    assert!(app.borrow().editor.page.items().is_empty());
    // The words take the keys that the folders use.
    h.key_press(Press::Backspace);
    h.run();
    assert_eq!(h.get_by_role(Role::TextInput).value().as_deref(), Some("beac"));
    h.key_press(Press::Escape);
    h.run();
    assert!(h.query_by_role(Role::Tab).is_none());
}

/// In a test's window a letter that no font has is no empty box: drawing it fails the test.
#[test]
fn a_japanese_title_is_drawn_in_a_font_that_has_it_or_as_a_readable_name() {
    let internet = Internet::new();
    let folder = Folder::new();
    for system_fonts in [false, true] {
        let app = folder.app(internet.services(), false);
        let mut h = window(&app);
        if system_fonts {
            // As the app's own window does.
            let fonts = egui_system_font_provider::SystemFontProvider::new();
            h.ctx.add_font_provider(Arc::new(fonts));
            h.run();
        }
        open(&mut h);
        find(&mut h, "sunflower");
        until(&mut h, "found", |h| says(h, "1 found"));
        let font = egui::FontId::proportional(12.0);
        let has = h.ctx.fonts_mut(|fonts| fonts.has_glyphs(&font, JAPANESE));
        assert!(system_fonts || !has, "the app's own font has none of these");
        h.get_by_role_and_label(Role::Button, &format!("{JAPANESE}, CC0")).hover();
        let title = if has { JAPANESE } else { "Photo" };
        let by = if has { "Photo by 花子\n" } else { "" };
        until(&mut h, "its title", |h| says(h, &format!("{title}\n{by}CC0")));
    }
}

/// Pictures to look at: `target/tmp/stock-photo-search-shots`. Skipped without a graphics card.
#[test]
fn the_tab_is_drawn() {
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
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services(), true);
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stock-photo-search-shots");
    fs::create_dir_all(&shots).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    // Draws until this many pixels are blue: small photos come when they are read.
    let shot = |h: &mut Harness<'_>, name: &str, least: usize| {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            h.run();
            let picture = h.render().unwrap();
            picture.save(shots.join(format!("{name}.png"))).unwrap();
            let blue = |p: &&image::Rgba<u8>| (0..3).all(|i| p.0[i].abs_diff(BLUE[i]) < 12);
            if picture.pixels().filter(blue).count() >= least {
                return;
            }
            assert!(Instant::now() < end, "{name} is not drawn");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let at = app.borrow().editor.to_screen((2.0, 2.0));
    double_click(&mut h, at);
    shot(&mut h, "folders", 0);
    stock_tab(&mut h);
    shot(&mut h, "empty", 0);
    find(&mut h, "sunflower");
    until(&mut h, "found", |h| says(h, "1 found"));
    shot(&mut h, "no-letters", 90 * 40);
    h.ctx.add_font_provider(Arc::new(egui_system_font_provider::SystemFontProvider::new()));
    shot(&mut h, "letters", 90 * 40);
    h.key_press_modifiers(Modifiers::COMMAND, Press::A);
    find(&mut h, "beach");
    until(&mut h, "found", |h| says(h, "14 found"));
    h.get_by_role_and_label(Role::Button, "Beach 002, PD").hover();
    until(&mut h, "who made it", |h| says(h, "Photo by Ann"));
    shot(&mut h, "found", 8 * 90 * 40);
    // Each search is drawn while its second question is held back, so that it cannot give up.
    let held = |words| internet.asked(words).len() == 2;
    internet.set(|served| served.stuck = Some("gsroffset=20"));
    press(&mut h, "Load More");
    until(&mut h, "it says so", |h| says(h, "is busy. Trying again") && held("gsroffset=20"));
    shot(&mut h, "busy-more", 8 * 90 * 40);
    h.get_by_role(Role::TextInput).focus();
    h.run();
    internet.set(|served| served.stuck = Some("bed"));
    find(&mut h, " bed");
    until(&mut h, "it says so", |h| says(h, "is busy.\nTrying again") && held("bed"));
    shot(&mut h, "busy", 0);
    internet.set(|served| served.stuck = None);
    until(&mut h, "found", |h| says(h, "14 found"));
    internet.set(|served| served.down = true);
    h.get_by_role_and_label(Role::RadioButton, "Square").click();
    h.run();
    until(&mut h, "it says so", |h| says(h, "Check the internet connection"));
    shot(&mut h, "offline", 0);
    internet.set(|served| served.down = false);
    press(&mut h, "Try Again");
    until(&mut h, "found", |h| says(h, "found."));
    press(&mut h, "Beach 005, PD");
    until(&mut h, "which part is asked", |h| says(h, "select the area"));
    assert_eq!(source(&app, 0), "");
    press(&mut h, "OK");
    // A large one may still be being read.
    until(&mut h, "it is placed", |h| !says(h, "select the area"));
    shot(&mut h, "page", 5000);
}
