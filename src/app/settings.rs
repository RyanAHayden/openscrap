//! The preferences in the user's settings file: a line `name = value` for each one that is not at
//! its default. The file's other lines (`extras`, comments) are left as they are.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::drop::AddAs;
use super::preferences::{BlankPage, MOST_KEPT, MOST_MINUTES, MOST_UNDO_LEVELS, Preferences};
use super::save::replace_file;
use crate::model::{Resolution, SizeUnit};
use crate::online_search::photos::Key;
use crate::page_render::Sampling;
use crate::project::PictureKind;

const DROPS: [(Option<AddAs>, &str); 6] = [
    (None, "ask"),
    (Some(AddAs::Item(PictureKind::Photo)), "photo"),
    (Some(AddAs::Item(PictureKind::Embellishment)), "embellishment"),
    (Some(AddAs::Item(PictureKind::PaperScrap)), "paper scrap"),
    (Some(AddAs::Background { tiled: false }), "background"),
    (Some(AddAs::Background { tiled: true }), "tiled background"),
];
const UNITS: [(SizeUnit, &str); 3] = [
    (SizeUnit::Pixels, "pixels"),
    (SizeUnit::Inches, "inches"),
    (SizeUnit::Centimeters, "centimeters"),
];
/// The resolution's unit: whether it is per centimetre.
const PER: [(bool, &str); 2] = [(false, "inch"), (true, "centimeter")];
const SAMPLINGS: [(Sampling, &str); 3] = [
    (Sampling::Nearest, "nearest neighbor"),
    (Sampling::Bilinear, "bilinear"),
    (Sampling::Bicubic, "bicubic"),
];
const YES_NO: [(bool, &str); 2] = [(true, "yes"), (false, "no")];

