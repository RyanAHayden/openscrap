//! Small pictures of picture files, read on threads of their own so that the window never waits for
//! one. Each is read once and kept.

use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::found_picture::Contrast;
use super::open::Picture;
use crate::gallery;

/// How many files are read at the same time.
const READERS: usize = 4;
/// How many small pictures are kept from one window to the next.
const KEPT: usize = 1000;
/// How often one that could not be read is tried again, by a loader that does that.
const AGAIN: u32 = 3;

/// A file, and how many pixels its small picture has at most each way.
type Wanted = (PathBuf, u32);

#[derive(Default)]
struct State {
    /// What to read, the last one asked for first: that is what is in view now.
    waiting: Vec<Wanted>,
    busy: HashSet<Wanted>,
    readers: usize,
    read: HashMap<Wanted, (Picture, Contrast)>,
    /// Those that could not be read and are tried again: how often that was, and when it is time.
    failed: HashMap<Wanted, (u32, Instant)>,
}

/// Makes the small picture of a file, or of something else that has a name like one.
type Read = dyn Fn(&Path, u32) -> Result<image::RgbaImage, Failed> + Send + Sync;

/// Whether what could not be read is worth another try.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failed {
    TryAgain,
    ForGood,
}

/// Reads small pictures. Its copies share what they read.
#[derive(Clone)]
pub(super) struct Loader(Arc<Mutex<State>>, Arc<Read>, Duration);

impl Default for Loader {
    fn default() -> Loader {
        Loader::reading(small)
    }
}

impl std::fmt::Debug for Loader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Loader").field("read", &self.state().read.len()).finish()
    }
}

impl Loader {
    /// One that makes its small pictures with this.
    pub(super) fn reading(
        read: impl Fn(&Path, u32) -> Option<image::RgbaImage> + Send + Sync + 'static,
    ) -> Loader {
        let read = move |file: &Path, side| read(file, side).ok_or(Failed::ForGood);
        Loader(Arc::default(), Arc::new(read), Duration::ZERO)
    }

    /// The same, but what is worth another try gets one after this pause, and then after longer
    /// ones, while it is in view.
    pub(super) fn trying_again(
        pause: Duration,
        read: impl Fn(&Path, u32) -> Result<image::RgbaImage, Failed> + Send + Sync + 'static,
    ) -> Loader {
        Loader(Arc::default(), Arc::new(read), pause)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The small picture of this file, or [`Picture::NotRead`] while it is still being read; the
    /// window is drawn again once it is there.
    pub(super) fn get(&self, ctx: &egui::Context, file: &Path, side: u32) -> Picture {
        self.get_with_contrast(ctx, file, side).0
    }

    /// The same, and where it can be seen.
    pub(super) fn get_with_contrast(
        &self,
        ctx: &egui::Context,
        file: &Path,
        side: u32,
    ) -> (Picture, Contrast) {
        let wanted = (file.to_path_buf(), side);
        let mut state = self.state();
        if let Some(read) = state.read.get(&wanted) {
            return read.clone();
        }
        let early = state.failed.get(&wanted).map(|(_, at)| at.duration_since(Instant::now()));
        if let Some(early) = early.filter(|early| !early.is_zero()) {
            ctx.request_repaint_after(early);
        } else if !state.busy.contains(&wanted) && !state.waiting.contains(&wanted) {
            state.waiting.push(wanted);
            if state.readers < READERS {
                state.readers += 1;
                let (loader, ctx) = (self.clone(), ctx.clone());
                std::thread::spawn(move || loader.read_all(&ctx));
            }
        }
        (Picture::NotRead, Contrast::ENOUGH)
    }

    /// Another list is shown: what is not read yet of the old one need not be. Too many kept ones
    /// go.
    pub(super) fn start_over(&self) {
        let mut state = self.state();
        state.waiting.clear();
        if state.read.len() > KEPT {
            state.read.clear();
        }
    }

    /// Try again to read those that could not be read.
    pub(super) fn forget_missing(&self) {
        let mut state = self.state();
        state.read.retain(|_, (picture, _)| *picture != Picture::Missing);
        state.failed.clear();
    }

    /// Read what waits until nothing does.
    fn read_all(&self, ctx: &egui::Context) {
        loop {
            let wanted = {
                let mut state = self.state();
                let Some(wanted) = state.waiting.pop() else {
                    state.readers -= 1;
                    return;
                };
                state.busy.insert(wanted.clone());
                wanted
            };
            // A broken file must not end the reading of the others.
            let small = catch_unwind(AssertUnwindSafe(|| (self.1)(&wanted.0, wanted.1)));
            let small = small.unwrap_or(Err(Failed::ForGood));
            let again = matches!(small, Err(Failed::TryAgain));
            let contrast = small.as_ref().map_or(Contrast::ENOUGH, Contrast::of);
            let picture = Picture::load(ctx, &wanted.0.to_string_lossy(), small.ok());
            let mut state = self.state();
            state.busy.remove(&wanted);
            let failed = state.failed.remove(&wanted).map_or(0, |(times, _)| times);
            if again && failed < AGAIN {
                let at = Instant::now() + self.2 * 2_u32.pow(failed);
                state.failed.insert(wanted, (failed + 1, at));
            } else {
                state.read.insert(wanted, (picture, contrast));
            }
            drop(state);
            ctx.request_repaint();
        }
    }
}

/// The picture in this file, `side` pixels at most each way; a smaller one keeps its size.
fn small(file: &Path, side: u32) -> Option<image::RgbaImage> {
    let picture = gallery::open_picture(file).ok()?;
    let fits = picture.width() <= side && picture.height() <= side;
    Some(if fits { picture } else { picture.thumbnail(side, side) }.into_rgba8())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn pictures_are_read_beside_the_window() {
        let dir = std::env::temp_dir().join(format!("openscrap-loader-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (good, bad) = (dir.join("good.png"), dir.join("bad.png"));
        image::RgbImage::new(400, 200).save(&good).unwrap();
        std::fs::write(&bad, "no picture").unwrap();
        let (loader, ctx) = (Loader::default(), egui::Context::default());
        let first = [&good, &bad].map(|file| loader.get(&ctx, file, 96));
        assert!(first == [Picture::NotRead, Picture::NotRead], "asking does not wait");
        let until = Instant::now() + Duration::from_secs(60);
        let read = loop {
            let now = [&good, &bad].map(|file| loader.get(&ctx, file, 96));
            if !now.contains(&Picture::NotRead) {
                break now;
            }
            assert!(Instant::now() < until, "never read");
            std::thread::sleep(Duration::from_millis(5));
        };
        let [Picture::Shown(texture), Picture::Missing] = read else { panic!("one is a picture") };
        assert_eq!(texture.resolution(), [96, 48]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
