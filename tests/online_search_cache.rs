//! Clipart Search and Stock Photo Search remember what they found, against a server of the test's
//! own: nothing here uses the internet, or the user's own cache. What is kept, and for how long, is
//! in research/online-search.md.

use std::cell::RefCell;
use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use egui::{Key as Button, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::clipart_search::Clipart;
use openscrap::features::Extras;
use openscrap::online_search::cache::Cache;
use openscrap::online_search::photos::{Key, Keys, Orientation, Question};
use openscrap::online_search::{Http, SearchError, clipart, photos};

const PLENTY: u64 = 1_000_000;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// The internet of one test: a server on this computer that finds two pictures for any words.
struct Internet {
    address: String,
    state: Arc<Mutex<Served>>,
    over: Arc<AtomicBool>,
}

#[derive(Default)]
struct Served {
    asked: Vec<String>,
    /// The services that are busy.
    busy: Vec<&'static str>,
    /// Whether nothing works.
    down: bool,
    /// What Pexels answers with, when it does not work.
    pexels_fails: Option<&'static str>,
    /// Whether Commons is busy for all but its first part.
    only_first: bool,
    /// Whether Commons finds nothing yet in its first part.
    none_yet: bool,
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

    /// How often something with this in it was asked for.
    fn asked(&self, part: &str) -> usize {
        self.state.lock().unwrap().asked.iter().filter(|one| one.contains(part)).count()
    }

    fn clipart(&self) -> clipart::Services {
        let at = |path: &str| format!("{}/{path}", self.address);
        clipart::Services { commons: at("commons"), openverse: at("openverse") }
    }

    fn photos(&self, keys: Keys) -> photos::Services {
        let at = |path: &str| format!("{}/{path}", self.address);
        photos::Services {
            commons: at("commons"),
            openverse: at("openverse"),
            pexels: at("pexels"),
            unsplash: at("unsplash"),
            keys,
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
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    let path = first.split(' ').nth(1).unwrap_or_default().to_string();
    let service = path[1..].split(['?', '/']).next().unwrap_or_default();
    let (busy, down, none_yet, fails) = {
        let mut state = shared.lock().unwrap();
        state.asked.push(path.clone());
        let later = service == "commons" && state.only_first && !path.contains("gsroffset=0");
        let busy = later || state.busy.contains(&service);
        let fails = state.pexels_fails.filter(|_| service == "pexels");
        (busy, state.down, state.none_yet, fails)
    };
    if down {
        return;
    }
    let body = match service {
        _ if busy || fails.is_some() => Vec::new(),
        "commons" if none_yet => br#"{"continue":{"gsroffset":50}}"#.to_vec(),
        "commons" => commons(&path, address).into_bytes(),
        "openverse" => format!(
            r#"{{"page_count":2,"results":[{{"title":"Rose","creator":"Bo","license":"pdm",
            "url":"{address}/full/rose.png","thumbnail":"{address}/small/rose.png"}}]}}"#
        )
        .into_bytes(),
        "pexels" => format!(
            r#"{{"photos":[{{"alt":"Waves","photographer":"Cy","src":{{
            "medium":"{address}/small/waves.png","large2x":"{address}/full/waves.png"}}}}]}}"#
        )
        .into_bytes(),
        "unsplash" => format!(
            r#"{{"total_pages":1,"results":[{{"description":"Pier","user":{{"name":"Di"}},
            "urls":{{"raw":"{address}/full/pier.png","small":"{address}/small/pier.png"}}}}]}}"#
        )
        .into_bytes(),
        _ => png(),
    };
    let status = fails.unwrap_or(if busy { "503 Busy" } else { "200 OK" });
    let head =
        format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
}

/// Half see-through.
fn png() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let picture = image::RgbaImage::from_pixel(250, 125, image::Rgba([220, 30, 40, 128]));
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