/// The word for this value.
fn word<T: PartialEq>(words: &[(T, &'static str)], value: &T) -> String {
    let found = words.iter().find(|(one, _)| one == value);
    found.map_or("", |(_, word)| word).to_string()
}

/// The value this word is for.
fn value<T: Clone>(words: &[(T, &'static str)], text: &str) -> Option<T> {
    let found = words.iter().find(|(_, word)| word.eq_ignore_ascii_case(text));
    found.map(|(value, _)| value.clone())
}

fn colour([r, g, b, _]: [u8; 4]) -> String {
    format!("{r}, {g}, {b}")
}

fn read_colour(text: &str) -> Option<[u8; 4]> {
    let parts: Vec<u8> = text.split(',').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
    let [r, g, b] = parts[..] else { return None };
    Some([r, g, b, 255])
}

/// Every preference as its line's name and value.
fn lines(set: &Preferences) -> Vec<(&'static str, String)> {
    let Preferences {
        autosave,
        editor,
        drop_as,
        content,
        template_safe_fonts,
        blank_page,
        photo_keys,
    } = set;
    let yes = |on: bool| word(&YES_NO, &on);
    let key = |key: &Option<Key>| key.as_ref().map_or(String::new(), |Key(key)| key.clone());
    vec![
        ("auto-save", yes(autosave.enabled)),
        ("auto-save interval", autosave.interval.to_string()),
        ("auto-save purge level", autosave.purge_level.to_string()),
        ("undo levels", editor.undo_levels.to_string()),
        ("selected color", colour(editor.selected)),
        ("grouped color", colour(editor.grouped)),
        ("pinned color", colour(editor.pinned)),
        ("stage color", colour(editor.stage)),
        ("dropped pictures", word(&DROPS, drop_as)),
        ("show original projects", yes(content.projects)),
        ("only template-safe fonts", yes(*template_safe_fonts)),
        ("blank page width", blank_page.width.to_string()),
        ("blank page height", blank_page.height.to_string()),
        ("blank page unit", word(&UNITS, &blank_page.unit)),
        ("blank page resolution", blank_page.resolution.pixels.to_string()),
        ("blank page resolution per", word(&PER, &blank_page.resolution.per_cm)),
        ("quality zoomed out", word(&SAMPLINGS, &editor.zoomed_out)),
        ("quality zoomed in", word(&SAMPLINGS, &editor.zoomed_in)),
        ("quality temporary", word(&SAMPLINGS, &editor.temporary)),
        ("pexels key", key(&photo_keys.pexels)),
        ("unsplash key", key(&photo_keys.unsplash)),
    ]
}

/// Set the preference this line is about. `None` when it cannot have that value.
fn take(set: &mut Preferences, name: &str, text: &str) -> Option<()> {
    let Preferences {
        autosave,
        editor,
        drop_as,
        content,
        template_safe_fonts,
        blank_page,
        photo_keys,
    } = set;
    let yes = || value(&YES_NO, text);
    let sampling = || value(&SAMPLINGS, text);
    let count = |most: usize| text.parse().ok().filter(|n| (1..=most).contains(n));
    let key = || (!text.is_empty()).then(|| Key(text.to_string()));
    let length = || text.parse().ok().filter(|n: &f64| n.is_finite() && *n > 0.0);
    let Resolution { pixels, per_cm } = &mut blank_page.resolution;
    match name {
        "auto-save" => autosave.enabled = yes()?,
        "auto-save interval" => autosave.interval = count(MOST_MINUTES as usize)? as u32,
        "auto-save purge level" => autosave.purge_level = count(MOST_KEPT)?,
        "undo levels" => editor.undo_levels = count(MOST_UNDO_LEVELS)?,
        "selected color" => editor.selected = read_colour(text)?,
        "grouped color" => editor.grouped = read_colour(text)?,
        "pinned color" => editor.pinned = read_colour(text)?,
        "stage color" => editor.stage = read_colour(text)?,
        "dropped pictures" => *drop_as = value(&DROPS, text)?,
        "show original projects" => content.projects = yes()?,
        "only template-safe fonts" => *template_safe_fonts = yes()?,
        "blank page width" => blank_page.width = length()?,
        "blank page height" => blank_page.height = length()?,
        "blank page unit" => blank_page.unit = value(&UNITS, text)?,
        "blank page resolution" => *pixels = length()?,
        "blank page resolution per" => *per_cm = value(&PER, text)?,
        "quality zoomed out" => editor.zoomed_out = sampling()?,
        "quality zoomed in" => editor.zoomed_in = sampling()?,
        "quality temporary" => editor.temporary = sampling()?,
        "pexels key" => photo_keys.pexels = key(),
        "unsplash key" => photo_keys.unsplash = key(),
        // Another part of the app's, or a later version's.
        _ => {}
    }
    Some(())
}

/// A line's name in small letters, and its value without a comment after it.
fn parts(line: &str) -> Option<(String, &str)> {
    let (name, value) = line.split('#').next()?.split_once('=')?;
    Some((name.trim().to_lowercase(), value.trim()))
}

/// The preferences in this text, and what in it could not be used: those are at their default.
pub fn from_text(text: &str) -> (Preferences, Vec<String>) {
    let (mut set, mut problems) = (Preferences::default(), Vec::new());
    for (at, line) in text.lines().enumerate() {
        let Some((name, value)) = parts(line) else { continue };
        if take(&mut set, &name, value).is_none() {
            problems.push(format!("settings file, line {}: {name} cannot be \"{value}\"", at + 1));
        }
    }
    if let Err(wrong) = set.blank_page.checked() {
        problems.push(format!("settings file, blank page: {wrong}"));
        set.blank_page = BlankPage::default();
    }
    (set, problems)
}

/// The preferences in this settings file, and what in it could not be used. With no file all are at
/// their default.
pub fn read(file: &Path) -> (Preferences, Vec<String>) {
    match fs::read_to_string(file) {
        Ok(text) => from_text(&text),
        // No file yet, or one that cannot be read: the extras are read from it too, and say so.
        Err(_) => Default::default(),
    }
}

/// This text with these preferences in it in place of those it had.
pub fn with_preferences(text: &str, set: &Preferences) -> String {
    let default = lines(&Preferences::default());
    let mut left: Vec<(&str, String)> = lines(set);
    left.retain(|line| !default.contains(line));
    let mut new = String::new();
    for line in text.lines() {
        let named = parts(line).filter(|(name, _)| default.iter().any(|(one, _)| one == name));
        if let Some((name, value)) = named {
            // One that says the same already stays where it is.
            let same = left.iter().position(|(one, to)| *one == name && to == value);
            let Some(same) = same else { continue };
            left.remove(same);
        }
        new.push_str(line);
        new.push('\n');
    }
    for (name, value) in left {
        new.push_str(&format!("{name} = {value}\n"));
    }
    new
}

/// Keep these preferences in this settings file.
pub fn keep(file: &Path, set: &Preferences) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{}: {e}", file.display());
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(at(e)),
    };
    let new = with_preferences(&text, set);
    if new == text {
        return Ok(());
    }
    fs::create_dir_all(file.parent().unwrap_or(Path::new(""))).map_err(at)?;
    replace_file(file, new.as_bytes()).map_err(at)
}
