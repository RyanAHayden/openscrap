//! Clipart that is free to use: drawings in Wikimedia Commons, or those Openverse knows when
//! Commons is too busy. Neither needs an account or a key.

use std::time::Duration;

use serde_json::Value;

use super::cache::{Asked, COMMONS, List, OPENVERSE};
use super::waiting::{Coming, Waiting};
use super::{Found, Http, License, SearchError};

/// How many pictures are asked for at once: the most Openverse gives without an account.
const AT_ONCE: u64 = 20;
/// How far Openverse goes on without an account.
const OPENVERSE_END: u64 = 240;
/// How wide the small pictures are. Commons only makes a few sizes.
const SMALL: &str = "250";
/// The same in the address of a small picture, and what stands there for one to put on a page.
const SMALL_PART: &str = "/250px-";
const LARGE_PART: &str = "/960px-";
/// How wide the copies are that Commons makes of its photos and other pictures of pixels.
const COPIES: [u64; 6] = [1920, 1280, 960, 500, 330, 250];
/// The longest name, in bytes, that a copy surely has in its address. Commons shortens longer ones.
const LONGEST_NAME: usize = 160;
/// Where the files of Commons are, and the pictures it makes of its drawings.
const ORIGINALS: &str = "https://upload.wikimedia.org/wikipedia/commons/";
const RENDERINGS: &str = "https://thumb.wikimedia.org/wikipedia/commons/thumb/";

/// Where the services are.
#[derive(Debug, Clone)]
pub struct Services {
    pub commons: String,
    pub openverse: String,
}

impl Default for Services {
    fn default() -> Services {
        Services {
            commons: "https://commons.wikimedia.org/w/api.php".to_string(),
            openverse: "https://api.openverse.org/v1/images/".to_string(),
        }
    }
}

/// Where the next part of a search starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum More {
    Commons(u64),
    Openverse(u64),
}

/// Where the first part is, of each service.
const STARTS: [More; 2] = [More::Commons(0), More::Openverse(1)];

impl More {
    /// What is asked for here, as it is remembered.
    fn asked(self, words: &str) -> Asked<'_> {
        let (service, from) = match self {
            More::Commons(from) => (COMMONS, from),
            More::Openverse(from) => (OPENVERSE, from),
        };
        Asked { kind: "clipart", service, words, shape: "", from }
    }

    /// The same service, from here on.
    fn at(self, from: u64) -> More {
        match self {
            More::Commons(_) => More::Commons(from),
            More::Openverse(_) => More::Openverse(from),
        }
    }

    fn from(self) -> u64 {
        match self {
            More::Commons(from) | More::Openverse(from) => from,
        }
    }
}

/// A part of what was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub found: Vec<Found>,
    /// Where the rest is, if there is more.
    pub more: Option<More>,
}

/// Find clipart for these words: the first part, or the one that starts at `from`.
pub fn search(
    http: &Http,
    services: &Services,
    words: &str,
    from: Option<More>,
) -> Result<Part, SearchError> {
    search_while(http, services, words, from, &|_| true)
}

/// The same, for as long as it is wanted. `wanted` is told whether the search is waiting for a busy
/// service. Once it says no, that waiting ends, and the answer means nothing. What is remembered of
/// an earlier search is not asked for again.
pub fn search_while(
    http: &Http,
    services: &Services,
    words: &str,
    from: Option<More>,
    wanted: &dyn Fn(bool) -> bool,
) -> Result<Part, SearchError> {
    let Some(cache) = &http.cache else { return ask(http, services, words, from, wanted) };
    let starts = from.map_or(STARTS.to_vec(), |from| vec![from]);
    let kept = |at: &More| {
        let List { found, more } = cache.list(&at.asked(words))?;
        Some(Part { found, more: more.map(|more| at.at(more)) })
    };
    if let Some(part) = starts.iter().find_map(kept) {
        return Ok(part);
    }
    let part = ask(http, services, words, from, wanted)?;
    for asked in starts.iter().map(|at| at.asked(words)) {
        // Only the service it is from keeps it.
        cache.keep_list(&asked, &part.found, part.more.map(More::from));
    }
    Ok(part)
}

