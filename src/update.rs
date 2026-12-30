//! Whether GitHub has a newer openscrap than the one that runs.
//!
//! It waits for the network, so the app calls it from a thread of its own. What is asked, and what
//! counts as newer, is in `research/updates.md`.

use std::fmt;
use std::time::Duration;

use serde_json::Value;
use ureq::Body;
use ureq::config::ConfigBuilder;
use ureq::http::Response;
use ureq::typestate::AgentScope;

pub mod download;

/// Where GitHub tells of the newest release.
pub const LATEST: &str = "https://api.github.com/repos/RyanAHayden/openscrap/releases/latest";
/// What GitHub sees as the program that asks: it answers nobody without a name. The version that
/// runs is not in it, nor anything about the user.
const USER_AGENT: &str = "openscrap";
/// The most bytes of an answer that are read.
const LARGEST: u64 = 4 * 1024 * 1024;

/// Why it is not known whether there is a newer version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    /// GitHub cannot be reached, or takes too long.
    Offline,
    /// GitHub takes no more questions now.
    Busy,
    /// The answer is not as it should be.
    Broken(String),
}

impl fmt::Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UpdateError::Offline => f.write_str("GitHub cannot be reached."),
            UpdateError::Busy => f.write_str("GitHub is busy."),
            UpdateError::Broken(why) => write!(f, "GitHub's answer cannot be used: {why}"),
        }
    }
}

impl std::error::Error for UpdateError {}

/// A version of openscrap on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// Its number, as `0.3.0`.
    pub version: String,
    /// What is new in it, in Markdown. Empty when nothing was written.
    pub notes: String,
    /// The address of its page, for a browser.
    pub page: String,
    pub files: Vec<ReleaseFile>,
}

/// A file to download from a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseFile {
    pub name: String,
    pub address: String,
    /// In bytes.
    pub size: u64,
}

/// Asks for the newest release.
#[derive(Debug, Clone)]
pub struct Releases {
    /// Who is asked. Tests name a server of their own.
    pub address: String,
    /// The longest that one question may take, from start to end.
    pub patience: Duration,
}

impl Default for Releases {
    fn default() -> Releases {
        Releases { address: LATEST.to_string(), patience: Duration::from_secs(20) }
    }
}

impl Releases {
    /// The newest release, if it is newer than the version `running`. It asks once.
    pub fn newer_than(&self, running: &str) -> Result<Option<Release>, UpdateError> {
        let running =
            Version::read(running).ok_or_else(|| broken("the running version is no version"))?;
        let answer: Value =
            serde_json::from_slice(&self.ask()?).map_err(|why| broken(&why.to_string()))?;
        if flag(&answer, "draft")? || flag(&answer, "prerelease")? {
            return Ok(None);
        }
        let tag = text(&answer, "tag_name")?;
        let number = tag.strip_prefix('v').unwrap_or_default();
        let version = Version::read(number)
            .ok_or_else(|| broken(&format!("the tag {tag:?} is no version")))?;
        if version.preview || !version.is_newer_than(running) {
            return Ok(None);
        }
        let files = answer["assets"].as_array().ok_or_else(|| missing("assets"))?;
        Ok(Some(Release {
            version: number.to_string(),
            // GitHub sends null for a release with no notes.
            notes: answer["body"].as_str().unwrap_or_default().to_string(),
            page: text(&answer, "html_url")?.to_string(),
            files: files.iter().map(file).collect::<Result<_, _>>()?,
        }))
    }

    fn ask(&self) -> Result<Vec<u8>, UpdateError> {
        let agent: ureq::Agent = agent().timeout_global(Some(self.patience)).build().into();
        let mut answer = answered(agent.get(&self.address).call())?;
        answer.body_mut().with_config().limit(LARGEST).read_to_vec().map_err(failure)
    }
}

/// What asks GitHub, for the caller to give time limits.
fn agent() -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder().http_status_as_error(false).user_agent(USER_AGENT)
}

/// The answer, if it is what was asked for.
fn answered(answer: Result<Response<Body>, ureq::Error>) -> Result<Response<Body>, UpdateError> {
    let answer = answer.map_err(failure)?;
    match answer.status().as_u16() {
        200 => Ok(answer),
        // GitHub says 403 as well as 429 to an address that has asked too often.
        403 | 429 | 500..=599 => Err(UpdateError::Busy),
        other => Err(broken(&format!("error {other}"))),
    }
}

/// A version's three numbers, and whether it is a preview (`0.3.0-preview.1`) of that version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Version {
    numbers: [u64; 3],
    preview: bool,
}

impl Version {
    fn read(text: &str) -> Option<Version> {
        let (numbers, preview) = match text.split_once('-') {
            Some((numbers, _)) => (numbers, true),
            None => (text, false),
        };
        let number = |part: &str| {
            // parse() would take a plus sign too.
            part.bytes().all(|one| one.is_ascii_digit()).then(|| part.parse().ok()).flatten()
        };
        let numbers: Vec<u64> = numbers.split('.').map(number).collect::<Option<_>>()?;
        Some(Version { numbers: numbers.try_into().ok()?, preview })
    }

    /// A version is newer than its own previews.
    fn is_newer_than(self, other: Version) -> bool {
        (self.numbers, !self.preview) > (other.numbers, !other.preview)
    }
}

fn file(asset: &Value) -> Result<ReleaseFile, UpdateError> {
    Ok(ReleaseFile {
        name: text(asset, "name")?.to_string(),
        address: text(asset, "browser_download_url")?.to_string(),
        size: asset["size"].as_u64().ok_or_else(|| missing("size"))?,
    })
}

fn text<'a>(from: &'a Value, name: &str) -> Result<&'a str, UpdateError> {
    from[name].as_str().ok_or_else(|| missing(name))
}

fn flag(from: &Value, name: &str) -> Result<bool, UpdateError> {
    from[name].as_bool().ok_or_else(|| missing(name))
}

fn missing(name: &str) -> UpdateError {
    broken(&format!("it has no {name}"))
}

fn broken(why: &str) -> UpdateError {
    UpdateError::Broken(why.to_string())
}

fn failure(why: ureq::Error) -> UpdateError {
    match why {
        ureq::Error::Io(_)
        | ureq::Error::Timeout(_)
        | ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed => UpdateError::Offline,
        other => broken(&other.to_string()),
    }
}
