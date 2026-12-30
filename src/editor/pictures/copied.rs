//! Long picture files are copied into the project's folder on a thread of their own, before the
//! picture is added: adding it then only gives the copy its name.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use super::super::compared::{self, Stamped, stamped};
use super::{copy, not_copied};

/// A copy of a picture in the folder it will be in, until it gets its name there. It is gone when
/// nobody wants it any more.
#[derive(Debug)]
pub(in crate::editor) struct Part(PathBuf);

impl Part {
    /// One to be made in this folder.
    pub(in crate::editor) fn new_in(folder: &Path) -> Part {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        Part(folder.join(format!(".openscrap-copy-{}-{made}.part", std::process::id())))
    }

    /// Copy this file to it.
    pub(in crate::editor) fn fill(&self, file: &Path) -> io::Result<()> {
        copy(file, &self.0)
    }

    /// Give the copy this name, which nothing has yet. Whether that went well.
    pub(in crate::editor) fn name(&self, to: &Path) -> bool {
        fs::rename(&self.0, to).is_ok()
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// The copies that wait for their names, each with the file it was made of as that was then.
static WAITING: Mutex<Vec<(Stamped, Weak<Part>)>> = Mutex::new(Vec::new());

/// A long file, copied for [`Editor::take_in`](super::Editor::take_in). The copy is gone with this,
/// unless it was taken in.
#[derive(Debug)]
pub(crate) struct Copied {
    of: Stamped,
    folder: PathBuf,
    part: Arc<Part>,
}

impl Copied {
    /// Copy this file to that folder, on any thread. One that fails leaves nothing.
    pub(crate) fn new(file: &Path, folder: &Path) -> Result<Copied, String> {
        let file = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        // Before the copying: after a change during it, it is copied again.
        let of = stamped(&file).ok_or_else(|| format!("{} is gone", file.display()))?;
        let part = Arc::new(Part::new_in(folder));
        part.fill(&file).map_err(|why| not_copied(folder, &why))?;
        let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.retain(|(_, part)| part.strong_count() > 0);
        waiting.push((of.clone(), Arc::downgrade(&part)));
        Ok(Copied { of, folder: folder.to_path_buf(), part })
    }

    /// Whether this is a copy of the file as it is now, waiting in that folder.
    pub(crate) fn is_of(&self, file: &Path, folder: &Path) -> bool {
        let file = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        self.folder == folder && self.part.0.is_file() && stamped(&file).as_ref() == Some(&self.of)
    }
}

/// Copy a file to a name nothing has yet: with the copy that waits in that folder, when there is
/// one. The file and that copy do not have to be compared any more.
pub(super) fn copy_or_name(file: &Path, to: &Path) -> io::Result<()> {
    let now = stamped(file);
    let part = {
        let waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
        let mut parts = waiting.iter().filter(|(of, _)| now.as_ref() == Some(of));
        parts.find_map(|(_, part)| part.upgrade().filter(|part| part.0.parent() == to.parent()))
    };
    if let Some(of) = now.filter(|_| part.is_some_and(|part| part.name(to))) {
        compared::copied(&of, to);
        Ok(())
    } else {
        copy(file, to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_gets_its_name_or_is_gone() {
        let folder = std::env::temp_dir().join(format!("openscrap-copied-{}", std::process::id()));
        let images = folder.join("images");
        fs::create_dir_all(&images).unwrap();
        let file = folder.join("photo");
        fs::write(&file, "one").unwrap();
        let files = || fs::read_dir(&images).unwrap().count();

        let copied = Copied::new(&file, &images).unwrap();
        assert!(copied.is_of(&file, &images) && !copied.is_of(&file, &folder));
        copy_or_name(&file, &images.join("named")).unwrap();
        assert_eq!(files(), 1, "it was the copy that got the name");
        drop(copied);
        assert_eq!(fs::read(images.join("named")).unwrap(), b"one");

        let copied = Copied::new(&file, &images).unwrap();
        assert_eq!(files(), 2);
        fs::write(&file, "another").unwrap();
        assert!(!copied.is_of(&file, &images), "the file was changed");
        copy_or_name(&file, &images.join("changed")).unwrap();
        assert_eq!(fs::read(images.join("changed")).unwrap(), b"another");
        drop(copied);
        assert_eq!(files(), 2, "the old copy is gone");

        assert!(Copied::new(&file, &file).unwrap_err().contains("could not be copied to"));
        fs::remove_dir_all(&folder).unwrap();
    }
}
