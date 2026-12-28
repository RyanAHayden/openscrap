//! Auto-save: every so many minutes a changed scrapbook is copied to a folder of its own in the
//! auto-save folder, and the oldest copies there are deleted. The scrapbook's own file is not
//! touched. When and how many is set in Edit > Preferences, Document.
//!
//! What this does, and why, is in `research/preferences.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::App;
use super::save;
use crate::model::Page;

/// What stands between a scrapbook's name and the copy's number.
const MARK: &str = " - auto-save ";

/// The copies made of a scrapbook while it is worked on.
#[derive(Debug, Clone)]
pub struct AutoSave {
    /// The folder they are made in; `None` when the user has no home.
    pub folder: Option<PathBuf>,
    /// How long a minute of the interval is: tests make it shorter.
    pub minute: Duration,
    /// When the interval that runs now began.
    since: Option<Instant>,
    /// The pages in the last copy: the same ones are not copied twice.
    last: Vec<(String, Page)>,
    /// Whether the person was told that copies cannot be made. They are told once.
    told: bool,
}

impl Default for AutoSave {
    fn default() -> AutoSave {
        let documents = save::user_documents();
        AutoSave {
            folder: documents.map(|at| at.join(crate::NAME).join("Auto-Save")),
            minute: Duration::from_secs(60),
            since: None,
            last: Vec::new(),
            told: false,
        }
    }
}

impl AutoSave {
    /// Whether this project file is one of the copies.
    pub(super) fn holds(&self, file: &Path) -> bool {
        let real = |path: &Path| path.canonicalize().unwrap_or(path.to_path_buf());
        let copy = file.parent().filter(|folder| number(folder).is_some());
        let outer = copy.and_then(Path::parent).map(real);
        outer.is_some() && outer == self.folder.as_deref().map(real)
    }

    /// The copies there are, each with its number, the newest first.
    pub fn copies(&self) -> Vec<(u64, PathBuf)> {
        let entries = self.folder.as_ref().and_then(|folder| fs::read_dir(folder).ok());
        let paths = entries.into_iter().flatten().flatten().map(|entry| entry.path());
        let mut copies: Vec<(u64, PathBuf)> = paths
            .filter_map(|path| {
                // Nothing else in the folder is touched.
                let file = path.join(format!("{}.sbm", path.file_name()?.to_str()?));
                file.is_file().then_some((number(&path)?, path))
            })
            .collect();
        copies.sort();
        copies.reverse();
        copies
    }
}

/// The number of the copy in this folder.
fn number(folder: &Path) -> Option<u64> {
    folder.file_name()?.to_str()?.rsplit_once(MARK)?.1.parse().ok()
}

/// The name of the scrapbook a copy of this name was made of.
pub(super) fn scrapbook_name(copy: &str) -> Option<&str> {
    let (name, number) = copy.rsplit_once(MARK)?;
    number.parse::<u64>().ok().map(|_| name)
}

/// Make a copy when it is time to.
pub(super) fn watch(app: &mut App, ctx: &egui::Context) {
    let set = app.preferences.autosave;
    if !set.enabled {
        app.autosave.since = None;
        return;
    }
    let now = Instant::now();
    let since = *app.autosave.since.get_or_insert(now);
    let interval = app.autosave.minute * set.interval;
    let left = interval.saturating_sub(now - since);
    if !left.is_zero() {
        // Nothing else may wake the window until then.
        return ctx.request_repaint_after(left);
    }
    if app.editor.is_dragging() {
        // The page is between two states: right after the drag.
        return ctx.request_repaint_after(Duration::from_millis(200));
    }
    app.autosave.since = Some(now);
    ctx.request_repaint_after(interval);
    match make(app, set.purge_level) {
        Ok(()) => app.autosave.told = false,
        Err(why) => {
            eprintln!("the scrapbook could not be auto-saved: {why}");
            if !app.autosave.told && !app.save.is_open() {
                app.autosave.told = true;
                let text = format!("The scrapbook could not be auto-saved.\n{why}");
                app.save.notice(&text, None);
                ctx.request_repaint();
            }
        }
    }
}

/// Copy the scrapbook, when it has changes that are neither saved nor in the last copy, and delete
/// the oldest copies beyond this many.
fn make(app: &mut App, purge_level: usize) -> Result<(), String> {
    if !app.editor.changed() {
        return Ok(());
    }
    let pages = app.editor.as_project().pages;
    let pages: Vec<_> = pages.into_iter().map(|one| (one.name().to_string(), one.page)).collect();
    if pages == app.autosave.last {
        return Ok(());
    }
    let folder = app.autosave.folder.clone().ok_or("There is no documents folder.")?;
    let name = save::name(&app.editor).unwrap_or(save::FIRST_NAME.to_string());
    let name = scrapbook_name(&name).unwrap_or(&name);
    let next = app.autosave.copies().first().map_or(1, |(number, _)| number + 1);
    fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    save::save_backup(&app.editor, &folder.join(format!("{name}{MARK}{next}")))?;
    app.autosave.last = pages;
    for (_, old) in app.autosave.copies().into_iter().skip(purge_level) {
        // The one that is open is still needed: its pictures are in it.
        // It may have been opened through a link.
        let real = |path: &Path| path.canonicalize().ok();
        if app.editor.folder().and_then(real).is_some_and(|open| real(&old) == Some(open)) {
            continue;
        }
        if let Err(why) = fs::remove_dir_all(&old) {
            eprintln!("an old auto-save could not be deleted: {}: {why}", old.display());
        }
    }
    Ok(())
}
