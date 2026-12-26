//! Finding the user's install of the original, Scrapbook MAX! 2.
//!
//! openscrap ships none of the original's content (papers, embellishments,
//! shapes, music, templates): it reads them from the user's own install. This
//! module finds that install folder and lists the content folders in it.
//!
//! Where it looks, in order (see `research/install-layout.md`):
//!
//! 1. A configured path: the one passed in, else the `OPENSCRAP_INSTALL`
//!    environment variable. It may name the install folder itself, a Wine
//!    prefix, or a Windows drive root (anything holding `Program Files`).
//!    When it is set but holds no install, that is an error: the search does
//!    not quietly fall back to another copy. Only the folder the person kept in
//!    the settings file ([`find_user_install`]) stands in for it; with nothing
//!    configured that folder comes before the places below.
//! 2. Wine prefixes: `$WINEPREFIX`, `~/.wine`, winetricks' prefixes under
//!    `~/.local/share/wineprefixes/`, and Bottles' under
//!    `~/.local/share/bottles/bottles/`.
//! 3. Windows' Program Files folders: `%ProgramFiles(x86)%`, `%ProgramFiles%`,
//!    then `C:\Program Files (x86)` and `C:\Program Files`.
//!
//! In each Program Files folder the install is a folder named like
//! `Scrapbook MAX! 2.0` (letter case ignored: the original's own files spell
//! it `Scrapbook Max! 2.0` too).

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// The environment variable that names the install, when no path is passed.
pub const INSTALL_ENV: &str = "OPENSCRAP_INSTALL";

/// The settings file's line that names the install: `install = /the/folder`. All after the `=` is
/// the path, a `#` too.
pub const INSTALL_KEY: &str = "install";

/// The original's main program, in the install folder.
pub const PROGRAM_EXE: &str = "Scrapbook MAX!.exe";

/// The install folder's usual name (matched ignoring case).
pub const INSTALL_FOLDER: &str = "Scrapbook MAX! 2.0";

/// The kinds of content the original ships, each in a folder of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ContentKind {
    Backgrounds,
    Embellishments,
    PaperScraps,
    Shapes,
    Photos,
    Music,
    Templates,
}

impl ContentKind {
    /// Every kind, in the order a report lists them.
    pub const ALL: [ContentKind; 7] = [
        ContentKind::Backgrounds,
        ContentKind::Embellishments,
        ContentKind::PaperScraps,
        ContentKind::Shapes,
        ContentKind::Photos,
        ContentKind::Music,
        ContentKind::Templates,
    ];

    /// The folder, relative to the install folder, as the original names it.
    pub fn folder(self) -> &'static [&'static str] {
        match self {
            ContentKind::Backgrounds => &["Gallery", "Images", "Backgrounds"],
            ContentKind::Embellishments => &["Gallery", "Images", "Embellishments"],
            ContentKind::PaperScraps => &["Gallery", "Images", "Paper Scraps"],
            ContentKind::Shapes => &["Gallery", "Images", "Shapes"],
            ContentKind::Photos => &["Gallery", "Images", "Photos"],
            ContentKind::Music => &["Gallery", "Audio", "Music"],
            ContentKind::Templates => &["Templates"],
        }
    }

    /// The name the original's gallery shows for this kind.
    pub fn label(self) -> &'static str {
        match self {
            ContentKind::Backgrounds => "Backgrounds",
            ContentKind::Embellishments => "Embellishments",
            ContentKind::PaperScraps => "Paper Scraps",
            ContentKind::Shapes => "Shapes",
            ContentKind::Photos => "Photos",
            ContentKind::Music => "Music",
            ContentKind::Templates => "Templates",
        }
    }
}

/// One content folder found in the install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentFolder {
    pub kind: ContentKind,
    pub path: PathBuf,
    /// Files in the folder and the folders under it.
    pub files: usize,
}

/// Where the search found the install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// The configured path (passed in, or from `OPENSCRAP_INSTALL`).
    Configured,
    /// A Wine prefix.
    WinePrefix(PathBuf),
    /// A Windows Program Files folder.
    ProgramFiles,
}

/// The user's install of the original, and the content folders in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Install {
    /// The install folder (the one holding `Scrapbook MAX!.exe`, `Gallery`, `Templates`).
    pub root: PathBuf,
    pub found: Found,
    /// The content folders that exist, in [`ContentKind::ALL`] order.
    pub content: Vec<ContentFolder>,
}

