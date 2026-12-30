//! The Clipart Search tab of Object > Embellishment, against a server of the test's own: nothing
//! here uses the internet. What the services answer is in research/online-search.md.

use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::app::clipart_search::Clipart;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::ItemKind;
use openscrap::online_search::clipart::{More, Services, search, search_while};
use openscrap::online_search::{Http, License, SearchError};

const RED: [u8; 4] = [220, 30, 40, 255];

/// The internet of one test: a server on this computer that knows some clipart.
struct Internet {
    address: String,
    state: Arc<Mutex<Served>>,
    over: Arc<AtomicBool>,
}

#[derive(Default)]
struct Served {
    /// What was asked for, in turn.
    asked: Vec<String>,
    /// How many times Commons still says that it is busy.
    busy: u32,
    /// How many seconds Openverse says it is to be left alone, when it refuses to answer.
    refuses: Option<u32>,
    /// The same for Commons.
    commons_refuses: Option<u32>,
    /// How many searches Openverse says are left today, when it answers.
    left: Option<u32>,
    /// Whether that answer is an old one that something on the way kept.
    old: bool,
    /// Whether Openverse holds its answer back until this changes.
    openverse_stuck: bool,
    /// Whether Openverse finds nothing.
    openverse_empty: bool,
    /// Whether Commons sends no originals.
    no_originals: bool,
    /// Commons is busy for questions with this in them. It answers the first, and holds the others
    /// back until this changes.
    stuck: Option<&'static str>,
    /// How many questions Commons answers. It holds the others back until this changes.
    commons_answers: Option<usize>,
    /// Whether nothing works.
    down: bool,
    /// How long a picture for the page takes to come.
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

    /// What was asked for that has this in it.
    fn asked(&self, part: &str) -> Vec<String> {
        let state = self.state.lock().unwrap();
        state.asked.iter().filter(|one| one.contains(part)).cloned().collect()
    }