/// Two pictures, and two more in a second part. Nothing for "xyzzy".
fn commons(path: &str, address: &str) -> String {
    if path.contains("xyzzy") {
        return r#"{"batchcomplete":true}"#.to_string();
    }
    let first = path.contains("gsroffset=0");
    let kind = if path.contains("jpeg") { "image/jpeg" } else { "image/png" };
    let pages = if first { [1, 2] } else { [3, 4] }.map(|n| {
        format!(
            r#"{{"title":"File:Flower {n}.png","index":{n},"imageinfo":[{{"width":3000,
            "height":2000,"url":"{address}/full/{n}.png","thumburl":"{address}/small/{n}.png",
            "mime":"{kind}","extmetadata":{{"License":{{"value":"cc0"}},
            "Artist":{{"value":"Ann"}}}}}}]}}"#
        )
    });
    let more = if first { r#""continue":{"gsroffset":20},"# } else { "" };
    format!(r#"{{{more}"query":{{"pages":[{}]}}}}"#, pages.join(","))
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-search-cache-test-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    /// What a newly started app asks with: it only has the folder of the one before.
    fn start(&self) -> Http {
        self.start_with(PLENTY)
    }

    fn start_with(&self, most: u64) -> Http {
        let mut http = Http::default();
        http.pause = Duration::from_millis(1);
        http.remembering(Cache::new(self.0.join("cache"), most))
    }

    /// The files that are kept.
    fn kept(&self) -> Vec<PathBuf> {
        let files = fs::read_dir(self.0.join("cache")).into_iter().flatten();
        files.map(|file| file.unwrap().path()).collect()
    }

    fn size(&self) -> u64 {
        self.kept().iter().map(|file| fs::metadata(file).unwrap().len()).sum()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Make this file one that was kept so long ago.
fn age(file: &Path, by: Duration) {
    let file = fs::File::options().write(true).open(file).unwrap();
    file.set_modified(SystemTime::now() - by).unwrap();
}

fn asks(words: &str, orientation: Orientation) -> Question {
    Question { words: words.to_string(), orientation }
}

fn key(text: &str) -> Option<Key> {
    Some(Key(text.to_string()))
}

#[test]
fn the_same_clipart_search_asks_once_also_after_a_new_start_and_while_nothing_works() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let services = internet.clipart();
    let http = folder.start();
    let first = clipart::search(&http, &services, "Red flower", None).unwrap();
    let rest = clipart::search(&http, &services, "Red flower", first.more).unwrap();
    let small = http.small(&first.found[0].small, 96).unwrap();
    assert_eq!((first.found.len(), rest.found.len(), rest.more), (2, 2, None));
    assert_eq!((internet.asked("/commons"), internet.asked("/small/")), (2, 1));

    for (http, broken) in [(http, false), (folder.start(), false), (folder.start(), true)] {
        internet.set(|served| served.down = broken);
        let again = clipart::search(&http, &services, "  red   FLOWER ", None).unwrap();
        assert_eq!(again, first);
        assert_eq!(clipart::search(&http, &services, "red flower", again.more).unwrap(), rest);
        assert_eq!(http.small(&first.found[0].small, 96).unwrap(), small);
    }
    assert_eq!((internet.asked("/commons"), internet.asked("/small/")), (2, 1));
    // Other words are another search.
    internet.set(|served| served.down = false);
    clipart::search(&folder.start(), &services, "redflower", None).unwrap();
    assert_eq!(internet.asked("/commons"), 3);
}

#[test]
fn the_same_photo_search_asks_once_for_each_shape_and_not_for_clipart() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let services = internet.photos(Keys::default());
    let wide = asks("beach", Orientation::Landscape);
    let first = photos::search(&folder.start(), &services, &wide, None).unwrap();
    let asked = internet.asked("/");
    internet.set(|served| served.busy = vec!["commons", "openverse"]);
    assert_eq!(photos::search(&folder.start(), &services, &wide, None).unwrap(), first);
    assert_eq!(internet.asked("/"), asked);

    // Another shape, or clipart, is not answered with these.
    let all = asks("beach", Orientation::All);
    let http = folder.start();
    assert_eq!(photos::search(&http, &services, &all, None), Err(SearchError::Busy));
    let clipart = clipart::search(&http, &internet.clipart(), "beach", None);
    assert_eq!(clipart, Err(SearchError::Busy));
}

#[test]
fn what_openverse_found_while_commons_was_busy_is_remembered_with_its_load_more() {
    let (internet, folder) = (Internet::new(), Folder::new());
    internet.set(|served| served.busy = vec!["commons"]);
    let services = internet.clipart();
    let http = folder.start();
    let first = clipart::search(&http, &services, "rose", None).unwrap();
    let rest = clipart::search(&http, &services, "rose", first.more).unwrap();
    assert_eq!(first.more, Some(clipart::More::Openverse(2)));
    internet.set(|served| served.down = true);
    let http = folder.start();
    assert_eq!(clipart::search(&http, &services, "rose", None).unwrap(), first);
    assert_eq!(clipart::search(&http, &services, "rose", first.more).unwrap(), rest);
}

#[test]
fn errors_and_nothing_found_are_not_remembered() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let services = internet.clipart();
    let http = folder.start();
    internet.set(|served| served.busy = vec!["commons", "openverse", "small"]);
    assert_eq!(clipart::search(&http, &services, "rose", None), Err(SearchError::Busy));
    internet.set(|served| (served.busy, served.down) = (Vec::new(), true));
    assert!(clipart::search(&http, &services, "rose", None).is_err());
    internet.set(|served| served.down = false);
    assert!(clipart::search(&http, &services, "xyzzy", None).unwrap().found.is_empty());
    assert!(folder.kept().is_empty());

    let found = clipart::search(&http, &services, "rose", None).unwrap();
    internet.set(|served| served.busy = vec!["small"]);
    assert_eq!(http.small(&found.found[0].small, 96), Err(SearchError::Busy));
    assert_eq!(folder.kept().len(), 1, "only the list");

    // Commons has none of the shape yet, and Openverse, which would help, is busy.
    internet.set(|served| (served.busy, served.none_yet) = (vec!["openverse"], true));
    let (services, square) = (internet.photos(Keys::default()), asks("sea", Orientation::Square));
    assert!(photos::search(&http, &services, &square, None).unwrap().photos.is_empty());
    internet.set(|served| served.busy.clear());
    assert_eq!(photos::search(&http, &services, &square, None).unwrap().photos.len(), 1);
}

