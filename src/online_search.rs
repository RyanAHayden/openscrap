//! Pictures from the internet that are free to use: what every search of them shares. Asking the
//! services, reading what they send, and saving a picture for the page.
//!
//! Everything here waits for the network, so the app calls it from threads of its own. Which
//! services are asked, and why, is in `research/online-search.md`.

use std::fmt;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use image::{ImageFormat, RgbaImage};
use resvg::{tiny_skia, usvg};

pub mod cache;
pub mod clipart;
pub mod photos;
mod waiting;

/// How often a service that is busy is asked for a picture.
const TRIES: u32 = 5;
/// The most bytes of a picture that are read.
const LARGEST: u64 = 40 * 1024 * 1024;
/// The longest side, in pixels, of the picture made from a drawing (SVG), which has no size of its
/// own that matters.
const DRAWING_SIDE: u32 = 1024;
/// What the services see as the program that asks. It names neither the app nor its user.
const USER_AGENT: &str = "clipart-search/1.0";

/// Why a search or a download failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    /// The service cannot be reached.
    Offline,
    /// The service takes no more questions now.
    Busy,
    /// The service or the picture is not as it should be.
    Broken(String),
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SearchError::Offline => f.write_str(
                "The online search cannot be reached.\nCheck the internet connection and try again.",
            ),
            SearchError::Busy => {
                f.write_str("The online search is busy.\nWait a moment and try again.")
            }
            SearchError::Broken(why) => write!(f, "The online search did not work.\n{why}"),
        }
    }
}

impl std::error::Error for SearchError {}

/// Why a picture may be used freely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum License {
    /// Its maker gave up all rights.
    Cc0,
    /// Nobody has rights in it.
    PublicDomain,
    /// These services let anyone use their photos, with no name beside them.
    Pexels,
    Unsplash,
}

impl License {
    /// The few letters on the picture.
    pub fn badge(self) -> &'static str {
        match self {
            License::Cc0 => "CC0",
            License::PublicDomain => "PD",
            License::Pexels => "Pexels",
            License::Unsplash => "Unsplash",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            License::Cc0 => "CC0 (no rights reserved)",
            License::PublicDomain => "Public domain",
            License::Pexels => "Pexels License (free to use)",
            License::Unsplash => "Unsplash License (free to use)",
        }
    }
}

/// A picture that was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub title: String,
    pub creator: Option<String>,
    pub license: License,
    /// The website it is from.
    pub source: &'static str,
    /// Where its small picture is, and the picture itself.
    pub small: String,
    pub file: String,
}

/// Asks the services. Its copies share their connections.
#[derive(Debug, Clone)]
pub struct Http {
    agent: ureq::Agent,
    /// How long to wait before a busy service is asked again.
    pub pause: Duration,
    /// The services that are not asked for now.
    refusals: waiting::Refusals,
    /// How many searches the services still allow today.
    searches_left: waiting::SearchesLeft,
    /// Where what was found is kept, if it is.
    cache: Option<cache::Cache>,
}

impl Default for Http {
    fn default() -> Http {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent(USER_AGENT)
            .build();
        Http {
            agent: config.into(),
            pause: Duration::from_secs(2),
            refusals: waiting::Refusals::default(),
            searches_left: waiting::SearchesLeft::default(),
            cache: None,
        }
    }
}

impl Http {
    /// The app's: it remembers what was found, also after a new start.
    pub fn of_app() -> Http {
        Http { cache: cache::Cache::of_user(), ..Http::default() }
    }

    /// The same, but it remembers what was found in this place.
    pub fn remembering(self, cache: cache::Cache) -> Http {
        Http { cache: Some(cache), ..self }
    }

    /// What is at this address. A busy service is asked again a few times.
    pub fn get(&self, address: &str, query: &[(&str, &str)]) -> Result<Vec<u8>, SearchError> {
        self.patiently(address, || self.get_once(address, query, None))
    }