fn ask(
    http: &Http,
    services: &Services,
    words: &str,
    from: Option<More>,
    wanted: &dyn Fn(bool) -> bool,
) -> Result<Part, SearchError> {
    let mut waiting = Waiting::new(http, wanted);
    let mut at = from;
    loop {
        let part = match at {
            Some(More::Openverse(page)) => {
                waiting.ask(&services.openverse, || openverse(http, services, words, page))?
            }
            Some(More::Commons(offset)) => {
                waiting.ask(&services.commons, || commons(http, services, words, offset))?
            }
            None => first(http, services, words, &mut waiting)?,
        };
        // A part may hold nothing that is free to use, with more after it.
        let last = !part.found.is_empty() || part.more.is_none() || part.more == at;
        if last || waiting.is_over(false) {
            return Ok(part);
        }
        at = part.more;
    }
}

/// What Openverse is asked beside a busy Commons, once in a search.
#[derive(Default)]
struct Beside {
    asked: bool,
    coming: Option<Coming<Part>>,
    /// It answered, but found nothing.
    nothing: Option<Part>,
    found: Option<Part>,
    /// It does not work, and not because it is busy: asking again would only cost a search.
    failed: bool,
}

impl Beside {
    fn ask(&mut self, http: &Http, services: &Services, words: &str) {
        self.asked = true;
        let (http, services, words) = (http.clone(), services.clone(), words.to_string());
        self.coming = Some(Coming::of(move || openverse(&http, &services, &words, 1)));
    }

    fn take(&mut self, answer: Result<Part, SearchError>) {
        self.coming = None;
        match answer {
            Ok(part) if part.found.is_empty() => self.nothing = Some(part),
            Ok(part) => self.found = Some(part),
            Err(why) => self.failed = why != SearchError::Busy,
        }
    }

    /// Whether it has found something by now.
    fn has_found(&mut self) -> bool {
        let answer = self.coming.as_ref().and_then(|coming| coming.within(Duration::ZERO));
        if let Some(answer) = answer {
            self.take(answer);
        }
        self.found.is_some()
    }
}

/// The first part: from Commons, or from Openverse when Commons does not work. When Commons stays
/// busy, Openverse is asked too, and the first answer is taken: that of Commons also when it finds
/// nothing. When both are busy, Commons is waited for, as that is often over in seconds.
fn first(
    http: &Http,
    services: &Services,
    words: &str,
    waiting: &mut Waiting<'_>,
) -> Result<Part, SearchError> {
    let mut beside = Beside::default();
    loop {
        let own = {
            let (http, services, words) = (http.clone(), services.clone(), words.to_string());
            Coming::of(move || commons(&http, &services, &words, 0))
        };
        let why = match waiting.wait_for(&own, || beside.has_found()) {
            Some(Err(why @ (SearchError::Busy | SearchError::Broken(_)))) => why,
            Some(done) => return done,
            // Openverse was first, or the search is not wanted any more.
            None => return beside.found.ok_or(SearchError::Busy),
        };
        if waiting.is_over(why == SearchError::Busy) {
            return Err(why);
        }
        if why != SearchError::Busy || http.refusals.holds(&services.commons) {
            // Waiting for Commons is no use.
            if let Some(coming) = &beside.coming
                && let Some(answer) = waiting.wait_for(coming, || false)
            {
                beside.take(answer);
            }
            if let Some(part) = beside.found.or(beside.nothing) {
                return Ok(part);
            }
            if beside.failed || waiting.is_over(why == SearchError::Busy) {
                return Err(why);
            }
            let other = || openverse(http, services, words, 1);
            return waiting.ask(&services.openverse, other).map_err(|_| why);
        }
        // Commons may know what Openverse does not, but is not waited for much longer then.
        if waiting.is_long()
            && let Some(part) = beside.nothing.take()
        {
            return Ok(part);
        }
        if !beside.asked && waiting.is_time_for(&services.openverse) {
            beside.ask(http, services, words);
        }
        if !waiting.pause_unless(|| beside.has_found()) {
            return Err(why);
        }
        if let Some(part) = beside.found.take() {
            return Ok(part);
        }
    }
}

pub(super) fn read(answer: &[u8]) -> Result<Value, SearchError> {
    serde_json::from_slice(answer)
        .map_err(|why| SearchError::Broken(format!("Its answer cannot be read: {why}")))
}

pub(super) fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::trim).filter(|text| !text.is_empty()).map(str::to_string)
}

