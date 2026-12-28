//! Writing a scrapbook to disk so that a save that fails never loses what was there: every file
//! and folder is written beside the old one under another name, then renamed over it.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::app::refusal;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;
use crate::project::Document;

/// What a project's folder keeps beside its project file.
const KEPT: [&str; 3] = ["Resources", "Pages", "thumbnail.dat"];

/// Puts a file or a folder in the system's trash.
pub type Trash = fn(&Path) -> Result<(), trash::Error>;

/// Save the editor's pages to this project file, in place of what it holds.
pub fn save(editor: &Editor, file: &Path) -> Result<(), String> {
    let folder = file.parent().unwrap_or(Path::new(""));
    let project = editor.as_project();
    copy_named_pictures(editor, project.pages.iter().map(|page| &page.page), folder)?;
    let bytes = project_bytes(editor, folder)?;
    replace_file(file, &bytes).map_err(|e| format!("{}: {e}", file.display()))
}

/// Save the editor's pages as a new scrapbook: the folder `folder`, named as its project file,
/// with the pictures and other files of the project open now. A folder of that name goes to the
/// trash with all that is in it. Gives back the new project file.
pub fn save_copy(editor: &Editor, folder: &Path, trash: Trash) -> Result<PathBuf, String> {
    let away = |old: &Path| put_in_trash(old, folder, trash);
    make(folder, away, |new, file| write_copy(editor, new, file, copy_all))
}

/// The same, but a folder of that name is deleted, and sharing with the open project the files it has already where the disk can do that, so
/// that a copy made every few minutes takes no room for the pictures.
pub fn save_backup(editor: &Editor, folder: &Path) -> Result<PathBuf, String> {
    make(folder, delete, |new, file| write_copy(editor, new, file, link_all))
}

/// Make a scrapbook of this project file and what `fill` puts beside it, in the folder `folder`,
/// named as the project file. A folder of that name goes to the trash with all that is in it. Gives
/// back the new project file.
pub fn create(
    document: &Document,
    folder: &Path,
    trash: Trash,
    fill: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let away = |old: &Path| put_in_trash(old, folder, trash);
    make(folder, away, |new, file| {
        clear(new)?;
        fs::create_dir_all(new.join("Resources")).map_err(|e| at(new, e))?;
        fill(new)?;
        let file = new.join(file);
        write_whole(&file, &document.to_bytes()).map_err(|e| at(&file, e))
    })
}

/// Have a scrapbook's folder written under another name, given with its project file's name, and
/// put it in place once it is whole. `away` takes a folder that was there out of the way.
fn make(
    folder: &Path,
    away: impl Fn(&Path) -> Result<(), String>,
    write: impl FnOnce(&Path, &str) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let new = beside(folder, "saving");
    let written = write(&new, &format!("{name}.sbm"));
    let placed = written.and_then(|()| put_in_place(&new, folder, away));
    if let Err(why) = placed {
        // The half-written copy is of no use. What stopped the save is what to tell.
        let _ = fs::remove_dir_all(&new);
        return Err(why);
    }
    Ok(folder.join(format!("{name}.sbm")))
}

/// What went wrong, and with which file.
fn at(path: &Path, e: io::Error) -> String {
    format!("{}: {e}", path.display())
}

/// Remove what a save that was cut off left under this name.
fn clear(new: &Path) -> Result<(), String> {
    if new.exists() { fs::remove_dir_all(new).map_err(|e| at(new, e)) } else { Ok(()) }
}

fn write_copy(
    editor: &Editor,
    new: &Path,
    file: &str,
    copy: fn(&Path, &Path) -> io::Result<()>,
) -> Result<(), String> {
    clear(new)?;
    fs::create_dir_all(new.join("Resources")).map_err(|e| at(new, e))?;
    // Pages whose folder is gone can still be saved.
    if let Some(old) = editor.folder().filter(|old| old.is_dir()) {
        for entry in fs::read_dir(old).map_err(|e| at(old, e))? {
            let entry = entry.map_err(|e| at(old, e))?;
            let name = entry.file_name();
            // Only what is the project's: its folder may hold anything else, too.
            let kept = KEPT.iter().find(|kept| name.eq_ignore_ascii_case(kept));
            if let Some(kept) = kept {
                copy(&entry.path(), &new.join(kept)).map_err(|e| at(&entry.path(), e))?;
            }
        }
    }
    let project = editor.as_project();
    let pages = project.pages.iter().map(|page| &page.page).chain(editor.pages_in_history());
    copy_named_pictures(editor, pages, new)?;
    let bytes = project_bytes(editor, new)?;
    let file = new.join(file);
    write_whole(&file, &bytes).map_err(|e| at(&file, e))
}

/// Every picture file a page names: what it shows, and the shapes and erased parts cut from it.
pub fn picture_files(page: &Page) -> Vec<String> {
    let mut sources = page_render::sources(page);
    for item in page.items() {
        let masks = [&item.look.shape, &item.look.eraser];
        sources.extend(masks.into_iter().flatten().map(|mask| mask.source.clone()));
    }
    sources
}

/// Copy the pictures these pages name to the `Resources` of the scrapbook in this folder, but for
/// those it has.
fn copy_named_pictures<'a>(
    editor: &Editor,
    pages: impl Iterator<Item = &'a Page>,
    folder: &Path,
) -> Result<(), String> {
    let resources = folder.join("Resources");
    for page in pages {
        for source in picture_files(page) {
            if Path::new(&source).is_absolute() {
                continue;
            }
            let parts: PathBuf = source.split(['\\', '/']).filter(|s| !s.is_empty()).collect();
            let to = resources.join(&parts);
            if parts.components().any(|part| part.as_os_str() == "..") || to.exists() {
                continue;
            }
            // A picture that is not found was missing before the copy, too.
            let Some(from) = editor.images.resolve(&source) else { continue };
            // Beside the project file is in the scrapbook too.
            if from.starts_with(folder) {
                continue;
            }
            copy_all(&from, &to).map_err(|e| format!("{}: {e}", from.display()))?;
        }
    }
    Ok(())
}