    fn services(&self) -> Services {
        let at = |path: &str| format!("{}/{path}", self.address);
        Services { commons: at("commons"), openverse: at("openverse") }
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
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    let path = first.split(' ').nth(1).unwrap_or_default().to_string();
    let mut about = String::new();
    let (busy, refuses, down, slow, empty) = {
        let mut state = shared.lock().unwrap();
        state.asked.push(path.clone());
        let stuck = state.stuck.filter(|it| path.starts_with("/commons") && path.contains(it));
        if let Some(stuck) = stuck {
            let first = state.asked.iter().filter(|one| one.contains(stuck)).count() == 1;
            while !first && state.stuck == Some(stuck) {
                drop(state);
                std::thread::sleep(Duration::from_millis(1));
                state = shared.lock().unwrap();
            }
        }
        if path.starts_with("/commons") {
            let number = state.asked.iter().filter(|one| one.starts_with("/commons")).count();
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
        let counted = path.starts_with("/commons") && state.busy > 0;
        state.busy -= u32::from(counted);
        let busy = counted || stuck.is_some();
        let refuses = if path.starts_with("/openverse") {
            state.refuses
        } else if path.starts_with("/full/") {
            state.no_originals.then_some(600)
        } else {
            state.commons_refuses.filter(|_| path.starts_with("/commons"))
        };
        (busy, refuses, state.down, state.slow, state.openverse_empty)
    };
    if down {
        return;
    }
    if let Some(seconds) = refuses {
        let head = format!(
            "HTTP/1.1 429 Too Many Requests\r\nRetry-After: {seconds}\r\nContent-Length: 0\r\n\
            Connection: close\r\n\r\n"
        );
        let _ = stream.write_all(head.as_bytes());
        return;
    }
    let body = if path.starts_with("/commons") {
        if busy {
            br#"{"error":{"code":"cirrussearch-too-busy-error","info":"Busy."}}"#.to_vec()
        } else {
            commons(&path, address).into_bytes()
        }
    } else if path.starts_with("/openverse") && empty {
        br#"{"page_count":0,"results":[]}"#.to_vec()
    } else if path.starts_with("/openverse") {
        openverse(&path, address).into_bytes()
    } else if path.ends_with(".svg") {
        SVG.as_bytes().to_vec()
    } else if path.ends_with(".png") {
        if path.contains("960px-") {
            std::thread::sleep(slow);
        }
        png()
    } else {
        b"no picture".to_vec()
    };
    let length = body.len();
    let head =
        format!("HTTP/1.1 200 OK\r\n{about}Content-Length: {length}\r\nConnection: close\r\n\r\n");
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
}

/// 40 by 20, the left half red and the rest see-through.
const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20">
    <rect width="20" height="20" fill="#dc1e28"/></svg>"##;

fn png() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let picture = image::RgbaImage::from_pixel(250, 125, image::Rgba(RED));
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

/// 23 flowers, 20 at a time; the third may not be used freely. Nothing for other words.
fn commons(path: &str, address: &str) -> String {
    if path.contains("gsrsearch=sakura") {
        return format!(
            r#"{{"query":{{"pages":[{{"title":"File:桜の花.svg","index":1,"imageinfo":[{{
            "url":"{address}/full/s.svg","thumburl":"{address}/small/250px-s.png",
            "mime":"image/svg+xml","extmetadata":{{"License":{{"value":"cc0"}},
            "Artist":{{"value":"花子"}}}}}}]}}]}}}}"#
        );
    }
    if path.contains("gsrsearch=gull") {
        return format!(
            r#"{{"query":{{"pages":[{{"title":"File:Gull.png","index":1,"imageinfo":[{{
            "width":700,"height":350,"url":"{address}/full/gull.png",
            "thumburl":"{address}/small/250px-gull.png","mime":"image/png",
            "extmetadata":{{"License":{{"value":"cc0"}}}}}}]}}]}}}}"#
        );
    }
    if !path.contains("gsrsearch=flower") {
        return r#"{"batchcomplete":true}"#.to_string();
    }
    let from = if path.contains("gsroffset=20") { 21 } else { 1 };
    let to = if from == 1 { 20 } else { 23 };
    // The answer's pages are in no order.
    let pages: Vec<String> = (from..=to)
        .rev()
        .map(|n| {
            let (code, short) = match n {
                2 => ("pd", "Public domain"),
                3 => ("cc-by-sa-4.0", "CC BY-SA 4.0"),
                _ => ("cc0", "CC0"),
            };
            let index = n - from + 1;
            // Commons made a picture of most drawings; the first has none to put on a page.
            let small = if n == 1 { "" } else { "250px-" };
            format!(
                r#"{{"title":"File:Flower {n:02}.svg","index":{index},"imageinfo":[{{
                "url":"{address}/full/{n}.svg","thumburl":"{address}/small/{small}{n}.png",
                "mime":"image/svg+xml","extmetadata":{{"License":{{"value":"{code}"}},
                "LicenseShortName":{{"value":"{short}"}},
                "Artist":{{"value":"<a href='x'>Ann</a>"}}}}}}]}}"#
            )
        })
        .collect();
    let more = if from == 1 { r#""continue":{"gsroffset":20},"# } else { "" };
    format!(r#"{{{more}"query":{{"pages":[{}]}}}}"#, pages.join(","))
}

fn openverse(path: &str, address: &str) -> String {
    let page = if path.contains("page=2") { 2 } else { 1 };
    format!(
        r#"{{"page_count":2,"results":[
        {{"title":"Rose {page}","creator":"Bo","license":"pdm","filetype":"svg",
        "url":"{address}/full/rose.svg","thumbnail":"{address}/no/thumb"}},
        {{"title":"Tulip {page}","creator":null,"license":"cc0","filetype":"png",
        "url":"{address}/full/tulip.png","thumbnail":"{address}/small/tulip.png"}},
        {{"title":"Not free","license":"by","url":"{address}/full/no.png"}}]}}"#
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
    Services { commons: at.clone(), openverse: at }
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-clipart-test-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    /// The app with the built-in gallery, and this for its internet.
    fn app(&self, services: Services) -> RefCell<App> {
        let mut app = App::blank(Extras::none());
        app.save.folder = Some(self.0.join("Projects"));
        app.recent = openscrap::app::recent::Recent::kept_in(self.0.join("recent"));
        app.pictures.pictures = None;
        app.pictures.documents = Some(self.0.clone());
        app.pictures.clipart = Clipart::new(http(), services, self.0.join("downloads"));
        let builtin = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        app.use_content(openscrap::builtin_content::Content {
            builtin: Some(openscrap::builtin_content::ContentRoot::new(builtin)),
            user: None,
        });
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

/// Open Object > Embellishment on its Clipart Search tab.
fn open(h: &mut Harness<'_>) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num2);
    h.run();
    h.get_by_role_and_label(Role::Tab, "Clipart Search").click();
    h.run();
}

/// Type these words, which have the keyboard, and press Enter.
fn find(h: &mut Harness<'_>, words: &str) {
    h.get_by_role(Role::TextInput).type_text(words);
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// The picture came, and its properties are shown: put it on the page as it is.
fn place(h: &mut Harness<'_>) {
    until(h, "its properties", |h| h.query_by_role_and_label(Role::Tab, "Advanced").is_some());
    press(h, "OK");
    // A large one may still be being read.
    until(h, "it is placed", |h| h.query_by_role_and_label(Role::Tab, "Advanced").is_none());
}

fn enabled(h: &Harness<'_>, button: &str) -> bool {
    !h.get_by_role_and_label(Role::Button, button).accesskit_node().is_disabled()
}

#[test]
fn a_search_finds_only_what_is_free_to_use_part_by_part() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    let first = search(&http, &services, "flower", None).unwrap();
    assert_eq!(first.found.len(), 19, "the one that is not free is left out");
    assert_eq!(first.more, Some(More::Commons(20)));
    let titles: Vec<&str> = first.found.iter().take(3).map(|one| one.title.as_str()).collect();
    assert_eq!(titles, ["Flower 01", "Flower 02", "Flower 04"], "the best first");
    assert_eq!(first.found[0].license, License::Cc0);
    assert_eq!(first.found[1].license, License::PublicDomain);
    assert_eq!(first.found[0].creator.as_deref(), Some("Ann"));

    let rest = search(&http, &services, "flower", first.more).unwrap();
    assert_eq!(rest.found.len(), 3);
    assert_eq!(rest.found[0].title, "Flower 21");
    assert_eq!(rest.more, None);

    let none = search(&http, &services, "xyzzy", None).unwrap();
    assert!(none.found.is_empty() && none.more.is_none());
}

#[test]
fn clipart_that_is_no_drawing_is_added_while_commons_refuses_to_send_originals() {
    let internet = Internet::new();
    let folder = Folder::new();
    let (http, services) = (http(), internet.services());
    internet.set(|served| served.no_originals = true);
    let part = search(&http, &services, "gull", None).unwrap();
    let file = http.download(&part.found[0], &folder.0);
    assert!(file.as_ref().is_ok_and(|file| file.is_file()), "{file:?}");
    assert_eq!(internet.asked("/500px-gull.png").len(), 1);
    assert!(internet.asked("/full/").is_empty());
}

#[test]
fn a_busy_service_is_asked_again_and_then_the_other_one() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    internet.set(|served| served.busy = 1);
    let found = search(&http, &services, "flower", None).unwrap();
    assert_eq!(found.more, Some(More::Commons(20)));
    assert!(internet.asked("/openverse").is_empty());

    internet.set(|served| served.busy = 1000);
    let found = search(&http, &services, "flower", None).unwrap();
    let titles: Vec<&str> = found.found.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, ["Rose 1", "Tulip 1"], "only what is free to use");
    assert!(found.found[0].small.ends_with("rose.svg"), "it has no small one of a drawing");
    assert!(found.found[1].small.ends_with("small/tulip.png"));
    let rest = search(&http, &services, "flower", found.more).unwrap();
    assert_eq!((rest.found[0].title.as_str(), rest.more), ("Rose 2", None));
}

