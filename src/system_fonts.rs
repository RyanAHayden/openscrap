//! What the page renderer and the measuring of text both need of the fonts: the list of this
//! machine's, made once, and the files of the content folders' own. Getting them takes tens of
//! milliseconds, long enough to be seen as a stop, so the app does it beside its window as it
//! starts ([`prepare_beside`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use parley::fontique::{Blob, Collection, CollectionOptions};

static LISTED: LazyLock<Mutex<Collection>> = LazyLock::new(|| {
    Mutex::new(Collection::new(CollectionOptions { shared: false, system_fonts: true }))
});

/// The font files read ahead.
static READ: LazyLock<Mutex<HashMap<PathBuf, Blob<u8>>>> = LazyLock::new(Mutex::default);

/// The system's fonts, to add others to: what is added to one of these is not in the next. The
/// first call lists them; one made meanwhile waits for that.
pub fn collection() -> Collection {
    LISTED.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// A font file's data, from the disk unless it was read ahead.
pub fn read(file: &Path) -> std::io::Result<Blob<u8>> {
    let ahead = READ.lock().unwrap_or_else(PoisonError::into_inner).get(file).cloned();
    ahead.map_or_else(|| std::fs::read(file).map(Blob::from), Ok)
}

/// On a thread of its own, list the system's fonts, read the default one, and read the font files
/// that go with these folders. The files are only read: they are used once they are added
/// ([`crate::text_metrics::add_fonts_for_root`]), so nothing is measured differently for this.
pub fn prepare_beside(roots: Vec<PathBuf>) {
    let prepare = move || {
        crate::text_metrics::measure(crate::text_metrics::HEIGHT_SAMPLE, "", 700.0);
        for folder in roots.iter().flat_map(|root| crate::page_render::font_folders_for(root)) {
            let Ok(entries) = std::fs::read_dir(folder) else { continue };
            for file in entries.filter_map(|entry| Some(entry.ok()?.path())) {
                if !crate::page_render::is_font_file(&file) {
                    continue;
                }
                let Ok(data) = read(&file) else { continue };
                READ.lock().unwrap_or_else(PoisonError::into_inner).insert(file, data);
            }
        }
    };
    // Without a thread, each is done when it is first needed.
    let _ = std::thread::Builder::new().name("fonts".to_string()).spawn(prepare);
}