    /// Ask once, or not at all when the service said that it takes no more questions for a long
    /// time. `key` is for the services that want one, and goes to no other address.
    fn get_once(
        &self,
        address: &str,
        query: &[(&str, &str)],
        key: Option<&str>,
    ) -> Result<Vec<u8>, SearchError> {
        if self.refusals.holds(address) {
            return Err(SearchError::Busy);
        }
        let mut request = self.agent.get(address).query_pairs(query.iter().copied());
        if let Some(key) = key {
            request = request.header("Authorization", key);
        }
        let mut answer = request.call().map_err(failure)?;
        let said = |name: &str| answer.headers().get(name).and_then(|it| it.to_str().ok());
        // An answer with an age was kept on the way: its number is an old one.
        if said("age").is_none_or(|age| age.trim() == "0")
            && let Some(left) = said("x-ratelimit-available-anon_search")
        {
            self.searches_left.note(address, left);
        }
        match answer.status().as_u16() {
            200 => {}
            429 => {
                self.refusals.note(address, said("retry-after").unwrap_or_default());
                return Err(SearchError::Busy);
            }
            503 => return Err(SearchError::Busy),
            other => return Err(SearchError::Broken(format!("It answered with error {other}."))),
        }
        answer.body_mut().with_config().limit(LARGEST).read_to_vec().map_err(failure)
    }

    /// Do this again while the service is busy, but not for ever.
    fn patiently<T>(
        &self,
        address: &str,
        ask: impl Fn() -> Result<T, SearchError>,
    ) -> Result<T, SearchError> {
        for _ in 1..TRIES {
            match ask() {
                Err(SearchError::Busy) if !self.refusals.holds(address) => {
                    std::thread::sleep(self.pause);
                }
                done => return done,
            }
        }
        ask()
    }

    /// The small picture at this address, `side` pixels at most each way. One that is remembered is
    /// not asked for again.
    pub fn small(&self, address: &str, side: u32) -> Result<RgbaImage, SearchError> {
        if let Some(kept) = self.cache.as_ref().and_then(|cache| cache.small(address, side)) {
            return Ok(kept);
        }
        let picture = self.small_from_service(address, side)?;
        if let Some(cache) = &self.cache {
            cache.keep_small(address, side, &picture);
        }
        Ok(picture)
    }

    fn small_from_service(&self, address: &str, side: u32) -> Result<RgbaImage, SearchError> {
        let bytes = self.get(address, &[])?;
        if is_drawing(&bytes) {
            return draw(&bytes, side);
        }
        let picture = image::load_from_memory(&bytes).map_err(unreadable)?;
        let fits = picture.width() <= side && picture.height() <= side;
        Ok(if fits { picture } else { picture.thumbnail(side, side) }.into_rgba8())
    }

    /// Download this picture to a file in `folder`, named after its title. A drawing is made into
    /// a PNG, as pages show no drawings. One that is there already is not downloaded again.
    pub fn download(&self, found: &Found, folder: &Path) -> Result<PathBuf, SearchError> {
        // A folder for each address: two pictures may have the same title.
        let mut hash = DefaultHasher::new();
        found.file.hash(&mut hash);
        let folder = folder.join(format!("{:016x}", hash.finish()));
        let name = file_name(&found.title);
        let ends = [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::Gif];
        let named = |format: ImageFormat| {
            folder.join(format!("{name}.{}", format.extensions_str().first().unwrap_or(&"png")))
        };
        if let Some(there) = ends.map(named).into_iter().find(|file| file.is_file()) {
            return Ok(there);
        }
        let bytes = self.get(&found.file, &[])?;
        let unsaved = |why: &dyn fmt::Display| {
            SearchError::Broken(format!("The picture could not be saved: {why}"))
        };
        fs::create_dir_all(&folder).map_err(|why| unsaved(&why))?;
        // Under another name until it is whole.
        let part = folder.join("part");
        let format = if is_drawing(&bytes) {
            let picture = draw(&bytes, DRAWING_SIDE)?;
            picture.save_with_format(&part, ImageFormat::Png).map_err(|why| unsaved(&why))?;
            ImageFormat::Png
        } else {
            let format = image::guess_format(&bytes).map_err(unreadable)?;
            if !ends.contains(&format) {
                return Err(unreadable("not a PNG, JPEG or GIF"));
            }
            image::load_from_memory_with_format(&bytes, format).map_err(unreadable)?;
            fs::write(&part, &bytes).map_err(|why| unsaved(&why))?;
            format
        };
        let file = named(format);
        fs::rename(&part, &file).map_err(|why| unsaved(&why))?;
        Ok(file)
    }
}

