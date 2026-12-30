//! What the online searches found, kept on this computer: the lists, and the small pictures in them.
//! The same search is then answered at once, also when the services are busy or cannot be reached.
//!
//! Only what Wikimedia Commons and Openverse found is kept: the terms of the other services do not
//! allow it. Why, and what else was decided, is in `research/online-search.md`.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use image::{ImageFormat, RgbaImage};
use serde_json::{Value, json};

use super::{Found, License};

/// The services whose answers may be kept, as [`Found::source`] names them.
pub(super) const COMMONS: &str = "Wikimedia Commons";
pub(super) const OPENVERSE: &str = "Openverse";
/// How long something is kept, and how many bytes all of it may have.
const LONGEST: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const MOST: u64 = 200 * 1000 * 1000;
/// How far in the future a file may be from, as clocks are set back a little now and then.
const CLOCK: Duration = Duration::from_secs(24 * 60 * 60);
/// What each file starts with. Another number makes all older files ones that are ignored.
const MARK: &str = "openscrap online search 1";
/// How the names of the files end: whole ones, and those being written.
const WHOLE: &str = "kept";
const PART: &str = "part";

/// One part of a search.
#[derive(Debug, Clone, Copy)]
pub(super) struct Asked<'a> {
    /// What is looked for, such as clipart.
    pub kind: &'static str,
    /// The service, as [`Found::source`] names it.
    pub service: &'static str,
    pub words: &'a str,
    pub shape: &'static str,
    /// Where in all that the service has this part starts.
    pub from: u64,
}

impl Asked<'_> {
    /// The same for words that differ only in capitals and spaces.
    fn key(&self) -> String {
        let words = self.words.to_lowercase();
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        json!(["list", self.kind, self.service, words, self.shape, self.from]).to_string()
    }
}

/// What was found, and where the same service goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct List {
    pub found: Vec<Found>,
    pub more: Option<u64>,
}

/// The folder with what was found. Copies share it. When something cannot be read or written, it
/// is as if it had not been kept.
#[derive(Debug, Clone)]
pub struct Cache {
    folder: PathBuf,
    most: u64,
    state: Arc<Mutex<State>>,
}

#[derive(Debug, Default)]
struct State {
    /// The bytes written since the folder was tidied. None before the first time.
    written: Option<u64>,
    /// The addresses of small pictures that may be kept: those in lists that may be.
    small: HashSet<String>,
}

impl Cache {
    /// The one in the app's own folder in this user's cache, if there is such a place.
    pub fn of_user() -> Option<Cache> {
        Some(Cache::new(user_folder()?, MOST))
    }