/// What Commons answers, asked once. It says inside its answer that it is busy.
pub(super) fn commons_once(
    http: &Http,
    address: &str,
    query: &[(&str, &str)],
) -> Result<Value, SearchError> {
    let answer = read(&http.get_once(address, query, None)?)?;
    match answer["error"]["code"].as_str() {
        None => Ok(answer),
        Some(code) if code.contains("too-busy") || code == "ratelimited" => Err(SearchError::Busy),
        Some(code) => Err(SearchError::Broken(format!("It answered with error {code}."))),
    }
}

/// The license of a file in Commons, from its code and short name, if the file is free to use.
pub(super) fn commons_license(code: Option<String>, short: Option<String>) -> Option<License> {
    let [code, short] = [code, short].map(|one| one.unwrap_or_default().to_lowercase());
    if code == "cc0" || short == "cc0" {
        Some(License::Cc0)
    } else if short == "public domain" || short.starts_with("pdm") {
        Some(License::PublicDomain)
    } else {
        None
    }
}

fn commons(
    http: &Http,
    services: &Services,
    words: &str,
    offset: u64,
) -> Result<Part, SearchError> {
    let wanted = format!("{} filetype:drawing haslicense:unrestricted", plain(words));
    let (count, offset) = (AT_ONCE.to_string(), offset.to_string());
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
    let found = pages.into_iter().filter_map(|page| {
        let info = &page["imageinfo"][0];
        let about = |name: &str| text(&info["extmetadata"][name]["value"]);
        // What Commons calls free to use is checked again here.
        let license = commons_license(about("License"), about("LicenseShortName"))?;
        let kinds = ["image/svg+xml", "image/png", "image/jpeg", "image/gif"];
        info["mime"].as_str().filter(|kind| kinds.contains(kind))?;
        let title = text(&page["title"])?;
        let title = title.strip_prefix("File:").unwrap_or(&title);
        let title = title.rsplit_once('.').map_or(title, |(name, _)| name);
        let original = text(&info["url"])?;
        let small = text(&info["thumburl"]).unwrap_or_else(|| original.clone());
        // Commons soon refuses to send more originals, but not the pictures it makes of them.
        let copy = if info["mime"] != "image/svg+xml" {
            info["width"].as_u64().and_then(|width| largest_copy(&small, width))
        } else {
            small.contains(SMALL_PART).then(|| small.replacen(SMALL_PART, LARGE_PART, 1))
        };
        let file = copy.unwrap_or(original);
        Some(Found {
            title: title.to_string(),
            creator: about("Artist").map(|artist| without_tags(&artist)).filter(|a| !a.is_empty()),
            license,
            source: COMMONS,
            small,
            file,
        })
    });
    let more = answer["continue"]["gsroffset"].as_u64().map(More::Commons);
    Ok(Part { found: found.collect(), more })
}

fn openverse(
    http: &Http,
    services: &Services,
    words: &str,
    page: u64,
) -> Result<Part, SearchError> {
    let (count, number) = (AT_ONCE.to_string(), page.to_string());
    let query = [
        ("q", words),
        ("license", "cc0,pdm"),
        ("category", "illustration"),
        ("page_size", &count),
        ("page", &number),
    ];
    let answer = read(&http.get_once(&services.openverse, &query, None)?)?;
    let found = answer["results"].as_array().into_iter().flatten().filter_map(|one| {
        let license = match one["license"].as_str()? {
            "cc0" => License::Cc0,
            "pdm" => License::PublicDomain,
            _ => return None,
        };
        let mut file = text(&one["url"])?;
        // Openverse has no small pictures of drawings, but most are from Commons, which has.
        let drawing = one["filetype"] == "svg" || file.to_lowercase().ends_with(".svg");
        let mut small = text(&one["thumbnail"]).filter(|_| !drawing);
        if let Some(rendering) = rendering(&file).filter(|_| drawing) {
            file = rendering.replacen(SMALL_PART, LARGE_PART, 1);
            small = Some(rendering);
        } else if let Some(copy) = copy_of_original(&file, one["width"].as_u64()) {
            file = copy;
        }
        Some(Found {
            title: text(&one["title"]).unwrap_or_else(|| "Clipart".to_string()),
            creator: text(&one["creator"]),
            license,
            source: OPENVERSE,
            small: small.unwrap_or_else(|| file.clone()),
            file,
        })
    });
    let pages = answer["page_count"].as_u64().unwrap_or(0).min(OPENVERSE_END / AT_ONCE);
    let more = (page < pages).then_some(More::Openverse(page + 1));
    Ok(Part { found: found.collect(), more })
}

