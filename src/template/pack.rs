//! Gallery pack reader (`.smb`): a ZIP of pictures for the gallery with an `install.ini` that says
//! where each goes. Read from the original's importer; no pack of the vendor's was seen.
//! Format notes: `research/file-formats.md`.

use std::fs::File;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

use super::{TemplateError, inside, latin1};

/// The entry that says where the files go.
const LIST_ENTRY: &str = "install.ini";

/// The folder of the user's own that a file of a pack goes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Gallery,
    Templates,
}

/// A file of a pack, and where it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackFile {
    /// Its name in the ZIP.
    pub entry: String,
    pub place: Place,
    /// Where in that folder, with its own name.
    pub path: PathBuf,
}

/// An open gallery pack.
pub struct Pack<R: Read + Seek> {
    zip: zip::ZipArchive<R>,
    files: Vec<PackFile>,
    fonts: Vec<String>,
}

impl Pack<File> {
    /// Opens a `.smb` file.
    pub fn open(path: &Path) -> Result<Self, TemplateError> {
        Pack::from_reader(File::open(path)?)
    }
}

impl<R: Read + Seek> Pack<R> {
    /// Reads a pack's list. One that would put a file outside the user's folders is refused whole.
    pub fn from_reader(reader: R) -> Result<Self, TemplateError> {
        let mut zip = zip::ZipArchive::new(reader)?;
        let names: Vec<String> = zip.file_names().map(str::to_string).collect();
        if let Some(bad) = names.iter().find(|name| inside(name).is_none()) {
            return Err(TemplateError::BadName(bad.clone()));
        }
        let missing = || TemplateError::Missing(LIST_ENTRY.to_string());
        let list = names.iter().find(|n| n.eq_ignore_ascii_case(LIST_ENTRY)).ok_or_else(missing)?;
        let mut text = Vec::new();
        zip.by_name(list)?.read_to_end(&mut text)?;
        let text = latin1(&text);

        // As the original: a list without the number of its format is none.
        if !section(&text, "Information")
            .any(|(key, value)| key.eq_ignore_ascii_case("Format") && !value.is_empty())
        {
            return Err(TemplateError::Missing(format!("format number in {LIST_ENTRY}")));
        }
        let mut files: Vec<PackFile> = Vec::new();
        for (which, to) in section(&text, "GalleryFiles").filter(|(_, to)| !to.is_empty()) {
            let (place, folder) =
                folder(to).ok_or_else(|| TemplateError::BadName(to.to_string()))?;
            let packed = names.iter().filter(|name| !name.ends_with(['/', '\\']));
            for entry in packed.filter(|name| matches(which, name)) {
                let own = entry.rsplit(['/', '\\']).next().unwrap_or_default();
                let there = |path: &Path| {
                    let other =
                        files.iter().find(|one| one.place == place && same(&one.path, path));
                    other.map(|one| one.entry.as_str())
                };
                // Two files of one name from two folders: the later gets a name of its own.
                let paths = (1..).map(|n| folder.join(numbered(own, n)));
                let mut free = paths.skip_while(|path| there(path).is_some_and(|by| by != entry));
                let path = free.next().unwrap_or_default();
                if there(&path).is_none() {
                    files.push(PackFile { entry: entry.clone(), place, path });
                }
            }
        }
        let fonts = section(&text, "Fonts").filter(|(_, file)| !file.eq_ignore_ascii_case("NONE"));
        let fonts = fonts.map(|(_, file)| file.to_string()).collect();
        Ok(Pack { zip, files, fonts })
    }

    /// The files, in the list's order.
    pub fn files(&self) -> &[PackFile] {
        &self.files
    }

    /// The font files the pack brings, which are not put anywhere.
    pub fn fonts(&self) -> &[String] {
        &self.fonts
    }

    /// The bytes of one of the files.
    pub fn read(&mut self, file: &PackFile) -> Result<Vec<u8>, TemplateError> {
        let mut bytes = Vec::new();
        self.zip.by_name(&file.entry)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

/// Whether these are one place on a disk that takes `A` and `a` as the same.
fn same(one: &Path, other: &Path) -> bool {
    one.to_string_lossy().to_lowercase() == other.to_string_lossy().to_lowercase()
}

/// This file name, or from the second on with a number: `shell_2.png`.
fn numbered(name: &str, n: usize) -> String {
    match name.rsplit_once('.') {
        _ if n == 1 => name.to_string(),
        Some((stem, end)) => format!("{stem}_{n}.{end}"),
        None => format!("{name}_{n}"),
    }
}

/// The `key=value` lines of a section of an ini file.
fn section<'t>(text: &'t str, name: &str) -> impl Iterator<Item = (&'t str, &'t str)> {
    let head = move |line: &str| line.strip_prefix('[')?.strip_suffix(']').map(str::to_string);
    let name = name.to_string();
    text.lines()
        .map(str::trim)
        .scan(false, move |within, line| {
            if let Some(found) = head(line) {
                *within = found.trim().eq_ignore_ascii_case(&name);
                return Some(None);
            }
            Some(Some(line).filter(|line| *within && !line.starts_with(';')))
        })
        .flatten()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim().trim_matches('"')))
}

/// The folder a list names (`#GALLERY#\Images\Embellishments\Sea`): which of the user's own, and
/// where in it. `None` for one that is anywhere else.
fn folder(named: &str) -> Option<(Place, PathBuf)> {
    let mut parts = inside(named)?.into_iter();
    let mut first = parts.next()?;
    // The original's own folder, which holds the two.
    if first.eq_ignore_ascii_case("#HOMEDIR#") {
        first = parts.next()?;
    }
    let place = match first.to_ascii_uppercase().as_str() {
        "#GALLERY#" | "GALLERY" => Place::Gallery,
        "#TEMPLATES#" | "#USERTEMPLATES#" | "TEMPLATES" => Place::Templates,
        _ => return None,
    };
    Some((place, parts.collect()))
}

/// Whether this entry is one the list means: in the same folder, with a name that fits (`*` stands
/// for any letters, `?` for one).
fn matches(which: &str, entry: &str) -> bool {
    let split = |path: &str| -> Vec<String> {
        path.split(['/', '\\']).filter(|p| !p.is_empty()).map(str::to_lowercase).collect()
    };
    let (which, entry) = (split(which), split(entry));
    let (Some((name, folder)), Some((own, inside))) = (which.split_last(), entry.split_last())
    else {
        return false;
    };
    let any = name == "*.*";
    folder == inside && (any || fits(name, own))
}

fn fits(pattern: &str, name: &str) -> bool {
    let name: Vec<char> = name.chars().collect();
    // Which beginnings of the name fit the pattern so far.
    let mut so_far = vec![false; name.len() + 1];
    so_far[0] = true;
    for one in pattern.chars() {
        let mut next = vec![false; name.len() + 1];
        next[0] = one == '*' && so_far[0];
        for at in 0..name.len() {
            next[at + 1] = match one {
                '*' => so_far[at + 1] || next[at],
                '?' => so_far[at],
                letter => so_far[at] && letter == name[at],
            };
        }
        so_far = next;
    }
    so_far[name.len()]
}