impl Install {
    /// Reads the install at `root`, if it is one.
    pub fn open(root: &Path, found: Found) -> Option<Install> {
        if !is_install(root) {
            return None;
        }
        let content = ContentKind::ALL
            .iter()
            .filter_map(|&kind| {
                let path = kind.folder().iter().fold(root.to_path_buf(), |p, part| p.join(part));
                path.is_dir().then(|| ContentFolder { kind, files: count_files(&path), path })
            })
            .collect();
        Some(Install { root: root.to_path_buf(), found, content })
    }

    /// The content folder of one kind, if the install has it.
    pub fn folder(&self, kind: ContentKind) -> Option<&ContentFolder> {
        self.content.iter().find(|c| c.kind == kind)
    }

    /// A few lines for the user: where the install is and what content it has.
    pub fn report(&self) -> String {
        let mut out = format!("Scrapbook MAX! 2 found at {}", self.root.display());
        match &self.found {
            Found::Configured => out.push_str(" (configured)"),
            Found::WinePrefix(p) => out.push_str(&format!(" (Wine prefix {})", p.display())),
            Found::ProgramFiles => {}
        }
        out.push('\n');
        for kind in ContentKind::ALL {
            match self.folder(kind) {
                Some(c) => {
                    let noun = if c.files == 1 { "file" } else { "files" };
                    out.push_str(&format!("  {}: {} {noun}\n", kind.label(), c.files));
                }
                None => out.push_str(&format!("  {}: missing\n", kind.label())),
            }
        }
        out
    }
}

/// Why no install was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallError {
    /// The configured path holds no install.
    NotAnInstall(PathBuf),
    /// No install in any of the usual places; `searched` lists the Program
    /// Files folders that were looked in.
    NotFound { searched: Vec<PathBuf> },
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InstallError::NotAnInstall(p) => {
                write!(
                    f,
                    "no Scrapbook MAX! 2 install in {} (set by {INSTALL_ENV} or passed in)",
                    p.display()
                )
            }
            InstallError::NotFound { searched } => {
                write!(
                    f,
                    "Scrapbook MAX! 2 not found; set {INSTALL_ENV} to its folder. Looked in:"
                )?;
                for p in searched {
                    write!(f, "\n  {}", p.display())?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for InstallError {}

/// What the search reads from the environment, so tests can fake it.
#[derive(Debug, Clone, Default)]
pub struct SearchEnv {
    /// The user's home folder (`$HOME`), for `~/.wine` and the like.
    pub home: Option<PathBuf>,
    /// Environment variables the search reads: `OPENSCRAP_INSTALL`,
    /// `WINEPREFIX`, `ProgramFiles(x86)`, `ProgramFiles`.
    pub vars: HashMap<String, String>,
    /// Also look in `C:\Program Files (x86)` and `C:\Program Files` (on Windows).
    pub windows_defaults: bool,
}

impl SearchEnv {
    /// The running process's environment.
    pub fn from_process() -> SearchEnv {
        let vars = [INSTALL_ENV, "WINEPREFIX", "ProgramFiles(x86)", "ProgramFiles"]
            .iter()
            .filter_map(|&k| std::env::var(k).ok().map(|v| (k.to_string(), v)))
            .collect();
        let home =
            std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
        SearchEnv { home, vars, windows_defaults: cfg!(windows) }
    }

    fn var(&self, key: &str) -> Option<PathBuf> {
        self.vars.get(key).filter(|v| !v.is_empty()).map(PathBuf::from)
    }

    /// Wine prefixes to look in, in order, without duplicates.
    pub fn wine_prefixes(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        out.extend(self.var("WINEPREFIX"));
        if let Some(home) = &self.home {
            out.push(home.join(".wine"));
            for dir in [".local/share/wineprefixes", ".local/share/bottles/bottles"] {
                out.extend(sorted_subfolders(&home.join(dir)));
            }
        }
        dedup(out)
    }

    /// Windows Program Files folders to look in, in order, without duplicates.
    pub fn program_files(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> =
            ["ProgramFiles(x86)", "ProgramFiles"].iter().filter_map(|k| self.var(k)).collect();
        if self.windows_defaults {
            out.push(PathBuf::from(r"C:\Program Files (x86)"));
            out.push(PathBuf::from(r"C:\Program Files"));
        }
        dedup(out)
    }
}

/// Finds the install: `configured` if given, else `OPENSCRAP_INSTALL`, else
/// the usual Wine prefixes and Program Files folders.
pub fn find_install(configured: Option<&Path>, env: &SearchEnv) -> Result<Install, InstallError> {
    if let Some(path) = configured.map(Path::to_path_buf).or_else(|| env.var(INSTALL_ENV)) {
        return find_in_configured(&path).ok_or(InstallError::NotAnInstall(path));
    }
    let mut searched = Vec::new();
    for prefix in env.wine_prefixes() {
        for pf in prefix_program_files(&prefix) {
            if let Some(i) = find_in_program_files(&pf, Found::WinePrefix(prefix.clone())) {
                return Ok(i);
            }
            searched.push(pf);
        }
    }
    for pf in env.program_files() {
        if let Some(i) = find_in_program_files(&pf, Found::ProgramFiles) {
            return Ok(i);
        }
        searched.push(pf);
    }
    Err(InstallError::NotFound { searched })
}

/// Finds the install with the running process's environment and the user's settings file. The
/// folder in the settings counts when nothing that is configured holds an install; when it is
/// gone, the usual places are searched.
pub fn find_user_install(configured: Option<&Path>) -> Result<Install, InstallError> {
    let env = SearchEnv::from_process();
    let kept = || {
        let folder = kept_install(&crate::features::settings_path()?)?;
        find_in_configured(&folder)
    };
    if configured.is_some() || env.var(INSTALL_ENV).is_some() {
        return find_install(configured, &env).or_else(|why| kept().ok_or(why));
    }
    kept().map_or_else(|| find_install(None, &env), Ok)
}

/// The install folder this settings file names.
pub fn kept_install(settings: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(settings).ok()?;
    // The last one counts.
    text.lines().filter_map(install_line).next_back().map(PathBuf::from)
}

fn install_line(line: &str) -> Option<&str> {
    let (key, value) = line.split_once('=')?;
    let value = value.trim();
    (key.trim().eq_ignore_ascii_case(INSTALL_KEY) && !value.is_empty()).then_some(value)
}

/// Keep the install folder in this settings file, whose other lines stay as they are.
pub fn keep_install(settings: &Path, root: &Path) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{}: {e}", settings.display());
    let path = root.to_str().filter(|path| !path.contains(['\n', '\r']) && path.trim() == *path);
    let path = path.ok_or("the folder's name cannot be written in the settings file")?;
    let text = match fs::read_to_string(settings) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(at(e)),
    };
    let others = text.lines().filter(|line| install_line(line).is_none());
    let mut new: String = others.map(|line| format!("{line}\n")).collect();
    new.push_str(&format!("{INSTALL_KEY} = {path}\n"));
    fs::create_dir_all(settings.parent().unwrap_or(Path::new(""))).map_err(at)?;
    crate::app::save::replace_file(settings, new.as_bytes()).map_err(at)
}

