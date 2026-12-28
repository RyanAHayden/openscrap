//! The dictionaries on this computer, in Hunspell's format: which there are, which one goes with
//! the system's language, and reading them.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use spellbook::Dictionary;

mod slips;

/// The folders where systems and LibreOffice keep dictionaries.
pub(super) fn folders() -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    let mut all: Vec<PathBuf> = Vec::new();
    // Hunspell's own.
    if let Some(paths) = var("DICPATH") {
        all.extend(std::env::split_paths(&paths));
    }
    let home = var("HOME").map(PathBuf::from);
    if cfg!(windows) {
        for name in ["ProgramFiles", "ProgramFiles(x86)"] {
            let office = var(name).map(|folder| PathBuf::from(folder).join("LibreOffice"));
            all.extend(office.map(|office| office.join("share").join("extensions")));
        }
    } else if cfg!(target_os = "macos") {
        all.extend(home.map(|home| home.join("Library/Spelling")));
        let office = "/Applications/LibreOffice.app/Contents/Resources/extensions";
        let there = ["/Library/Spelling", "/opt/homebrew/share/hunspell", office];
        all.extend(there.map(PathBuf::from));
        all.push("/usr/local/share/hunspell".into());
    } else {
        let data = var("XDG_DATA_HOME").map(PathBuf::from);
        let mut shares: Vec<PathBuf> =
            data.or(home.map(|home| home.join(".local/share"))).into_iter().collect();
        match var("XDG_DATA_DIRS") {
            Some(paths) => shares.extend(std::env::split_paths(&paths)),
            None => shares.push("/usr/local/share".into()),
        }
        shares.push("/usr/share".into());
        for share in shares {
            all.extend(["hunspell", "myspell"].map(|name| share.join(name)));
        }
        for lib in ["/usr/lib", "/usr/lib64", "/opt"] {
            all.push(Path::new(lib).join("libreoffice/share/extensions"));
        }
    }
    all
}

/// The other half of a dictionary: the rules that go with its words.
fn rules(words: &Path) -> PathBuf {
    words.with_extension("aff")
}

/// The dictionaries in these folders and the folders in them, by name. Of two with one name, the
/// first is taken.
pub(super) fn find(folders: &[PathBuf]) -> Vec<PathBuf> {
    let listed = |folder: &Path| {
        let there = fs::read_dir(folder).into_iter().flatten().flatten();
        let mut there: Vec<PathBuf> = there.map(|one| one.path()).collect();
        there.sort();
        there
    };
    let mut found: Vec<PathBuf> = Vec::new();
    let mut take = |file: PathBuf| {
        let words = file.extension() == Some(OsStr::new("dic")) && rules(&file).is_file();
        if words && found.iter().all(|one| one.file_name() != file.file_name()) {
            found.push(file);
        }
    };
    for folder in folders {
        for one in listed(folder) {
            if one.is_dir() {
                listed(&one).into_iter().for_each(&mut take);
            } else {
                take(one);
            }
        }
    }
    found.sort_by_key(|file| name(file).to_lowercase());
    found
}