    /// One in this folder, which is its own, with at most about this many bytes.
    pub fn new(folder: PathBuf, most: u64) -> Cache {
        Cache { folder, most, state: Arc::default() }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What was found then.
    pub(super) fn list(&self, asked: &Asked<'_>) -> Option<List> {
        let list = read_list(&self.read(&asked.key())?, asked.service)?;
        self.allow_small(&list.found);
        Some(list)
    }

    /// Keep this list, if it has something in it and its service allows that.
    pub(super) fn keep_list(&self, asked: &Asked<'_>, found: &[Found], more: Option<u64>) {
        let allowed = |one: &Found| {
            [COMMONS, OPENVERSE].contains(&one.source)
                && one.source == asked.service
                && matches!(one.license, License::Cc0 | License::PublicDomain)
        };
        if found.is_empty() || !found.iter().all(allowed) {
            return;
        }
        self.allow_small(found);
        let found: Vec<Value> = found
            .iter()
            .map(|one| {
                json!({
                    "title": one.title,
                    "creator": one.creator,
                    "license": one.license.badge(),
                    "small": one.small,
                    "file": one.file,
                })
            })
            .collect();
        self.write(&asked.key(), json!({ "found": found, "more": more }).to_string().as_bytes());
    }

    fn allow_small(&self, found: &[Found]) {
        self.state().small.extend(found.iter().map(|one| one.small.clone()));
    }

    /// The small picture of this address, made to have `side` pixels at most each way.
    pub(super) fn small(&self, address: &str, side: u32) -> Option<RgbaImage> {
        let bytes = self.read(&small_key(address, side))?;
        Some(image::load_from_memory_with_format(&bytes, ImageFormat::Png).ok()?.into_rgba8())
    }

    /// Keep this small picture, if it is in a list that may be kept.
    pub(super) fn keep_small(&self, address: &str, side: u32, picture: &RgbaImage) {
        if !self.state().small.contains(address) {
            return;
        }
        let mut bytes = Cursor::new(Vec::new());
        if picture.write_to(&mut bytes, ImageFormat::Png).is_ok() {
            self.write(&small_key(address, side), bytes.get_ref());
        }
    }

    fn file(&self, key: &str) -> PathBuf {
        self.folder.join(format!("{:016x}.{WHOLE}", sum(&[key.as_bytes()])))
    }

    /// What is kept under this key. A file that is old or damaged is removed.
    fn read(&self, key: &str) -> Option<Vec<u8>> {
        self.tidy_once();
        let file = self.file(key);
        let bytes = fs::read(&file).ok()?;
        let fresh = fs::metadata(&file).and_then(|about| about.modified()).is_ok_and(is_fresh);
        let inside = content(&bytes, key).filter(|_| fresh).map(<[u8]>::to_vec);
        if inside.is_none() {
            let _ = fs::remove_file(&file);
        }
        inside
    }

    fn write(&self, key: &str, content: &[u8]) {
        self.tidy_once();
        let head = format!("{MARK}\n{:016x}\n{key}\n", sum(&[key.as_bytes(), content]));
        let bytes = [head.as_bytes(), content].concat();
        // Under another name until it is whole; another openscrap may write the same.
        static WRITTEN: AtomicU32 = AtomicU32::new(0);
        let number = WRITTEN.fetch_add(1, Ordering::Relaxed);
        let part = self.folder.join(format!("{}-{number}.{PART}", std::process::id()));
        let done = make_folder(&self.folder)
            .and_then(|()| fs::write(&part, &bytes))
            .and_then(|()| fs::rename(&part, self.file(key)));
        if done.is_err() {
            let _ = fs::remove_file(&part);
            return;
        }
        let mut state = self.state();
        let written = state.written.unwrap_or(0) + bytes.len() as u64;
        // Another openscrap, or the other search, writes here too: only a look at the folder tells
        // how full it is.
        let look = written > self.most / 20;
        state.written = Some(if look { 0 } else { written });
        drop(state);
        if look {
            self.tidy();
        }
    }

    fn tidy_once(&self) {
        let mut state = self.state();
        let first = state.written.is_none();
        state.written.get_or_insert(0);
        drop(state);
        if first {
            self.tidy();
        }
    }

    /// Remove what is old, and then the oldest until the rest is not too much.
    fn tidy(&self) {
        let Ok(files) = fs::read_dir(&self.folder) else { return };
        let mut kept = Vec::new();
        for file in files.flatten() {
            let path = file.path();
            // Nothing else than its own files is touched.
            let own = path.extension().is_some_and(|end| end == WHOLE || end == PART);
            let Ok(about) = file.metadata() else { continue };
            if !own || !about.is_file() {
                continue;
            }
            match about.modified() {
                Ok(at) if is_fresh(at) => kept.push((at, about.len(), path)),
                _ => {
                    let _ = fs::remove_file(path);
                }
            }
        }
        kept.sort();
        let mut all: u64 = kept.iter().map(|(_, size, _)| size).sum();
        // Room for what is written until the next look.
        let most = self.most - self.most / 20;
        for (_, size, path) in kept {
            if all <= most {
                break;
            }
            if fs::remove_file(path).is_ok() {
                all -= size;
            }
        }
    }
}

fn small_key(address: &str, side: u32) -> String {
    json!(["small", address, side]).to_string()
}

fn read_list(bytes: &[u8], service: &'static str) -> Option<List> {
    let list: Value = serde_json::from_slice(bytes).ok()?;
    let text = |value: &Value| value.as_str().map(str::to_string);
    let one = |one: &Value| {
        let license = one["license"].as_str()?;
        Some(Found {
            title: text(&one["title"])?,
            creator: text(&one["creator"]),
            license: [License::Cc0, License::PublicDomain]
                .into_iter()
                .find(|it| it.badge() == license)?,
            source: service,
            small: text(&one["small"])?,
            file: text(&one["file"])?,
        })
    };
    let found = list["found"].as_array()?.iter().map(one).collect::<Option<Vec<_>>>()?;
    Some(List { found, more: list["more"].as_u64() })
}

/// What is in a file with these bytes, if it is whole and was kept under this key.
fn content<'a>(bytes: &'a [u8], key: &str) -> Option<&'a [u8]> {
    let mut lines = bytes.splitn(4, |byte| *byte == b'\n');
    let (mark, written, its_key, content) =
        (lines.next()?, lines.next()?, lines.next()?, lines.next()?);
    let right = format!("{:016x}", sum(&[its_key, content]));
    let whole = mark == MARK.as_bytes() && written == right.as_bytes();
    (whole && its_key == key.as_bytes()).then_some(content)
}