#[test]
fn when_both_are_busy_commons_is_waited_for_and_a_used_up_openverse_is_left_alone() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    internet.set(|served| (served.busy, served.refuses) = (8, Some(49509)));
    let found = search(&http, &services, "flower", None).unwrap();
    assert_eq!((found.found.len(), found.more), (19, Some(More::Commons(20))));
    assert_eq!(internet.asked("/commons").len(), 9);

    internet.set(|served| served.busy = 8);
    assert_eq!(search(&http, &services, "flower", None).unwrap().found.len(), 19);
    assert_eq!(internet.asked("/openverse").len(), 1, "once over two searches");

    // Load More waits too. Nothing waits for ever.
    internet.set(|served| served.busy = 8);
    assert_eq!(search(&http, &services, "flower", found.more).unwrap().found.len(), 3);
    internet.set(|served| served.busy = 1000);
    assert_eq!(search(&http, &services, "flower", None), Err(SearchError::Busy));
}

#[test]
fn a_commons_that_wants_to_be_left_alone_is_not_waited_for() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    internet.set(|served| served.commons_refuses = Some(3600));
    for _ in 0..2 {
        let found = search(&http, &services, "flower", None).unwrap();
        assert_eq!(found.more, Some(More::Openverse(2)));
    }
    assert_eq!(internet.asked("/commons").len(), 1);
}

