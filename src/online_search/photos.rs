//! Photos that are free to use: those in Wikimedia Commons, or those Openverse knows when Commons
//! is too busy or has none of the shape wanted. Neither needs an account or a key. With a key of the
//! user's own, Pexels or Unsplash is asked first.

use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::cache::{Asked, COMMONS, List, OPENVERSE};
use super::clipart::{
    commons_license, commons_once, copy_of_original, largest_copy, plain, read, text, without_tags,
};
use super::waiting::Waiting;
use super::{Found, Http, License, SearchError};

/// How many photos are asked for at once: the most Openverse gives without an account.
const AT_ONCE: u64 = 20;
/// The same of Commons when only one shape is wanted, as it cannot look for shapes itself.
const TO_CHOOSE_FROM: u64 = 50;
/// How many of one shape make a part, and how often Commons is asked for them.
const ENOUGH: usize = 12;
const ASKS: u32 = 4;
/// How far Openverse goes on without an account.
const OPENVERSE_END: u64 = 240;
/// How wide the small pictures of Commons are. It only makes a few sizes.
const SMALL: &str = "250";
/// What makes an Unsplash photo a JPEG of that size.
const UNSPLASH_LARGE: &str = "fm=jpg&q=85&fit=max&w=1920&h=1920";
/// How much longer than the other a side of a square photo may be.
const NEARLY_SQUARE: f64 = 1.1;

/// The key a photo service gave the user. It is not shown when printed.
#[derive(Clone, PartialEq, Eq)]
pub struct Key(pub String);

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(..)")
    }
}

/// The user's own keys, for the services that need one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keys {
    pub pexels: Option<Key>,
    pub unsplash: Option<Key>,
}

/// Where the services are, and the keys for them.
#[derive(Debug, Clone)]
pub struct Services {
    pub commons: String,
    pub openverse: String,
    pub pexels: String,
    pub unsplash: String,
    pub keys: Keys,
}

impl Default for Services {
    fn default() -> Services {
        Services {
            commons: "https://commons.wikimedia.org/w/api.php".to_string(),
            openverse: "https://api.openverse.org/v1/images/".to_string(),
            pexels: "https://api.pexels.com/v1/search".to_string(),
            unsplash: "https://api.unsplash.com/search/photos".to_string(),
            keys: Keys::default(),
        }
    }
}

impl Services {
    /// The services in the order they are asked: the next one when one is busy.
    pub fn in_turn(&self) -> Vec<Service> {
        let keyed = [
            (Service::Pexels, self.keys.pexels.is_some()),
            (Service::Unsplash, self.keys.unsplash.is_some()),
        ];
        let keyed = keyed.into_iter().filter(|(_, has_key)| *has_key).map(|(one, _)| one);
        keyed.chain([Service::Commons, Service::Openverse]).collect()
    }

    fn address(&self, service: Service) -> &str {
        match service {
            Service::Pexels => &self.pexels,
            Service::Unsplash => &self.unsplash,
            Service::Commons => &self.commons,
            Service::Openverse => &self.openverse,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Pexels,
    Unsplash,
    Commons,
    Openverse,
}

impl Service {
    pub fn name(self) -> &'static str {
        match self {
            Service::Pexels => "Pexels",
            Service::Unsplash => "Unsplash",
            Service::Commons => COMMONS,
            Service::Openverse => OPENVERSE,
        }
    }
}

/// Which way up a photo is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    All,
    Landscape,
    Portrait,
    Square,
}

impl Orientation {
    pub const EACH: [Orientation; 4] =
        [Orientation::All, Orientation::Landscape, Orientation::Portrait, Orientation::Square];

    pub fn name(self) -> &'static str {
        match self {
            Orientation::All => "All",
            Orientation::Landscape => "Landscape",
            Orientation::Portrait => "Portrait",
            Orientation::Square => "Square",
        }
    }

    /// Whether a photo of this size is one of these.
    fn fits(self, width: u64, height: u64) -> bool {
        let (width, height) = (width as f64, height as f64);
        let (wide, tall) = (width > height * NEARLY_SQUARE, height > width * NEARLY_SQUARE);
        match self {
            Orientation::All => true,
            Orientation::Landscape => wide,
            Orientation::Portrait => tall,
            Orientation::Square => !wide && !tall && width > 0.0,
        }
    }

    /// A service's word for it, from its words for landscape, portrait and square.
    fn word(self, [landscape, portrait, square]: [&'static str; 3]) -> Option<&'static str> {
        match self {
            Orientation::All => None,
            Orientation::Landscape => Some(landscape),
            Orientation::Portrait => Some(portrait),
            Orientation::Square => Some(square),
        }
    }
}

/// What is looked for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Question {
    pub words: String,
    pub orientation: Orientation,
}

