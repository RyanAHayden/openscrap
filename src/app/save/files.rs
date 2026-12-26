//! Writing a scrapbook to disk so that a save that fails never loses what was there: every file
//! and folder is written beside the old one under another name, then renamed over it.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::editor::Editor;
use crate::page_render;
use crate::project::Document;

/// What a project's folder keeps beside its project file.
const KEPT: [&str; 3] = ["Resources", "Pages", "thumbnail.dat"];

/// Puts a folder in the system's trash.
pub type Trash = fn(&Path) -> Result<(), String>;

/// Save the editor's pages to this project file, in place of what it holds.
pub fn save(editor: &Editor, file: &Path) -> Result<(), String> {
    let folder = file.parent().unwrap_or(Path::new(""));
    let bytes = project_bytes(editor, folder)?;
    replace_file(file, &bytes).map_err(|e| format!("{}: {e}", file.display()))
}

/// Save the editor's pages as a new scrapbook: the folder `folder`, named as its project file,
/// with the pictures and other files of the project open now. A folder of that name goes to the
/// trash. Gives back the new project file.
pub fn save_copy(editor: &Editor, folder: &Path, trash: Trash) -> Result<PathBuf, String> {
    make(folder, trash, |new, file| write_copy(editor, new, file))
}

/// Make a scrapbook of this project file and what `fill` puts beside it, in the folder `folder`,
/// named as the project file. A folder of that name goes to the trash. Gives back the new project
/// file.
pub fn create(
    document: &Document,
    folder: &Path,
    trash: Trash,
    fill: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<PathBuf, String> {
    make(folder, trash, |new, file| {
        clear(new)?;
        fs::create_dir_all(new.join("Resources")).map_err(|e| at(new, e))?;
        fill(new)?;
        let file = new.join(file);
        write_whole(&file, &document.to_bytes()).map_err(|e| at(&file, e))
    })
}

/// Have a scrapbook's folder written under another name, given with its project file's name, and
/// put it in place once it is whole.
fn make(
    folder: &Path,
    trash: Trash,
    write: impl FnOnce(&Path, &str) -> Result<(), String>,
) -> Result<PathBuf, String> {
    let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let new = beside(folder, "saving");
    let written = write(&new, &format!("{name}.sbm"));
    let placed = written.and_then(|()| put_in_place(&new, folder, trash));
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

fn write_copy(editor: &Editor, new: &Path, file: &str) -> Result<(), String> {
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
                copy_all(&entry.path(), &new.join(kept)).map_err(|e| at(&entry.path(), e))?;
            }
        }
    }
    copy_named_pictures(editor, &new.join("Resources"))?;
    let bytes = project_bytes(editor, new)?;
    let file = new.join(file);
    write_whole(&file, &bytes).map_err(|e| at(&file, e))
}

/// Copy the pictures found outside the project's `Resources` that the pages name, or would after an
/// Undo or Redo.
fn copy_named_pictures(editor: &Editor, resources: &Path) -> Result<(), String> {
    let project = editor.as_project();
    for page in project.pages.iter().map(|page| &page.page).chain(editor.pages_in_history()) {
        let mut sources = page_render::sources(page);
        for item in page.items() {
            let masks = [&item.look.shape, &item.look.eraser];
            sources.extend(masks.into_iter().flatten().map(|mask| mask.source.clone()));
        }
        for source in sources {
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
        // On the disk before the scrapbook this one replaces goes to the trash.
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

/// Rename the folder `new` to `folder`. One that is there already goes to the trash with all that is
/// in it, once the new one has its name. If the trash does not take it, it gets its name back.
fn put_in_place(new: &Path, folder: &Path, trash: Trash) -> Result<(), String> {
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
        rename(&old, &replaced_name(folder))?;
    }
    rename(folder, &old)?;
    if let Err(why) = rename(new, folder) {
        rename(&old, folder)?;
        return Err(why);
    }
    sync_folder(parent);
    let shown = replaced_name(folder);
    let Err(why) = rename(&old, &shown).and_then(|()| trash(&shown)) else { return Ok(()) };
    let Some(kept) = [&shown, &old].into_iter().find(|kept| kept.exists()) else {
        // It is out of the way all the same.
        return Ok(());
    };
    rename(folder, new)?;
    rename(kept, folder)?;
    sync_folder(parent);
    Err(format!("The scrapbook that has this name could not be moved to the trash.\n{why}"))
}

/// The name a replaced folder has in the trash: not hidden, and free, so that it can be put back
/// beside the new one.
fn replaced_name(folder: &Path) -> PathBuf {
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    let first = folder.with_file_name(format!("{name} (replaced)"));
    let others = (2..).map(|n| folder.with_file_name(format!("{name} (replaced {n})")));
    std::iter::once(first).chain(others).find(|path| !path.exists()).expect("a free name")
}

/// A hidden name beside this path, for what is written before it takes its place.
fn beside(path: &Path, what: &str) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{what}"))
}
