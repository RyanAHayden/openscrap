//! The content openscrap comes with (`assets/` in the repo) and the user's own, in
//! `openscrap` in their documents. Both have the same layout:
//!
//! - `Gallery/Images/{Backgrounds,Embellishments,Paper Scraps,Shapes}/<set>/<picture>`
//! - `Templates/<name>.sm2t`
//! - `Fonts/<font file>`
//! - `Dictionaries/<name>.dic`, each with its `.aff`: only the built-in one is looked in
//!
//! The built-in content is looked for beside the program, then where a package installs it, then
//! (debug builds) in the repo. Failing those, the copy inside the program is unpacked to the
//! user's data folder, once for each change of it.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::app::save;

/// The file that says which bundle a folder was unpacked from: its fingerprint, then its files.
const MARK: &str = ".unpacked";

/// A folder with content in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentRoot {
    pub path: PathBuf,
}

impl ContentRoot {
    pub fn new(path: impl Into<PathBuf>) -> ContentRoot {
        ContentRoot { path: path.into() }
    }

    /// The gallery's pictures, for [`crate::gallery::scan_gallery`].
    pub fn gallery(&self) -> PathBuf {
        self.path.join("Gallery").join("Images")
    }

    pub fn templates(&self) -> PathBuf {
        self.path.join("Templates")
    }

    pub fn fonts(&self) -> PathBuf {
        self.path.join("Fonts")
    }

    /// The spell checker's main dictionaries.
    pub fn dictionaries(&self) -> PathBuf {
        self.path.join("Dictionaries")
    }

    /// Whether any of its folders is there.
    fn has_content(&self) -> bool {
        self.gallery().is_dir() || self.templates().is_dir() || self.fonts().is_dir()
    }
}

/// The content folders of this run of the app.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Content {
    /// What openscrap comes with; `None` when it is nowhere and cannot be unpacked.
    pub builtin: Option<ContentRoot>,
    /// The user's own; its folders need not be there. `None` when the user has no home.
    pub user: Option<ContentRoot>,
}

impl Content {
    /// The content folders for this user and this program.
    pub fn find() -> Content {
        Content::find_in(&Places::of_process(), &BUNDLE)
    }

    /// The content folders in these places, with this bundle for a program that is on its own.
    pub fn find_in(places: &Places, bundle: &Bundle) -> Content {
        let there = places.installed().into_iter().map(ContentRoot::new);
        let builtin = there
            .into_iter()
            .find(ContentRoot::has_content)
            .or_else(|| places.repo.clone().filter(|repo| repo.is_dir()).map(ContentRoot::new))
            .or_else(|| {
                let to = places.data.as_ref()?.join(crate::NAME).join("content");
                if bundle.files.is_empty() {
                    return None;
                }
                if let Err(why) = bundle.unpack(&to) {
                    eprintln!("cannot unpack the built-in content to {}: {why}", to.display());
                }
                // What an earlier run unpacked is still good.
                Some(ContentRoot::new(to)).filter(ContentRoot::has_content)
            });
        let user = places.documents.as_ref().map(|at| ContentRoot::new(at.join(crate::NAME)));
        Content { builtin, user }
    }

    /// Both folders, the built-in one first.
    pub fn roots(&self) -> impl Iterator<Item = &ContentRoot> {
        self.builtin.iter().chain(&self.user)
    }
}

/// Where content is looked for, so tests can name their own places.
#[derive(Debug, Clone, Default)]
pub struct Places {
    /// The folder the program is in.
    pub program: Option<PathBuf>,
    /// The repo's `assets` folder, for a program built to be tried out.
    pub repo: Option<PathBuf>,
    /// The folder where programs keep their data for this user.
    pub data: Option<PathBuf>,
    /// The user's documents.
    pub documents: Option<PathBuf>,
}

impl Places {
    /// The places for this program and this user.
    pub fn of_process() -> Places {
        let program = std::env::current_exe().and_then(|exe| exe.canonicalize()).ok();
        Places {
            program: program.and_then(|exe| Some(exe.parent()?.to_path_buf())),
            repo: cfg!(debug_assertions)
                .then(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")),
            data: data_folder(),
            documents: save::user_documents(),
        }
    }

    /// Where the built-in content is when it was put on the disk with the program.
    fn installed(&self) -> Vec<PathBuf> {
        let Some(program) = &self.program else { return Vec::new() };
        let mut places = vec![program.join("assets")];
        // A package's `bin/openscrap` goes with its `share/openscrap`.
        places.extend(program.parent().map(|up| up.join("share").join(crate::NAME)));
        places
    }
}

/// The folder where programs keep their data for this user.
fn data_folder() -> Option<PathBuf> {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        set("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        Some(set("HOME")?.join("Library/Application Support"))
    } else {
        set("XDG_DATA_HOME").or_else(|| Some(set("HOME")?.join(".local/share")))
    }
}

/// Content files inside the program.
#[derive(Debug, Clone, Copy)]
pub struct Bundle {
    /// Changes when any of the files does.
    pub fingerprint: &'static str,
    /// Each file's place in the content folder, with `/` between folders, and what is in it.
    pub files: &'static [(&'static str, &'static [u8])],
}

/// The files of `assets/`, in a release build; empty in a debug build (see `build.rs`).
pub static BUNDLE: Bundle = include!(concat!(env!("OUT_DIR"), "/builtin_content.rs"));

impl Bundle {
    /// Write the files into this folder, unless this very bundle was unpacked there before. Files
    /// of an earlier bundle that this one lacks are removed.
    pub fn unpack(&self, to: &Path) -> io::Result<()> {
        let mark = to.join(MARK);
        let before = fs::read_to_string(&mark).unwrap_or_default();
        let mut before = before.lines();
        if before.next() == Some(self.fingerprint) {
            return Ok(());
        }
        for (name, bytes) in self.files {
            let file = to.join(name);
            if fs::read(&file).is_ok_and(|there| there == *bytes) {
                continue;
            }
            fs::create_dir_all(file.parent().unwrap_or(to))?;
            save::replace_file(&file, bytes)?;
        }
        let inside =
            |name: &Path| name.components().all(|part| matches!(part, Component::Normal(_)));
        for old in before.filter(|old| self.files.iter().all(|(name, _)| name != old)) {
            if inside(Path::new(old)) {
                // It may be gone already.
                let _ = fs::remove_file(to.join(old));
            }
        }
        let names = self.files.iter().map(|(name, _)| *name);
        let text = std::iter::once(self.fingerprint).chain(names).collect::<Vec<_>>().join("\n");
        // Last, so that an unpacking that was cut off is done again.
        save::replace_file(&mark, text.as_bytes())
    }
}