/// Where the next part of a search starts: at which photo of Commons, or which page of the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct More {
    pub service: Service,
    pub from: u64,
}

/// A photo that was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Photo {
    pub found: Found,
    /// What Unsplash wants to be asked for when the photo is used.
    used: Option<String>,
}

/// A part of what was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub photos: Vec<Photo>,
    /// Where the rest is, if there is more.
    pub more: Option<More>,
}

/// Find photos: the first part, or the one that starts at `from`.
pub fn search(
    http: &Http,
    services: &Services,
    question: &Question,
    from: Option<More>,
) -> Result<Part, SearchError> {
    search_while(http, services, question, from, &|_| true)
}

/// The same, for as long as it is wanted. `wanted` is told whether the search is waiting for a busy
/// service. Once it says no, that waiting ends, and the answer means nothing. What is remembered of
/// an earlier search is not asked for again, but a service with a key still comes first.
pub fn search_while(
    http: &Http,
    services: &Services,
    question: &Question,
    from: Option<More>,
    wanted: &dyn Fn(bool) -> bool,
) -> Result<Part, SearchError> {
    let mut waiting = Waiting::new(http, wanted);
    let Some(cache) = &http.cache else {
        return ask_services(http, services, question, from, &mut waiting);
    };
    let free = [Service::Commons, Service::Openverse];
    let starts = from.map_or(free.map(start).to_vec(), |from| vec![from]);
    let asked = |at: &More| Asked {
        kind: "photos",
        service: at.service.name(),
        words: &question.words,
        shape: question.orientation.name(),
        from: at.from,
    };
    let kept = starts.iter().filter(|at| free.contains(&at.service)).find_map(|at| {
        let List { found, more } = cache.list(&asked(at))?;
        let photos = found.into_iter().map(|found| Photo { found, used: None }).collect();
        Some(Part { photos, more: more.map(|from| More { service: at.service, from }) })
    });
    if let Some(kept) = kept {
        if from.is_none() {
            // There is something to show already, so these are not waited for.
            let mut waiting = Waiting::none(http, wanted);
            for service in services.in_turn().into_iter().filter(|one| !free.contains(one)) {
                match ask(http, services, question, start(service), &mut waiting, false) {
                    Err(why) if !is_refusal(&why) => {}
                    done => return done,
                }
            }
        }
        return Ok(kept);
    }
    let part = ask_services(http, services, question, from, &mut waiting)?;
    if waiting.cut_short || waiting.is_over(false) {
        // The next search may find more.
        return Ok(part);
    }
    let found: Vec<Found> = part.photos.iter().map(|photo| photo.found.clone()).collect();
    for at in &starts {
        // Only the service it is from keeps it, and only one that allows it.
        cache.keep_list(&asked(at), &found, part.more.map(|more| more.from));
    }
    Ok(part)
}

fn ask_services(
    http: &Http,
    services: &Services,
    question: &Question,
    from: Option<More>,
    waiting: &mut Waiting<'_>,
) -> Result<Part, SearchError> {
    match from {
        Some(at) => ask(http, services, question, at, waiting, true),
        None => first(http, services, question, waiting),
    }
}