#[test]
fn a_search_that_is_stopped_while_commons_answers_does_not_ask_openverse() {
    let internet = Internet::new();
    internet.set(|served| served.busy = 1000);
    // Not wanted any more once Commons was asked for the second time.
    let wanted = |_| internet.asked("/commons").len() < 2;
    let stopped = search_while(&http(), &internet.services(), "flower", None, &wanted);
    assert_eq!(stopped, Err(SearchError::Busy));
    assert_eq!(internet.asked("/commons").len(), 2);
    assert!(internet.asked("/openverse").is_empty());
}

/// How often Commons was asked before Openverse was, if it was.
fn before_openverse(internet: &Internet) -> Option<usize> {
    internet.asked("").iter().position(|one| one.starts_with("/openverse"))
}

/// With the app's own pauses: this is what the person waits for.
#[test]
fn openverse_is_asked_as_soon_as_commons_is_busy_twice() {
    let internet = Internet::new();
    internet.set(|served| served.busy = 5);
    let found = search(&Http::default(), &internet.services(), "flower", None).unwrap();
    assert_eq!(before_openverse(&internet), Some(2), "after one pause");
    assert_eq!((found.found.len(), found.more), (2, Some(More::Openverse(2))));
    assert_eq!(internet.asked("/openverse").len(), 1);
}

#[test]
fn commons_is_asked_on_while_openverse_thinks_and_the_first_answer_is_shown() {
    let internet = Internet::new();
    internet.set(|served| (served.busy, served.openverse_stuck) = (5, true));
    let found = search(&http(), &internet.services(), "flower", None);
    internet.set(|served| served.openverse_stuck = false);
    assert_eq!(found.unwrap().more, Some(More::Commons(20)));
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
    let (http, services) = (http(), internet.services());
    let searching = std::thread::spawn(move || search(&http, &services, "flower", None));
    let end = Instant::now() + Duration::from_secs(30);
    while internet.asked("/commons").len() < 3 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(1));
    }
    internet.set(|served| served.openverse_stuck = false);
    // Gives up on Commons only after 60 s.
    while !searching.is_finished() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(searching.is_finished(), "Commons is waited for");
    assert_eq!(searching.join().unwrap().unwrap().more, Some(More::Openverse(2)));
    internet.set(|served| served.commons_answers = None);
}

