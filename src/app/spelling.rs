//! The spell checker of the text Properties windows: wrong words are marked and slips put right
//! while typing, and the Spelling button goes through them one by one. Its page in Preferences is
//! in `spelling/page.rs`.
//!
//! What was decided is in `research/spelling.md`.

use std::fs;
use std::io::ErrorKind;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use spellbook::Dictionary;

use super::App;
use super::open::Browsing;
use super::save::replace_file;

pub(super) mod as_you_type;
mod corrections;
mod craft_words;
mod dictionaries;
pub(super) mod page;
pub(super) mod window;
mod words;

/// The custom dictionary's name, beside the settings file.
const CUSTOM: &str = "Custom.dic";
/// The most suggestions from the main dictionaries, and from the custom one.
const MOST: usize = 8;
const MOST_OWN: usize = 3;
/// A longer word gets no suggestions: they would take too long.
const LONGEST: usize = 50;
/// How often a window asks whether the dictionaries are read.
const ASK_AGAIN: Duration = Duration::from_millis(30);

/// What the Spell Checker page of Preferences sets. The defaults are the original's.
#[derive(Debug, Clone, PartialEq)]
pub struct SpellingOptions {
    /// Wrong words are underlined.
    pub as_you_type: bool,
    /// Common slips are put right.
    pub auto_correct: bool,
    /// The Spelling window has suggestions at once, not only when asked.
    pub always_suggest: bool,
    pub ignore_uppercase: bool,
    pub ignore_numbers: bool,
    pub ignore_addresses: bool,
    /// `THis` becomes `This`.
    pub two_capitals: bool,
    /// No suggestions from the custom dictionary.
    pub main_only: bool,
    pub capitalize_sentences: bool,
    /// The file of the user's own words; `None` for the one beside the settings file.
    pub custom: Option<PathBuf>,
    /// The main dictionaries' `.dic` files; `None` for the one of the system's language.
    pub main: Option<Vec<PathBuf>>,
}

impl Default for SpellingOptions {
    fn default() -> SpellingOptions {
        SpellingOptions {
            as_you_type: true,
            auto_correct: true,
            always_suggest: true,
            ignore_uppercase: true,
            ignore_numbers: true,
            ignore_addresses: true,
            two_capitals: true,
            main_only: false,
            capitalize_sentences: false,
            custom: None,
            main: None,
        }
    }
}

/// A file the Spell Checker page asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    Custom,
    Main,
}

/// What the spell checker works with.
#[derive(Debug, Clone)]
pub struct Spelling {
    /// Where dictionaries are looked for.
    pub folders: Vec<PathBuf>,
    /// The folder of the dictionaries openscrap brings, for when those have none that fits.
    pub builtin: Option<PathBuf>,
    /// The system's language, as `en-US`.
    pub language: Option<String>,
    /// Asks for a file with this file window, starting in this folder.
    pub browse: fn(rfd::AsyncFileDialog, Wanted, Option<&Path>) -> Browsing,
    /// The file window's answer, while it is open.
    browsing: Option<(Wanted, Browsing)>,
    /// The main dictionaries that were read, and from which files.
    main: Arc<Vec<Dictionary>>,
    read: Option<Vec<PathBuf>>,
    /// The ones that are being read, until they take the place of those.
    reading: Option<Reading>,
    /// The words of the custom dictionary.
    custom: Vec<String>,
    /// The words of Ignore All, until openscrap is closed.
    ignored: Vec<String>,
}

impl Default for Spelling {
    fn default() -> Spelling {
        Spelling {
            folders: Vec::new(),
            builtin: None,
            language: None,
            browse: ask_system,
            browsing: None,
            main: Arc::default(),
            read: None,
            reading: None,
            custom: Vec::new(),
            ignored: Vec::new(),
        }
    }
}