/// The first part, from the first service that has it. When none has, one that is only busy is
/// waited for: Commons, as that is often over in seconds, or else Openverse.
fn first(
    http: &Http,
    services: &Services,
    question: &Question,
    waiting: &mut Waiting<'_>,
) -> Result<Part, SearchError> {
    let mut first = None;
    let mut busy = Vec::new();
    for service in services.in_turn() {
        let answer = ask(http, services, question, start(service), waiting, false);
        let why = match answer {
            // Another service cannot be reached either, and one that refuses the key says so.
            Err(why @ SearchError::Broken(_))
                if matches!(service, Service::Pexels | Service::Unsplash) =>
            {
                return Err(why);
            }
            Err(why @ (SearchError::Busy | SearchError::Broken(_))) => why,
            Err(why) => return Err(why),
            Ok(part) => return Ok(of_the_shape(http, services, question, part, waiting)),
        };
        let is_busy = why == SearchError::Busy;
        if waiting.is_over(is_busy) {
            return Err(why);
        }
        if is_busy {
            busy.push(service);
        }
        first.get_or_insert(why);
    }
    for service in [Service::Commons, Service::Openverse] {
        if !busy.contains(&service) || http.refusals.holds(services.address(service)) {
            continue;
        }
        if !waiting.pause() {
            break;
        }
        match ask(http, services, question, start(service), waiting, true) {
            Err(SearchError::Busy | SearchError::Broken(_)) => {}
            Err(why) => return Err(why),
            Ok(part) => return Ok(of_the_shape(http, services, question, part, waiting)),
        }
    }
    Err(first.unwrap_or(SearchError::Busy))
}

/// This first part, or that of Openverse when Commons has none of the shape wanted yet: Openverse
/// can look for shapes. Without its help, Load More goes on in Commons.
fn of_the_shape(
    http: &Http,
    services: &Services,
    question: &Question,
    part: Part,
    waiting: &mut Waiting<'_>,
) -> Part {
    let none_yet = question.orientation != Orientation::All
        && part.photos.is_empty()
        && part.more.is_some_and(|more| more.service == Service::Commons);
    if !none_yet || waiting.is_over(false) {
        return part;
    }
    let other = ask(http, services, question, start(Service::Openverse), waiting, false);
    other.ok().filter(|other| !other.photos.is_empty()).unwrap_or(part)
}

/// Where the first part of this service is.
fn start(service: Service) -> More {
    More { service, from: if service == Service::Commons { 0 } else { 1 } }
}

/// Ask this service. A part may hold nothing that is free to use or of the shape wanted, with more
/// after it: then the next is asked for too, a few times. `long`: a busy service is waited for as
/// long as a search may take, and not only until it is time to try another one.
fn ask(
    http: &Http,
    services: &Services,
    question: &Question,
    at: More,
    waiting: &mut Waiting<'_>,
    long: bool,
) -> Result<Part, SearchError> {
    let service = at.service;
    let address = services.address(service);
    let mut one = |from, long| {
        let once = || match service {
            Service::Pexels => pexels(http, services, question, from),
            Service::Unsplash => unsplash(http, services, question, from),
            Service::Commons => commons(http, services, question, from),
            Service::Openverse => openverse(http, services, question, from),
        };
        let part =
            if long { waiting.ask(address, once) } else { waiting.ask_briefly(address, once) };
        // Whether to go on asking: not when nobody wants the answer any more.
        part.map(|part| (part, !waiting.is_over(false)))
    };
    let choosing = service == Service::Commons && question.orientation != Orientation::All;
    let enough = if choosing { ENOUGH } else { 1 };
    let (mut part, mut goes_on) = one(at.from, long)?;
    for _ in 1..ASKS {
        let more = part.more.filter(|_| goes_on && part.photos.len() < enough);
        let Some(more) = more else { break };
        // Photos that are there already are not held back for long.
        match one(more.from, long && part.photos.is_empty()) {
            Ok((next, wanted)) => {
                part.photos.extend(next.photos);
                part.more = next.more;
                goes_on = wanted;
            }
            Err(why) if part.photos.is_empty() => return Err(why),
            // What there is already is shown; Load More asks for this again.
            Err(_) => {
                waiting.cut_short = true;
                break;
            }
        }
    }
    Ok(part)
}

/// Download this photo to a file in `folder`.
pub fn download(
    http: &Http,
    services: &Services,
    photo: &Photo,
    folder: &Path,
) -> Result<PathBuf, SearchError> {
    let file = http.download(&photo.found, folder)?;
    if let (Some(address), Some(key)) = (&photo.used, &services.keys.unsplash) {
        // Only counts how often the photo is used: the photo is there without it.
        let _ = http.get_once(address, &[], Some(&unsplash_key(key)));
    }
    Ok(file)
}