/// Whether `dir` looks like the original's install folder: it holds the
/// main program, or both the `Gallery` and `Templates` folders.
pub fn is_install(dir: &Path) -> bool {
    dir.join(PROGRAM_EXE).is_file()
        || (dir.join("Gallery").is_dir() && dir.join("Templates").is_dir())
}

/// A configured path may be the install, a Wine prefix, or a drive root.
fn find_in_configured(path: &Path) -> Option<Install> {
    if let Some(i) = Install::open(path, Found::Configured) {
        return Some(i);
    }
    let mut places = prefix_program_files(path);
    places.extend(drive_program_files(path));
    places.push(path.to_path_buf());
    places.iter().find_map(|pf| find_in_program_files(pf, Found::Configured))
}

/// The Program Files folders inside a Wine prefix.
fn prefix_program_files(prefix: &Path) -> Vec<PathBuf> {
    drive_program_files(&prefix.join("drive_c"))
}

/// The Program Files folders on a Windows drive root.
fn drive_program_files(drive: &Path) -> Vec<PathBuf> {
    vec![drive.join("Program Files (x86)"), drive.join("Program Files")]
}

/// The install folder inside a Program Files folder, matched ignoring case.
fn find_in_program_files(program_files: &Path, found: Found) -> Option<Install> {
    let exact = program_files.join(INSTALL_FOLDER);
    if let Some(i) = Install::open(&exact, found.clone()) {
        return Some(i);
    }
    let wanted = INSTALL_FOLDER.to_lowercase();
    sorted_subfolders(program_files)
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase() == wanted))
        .find_map(|p| Install::open(&p, found.clone()))
}

fn sorted_subfolders(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<PathBuf> =
        entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    out.sort();
    out
}

fn count_files(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|e| {
            // The entry's own type: a symlinked folder is not followed, so a
            // link loop cannot recurse for ever. A symlinked file still counts.
            match e.file_type() {
                Ok(t) if t.is_dir() => count_files(&e.path()),
                Ok(t) if t.is_file() => 1,
                Ok(t) if t.is_symlink() => usize::from(e.path().is_file()),
                _ => 0,
            }
        })
        .sum()
}

fn dedup(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for p in paths {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}