#[test]
fn nothing_from_pexels_or_unsplash_is_kept_on_the_disk() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let all = asks("sea", Orientation::All);
    for (keys, service) in [
        (Keys { pexels: key("p"), unsplash: None }, "/pexels"),
        (Keys { pexels: None, unsplash: key("u") }, "/unsplash"),
    ] {
        let services = internet.photos(keys);
        for _ in 0..2 {
            let http = folder.start();
            let part = photos::search(&http, &services, &all, None).unwrap();
            http.small(&part.photos[0].found.small, 96).unwrap();
        }
        assert_eq!(internet.asked(service), 2);
    }
    assert!(folder.kept().is_empty(), "{:?}", folder.kept());
}

#[test]
fn a_service_with_a_key_comes_before_what_is_remembered_unless_it_does_not_answer() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let all = asks("sea", Orientation::All);
    let free =
        photos::search(&folder.start(), &internet.photos(Keys::default()), &all, None).unwrap();
    let services = internet.photos(Keys { pexels: key("p"), unsplash: None });
    let search = || photos::search(&folder.start(), &services, &all, None).unwrap();
    assert_eq!(search().photos[0].found.title, "Waves");

    internet.set(|served| served.busy = vec!["pexels", "commons", "openverse"]);
    let asked = internet.asked("/pexels");
    assert_eq!(search(), free);
    assert_eq!(internet.asked("/pexels"), asked + 1, "it is not waited for");
    internet.set(|served| served.pexels_fails = Some("500 Broken"));
    assert_eq!(search(), free);
    internet.set(|served| served.pexels_fails = Some("401 No"));
    let refused = photos::search(&folder.start(), &services, &all, None);
    assert!(matches!(refused, Err(SearchError::Broken(_))), "a wrong key is said: {refused:?}");
    internet.set(|served| served.down = true);
    assert_eq!(search(), free);
}

#[test]
fn photos_that_a_failure_cut_short_are_shown_but_not_remembered() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let services = internet.photos(Keys::default());
    let wide = asks("sea", Orientation::Landscape);
    let search = || photos::search(&folder.start(), &services, &wide, None).unwrap();
    internet.set(|served| served.only_first = true);
    assert_eq!(search().photos.len(), 2);
    assert!(folder.kept().is_empty());
    internet.set(|served| served.only_first = false);
    assert_eq!(search().photos.len(), 4);
    assert_eq!(folder.kept().len(), 1);
}

#[test]
fn what_is_old_is_asked_for_again() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let services = internet.clipart();
    let search = |http: &Http| {
        let found = clipart::search(http, &services, "rose", None).unwrap().found;
        http.small(&found[0].small, 96).unwrap();
        (internet.asked("/commons"), internet.asked("/small/"))
    };
    let running = folder.start();
    assert_eq!(search(&running), (1, 1));
    folder.kept().iter().for_each(|file| age(file, DAY * 29));
    assert_eq!(search(&folder.start()), (1, 1));
    // In an app that is still running, and in a new one.
    folder.kept().iter().for_each(|file| age(file, DAY * 31));
    assert_eq!(search(&running), (2, 2));
    folder.kept().iter().for_each(|file| age(file, DAY * 31));
    clipart::search(&folder.start(), &services, "tulip", None).unwrap();
    assert_eq!(folder.kept().len(), 1, "the old ones are gone, though nobody asked for them");
}