fn commons(
    http: &Http,
    services: &Services,
    question: &Question,
    offset: u64,
) -> Result<Part, SearchError> {
    let wanted = format!("{} filemime:image/jpeg haslicense:unrestricted", plain(&question.words));
    let count = if question.orientation == Orientation::All { AT_ONCE } else { TO_CHOOSE_FROM };
    let (count, offset) = (count.to_string(), offset.to_string());
    let query = [
        ("action", "query"),
        ("format", "json"),
        ("formatversion", "2"),
        ("generator", "search"),
        ("gsrnamespace", "6"),
        ("gsrsearch", &wanted),
        ("gsrlimit", &count),
        ("gsroffset", &offset),
        ("prop", "imageinfo"),
        ("iiprop", "url|mime|size|extmetadata"),
        ("iiextmetadatafilter", "License|LicenseShortName|Artist"),
        ("iiurlwidth", SMALL),
    ];
    let answer = commons_once(http, &services.commons, &query)?;
    let mut pages: Vec<&Value> =
        answer["query"]["pages"].as_array().into_iter().flatten().collect();
    pages.sort_by_key(|page| page["index"].as_i64());
    let photos = pages.into_iter().filter_map(|page| {
        let info = &page["imageinfo"][0];
        let width = info["width"].as_u64()?;
        if info["mime"] != "image/jpeg"
            || !question.orientation.fits(width, info["height"].as_u64()?)
        {
            return None;
        }
        let about = |name: &str| text(&info["extmetadata"][name]["value"]);
        let title = text(&page["title"])?;
        let title = title.strip_prefix("File:").unwrap_or(&title);
        let title = title.rsplit_once('.').map_or(title, |(name, _)| name);
        let original = text(&info["url"])?;
        let small = text(&info["thumburl"]).unwrap_or_else(|| original.clone());
        // Originals can be huge, and Commons soon refuses to send more of them.
        let file = largest_copy(&small, width).unwrap_or(original);
        let found = Found {
            title: title.to_string(),
            creator: about("Artist").map(|artist| without_tags(&artist)).filter(|a| !a.is_empty()),
            // What Commons calls free to use is checked again here.
            license: commons_license(about("License"), about("LicenseShortName"))?,
            source: Service::Commons.name(),
            small,
            file,
        };
        Some(Photo { found, used: None })
    });
    let photos = photos.collect();
    let more = answer["continue"]["gsroffset"].as_u64();
    Ok(Part { photos, more: more.map(|from| More { service: Service::Commons, from }) })
}

fn openverse(
    http: &Http,
    services: &Services,
    question: &Question,
    page: u64,
) -> Result<Part, SearchError> {
    let (count, number) = (AT_ONCE.to_string(), page.to_string());
    let mut query = vec![
        ("q", question.words.as_str()),
        ("license", "cc0,pdm"),
        ("category", "photograph"),
        ("page_size", &count),
        ("page", &number),
    ];
    let shape = question.orientation.word(["wide", "tall", "square"]);
    query.extend(shape.map(|shape| ("aspect_ratio", shape)));
    let answer = read(&http.get_once(&services.openverse, &query, None)?)?;
    let photos = answer["results"].as_array().into_iter().flatten().filter_map(|one| {
        let license = match one["license"].as_str()? {
            "cc0" => License::Cc0,
            "pdm" => License::PublicDomain,
            _ => return None,
        };
        let file = text(&one["url"])?;
        let found = Found {
            title: title(&one["title"]),
            creator: text(&one["creator"]),
            license,
            source: Service::Openverse.name(),
            small: text(&one["thumbnail"]).unwrap_or_else(|| file.clone()),
            // Many are from Commons, which soon refuses to send more originals.
            file: copy_of_original(&file, one["width"].as_u64()).unwrap_or(file),
        };
        Some(Photo { found, used: None })
    });
    let photos = photos.collect();
    let pages = answer["page_count"].as_u64().unwrap_or(0).min(OPENVERSE_END / AT_ONCE);
    Ok(Part { photos, more: next_page(Service::Openverse, page, page < pages) })
}

