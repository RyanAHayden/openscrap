//! Whether there is a newer openscrap, asked of a server of the test's own: nothing here asks the
//! real GitHub. What GitHub answers is in research/updates.md.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use openscrap::update::{LATEST, Release, ReleaseFile, Releases, UpdateError};
use serde_json::{Value, json};

/// A stand-in for GitHub that answers one question, and what it was asked.
struct GitHub {
    releases: Releases,
    asked: Receiver<Vec<String>>,
}

impl GitHub {
    /// `answer` is all that is sent back. With none, the question is never answered.
    fn new(answer: Option<String>) -> GitHub {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/latest", listener.local_addr().unwrap());
        let (tell, asked) = channel();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
            let question = lines.take_while(|line| !line.is_empty()).collect();
            let _ = tell.send(question);
            match answer {
                Some(answer) => {
                    let _ = stream.write_all(answer.as_bytes());
                }
                // Holds the line until the one who asks hangs up.
                None => {
                    let _ = BufReader::new(stream).read_line(&mut String::new());
                }
            }
        });
        GitHub { releases: Releases { address, ..Releases::default() }, asked }
    }

    fn saying(status: &str, body: &str) -> GitHub {
        let length = body.len();
        GitHub::new(Some(format!(
            "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        )))
    }

    fn with(release: &Value) -> GitHub {
        GitHub::saying("200 OK", &release.to_string())
    }
}

/// A release as GitHub describes it, with the parts that openscrap reads and one that it does not.
fn release(tag: &str) -> Value {
    json!({
        "tag_name": tag,
        "draft": false,
        "prerelease": false,
        "author": {"login": "someone"},
        "html_url": format!("https://example.org/releases/{tag}"),
        "body": "### Added\n- Glitter",
        "assets": [
            {"name": "openscrap.zip", "size": 1234, "browser_download_url": "https://example.org/a.zip"},
            {"name": "SHA256SUMS.txt", "size": 99, "browser_download_url": "https://example.org/sums"},
        ],
    })
}

/// The version that is found with this tag on GitHub, by an openscrap of version `running`.
fn found(tag: &str, running: &str) -> Option<String> {
    let found = GitHub::with(&release(tag)).releases.newer_than(running);
    found.unwrap().map(|it| it.version)
}

fn is_broken(github: &GitHub) -> bool {
    matches!(github.releases.newer_than("0.2.0"), Err(UpdateError::Broken(_)))
}

#[test]
fn a_newer_release_is_given_with_its_notes_page_and_files() {
    let file = |name: &str, address: &str, size| ReleaseFile {
        name: name.into(),
        address: address.into(),
        size,
    };
    let expected = Release {
        version: "0.3.0".into(),
        notes: "### Added\n- Glitter".into(),
        page: "https://example.org/releases/v0.3.0".into(),
        files: vec![
            file("openscrap.zip", "https://example.org/a.zip", 1234),
            file("SHA256SUMS.txt", "https://example.org/sums", 99),
        ],
    };
    let github = GitHub::with(&release("v0.3.0"));
    assert_eq!(github.releases.newer_than("0.2.0"), Ok(Some(expected)));
}

#[test]
fn the_same_and_an_older_release_are_not_newer() {
    assert_eq!(found("v0.2.0", "0.2.0"), None);
    assert_eq!(found("v0.1.9", "0.2.0"), None);
    assert_eq!(found("v0.9.9", "1.0.0"), None);
}

#[test]
fn versions_are_compared_as_numbers() {
    assert_eq!(found("v0.10.0", "0.9.0").as_deref(), Some("0.10.0"));
    assert_eq!(found("v0.9.0", "0.10.0"), None);
    assert_eq!(found("v0.2.10", "0.2.9").as_deref(), Some("0.2.10"));
}

#[test]
fn drafts_and_pre_releases_never_count() {
    for mark in ["draft", "prerelease"] {
        let mut marked = release("v0.3.0");
        marked[mark] = json!(true);
        assert_eq!(GitHub::with(&marked).releases.newer_than("0.2.0"), Ok(None), "{mark}");
    }
    // One that was not marked as such, but is named so.
    assert_eq!(found("v0.3.0-preview.1", "0.2.0"), None);
}

#[test]
fn a_preview_is_told_of_the_version_it_came_before() {
    assert_eq!(found("v0.3.0", "0.3.0-preview.1").as_deref(), Some("0.3.0"));
}

#[test]
fn a_release_without_notes_counts() {
    let mut silent = release("v0.3.0");
    silent["body"] = Value::Null;
    let found = GitHub::with(&silent).releases.newer_than("0.2.0").unwrap().unwrap();
    assert_eq!(found.notes, "");
}

#[test]
fn offline_is_an_error_and_no_crash() {
    // A port that was free a moment ago: nobody listens there.
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let address = format!("http://127.0.0.1:{port}/latest");
    let releases = Releases { address, ..Releases::default() };
    assert_eq!(releases.newer_than("0.2.0"), Err(UpdateError::Offline));
}

#[test]
fn an_answer_that_never_comes_is_not_waited_for_for_ever() {
    let mut github = GitHub::new(None);
    github.releases.patience = Duration::from_millis(300);
    let start = Instant::now();
    assert_eq!(github.releases.newer_than("0.2.0"), Err(UpdateError::Offline));
    // Far more than the limit, for a computer under load. Without a limit it would never end.
    assert!(start.elapsed() < Duration::from_secs(15), "{:?}", start.elapsed());
    assert!(Releases::default().patience <= Duration::from_secs(30));
}

#[test]
fn a_busy_github_is_an_error() {
    for status in ["403 Forbidden", "429 Too Many Requests", "503 Service Unavailable"] {
        let github = GitHub::saying(status, r#"{"message": "API rate limit exceeded"}"#);
        assert_eq!(github.releases.newer_than("0.2.0"), Err(UpdateError::Busy), "{status}");
    }
}

#[test]
fn a_broken_answer_is_an_error() {
    for body in ["", "<html>Sign in to this Wi-Fi</html>", "{\"tag_name\": \"v0.3", "[]", "{}"] {
        assert!(is_broken(&GitHub::saying("200 OK", body)), "{body}");
    }
    assert!(is_broken(&GitHub::saying("404 Not Found", "{}")));
    for tag in
        ["", "0.3.0", "v0.3", "v0.3.0.1", "v0.+3.0", "v0..3", "latest", "v99999999999999999999.0.0"]
    {
        assert!(is_broken(&GitHub::with(&release(tag))), "{tag}");
    }
    for part in ["tag_name", "draft", "prerelease", "html_url", "assets"] {
        let mut without = release("v0.3.0");
        without.as_object_mut().unwrap().remove(part);
        assert!(is_broken(&GitHub::with(&without)), "{part}");
    }
}

#[test]
fn an_answer_that_is_cut_off_is_an_error() {
    let github = GitHub::new(Some("HTTP/1.1 200 OK\r\nContent-Length: 999\r\n\r\n{\"tag".into()));
    assert!(github.releases.newer_than("0.2.0").is_err());
}

/// GitHub learns that some openscrap asks, and no more: not the version, the system or the user.
#[test]
fn nothing_about_the_user_is_sent() {
    let github = GitHub::with(&release("v0.3.0"));
    github.releases.newer_than("0.2.0").unwrap();
    let mut asked = github.asked.recv().unwrap();
    assert_eq!(asked.remove(0), "GET /latest HTTP/1.1");
    for line in asked {
        let (name, value) = line.split_once(':').unwrap();
        match name.to_ascii_lowercase().as_str() {
            "user-agent" => assert_eq!(value.trim(), "openscrap"),
            "accept" => assert_eq!(value.trim(), "*/*"),
            "host" | "accept-encoding" | "connection" => {}
            _ => panic!("sent as well: {line}"),
        }
    }
}

#[test]
fn the_app_asks_github_for_openscraps_newest_release() {
    assert_eq!(LATEST, "https://api.github.com/repos/RyanAHayden/openscrap/releases/latest");
    assert_eq!(Releases::default().address, LATEST);
}