#[test]
fn the_last_searches_of_openverse_are_kept_for_a_commons_that_stays_busy() {
    let internet = Internet::new();
    let (http, services) = (http(), internet.services());
    let ask = |http: &Http, busy| {
        internet.set(|served| {
            served.asked.clear();
            served.busy = busy;
        });
        search(http, &services, "flower", None).unwrap().more
    };
    // An answer that was kept on the way says nothing of what is left now.
    internet.set(|served| (served.left, served.old) = (Some(0), true));
    assert_eq!(ask(&http, 1000), Some(More::Openverse(2)));
    internet.set(|served| (served.left, served.old) = (Some(3), false));
    assert_eq!(ask(&http, 1000), Some(More::Openverse(2)));
    assert!(before_openverse(&internet).is_some_and(|asked| asked < 5), "not known to be few");

    assert_eq!(ask(&http, 4), Some(More::Commons(20)));
    assert_eq!(before_openverse(&internet), None, "Commons was not busy for long");
    assert_eq!(ask(&http, 1000), Some(More::Openverse(2)));
    assert!(before_openverse(&internet).is_some_and(|asked| asked >= 5));
}

#[test]
fn when_openverse_finds_nothing_commons_still_gets_its_time() {
    let internet = Internet::new();
    internet.set(|served| (served.busy, served.openverse_empty) = (4, true));
    let found = search(&http(), &internet.services(), "flower", None).unwrap();
    assert_eq!(found.more, Some(More::Commons(20)));
    internet.set(|served| served.busy = 1000);
    let found = search(&http(), &internet.services(), "flower", None).unwrap();
    assert!(found.found.is_empty() && found.more.is_none());
}

#[test]
fn small_pictures_are_made_from_pictures_and_drawings() {
    let internet = Internet::new();
    let at = |path: &str| format!("{}/{path}", internet.address);
    let small = http().small(&at("small/1.png"), 96).unwrap();
    assert_eq!((small.dimensions(), small.get_pixel(0, 0).0), ((96, 48), RED));
    let small = http().small(&at("full/1.svg"), 96).unwrap();
    assert_eq!((small.dimensions(), small.get_pixel(20, 20).0), ((96, 48), RED));
    assert_eq!(small.get_pixel(70, 20).0[3], 0, "the rest is see-through");
    assert!(matches!(http().small(&at("other"), 96), Err(SearchError::Broken(_))));
}

#[test]
fn without_the_internet_the_search_says_so() {
    assert_eq!(search(&http(), &nowhere(), "flower", None), Err(SearchError::Offline));
    let folder = Folder::new();
    let app = folder.app(nowhere());
    let mut h = window(&app);
    open(&mut h);
    find(&mut h, "flower");
    until(&mut h, "it says so", |h| says(h, "Check the internet connection"));
    press(&mut h, "Try Again");
    until(&mut h, "it says so again", |h| says(h, "Check the internet connection"));
    press(&mut h, "Cancel");
    assert!(app.borrow().editor.page.items().is_empty());
}

#[test]
fn the_window_says_that_it_tries_again_until_a_new_search_or_until_it_is_closed() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services());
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
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    find(&mut h, "flower");
    until(&mut h, "found", |h| says(h, "19 found"));
    stopped("xyzzy");

    // Load More says so too. Closing the window stops it, and it can be asked again.
    stuck("gsroffset=20");
    press(&mut h, "Load More");
    let waits_below = |h: &Harness<'_>| says(h, "is busy. Trying again");
    until(&mut h, "it says so", |h| waits_below(h) && held("gsroffset=20"));
    press(&mut h, "Cancel");
    stopped("gsroffset=20");
    open(&mut h);
    assert!(says(&h, "19 found") && enabled(&h, "Load More"));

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
    let app = folder.app(internet.services());
    let mut slower = http();
    slower.pause = Duration::from_millis(400);
    // 5 s with the app's pause of 2 s.
    let quiet = slower.pause * 5 / 2;
    let clipart = Clipart::new(slower, internet.services(), folder.0.join("downloads"));
    app.borrow_mut().pictures.clipart = clipart;
    internet.set(|served| (served.busy, served.refuses) = (1000, Some(49509)));
    let mut h = window(&app);
    open(&mut h);
    let start = Instant::now();
    find(&mut h, "flower");
    let end = start + Duration::from_secs(60);
    loop {
        h.run();
        let busy = says(&h, "is busy.\nTrying again");
        if start.elapsed() < quiet {
            assert!(!busy, "it says so after {:?}", start.elapsed());
            assert!(says(&h, "Searching for \"flower\"..."));
        } else if busy {
            break;
        }
        assert!(Instant::now() < end, "it never says so");
        std::thread::sleep(Duration::from_millis(5));
    }
    press(&mut h, "Cancel");
}