#[test]
fn a_damaged_file_is_ignored_and_made_again() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let services = internet.clipart();
    let found = |http: &Http| {
        let part = clipart::search(http, &services, "rose", None).unwrap();
        (http.small(&part.found[0].small, 96).unwrap(), part)
    };
    let first = found(&folder.start());
    let damages: [fn(&mut Vec<u8>); 4] = [
        |bytes| bytes.clear(),
        |bytes| bytes.truncate(bytes.len() / 2),
        |bytes| *bytes.last_mut().unwrap() ^= 1,
        |bytes| *bytes = b"\xff\xfe no list".to_vec(),
    ];
    for (times, damage) in damages.into_iter().enumerate() {
        assert_eq!(folder.kept().len(), 2);
        for file in folder.kept() {
            let mut bytes = fs::read(&file).unwrap();
            damage(&mut bytes);
            fs::write(&file, bytes).unwrap();
        }
        assert_eq!(found(&folder.start()), first);
        assert_eq!(internet.asked("/commons"), times + 2, "asked again once");
        assert_eq!(found(&folder.start()), first);
        assert_eq!(internet.asked("/small/"), times + 2, "and then remembered");
    }
}

#[test]
fn a_cache_that_is_too_full_loses_its_oldest() {
    let (internet, folder) = (Internet::new(), Folder::new());
    let services = internet.clipart();
    let search = |http: &Http, words: &str| {
        clipart::search(http, &services, words, None).unwrap();
        internet.asked("/commons")
    };
    let http = folder.start();
    let words = ["one", "two", "three", "four", "five", "six"];
    let mut sizes = 0;
    for (days, word) in (1..).zip(words) {
        let before = folder.kept();
        search(&http, word);
        let new = folder.kept().into_iter().find(|file| !before.contains(file)).unwrap();
        sizes += fs::metadata(&new).unwrap().len();
        // The first is the newest.
        age(&new, DAY * days);
    }
    let other = folder.0.join("cache/notes.txt");
    fs::write(&other, vec![b' '; 10_000]).unwrap();
    // Room for a little more than half of them.
    let most = sizes * 2 / 3;
    let http = folder.start_with(most);
    assert_eq!(search(&http, "one"), 6);
    assert_eq!((search(&http, "two"), search(&http, "three")), (6, 6));
    assert_eq!(search(&http, "six"), 7, "the oldest is gone");
    // It stays so while more is found.
    for more in 0..20 {
        search(&http, &format!("more {more}"));
        assert!(folder.size() - 10_000 <= most, "{} of {most}", folder.size() - 10_000);
    }
    assert!(other.is_file(), "a file that is not its own stays");
}

#[test]
fn a_folder_that_cannot_be_written_only_means_that_nothing_is_remembered() {
    let (internet, folder) = (Internet::new(), Folder::new());
    fs::write(folder.0.join("cache"), "a file, no folder").unwrap();
    let http = folder.start();
    for _ in 0..2 {
        let part = clipart::search(&http, &internet.clipart(), "rose", None).unwrap();
        http.small(&part.found[0].small, 96).unwrap();
    }
    assert_eq!((internet.asked("/commons"), internet.asked("/small/")), (2, 2));
}

/// Search for roses in the Clipart Search tab of a newly started app, until the window says this and
/// the list and its small pictures are kept.
fn roses_in_a_window(folder: &Folder, services: clipart::Services, says: &str) {
    let mut app = App::blank(Extras::none());
    app.save.folder = Some(folder.0.join("Projects"));
    app.recent = openscrap::app::recent::Recent::kept_in(folder.0.join("recent"));
    app.pictures.pictures = None;
    app.pictures.documents = Some(folder.0.clone());
    app.pictures.clipart = Clipart::new(folder.start(), services, folder.0.join("downloads"));
    let app = RefCell::new(app);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Button::Num2);
    h.run();
    h.get_by_role_and_label(Role::Tab, "Clipart Search").click();
    h.run();
    h.get_by_role(Role::TextInput).type_text("rose");
    h.run();
    h.key_press(Button::Enter);
    let end = Instant::now() + Duration::from_secs(60);
    // The list, and its two small pictures, which other threads keep.
    while h.query_by_label_contains(says).is_none() || folder.kept().len() < 3 {
        assert!(Instant::now() < end, "never: {says}");
        std::thread::sleep(Duration::from_millis(5));
        h.run();
    }
}

#[test]
fn the_window_shows_what_was_found_before_though_the_services_are_offline() {
    let (internet, folder) = (Internet::new(), Folder::new());
    roses_in_a_window(&folder, internet.clipart(), "2 found.");
    let asked = internet.asked("/");
    internet.set(|served| served.down = true);
    roses_in_a_window(&folder, internet.clipart(), "2 found.");
    assert_eq!(internet.asked("/"), asked);
}