/// A number that is another one when any of the bytes is (FNV-1a). Rust's own hashes may change
/// from one version to the next, and files are found again by this one.
fn sum(parts: &[&[u8]]) -> u64 {
    let bytes = parts.iter().copied().flatten();
    bytes.fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
        (sum ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Whether what was kept at this time is still good.
fn is_fresh(at: SystemTime) -> bool {
    match at.elapsed() {
        Ok(age) => age < LONGEST,
        Err(ahead) => ahead.duration() < CLOCK,
    }
}

/// Make the folder. The words in it are nobody else's business.
fn make_folder(folder: &Path) -> io::Result<()> {
    let mut maker = fs::DirBuilder::new();
    maker.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut maker, 0o700);
    maker.create(folder)
}

/// The app's own folder for this in the user's cache.
fn user_folder() -> Option<PathBuf> {
    // The systems say that a place that is no whole path is to be ignored.
    let set = |name| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let own = if cfg!(windows) {
        // Windows has no folder for caches alone.
        set("LOCALAPPDATA")?.join(crate::NAME).join("cache")
    } else if cfg!(target_os = "macos") {
        set("HOME")?.join("Library/Caches").join(crate::NAME)
    } else {
        set("XDG_CACHE_HOME").or_else(|| Some(set("HOME")?.join(".cache")))?.join(crate::NAME)
    };
    Some(own.join("online-search"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_and_spaces_make_no_other_search() {
        let key = |words, shape, from| {
            Asked { kind: "photos", service: COMMONS, words, shape, from }.key()
        };
        assert_eq!(key("  Red \t ROSE ", "All", 0), key("red rose", "All", 0));
        assert_ne!(key("red rose", "All", 0), key("redrose", "All", 0));
        assert_ne!(key("red rose", "All", 0), key("red rose", "Square", 0));
        assert_ne!(key("red rose", "All", 0), key("red rose", "All", 20));
    }

    #[test]
    fn a_file_with_any_byte_changed_or_cut_off_is_not_read() {
        let whole = format!("{MARK}\n{:016x}\nkey\na\nb", sum(&[b"key", b"a\nb"])).into_bytes();
        assert_eq!(content(&whole, "key"), Some(&b"a\nb"[..]));
        assert_eq!(content(&whole, "other"), None);
        for at in 0..whole.len() {
            assert_eq!(content(&whole[..at], "key"), None, "cut off at {at}");
            let mut changed = whole.clone();
            changed[at] ^= 1;
            assert_eq!(content(&changed, "key"), None, "changed at {at}");
        }
    }

    #[test]
    fn the_time_something_is_kept_ends() {
        let ago = |days: u64| SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
        assert_eq!([0, 29, 30, 400].map(|days| is_fresh(ago(days))), [true, true, false, false]);
        let ahead = |hours: u64| SystemTime::now() + Duration::from_secs(hours * 60 * 60);
        assert_eq!([1, 48].map(|hours| is_fresh(ahead(hours))), [true, false]);
    }
}