#[test]
fn clicked_clipart_is_put_on_the_page_and_in_the_scrapbook() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services());
    let mut h = window(&app);
    open(&mut h);
    find(&mut h, "xyzzy");
    until(&mut h, "nothing", |h| says(h, "Nothing was found for \"xyzzy\""));
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    find(&mut h, "flower");
    until(&mut h, "the first part", |h| says(h, "19 found"));
    until(&mut h, "small pictures", |_| !internet.asked("/small/1.png").is_empty());
    assert!(h.query_by_role_and_label(Role::Button, "Flower 02, PD").is_some());
    press(&mut h, "Load More");
    until(&mut h, "the rest", |h| says(h, "22 found"));
    assert!(!enabled(&h, "Load More"), "there is no more");

    press(&mut h, "Flower 01, CC0");
    place(&mut h);
    assert_eq!(app.borrow().editor.page.items().len(), 1);
    assert!(h.query_by_role(Role::Tab).is_none(), "the window is closed");
    let source = match &app.borrow().editor.page.items()[0].kind {
        ItemKind::Embellishment { source } => source.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(source, "AutoPlay\\Images\\Flower 01.png");
    // The first save gives the project its folder; what is added later goes there at once.
    h.key_press_modifiers(Modifiers::COMMAND, Key::S);
    h.run();
    press(&mut h, "OK");
    let file = app.borrow().editor.file().unwrap().to_path_buf();
    let kept = |name: &str| file.parent().unwrap().join("Resources/AutoPlay/Images").join(name);
    open(&mut h);
    press(&mut h, "Flower 02, PD");
    place(&mut h);
    assert_eq!(app.borrow().editor.page.items().len(), 2);
    assert!(kept("Flower 02.png").is_file());
    assert_eq!(internet.asked("/full/"), ["/full/1.svg"], "only what Commons has no picture of");
    assert_eq!(internet.asked("/960px-").len(), 1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::S);
    h.run();
    drop(h);

    // Without the internet and the downloads, the scrapbook still has them.
    drop(internet);
    fs::remove_dir_all(folder.0.join("downloads")).unwrap();
    let picture = image::open(kept("Flower 01.png")).unwrap().into_rgba8();
    assert_eq!((picture.dimensions(), picture.get_pixel(9, 9).0), ((1024, 512), RED));
    assert_eq!(picture.get_pixel(1000, 9).0[3], 0);
    let mut again = Editor::open(&file, Extras::none()).unwrap();
    let page = again.page.clone();
    assert_eq!(page.items().len(), 2);
    assert_eq!(again.images.missing(&page), Vec::<String>::new());
}

#[test]
fn a_download_that_fails_can_be_tried_again_and_one_that_is_left_is_not_added() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services());
    let mut h = window(&app);
    open(&mut h);
    find(&mut h, "flower");
    until(&mut h, "found", |h| says(h, "19 found"));
    internet.set(|served| served.down = true);
    press(&mut h, "Flower 01, CC0");
    until(&mut h, "it says so", |h| says(h, "Check the internet connection"));
    assert!(h.query_by_role_and_label(Role::Button, "Flower 04, CC0").is_some(), "all still there");
    internet.set(|served| served.down = false);
    press(&mut h, "Try Again");
    place(&mut h);
    assert_eq!(app.borrow().editor.page.items().len(), 1);

    // What was found is there again. Cancel stops what is on its way.
    internet.set(|served| served.slow = Duration::from_millis(300));
    open(&mut h);
    // The first is there already; this one is not.
    press(&mut h, "Flower 02, PD");
    assert!(says(&h, "Adding \"Flower 02\"..."));
    press(&mut h, "Cancel");
    std::thread::sleep(Duration::from_millis(600));
    open(&mut h);
    assert!(says(&h, "19 found"));
    assert_eq!(app.borrow().editor.page.items().len(), 1);
}