fn ask_system(dialog: rfd::AsyncFileDialog, wanted: Wanted, folder: Option<&Path>) -> Browsing {
    let title = match wanted {
        Wanted::Custom => "Custom Dictionary",
        Wanted::Main => "Add Dictionary",
    };
    let mut dialog = dialog
        .set_title(title)
        .add_filter("Dictionaries (*.dic)", &["dic", "DIC"])
        .add_filter("All files (*.*)", &["*"]);
    if let Some(folder) = folder.filter(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    Browsing::wait_for(dialog.pick_file())
}

/// Look for dictionaries where this system keeps them.
pub(super) fn use_system(app: &mut App) {
    app.spelling.folders = dictionaries::folders();
    app.spelling.language = sys_locale::get_locale();
}

/// The custom dictionary when none is picked.
fn usual_custom(app: &App) -> Option<PathBuf> {
    app.settings.as_ref().map(|settings| settings.with_file_name(CUSTOM))
}

/// The main dictionaries when none are picked: the system's for its language, or else the one
/// openscrap brings.
fn usual_main(spelling: &Spelling) -> Vec<PathBuf> {
    let fits = |folders: &[PathBuf]| {
        dictionaries::for_language(&dictionaries::find(folders), spelling.language.as_deref())
    };
    let system = fits(&spelling.folders);
    system.or_else(|| fits(spelling.builtin.as_slice())).into_iter().collect()
}

/// Read the dictionaries that are set, unless they were already. Gives back what could not be read.
pub(super) fn prepare(app: &mut App) -> Vec<String> {
    let mut problems = begin(app);
    if let Some(reading) = app.spelling.reading.take() {
        let main = reading.wait();
        problems.extend(app.spelling.take(reading.files, main));
    }
    problems
}

/// Like [`prepare`], with the main dictionaries read beside the window, which goes on without them.
/// [`arrived`] tells when they are there.
pub(super) fn prepare_beside(app: &mut App) {
    begin(app);
    if let Some(reading) = app.spelling.reading.clone() {
        std::thread::spawn(move || reading.wait());
    }
}

/// Whether the main dictionaries that were read beside the window came just now. While they are
/// read, the window is drawn again to ask once more.
pub(super) fn arrived(app: &mut App, ctx: &egui::Context) -> bool {
    let Some(reading) = &app.spelling.reading else { return false };
    let Some(main) = reading.done.get().cloned() else {
        ctx.request_repaint_after(ASK_AGAIN);
        return false;
    };
    let files = reading.files.clone();
    app.spelling.reading = None;
    // What is wrong with them is told when the Spelling button is pressed.
    app.spelling.take(files, main);
    true
}

/// Read the custom dictionary, and set which main ones are to be read, if any. Gives back what
/// could not be read.
fn begin(app: &mut App) -> Vec<String> {
    let mut problems = Vec::new();
    let options = &app.preferences.spelling;
    let custom = options.custom.clone().or_else(|| usual_custom(app));
    let main = options.main.clone();
    let spelling = &mut app.spelling;
    let main = main.unwrap_or_else(|| usual_main(spelling));
    spelling.custom.clear();
    if let Some(custom) = custom {
        match read_custom(&custom) {
            Ok(text) => spelling.custom = custom_words(&text),
            Err(why) => problems.push(why),
        }
    }
    if spelling.read.as_ref() == Some(&main) {
        spelling.reading = None;
    } else if main.is_empty() {
        spelling.reading = None;
        spelling.take(main, Main::default());
    } else if spelling.reading.as_ref().is_none_or(|reading| reading.files != main) {
        spelling.reading = Some(Reading { files: main, done: Arc::default() });
    }
    problems
}

/// Main dictionaries that are being read.
#[derive(Debug, Clone)]
struct Reading {
    files: Vec<PathBuf>,
    done: Arc<OnceLock<Main>>,
}

impl Reading {
    /// Read them, or wait for the thread that does so already.
    fn wait(&self) -> Main {
        self.done.get_or_init(|| Main::read(&self.files)).clone()
    }
}

/// What came of reading main dictionaries.
#[derive(Debug, Clone, Default)]
struct Main {
    dictionaries: Arc<Vec<Dictionary>>,
    /// What could not be read.
    problems: Vec<String>,
}

impl Main {
    fn read(files: &[PathBuf]) -> Main {
        let (mut read, mut problems) = (Vec::new(), Vec::new());
        for file in files {
            // A broken file must not end the thread, or the window would wait for ever.
            let one = catch_unwind(AssertUnwindSafe(|| dictionaries::read(file)));
            match one.unwrap_or_else(|_| Err(format!("{}: it cannot be read", file.display()))) {
                Ok(mut dictionary) => {
                    craft_words::add_to(&mut dictionary, file);
                    read.push(dictionary);
                }
                Err(why) => problems.push(why),
            }
        }
        Main { dictionaries: Arc::new(read), problems }
    }
}

/// The custom dictionary's text. One that is not there yet is empty.
fn read_custom(file: &Path) -> Result<String, String> {
    match fs::read(file) {
        Ok(bytes) => String::from_utf8(bytes)
            .map_err(|_| format!("{}: it is not written in UTF-8", file.display())),
        Err(why) if why.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(why) => Err(format!("{}: {why}", file.display())),
    }
}

/// The words in it, one a line. A dictionary's first line can be their number, and a word can have
/// flags after it.
fn custom_words(text: &str) -> Vec<String> {
    let words = text.trim_start_matches('\u{feff}').lines();
    let words = words.map(|line| plain(line.split('/').next().unwrap_or("").trim()));
    words.filter(|word| word.chars().any(char::is_alphabetic)).collect()
}

/// Keep this word in the custom dictionary.
fn add_word(app: &mut App, word: &str) -> Result<(), String> {
    let custom = app.preferences.spelling.custom.clone().or_else(|| usual_custom(app));
    let file = custom.ok_or("There is no folder to keep a custom dictionary in.")?;
    let word = plain(word);
    let mut text = read_custom(&file)?;
    if !custom_words(&text).contains(&word) {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&word);
        text.push('\n');
        let at = |why: std::io::Error| format!("{}: {why}", file.display());
        fs::create_dir_all(file.parent().unwrap_or(Path::new(""))).map_err(at)?;
        replace_file(&file, text.as_bytes()).map_err(at)?;
    }
    app.spelling.custom.push(word);
    Ok(())
}

