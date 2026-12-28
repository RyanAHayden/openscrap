//! The Stock Photo Search against the real Pexels and Unsplash. These tests use the internet, and two
//! of them a key of the user's own, so they only run when asked for:
//!
//! `PEXELS_KEY=... cargo test --test stock_photo_live -- --ignored pexels`
//! `UNSPLASH_KEY=... cargo test --test stock_photo_live -- --ignored unsplash`
//! `cargo test --test stock_photo_live -- --ignored wrong_key`
//!
//! Without its key a test fails, so that it is never taken for one that passed.

use std::path::PathBuf;

use openscrap::online_search::photos::{
    Key, Keys, Orientation, Question, Service, Services, download, search,
};
use openscrap::online_search::{Http, License, SearchError};

fn with(pexels: Option<&str>, unsplash: Option<&str>) -> Services {
    let key = |text: Option<&str>| text.map(|text| Key(text.to_string()));
    let keys = Keys { pexels: key(pexels), unsplash: key(unsplash) };
    Services { keys, ..Services::default() }
}

fn beach(orientation: Orientation) -> Question {
    Question { words: "beach".to_string(), orientation }
}

/// The key in this variable. It is never printed.
fn key(variable: &str) -> String {
    let key = std::env::var(variable).unwrap_or_default().trim().to_string();
    assert!(!key.is_empty(), "put a real key in {variable}");
    key
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Search, load more, look for each shape, and download a photo.
fn all_of(service: Service, license: License, services: &Services) {
    let http = Http::default();
    let first = search(&http, services, &beach(Orientation::All), None).unwrap();
    println!("{}: {} photos", service.name(), first.photos.len());
    assert!(first.photos.len() > 10);
    for photo in &first.photos {
        // Another service would answer in place of one that is busy.
        assert_eq!(photo.found.source, service.name());
        assert_eq!(photo.found.license, license);
        assert!(photo.found.creator.is_some(), "{:?}", photo.found);
    }

    let more = first.more.expect("there are more beaches than one part");
    assert_eq!(more.service, service);
    let next = search(&http, services, &beach(Orientation::All), Some(more)).unwrap();
    println!("Load More: {} photos", next.photos.len());
    assert!(!next.photos.is_empty());
    assert!(next.photos.iter().any(|one| !first.photos.contains(one)));

    for shape in [Orientation::Landscape, Orientation::Portrait, Orientation::Square] {
        let part = search(&http, services, &beach(shape), None).unwrap();
        let photo = part.photos.first().expect("a beach of each shape");
        assert_eq!(photo.found.source, service.name());
        let small = http.small(&photo.found.small, 250).unwrap();
        let (width, height) = small.dimensions();
        println!("{}: {} photos, first {width} x {height}", shape.name(), part.photos.len());
        // The services have their own idea of nearly square.
        let sides = f64::from(width) / f64::from(height);
        match shape {
            Orientation::Landscape => assert!(sides > 1.0),
            Orientation::Portrait => assert!(sides < 1.0),
            _ => assert!((0.75..1.34).contains(&sides)),
        }
    }

    let name = format!("openscrap-live-{}-{}", service.name(), std::process::id());
    let folder = Folder(std::env::temp_dir().join(name));
    let file = download(&http, services, &first.photos[0], &folder.0).unwrap();
    let (width, height) = image::image_dimensions(&file).unwrap();
    println!("downloaded: {width} x {height}");
    assert!(width.max(height) >= 1000, "too small for a page: {width} x {height}");
}

#[test]
#[ignore = "needs the internet and a Pexels key"]
fn pexels_finds_photos_with_a_real_key() {
    let services = with(Some(&key("PEXELS_KEY")), None);
    all_of(Service::Pexels, License::Pexels, &services);
}

#[test]
#[ignore = "needs the internet and an Unsplash key"]
fn unsplash_finds_photos_with_a_real_key() {
    let services = with(None, Some(&key("UNSPLASH_KEY")));
    all_of(Service::Unsplash, License::Unsplash, &services);
}

#[test]
#[ignore = "needs the internet"]
fn a_wrong_key_is_said_by_both_services() {
    for (service, services) in [
        (Service::Pexels, with(Some("not-a-key"), None)),
        (Service::Unsplash, with(None, Some("not-a-key"))),
    ] {
        let why = search(&Http::default(), &services, &beach(Orientation::All), None).unwrap_err();
        println!("{why}");
        let expected = format!(
            "{}: It answered with error 401. Check its key in the settings file.",
            service.name()
        );
        assert_eq!(why, SearchError::Broken(expected));
    }
}