/// The small picture Commons makes of this drawing of its own.
fn rendering(original: &str) -> Option<String> {
    let path = original.strip_prefix(ORIGINALS)?;
    let name = path.rsplit('/').next()?;
    Some(format!("{RENDERINGS}{path}{SMALL_PART}{name}.png"))
}

/// The largest copy Commons has of a picture this wide, from the address of its small one. None is
/// wider than the picture. Without one, there is only the original.
pub(super) fn largest_copy(small: &str, width: u64) -> Option<String> {
    let copy = COPIES.into_iter().find(|copy| *copy <= width)?;
    small.contains(SMALL_PART).then(|| small.replacen(SMALL_PART, &format!("/{copy}px-"), 1))
}

/// The same for a picture of pixels of which only the address in Commons is known.
pub(super) fn copy_of_original(original: &str, width: Option<u64>) -> Option<String> {
    let path = original.strip_prefix(ORIGINALS)?;
    let name = path.rsplit('/').next().filter(|name| name.len() <= LONGEST_NAME)?;
    let (_, kind) = name.rsplit_once('.')?;
    let kinds = ["jpg", "jpeg", "png", "gif"];
    kinds.contains(&kind.to_lowercase().as_str()).then_some(())?;
    largest_copy(&format!("{RENDERINGS}{path}{SMALL_PART}{name}"), width?)
}

/// The words without what Commons takes as orders, such as `insource:` or a leading `-`.
pub(super) fn plain(words: &str) -> String {
    let words = words.replace(|one: char| !one.is_alphanumeric() && one != '\'', " ");
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text of a piece of a web page, in one line. What the page hides is left out.
pub(super) fn without_tags(page: &str) -> String {
    let mut text = String::new();
    for (at, piece) in page.split('<').enumerate() {
        let shown = match piece.split_once('>') {
            Some((tag, _)) if at > 0 && tag.replace(' ', "").contains("display:none") => "",
            Some((_, after)) if at > 0 => after,
            _ => piece,
        };
        text.push_str(shown);
    }
    for (code, letter) in [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#039;", "'"),
        ("&nbsp;", " "),
        ("&amp;", "&"),
    ] {
        text = text.replace(code, letter);
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_makers_name_is_read_from_a_web_page() {
        let hidden = "Unknown<span style=\"display: none;\">Unknown </span>, released";
        assert_eq!(without_tags(hidden), "Unknown, released");
        assert_eq!(without_tags("<a href=\"x\">Ann &amp;\n Bo</a>"), "Ann & Bo");
    }

    #[test]
    fn a_drawing_in_commons_has_a_small_picture_there() {
        let small =
            "https://thumb.wikimedia.org/wikipedia/commons/thumb/b/b1/A.svg/250px-A.svg.png";
        let original = "https://upload.wikimedia.org/wikipedia/commons/b/b1/A.svg";
        assert_eq!(rendering(original).as_deref(), Some(small));
        assert_eq!(rendering("https://example.org/b/b1/A.svg"), None);
    }

    #[test]
    fn a_picture_in_commons_has_a_copy_that_is_not_wider() {
        let original = "https://upload.wikimedia.org/wikipedia/commons/c/c6/A_%281%29.jpg";
        let copy = |width| copy_of_original(original, Some(width));
        let at = |copy: u64| {
            let folder = "https://thumb.wikimedia.org/wikipedia/commons/thumb/c/c6/A_%281%29.jpg";
            Some(format!("{folder}/{copy}px-A_%281%29.jpg"))
        };
        assert_eq!([copy(4000), copy(1920), copy(1919)], [at(1920), at(1920), at(1280)]);
        assert_eq!([copy(960), copy(655), copy(250), copy(249)], [at(960), at(500), at(250), None]);
        assert_eq!(copy_of_original(original, None), None);
        assert_eq!(copy_of_original(&original.replace("jpg", "tif"), Some(960)), None);
        assert_eq!(copy_of_original("https://example.org/c/c6/A.jpg", Some(960)), None);
        assert_eq!(largest_copy("https://example.org/A.jpg", 960), None);
    }

    #[test]
    fn words_are_no_orders() {
        assert_eq!(plain("  red -rose incategory:\"x\" o'clock "), "red rose incategory x o'clock");
    }
}