/// The word as dictionaries have it: with a plain apostrophe, and no soft hyphens.
fn plain(word: &str) -> String {
    word.replace('\u{2019}', "'").replace('\u{ad}', "")
}

/// Whether the word is one of these: as it is there, with a capital, in capitals, or with 's.
fn is_among(own: &[String], word: &str) -> bool {
    let word = plain(word);
    let bare = word.strip_suffix("'s").or(word.strip_suffix("'S")).unwrap_or(&word);
    let capitals = words::is_uppercase(bare);
    own.iter().any(|one| {
        let with_capital = || {
            let mut letters = one.chars();
            let first = letters.next().into_iter().flat_map(char::to_uppercase);
            first.chain(letters).eq(bare.chars())
        };
        *one == word || one == bare || with_capital() || capitals && one.to_uppercase() == bare
    })
}

/// How many letters are to be changed, added, left out or swapped to get from one to the other.
fn distance(one: &str, other: &str) -> usize {
    let (one, other): (Vec<char>, Vec<char>) = (one.chars().collect(), other.chars().collect());
    let mut rows = vec![(0..=other.len()).collect::<Vec<usize>>()];
    for i in 1..=one.len() {
        let mut row = vec![i];
        for j in 1..=other.len() {
            let same = usize::from(one[i - 1] != other[j - 1]);
            let mut least = (rows[i - 1][j - 1] + same).min(rows[i - 1][j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && one[i - 1] == other[j - 2] && one[i - 2] == other[j - 1] {
                least = least.min(rows[i - 2][j - 2] + 1);
            }
            row.push(least);
        }
        rows.push(row);
    }
    rows[one.len()][other.len()]
}

impl Spelling {
    /// Whether main dictionaries are still being read, so that no word is marked by them yet.
    pub fn is_reading(&self) -> bool {
        self.reading.is_some()
    }

    /// Work with these main dictionaries from now on. Gives back what could not be read.
    fn take(&mut self, files: Vec<PathBuf>, main: Main) -> Vec<String> {
        self.main = main.dictionaries;
        // One that could not be read is tried again the next time.
        self.read = main.problems.is_empty().then_some(files);
        main.problems
    }

    /// Whether there is anything to look words up in.
    fn has_dictionary(&self) -> bool {
        !self.main.is_empty()
    }

    /// Whether the word is in the custom dictionary, or ignored.
    fn is_own(&self, word: &str) -> bool {
        is_among(&self.custom, word) || is_among(&self.ignored, word)
    }

    fn is_right(&self, word: &str) -> bool {
        let plain = plain(word);
        self.is_own(word) || self.main.iter().any(|one| one.check(&plain) || one.check(word))
    }

    /// Where the wrong words of this text are, in bytes. None without a dictionary.
    fn wrong(&self, text: &str, options: &SpellingOptions) -> Vec<std::ops::Range<usize>> {
        if !self.has_dictionary() {
            return Vec::new();
        }
        let mut words = words::words(text, options);
        words.retain(|word| !self.is_right(&text[word.clone()]));
        words
    }

    /// What may have been meant by this word, the best first.
    fn suggestions(&self, word: &str, options: &SpellingOptions) -> Vec<String> {
        let looked_up = plain(word);
        let mut all: Vec<String> = Vec::new();
        if looked_up.chars().count() > LONGEST {
            return all;
        }
        for dictionary in self.main.iter() {
            let mut some = Vec::new();
            dictionary.suggest(&looked_up, &mut some);
            // Some rules put a space before a word.
            for one in some.iter().map(|one| one.trim()) {
                if one != looked_up && all.iter().all(|there| there != one) {
                    all.push(one.to_string());
                }
            }
        }
        all.truncate(MOST);
        if !options.main_only {
            let small = looked_up.to_lowercase();
            let near = |one: &String| {
                let away = distance(&small, &one.to_lowercase());
                (away <= 2 && away * 2 < small.chars().count()).then(|| (away, one.clone()))
            };
            let mut own: Vec<(usize, String)> = self.custom.iter().filter_map(near).collect();
            own.sort();
            own.retain(|(_, one)| !all.contains(one));
            own.dedup();
            all.extend(own.into_iter().take(MOST_OWN).map(|(_, one)| one));
        }
        if word.contains('\u{2019}') {
            all.iter_mut().for_each(|one| *one = one.replace('\'', "\u{2019}"));
        }
        all
    }
}

/// What to say when there is no dictionary to look words up in.
fn no_dictionary(problems: &[String]) -> String {
    let mut text = "There is no dictionary to check the spelling with.\n\nInstall a Hunspell \
                    dictionary for your language, or add one in Edit > Preferences, Spell Checker."
        .to_string();
    for problem in problems {
        text.push_str("\n\n");
        text.push_str(problem);
    }
    text
}
