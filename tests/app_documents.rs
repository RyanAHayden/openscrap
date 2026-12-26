//! Which folder is the user's documents folder, with a faked answer from Windows.

use std::path::{Path, PathBuf};

use openscrap::app::save::documents_or_home;

const DESKTOP: &str = "XDG_DOCUMENTS_DIR=\"$HOME/Papiere\"";

#[test]
fn a_moved_documents_folder_is_the_one_windows_tells() {
    let moved = PathBuf::from("/users/ann/OneDrive/Documents");
    let home = Path::new("/users/ann");
    for (home, desktop) in [(Some(home), ""), (Some(home), DESKTOP), (None, "")] {
        assert_eq!(documents_or_home(Some(moved.clone()), home, desktop), Some(moved.clone()));
    }
}

#[test]
fn with_no_answer_it_is_looked_for_in_the_home_folder() {
    let home = Some(Path::new("/home/ann"));
    assert_eq!(documents_or_home(None, home, ""), Some("/home/ann/Documents".into()));
    assert_eq!(documents_or_home(None, home, DESKTOP), Some("/home/ann/Papiere".into()));
    assert_eq!(documents_or_home(None, None, DESKTOP), None);
}
