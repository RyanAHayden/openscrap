//! The fonts of this machine, listed once for all who use them: the page renderer and the measuring
//! of text. Listing them takes tens of milliseconds, a copy of the list a few microseconds.

use std::sync::{LazyLock, Mutex, PoisonError};

use parley::fontique::{Collection, CollectionOptions};

static LISTED: LazyLock<Mutex<Collection>> = LazyLock::new(|| {
    Mutex::new(Collection::new(CollectionOptions { shared: false, system_fonts: true }))
});

/// The system's fonts, to add others to: what is added to one of these is not in the next. The
/// first call lists them; one made meanwhile waits for that.
pub fn collection() -> Collection {
    LISTED.lock().unwrap_or_else(PoisonError::into_inner).clone()
}