/// What a dictionary is called: its file's name without the ending.
pub(super) fn name(file: &Path) -> String {
    file.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

/// The dictionary for this language (`en-US`, `de_DE.UTF-8`); with no language, the English one.
/// `None` when there is none for it.
pub(super) fn for_language(found: &[PathBuf], language: Option<&str>) -> Option<PathBuf> {
    let plain = |text: &str| text.replace('-', "_").to_lowercase();
    let language = plain(language.unwrap_or("").split(['.', '@']).next().unwrap_or(""));
    let language = match language.as_str() {
        "" | "c" | "posix" | "en" => "en_us",
        other => other,
    };
    let short = language.split('_').next().unwrap_or(language);
    let twice = format!("{short}_{short}");
    // The language and country, then the language as at home (de_DE), then any of it.
    let mut fits: Vec<(usize, usize, &PathBuf)> = Vec::new();
    for file in found {
        let name = plain(&name(file));
        let starts = |with: &str| {
            let rest = name.strip_prefix(with);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
        };
        let near = [language, &twice, short].iter().position(|with| starts(with));
        fits.extend(near.map(|near| (near, name.len(), file)));
    }
    fits.into_iter().min().map(|(_, _, file)| file.clone())
}

/// Read a dictionary. An error says what is wrong with it.
pub(super) fn read(file: &Path) -> Result<Dictionary, String> {
    let bytes = |file: &Path| fs::read(file).map_err(|why| format!("{}: {why}", file.display()));
    let (words, rules) = (bytes(file)?, bytes(&rules(file))?);
    let encoding = encoding(&rules)
        .map_err(|name| format!("{}: its encoding, {name}, is not known", file.display()))?;
    let text = |bytes: &[u8]| encoding.decode(bytes).0.into_owned();
    let (rules, words) = (text(&rules), text(&words));
    Dictionary::new(&rules, &words).or_else(|why| {
        let (rules, words) = slips::put_right(&rules, &words);
        // The first error has the line in the file.
        Dictionary::new(&rules, &words)
            .map_err(|_| format!("{}: it is no Hunspell dictionary ({why})", file.display()))
    })
}

/// How a dictionary is written, by the `SET` line of its rules.
fn encoding(rules: &[u8]) -> Result<&'static encoding_rs::Encoding, String> {
    let set = rules.split(|byte| matches!(byte, b'\n' | b'\r')).find_map(|line| {
        let line = line.strip_prefix(b"\xef\xbb\xbf").unwrap_or(line);
        line.strip_prefix(b"SET").filter(|rest| rest.starts_with(b" ") || rest.starts_with(b"\t"))
    });
    // Hunspell's own when none is named.
    let Some(set) = set else { return Ok(encoding_rs::WINDOWS_1252) };
    let set = String::from_utf8_lossy(set).trim().to_lowercase();
    let name = match set.as_str() {
        "tis620-2533" => "tis-620",
        other => other.strip_prefix("microsoft-").unwrap_or(other),
    };
    let name = name.strip_prefix("cp125").map_or(name.to_string(), |n| format!("windows-125{n}"));
    encoding_rs::Encoding::for_label(name.as_bytes()).ok_or(set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_one_for_the_language() {
        let files = |names: &[&str]| -> Vec<PathBuf> {
            names.iter().map(|name| PathBuf::from(format!("/d/{name}.dic"))).collect()
        };
        let found =
            files(&["de_AT", "de_DE_frami", "en_AU", "en_GB", "en_US", "en_US-large", "fr"]);
        for (language, wanted) in [
            (None, Some("en_US")),
            (Some("C.UTF-8"), Some("en_US")),
            (Some("en-GB"), Some("en_GB")),
            (Some("en_NZ.UTF-8"), Some("en_AU")),
            (Some("de-DE"), Some("de_DE_frami")),
            (Some("de-CH"), Some("de_DE_frami")),
            (Some("fr-FR"), Some("fr")),
            (Some("nl-NL"), None),
        ] {
            let picked = for_language(&found, language).map(|file| name(&file));
            assert_eq!(picked.as_deref(), wanted, "{language:?}");
        }
    }

    #[test]
    fn how_it_is_written() {
        for (set, wanted) in [
            ("SET UTF-8", "UTF-8"),
            ("\u{feff}SET UTF-8\r\nTRY abc", "UTF-8"),
            ("# German\nSET ISO8859-1", "windows-1252"),
            ("SET ISO8859-2", "ISO-8859-2"),
            ("SET microsoft-cp1251", "windows-1251"),
            ("SET KOI8-U", "KOI8-U"),
            ("TRY abc", "windows-1252"),
        ] {
            assert_eq!(encoding(set.as_bytes()).unwrap().name(), wanted, "{set}");
        }
        assert_eq!(encoding(b"SET klingon"), Err("klingon".to_string()));
    }

    /// Real dictionaries, in the folder `OPENSCRAP_TEST_DICTIONARIES`: how long each takes.
    #[test]
    #[ignore = "needs a folder of dictionaries"]
    fn real_ones() {
        let folder = std::env::var_os("OPENSCRAP_TEST_DICTIONARIES").unwrap();
        for file in find(&[folder.into()]) {
            let start = std::time::Instant::now();
            let dictionary = read(&file).unwrap();
            let read = start.elapsed();
            for word in ["sumer", "Geburstag", "sz\u{fc}let\u{e9}snap", "abcdefghijklmnopqrstuvw"] {
                let (start, mut some) = (std::time::Instant::now(), Vec::new());
                let right = dictionary.check(word);
                dictionary.suggest(word, &mut some);
                println!("{} {word}: {right} {some:?} {:?}", name(&file), start.elapsed());
            }
            println!("{} read in {read:?}", name(&file));
        }
    }
}