fn pexels(
    http: &Http,
    services: &Services,
    question: &Question,
    page: u64,
) -> Result<Part, SearchError> {
    let Some(Key(key)) = &services.keys.pexels else { return Err(no_key(Service::Pexels)) };
    let shape = question.orientation.word(["landscape", "portrait", "square"]);
    let answer = keyed(http, &services.pexels, question, shape, page, Service::Pexels, key)?;
    let photos = answer["photos"].as_array().into_iter().flatten().filter_map(|one| {
        let found = Found {
            title: title(&one["alt"]),
            creator: text(&one["photographer"]),
            license: License::Pexels,
            source: Service::Pexels.name(),
            small: text(&one["src"]["medium"])?,
            file: text(&one["src"]["large2x"]).or_else(|| text(&one["src"]["original"]))?,
        };
        Some(Photo { found, used: None })
    });
    let photos = photos.collect();
    let more = text(&answer["next_page"]).is_some();
    Ok(Part { photos, more: next_page(Service::Pexels, page, more) })
}

fn unsplash(
    http: &Http,
    services: &Services,
    question: &Question,
    page: u64,
) -> Result<Part, SearchError> {
    let Some(key) = &services.keys.unsplash else { return Err(no_key(Service::Unsplash)) };
    let shape = question.orientation.word(["landscape", "portrait", "squarish"]);
    let key = unsplash_key(key);
    let answer = keyed(http, &services.unsplash, question, shape, page, Service::Unsplash, &key)?;
    let photos = answer["results"].as_array().into_iter().flatten().filter_map(|one| {
        let raw = text(&one["urls"]["raw"])?;
        let and = if raw.contains('?') { '&' } else { '?' };
        let said = ["description", "alt_description"].map(|name| &one[name]);
        let found = Found {
            title: title(said.into_iter().find(|one| text(one).is_some()).unwrap_or(&Value::Null)),
            creator: text(&one["user"]["name"]),
            license: License::Unsplash,
            source: Service::Unsplash.name(),
            small: text(&one["urls"]["small"])?,
            file: format!("{raw}{and}{UNSPLASH_LARGE}"),
        };
        Some(Photo { found, used: text(&one["links"]["download_location"]) })
    });
    let photos = photos.collect();
    let more = page < answer["total_pages"].as_u64().unwrap_or(0);
    Ok(Part { photos, more: next_page(Service::Unsplash, page, more) })
}

/// Ask a service that needs a key.
fn keyed(
    http: &Http,
    address: &str,
    question: &Question,
    shape: Option<&str>,
    page: u64,
    service: Service,
    key: &str,
) -> Result<Value, SearchError> {
    let (count, page) = (AT_ONCE.to_string(), page.to_string());
    let mut query = vec![("query", question.words.as_str()), ("per_page", &count), ("page", &page)];
    query.extend(shape.map(|shape| ("orientation", shape)));
    let answer = http.get_once(address, &query, Some(key)).map_err(|why| match why {
        SearchError::Broken(why) => SearchError::Broken(format!(
            "{}: {why} Check its key in the settings file.",
            service.name()
        )),
        other => other,
    })?;
    read(&answer)
}

/// Whether the service does not want this question, as when its key is wrong. The user has to know
/// that; a service that fails for another reason may work the next time.
fn is_refusal(why: &SearchError) -> bool {
    matches!(why, SearchError::Broken(why) if why.contains("answered with error 4"))
}

fn unsplash_key(Key(key): &Key) -> String {
    format!("Client-ID {key}")
}

fn no_key(service: Service) -> SearchError {
    SearchError::Broken(format!("{} needs a key in the settings file.", service.name()))
}

fn next_page(service: Service, page: u64, more: bool) -> Option<More> {
    more.then_some(More { service, from: page + 1 })
}

/// A photo's title, in one line that is not too long.
fn title(value: &Value) -> String {
    let title = text(value).unwrap_or_else(|| "Photo".to_string());
    title.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_is_wide_tall_or_nearly_square() {
        let of = |width, height| {
            let mut each = Orientation::EACH.into_iter().skip(1);
            each.find(|one| one.fits(width, height)).unwrap()
        };
        assert_eq!(of(300, 200), Orientation::Landscape);
        assert_eq!(of(200, 300), Orientation::Portrait);
        assert_eq!(of(1050, 1000), Orientation::Square);
        assert_eq!(of(1000, 1050), Orientation::Square);
        assert!(Orientation::All.fits(1, 9));
    }

    #[test]
    fn a_key_is_not_printed() {
        let keys = Keys { pexels: Some(Key("secret".to_string())), unsplash: None };
        assert!(!format!("{keys:?}").contains("secret"));
    }
}