/// The project file's bytes for the editor's pages, kept in this folder.
fn project_bytes(editor: &Editor, folder: &Path) -> Result<Vec<u8>, String> {
    let document = editor.as_project().save_in(folder).map_err(|e| e.to_string())?;
    Ok(document.to_bytes())
}

/// Copy a file, or a folder with all that is in it.
fn copy_all(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() {
        if let Some(folder) = to.parent() {
            fs::create_dir_all(folder)?;
        }
        // On the disk before the scrapbook this one replaces is out of the way.
        let mut out = fs::File::create(to)?;
        io::copy(&mut fs::File::open(from)?, &mut out)?;
        return out.sync_all();
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        copy_all(&entry.path(), &to.join(entry.file_name()))?;
    }
    sync_folder(to);
    Ok(())
}

/// Give a file, or all that is in a folder, a second name. One that cannot have two is copied.
fn link_all(from: &Path, to: &Path) -> io::Result<()> {
    if !from.is_dir() {
        return fs::hard_link(from, to).or_else(|_| copy_all(from, to));
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        link_all(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

/// Put these bytes in place of the file's, all of them or none.
pub fn replace_file(file: &Path, bytes: &[u8]) -> io::Result<()> {
    // A link stays one: the file it leads to is replaced.
    let file = if file.exists() { file.canonicalize()? } else { file.to_path_buf() };
    let old = fs::metadata(&file).ok().map(|old| old.permissions());
    if old.as_ref().is_some_and(|old| old.readonly()) {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "the file is read-only"));
    }
    let new = beside(&file, "saving");
    let done = write_whole(&new, bytes)
        .and_then(|()| old.map_or(Ok(()), |old| fs::set_permissions(&new, old)))
        .and_then(|()| fs::rename(&new, &file));
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    done
}

/// Write a file and wait until it is on the disk.
fn write_whole(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut out = fs::File::create(file)?;
    out.write_all(bytes)?;
    out.sync_all()
}

/// Have the names in a folder on the disk too, where the system can.
fn sync_folder(folder: &Path) {
    if cfg!(unix)
        && let Ok(folder) = fs::File::open(folder)
    {
        let _ = folder.sync_all();
    }
}

/// Give scrapbooks their name back that were moved aside by a Save As cut off before the new one
/// was in place.
pub fn restore_moved_aside(scrapbooks: &Path) {
    let Ok(entries) = fs::read_dir(scrapbooks) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(name) = name.strip_prefix('.').and_then(|n| n.strip_suffix(".old")) else {
            continue;
        };
        let folder = scrapbooks.join(name);
        // Only a scrapbook: other programs have hidden files too.
        if !folder.exists() && entry.path().join(format!("{name}.sbm")).is_file() {
            let _ = fs::rename(entry.path(), folder);
        }
    }
}

/// Rename the folder `new` to `folder`. One that is there already goes away only once the new one
/// has its name, and gets it back if `away` fails.
fn put_in_place(
    new: &Path,
    folder: &Path,
    away: impl Fn(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let parent = folder.parent().unwrap_or(Path::new(""));
    let rename = |from: &Path, to: &Path| fs::rename(from, to).map_err(|e| at(folder, e));
    sync_folder(new);
    if !folder.exists() {
        rename(new, folder)?;
        sync_folder(parent);
        return Ok(());
    }
    let old = beside(folder, "old");
    if old.exists() {
        // Left by a save that was cut off: it may hold the only copy of something.
        away(&old)?;
    }
    rename(folder, &old)?;
    if let Err(why) = rename(new, folder) {
        rename(&old, folder)?;
        return Err(why);
    }
    sync_folder(parent);
    if let Err(why) = away(&old) {
        rename(folder, new)?;
        rename(&old, folder)?;
        sync_folder(parent);
        return Err(why);
    }
    Ok(())
}

/// Delete a replaced folder for good. The save is done: one that cannot be deleted does not undo
/// it.
fn delete(old: &Path) -> Result<(), String> {
    let _ = fs::remove_dir_all(old);
    Ok(())
}

/// Put `old`, the replaced folder that was called `folder`, in the trash. If that fails, it is
/// still at `old`.
fn put_in_trash(old: &Path, folder: &Path, trash: Trash) -> Result<(), String> {
    let shown = replaced_name(folder);
    fs::rename(old, &shown).map_err(|e| at(folder, e))?;
    match trash(&shown) {
        // Gone all the same: there is nothing to put back.
        Err(_) if !shown.exists() => Ok(()),
        Err(why) => {
            fs::rename(&shown, old).map_err(|e| at(&shown, e))?;
            eprintln!("cannot delete {}: {why}", folder.display());
            let because = refusal::because(&why);
            Err(format!("The scrapbook that has this name could not go to the trash {because}"))
        }
        Ok(()) => Ok(()),
    }
}

/// The name a replaced folder has in the trash: not hidden, and free, so that it can be put back
/// beside the new one.
fn replaced_name(folder: &Path) -> PathBuf {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let mut free = folder.with_file_name(format!("{name} (replaced)"));
    let mut number = 2;
    while free.exists() {
        free = folder.with_file_name(format!("{name} (replaced {number})"));
        number += 1;
    }
    free
}

/// A hidden name beside this path, for what is written before it takes its place.
fn beside(path: &Path, what: &str) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{what}"))
}
