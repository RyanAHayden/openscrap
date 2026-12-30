//! Whether two files hold the same bytes, remembered: the window has long ones compared on a thread of
//! its own before it adds a picture, so that adding it does not have to read them.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

/// Two files of at most this many bytes are compared at once: that is quicker than a frame.
const AT_ONCE: u64 = 1024 * 1024;

/// A file, its length, and when it was last changed.
pub(super) type Stamped = (PathBuf, u64, Option<SystemTime>);

/// What long files were compared, and whether they are the same.
static COMPARED: Mutex<Option<HashMap<(Stamped, Stamped), bool>>> = Mutex::new(None);

pub(super) fn stamped(file: &Path) -> Option<Stamped> {
    let about = fs::metadata(file).ok().filter(fs::Metadata::is_file)?;
    Some((file.to_path_buf(), about.len(), about.modified().ok()))
}

/// Whether this file is too long to be read or copied beside others in one frame.
pub(super) fn is_long(file: &Path) -> bool {
    fs::metadata(file).is_ok_and(|about| about.len() > AT_ONCE)
}

/// Whether the two are the same, where that is known without reading long files.
pub(super) fn known(one: &Path, other: &Path) -> Option<bool> {
    let Some((first, second)) = stamped(one).zip(stamped(other)) else { return Some(false) };
    if one == other {
        return Some(true);
    }
    if first.1 != second.1 {
        return Some(false);
    }
    if first.1 <= AT_ONCE {
        return Some(same_bytes(one, other));
    }
    let compared = COMPARED.lock().unwrap_or_else(PoisonError::into_inner);
    let compared = compared.as_ref()?;
    let both = (first, second);
    compared.get(&both).or_else(|| compared.get(&(both.1, both.0))).copied()
}

/// `to` is a copy of this file as it was then: what the file was compared with, the copy was too.
pub(super) fn copied(of: &Stamped, to: &Path) {
    let Some(to) = stamped(to).filter(|to| to.1 == of.1 && to.1 > AT_ONCE) else { return };
    let mut compared = COMPARED.lock().unwrap_or_else(PoisonError::into_inner);
    let compared = compared.get_or_insert_default();
    let others = compared.iter().filter_map(|((one, other), same)| {
        let with = if one == of {
            other
        } else if other == of {
            one
        } else {
            return None;
        };
        Some(((with.clone(), to.clone()), *same))
    });
    let others: Vec<_> = others.collect();
    compared.extend(others);
    compared.insert((of.clone(), to), true);
}

/// Compare them, however long they are, and remember it.
pub(super) fn compare(one: &Path, other: &Path) -> bool {
    if let Some(same) = known(one, other) {
        return same;
    }
    // Before the reading: after a change during it, they are compared again.
    let both = stamped(one).zip(stamped(other));
    let same = same_bytes(one, other);
    if let Some(both) = both {
        let mut compared = COMPARED.lock().unwrap_or_else(PoisonError::into_inner);
        compared.get_or_insert_default().insert(both, same);
    }
    same
}

fn same_bytes(one: &Path, other: &Path) -> bool {
    fs::read(one).ok().zip(fs::read(other).ok()).is_some_and(|(a, b)| a == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_files_are_compared_once_until_one_changes() {
        let folder =
            std::env::temp_dir().join(format!("openscrap-compared-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let (one, other) = (folder.join("one"), folder.join("other"));
        let mut bytes = vec![7; AT_ONCE as usize + 1];
        fs::write(&one, &bytes).unwrap();
        fs::write(&other, &bytes).unwrap();
        assert_eq!(known(&one, &other), None, "nobody read them");
        assert!(compare(&one, &other));
        assert_eq!(known(&one, &other), Some(true));

        bytes[AT_ONCE as usize] = 8;
        fs::write(&other, &bytes).unwrap();
        let later = SystemTime::now() + std::time::Duration::from_secs(5);
        fs::File::options().write(true).open(&other).unwrap().set_modified(later).unwrap();
        assert_eq!(known(&one, &other), None, "it was changed");
        assert!(!compare(&one, &other));
        assert_eq!(known(&one, &other), Some(false));

        fs::write(&other, &bytes[1..]).unwrap();
        assert_eq!(known(&one, &other), Some(false), "another length");
        fs::write(&one, &bytes[1..]).unwrap();
        assert_eq!(known(&one, &other), Some(true), "short ones are compared at once");
        fs::remove_file(&other).unwrap();
        assert_eq!(known(&one, &other), Some(false), "one is gone");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_copy_of_a_long_file_is_known_as_the_file_is() {
        let folder = std::env::temp_dir().join(format!("openscrap-known-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let [file, same, another, copy] =
            ["file", "same", "another", "copy"].map(|name| folder.join(name));
        let mut bytes = vec![7; AT_ONCE as usize + 1];
        fs::write(&file, &bytes).unwrap();
        fs::write(&same, &bytes).unwrap();
        bytes[0] = 8;
        fs::write(&another, &bytes).unwrap();
        assert_eq!(known(&file, &file), Some(true), "it is itself");
        assert!(compare(&file, &same));
        assert!(!compare(&another, &file));
        assert_eq!(known(&file, &another), Some(false), "either way round");

        let of = stamped(&file).unwrap();
        fs::copy(&file, &copy).unwrap();
        assert_eq!(known(&file, &copy), None, "nobody told");
        copied(&of, &copy);
        assert_eq!(known(&file, &copy), Some(true));
        assert_eq!(known(&same, &copy), Some(true));
        assert_eq!(known(&another, &copy), Some(false));

        let later = SystemTime::now() + std::time::Duration::from_secs(5);
        fs::File::options().write(true).open(&copy).unwrap().set_modified(later).unwrap();
        assert_eq!(known(&file, &copy), None, "it was changed");
        fs::remove_dir_all(&folder).unwrap();
    }
}
