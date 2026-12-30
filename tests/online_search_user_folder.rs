//! Where the app itself keeps what Clipart Search and Stock Photo Search found: this system's own
//! place for it, as research/online-search.md says. The app is told that the user's folders are
//! elsewhere, so the user's own cache is not touched. That needs a program of its own, so the test
//! starts itself again.

use std::fs;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;

use openscrap::online_search::{Http, clipart, photos};

const NAME: &str = "what_was_found_is_kept_in_this_systems_own_folder_for_it";
/// Set in the program that searches: the address of the services.
const SERVICES: &str = "OPENSCRAP_TEST_SERVICES";

/// The user's folder as the system names it to programs, and the cache's place in it.
#[cfg(windows)]
const PLACES: [(&str, &str); 1] = [("LOCALAPPDATA", "openscrap/cache/online-search")];
#[cfg(target_os = "macos")]
const PLACES: [(&str, &str); 1] = [("HOME", "Library/Caches/openscrap/online-search")];
#[cfg(not(any(windows, target_os = "macos")))]
const PLACES: [(&str, &str); 2] =
    [("HOME", ".cache/openscrap/online-search"), ("XDG_CACHE_HOME", "openscrap/online-search")];

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn what_was_found_is_kept_in_this_systems_own_folder_for_it() {
    if let Ok(services) = std::env::var(SERVICES) {
        return search(&services);
    }
    for (variable, place) in PLACES {
        // A space and an é, as user names have them.
        let name = format!("openscrap user é {variable} {}", std::process::id());
        let user = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&user.0).unwrap();
        let kept = user.0.join(place);

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn({
            let address = address.clone();
            // Two lists, and the small picture that is in both. Then nothing answers any more.
            move || (0..3).for_each(|_| answer(listener.accept().unwrap().0, &address))
        });
        searches_as(variable, &user.0, &address);
        server.join().unwrap();
        println!("{variable}: kept in {}", kept.display());
        assert_eq!(files(&kept), 3, "two lists and the small picture, in {}", kept.display());
        only_for_the_user(&kept);

        // A new start, with the services gone.
        searches_as(variable, &user.0, &address);
        assert_eq!(files(&kept), 3);
    }
}

/// Start this test again as the program that searches, for a user whose folder is this one.
fn searches_as(variable: &str, user: &Path, services: &str) {
    let done = Command::new(std::env::current_exe().unwrap())
        .args([NAME, "--exact", "--nocapture"])
        .env_remove("XDG_CACHE_HOME")
        .env(variable, user)
        .env(SERVICES, services)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&done.stdout) + String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success() && said.contains("1 passed"), "{said}");
}

/// What the app does for a search, with what it asks with.
fn search(services: &str) {
    let at = |path: &str| format!("{services}/{path}");
    let http = Http::of_app();
    let services = clipart::Services { commons: at("commons"), openverse: at("openverse") };
    let part = clipart::search(&http, &services, "flower", None).unwrap();
    assert_eq!(part.found.len(), 1);
    http.small(&part.found[0].small, 96).unwrap();

    let http = Http::of_app();
    let services = photos::Services {
        commons: at("commons"),
        openverse: at("openverse"),
        pexels: at("pexels"),
        unsplash: at("unsplash"),
        keys: photos::Keys::default(),
    };
    let asked =
        photos::Question { words: "flower".to_string(), orientation: photos::Orientation::All };
    let part = photos::search(&http, &services, &asked, None).unwrap();
    assert_eq!(part.photos.len(), 1);
    http.small(&part.photos[0].found.small, 96).unwrap();
}

fn files(folder: &Path) -> usize {
    fs::read_dir(folder).map_or(0, Iterator::count)
}

#[cfg(unix)]
fn only_for_the_user(folder: &Path) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(fs::metadata(folder).unwrap().permissions().mode() & 0o777, 0o700);
}

/// Windows gives a new folder the rights of the one it is in, and the user's own is the user's.
#[cfg(not(unix))]
fn only_for_the_user(_: &Path) {}

/// Answer one request as Wikimedia Commons, with one picture, and close.
fn answer(mut stream: TcpStream, address: &str) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
    let first = lines.next().unwrap();
    // The rest is read too: closing before that would cut the answer off.
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    // Only photos are asked for as JPEG.
    let kind = if first.contains("jpeg") { "image/jpeg" } else { "image/png" };
    let body = if first.contains("/commons") {
        format!(
            r#"{{"query":{{"pages":[{{"title":"File:Flower.png","index":1,"imageinfo":[{{
            "width":3000,"height":2000,"url":"{address}/full.png","thumburl":"{address}/small.png",
            "mime":"{kind}","extmetadata":{{"License":{{"value":"cc0"}}}}}}]}}]}}}}"#
        )
        .into_bytes()
    } else {
        let mut bytes = Cursor::new(Vec::new());
        let picture = image::RgbaImage::from_pixel(250, 125, image::Rgba([220, 30, 40, 255]));
        picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    };
    let head =
        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body)).unwrap();
}