fn failure(why: ureq::Error) -> SearchError {
    match why {
        ureq::Error::Io(_)
        | ureq::Error::Timeout(_)
        | ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed => SearchError::Offline,
        other => SearchError::Broken(other.to_string()),
    }
}

fn unreadable(why: impl fmt::Display) -> SearchError {
    SearchError::Broken(format!("The picture cannot be read: {why}"))
}

/// Whether this is an SVG and not a picture of pixels.
fn is_drawing(bytes: &[u8]) -> bool {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    let start = start.trim_start_matches('\u{feff}').trim_start();
    start.starts_with('<')
        && (start.contains("<svg") || String::from_utf8_lossy(bytes).contains("<svg"))
}

/// Draw an SVG, its longest side this many pixels.
fn draw(svg: &[u8], side: u32) -> Result<RgbaImage, SearchError> {
    /// Looks for the system's fonts once, when a drawing with text is met.
    static FONTS: LazyLock<usvg::FontdbResolver> = LazyLock::new(usvg::FontdbResolver::system);
    let mut resolvers = usvg::Resolvers { font: &*FONTS, ..Default::default() };
    // A drawing from the internet may not show files of this computer.
    resolvers.image_href.resolve_string = Box::new(|_, _, _| None);
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default(), &resolvers);
    let tree = tree.map_err(unreadable)?;
    let size = tree.size();
    let scale = side as f32 / size.width().max(size.height());
    let pixels = |length: f32| ((length * scale).round() as u32).clamp(1, side);
    let (width, height) = (pixels(size.width()), pixels(size.height()));
    let mut canvas =
        tiny_skia::Pixmap::new(width, height).ok_or_else(|| unreadable("it has no size"))?;
    let scaled = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, scaled, &mut canvas.as_mut());
    let pixels = canvas.pixels().iter().flat_map(|pixel| {
        let pixel = pixel.demultiply();
        [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]
    });
    RgbaImage::from_raw(width, height, pixels.collect()).ok_or_else(|| unreadable("no pixels"))
}

/// A file's name for this title, without its ending: nothing in it that a system cannot have.
fn file_name(title: &str) -> String {
    let safe = |one: char| if one.is_alphanumeric() || " -_".contains(one) { one } else { '_' };
    let name: String = title.chars().map(safe).take(60).collect();
    let name = name.trim();
    if name.is_empty() { "clipart".to_string() } else { name.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_makes_a_safe_file_name() {
        assert_eq!(file_name("Red flower 01"), "Red flower 01");
        assert_eq!(file_name("../a\\b:c?"), "___a_b_c_");
        assert_eq!(file_name("  "), "clipart");
        assert_eq!(file_name(&"花".repeat(200)).chars().count(), 60);
    }

    #[test]
    fn a_drawing_keeps_its_shape_and_what_is_see_through() {
        let svg = br##"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg" width="20"
            height="10"><rect width="10" height="10" fill="#f00"/></svg>"##;
        assert!(is_drawing(svg) && !is_drawing(b"\x89PNG<svg"));
        let picture = draw(svg, 200).unwrap();
        assert_eq!(picture.dimensions(), (200, 100));
        assert_eq!(picture.get_pixel(50, 50).0, [255, 0, 0, 255]);
        assert_eq!(picture.get_pixel(150, 50).0[3], 0);
    }

    #[test]
    fn a_drawing_shows_no_file_of_this_computer() {
        let file = std::env::temp_dir().join(format!("openscrap-href-{}.png", std::process::id()));
        RgbaImage::from_pixel(10, 10, image::Rgba([0, 0, 255, 255])).save(&file).unwrap();
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><image href="{}"
            width="10" height="10"/></svg>"#,
            file.display()
        );
        let picture = draw(svg.as_bytes(), 10).unwrap();
        fs::remove_file(&file).unwrap();
        assert!(picture.pixels().all(|pixel| pixel.0[3] == 0));
    }
}