#[test]
fn only_embellishments_have_the_clipart_tab() {
    let folder = Folder::new();
    let app = folder.app(nowhere());
    let mut h = window(&app);
    // Photos have a search of their own (tests/stock_photo_search.rs), paper scraps none.
    for (key, tabs) in [(Key::Num1, 2), (Key::Num3, 0)] {
        h.key_press_modifiers(Modifiers::COMMAND, key);
        h.run();
        assert_eq!(h.query_all_by_role(Role::Tab).count(), tabs);
        assert!(h.query_by_role_and_label(Role::Tab, "Clipart Search").is_none());
        press(&mut h, "Cancel");
    }
    open(&mut h);
    // The words take the keys that the lists use.
    h.get_by_role(Role::TextInput).type_text("rosy");
    h.run();
    h.key_press(Key::Backspace);
    h.run();
    assert_eq!(h.get_by_role(Role::TextInput).value().as_deref(), Some("ros"));
    h.get_by_role_and_label(Role::Tab, "Gallery").click();
    h.run();
    let sets = h.query_all_by_role(Role::ListBoxOption);
    assert!(sets.count() > 1, "the gallery is back");
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_role(Role::Tab).is_none());
}

/// In a test's window a letter that no font has is no empty box: drawing it fails the test. With the
/// system's fonts it is found (tests/stock_photo_search.rs).
#[test]
fn a_japanese_title_that_no_font_has_is_drawn_as_a_readable_name() {
    let internet = Internet::new();
    let folder = Folder::new();
    let app = folder.app(internet.services());
    let mut h = window(&app);
    open(&mut h);
    find(&mut h, "sakura");
    until(&mut h, "found", |h| says(h, "1 found"));
    h.get_by_role_and_label(Role::Button, "桜の花, CC0").hover();
    until(&mut h, "its title", |h| says(h, "Clipart\nCC0"));
}

/// Pictures to look at: `target/tmp/clipart-search-shots`. Skipped without a graphics card.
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
    let app = folder.app(internet.services());
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("clipart-search-shots");
    fs::create_dir_all(&shots).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    // Draws until this many pixels are red: small pictures come when they are read.
    let shot = |h: &mut Harness<'_>, name: &str, least: usize| {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            h.run();
            let picture = h.render().unwrap();
            picture.save(shots.join(format!("{name}.png"))).unwrap();
            let red = |p: &&image::Rgba<u8>| (0..3).all(|i| p.0[i].abs_diff(RED[i]) < 12);
            if picture.pixels().filter(red).count() >= least {
                return;
            }
            assert!(Instant::now() < end, "{name} is not drawn");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num2);
    shot(&mut h, "gallery", 0);
    h.get_by_role_and_label(Role::Tab, "Clipart Search").click();
    shot(&mut h, "empty", 0);
    find(&mut h, "flower");
    until(&mut h, "found", |h| says(h, "19 found"));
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
    until(&mut h, "found", |h| says(h, "19 found"));
    internet.set(|served| served.down = true);
    find(&mut h, " pot");
    until(&mut h, "it says so", |h| says(h, "Check the internet connection"));
    shot(&mut h, "offline", 0);
    internet.set(|served| served.down = false);
    press(&mut h, "Try Again");
    until(&mut h, "found", |h| says(h, "19 found"));
    press(&mut h, "Flower 01, CC0");
    place(&mut h);
    shot(&mut h, "page", 5000);
}
