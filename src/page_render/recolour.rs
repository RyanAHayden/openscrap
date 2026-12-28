//! Adjust color beside the window: a large picture on the screen is recoloured on a thread of its
//! own, and is drawn in the colours it had until that is done. Everything else that draws a page
//! (a page export, a thumbnail, a preview) waits for the colours, as [`Images::adjusted`] gives them.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use vello::Scene;

use super::pictures::{Images, Picture, adjust_picture};
use crate::model::{AdjustColour, ItemId, Page};

/// A picture of at most this many pixels is recoloured at once: it takes a few milliseconds, and
/// the old colours would only flicker.
const AT_ONCE: u64 = 256 * 256;
/// How many pictures are recoloured at the same time. Each takes up to 64 MB.
const SIDE_BY_SIDE: usize = 4;

/// Tells the window to draw again.
type Wake = Arc<dyn Fn() + Send + Sync>;

/// A picture in the colours of one Adjust color.
#[derive(Clone)]
struct Coloured {
    source: String,
    adjust: AdjustColour,
    picture: Picture,
}

/// A picture that is being recoloured.
struct Job {
    source: String,
    adjust: AdjustColour,
    /// The item it was first asked for; `None` once another page is shown.
    item: Option<ItemId>,
    made: Receiver<Picture>,
}

/// What [`Images`] keeps of the pictures recoloured beside the window.
#[derive(Default)]
pub(super) struct Recolouring {
    /// Set while the page is drawn for the screen.
    wake: Option<Wake>,
    /// The changed colours each item on the screen has now.
    shown: HashMap<ItemId, Coloured>,
    jobs: Vec<Job>,
}

/// A copy of [`Images`] draws elsewhere: it starts with nothing on the screen.
impl Clone for Recolouring {
    fn clone(&self) -> Recolouring {
        Recolouring::default()
    }
}

impl std::fmt::Debug for Recolouring {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Recolouring").field("jobs", &self.jobs.len()).finish_non_exhaustive()
    }
}

impl Recolouring {
    /// The file `source` names is another one now.
    pub(super) fn file_changed(&mut self, source: &str) {
        self.shown.retain(|_, shown| shown.source != source);
        self.jobs.retain(|job| job.source != source);
    }

    /// Recolour this picture on a thread of its own, unless it is being done or enough others are.
    /// False when no thread can be started.
    fn start(
        &mut self,
        item: ItemId,
        source: &str,
        adjust: &AdjustColour,
        plain: &Picture,
    ) -> bool {
        // One at a time for each item: a slider dragged along asks for new colours every frame.
        let busy =
            |job: &Job| job.item == Some(item) || (job.source == source && job.adjust == *adjust);
        if self.jobs.len() >= SIDE_BY_SIDE || self.jobs.iter().any(busy) {
            // Asked for again when one is done, as the page is drawn again then.
            return true;
        }
        let Some(wake) = self.wake.clone() else { return false };
        let (done, made) = channel();
        let (plain, colours) = (plain.clone(), *adjust);
        let work = move || {
            // Nobody waits for it when the file changed or the scrapbook was closed.
            if done.send(adjust_picture(&plain, &colours)).is_ok() {
                wake();
            }
        };
        let started = std::thread::Builder::new().name("adjust color".into()).spawn(work).is_ok();
        if started {
            let (source, adjust) = (source.to_string(), *adjust);
            self.jobs.push(Job { source, adjust, item: Some(item), made });
        }
        started
    }
}

/// [`super::scene`] for the window, which must not stand still: a large picture whose colours are
/// not worked out yet has its old ones in it. `wake` is called when that changes; then
/// [`Images::take_recoloured`] and draw again.
pub fn screen_scene(
    page: &Page,
    images: &mut Images,
    pixels_per_inch: f64,
    wake: impl Fn() + Send + Sync + 'static,
) -> Scene {
    images.recolouring.wake = Some(Arc::new(wake));
    let scene = super::scene(page, images, pixels_per_inch);
    images.recolouring.wake = None;
    images.recolouring.shown.retain(|id, _| page.get(*id).is_some());
    scene
}

impl Images {
    /// Take in the pictures recoloured since the last time. [`Images::generation`] changes when
    /// there are any.
    pub fn take_recoloured(&mut self) {
        let mut waiting = Vec::new();
        for job in std::mem::take(&mut self.recolouring.jobs) {
            match job.made.try_recv() {
                Ok(picture) => {
                    self.keep_adjusted(&job.source, &job.adjust, &picture);
                    if let Some(item) = job.item {
                        let shown = Coloured { source: job.source, adjust: job.adjust, picture };
                        self.recolouring.shown.insert(item, shown);
                    }
                    self.redraw();
                }
                Err(TryRecvError::Empty) => waiting.push(job),
                Err(TryRecvError::Disconnected) => {}
            }
        }
        self.recolouring.jobs = waiting;
    }

    /// Another page is shown: its items have no old colours yet.
    pub(crate) fn forget_shown_colours(&mut self) {
        self.recolouring.shown.clear();
        for job in &mut self.recolouring.jobs {
            job.item = None;
        }
    }

    /// The picture of an item with its colours changed. On the screen, a large one whose colours
    /// are not worked out yet is given in the colours the item had before.
    pub(super) fn item_picture(
        &mut self,
        item: ItemId,
        source: &str,
        adjust: &AdjustColour,
    ) -> Option<Picture> {
        if self.recolouring.wake.is_none() {
            return self.adjusted(source, adjust);
        }
        let plain = self.get(source)?;
        if !adjust.enabled {
            self.recolouring.shown.remove(&item);
            return Some(plain);
        }
        let old = self.recolouring.shown.get(&item).filter(|shown| shown.source == source);
        // Kept here for as long as it is shown: a page can have more than `adjusted` keeps.
        if let Some(shown) = old.filter(|shown| shown.adjust == *adjust) {
            return Some(shown.picture.clone());
        }
        let old = old.map_or_else(|| plain.clone(), |shown| shown.picture.clone());
        let small = u64::from(plain.width) * u64::from(plain.height) <= AT_ONCE;
        let ready = small || self.kept_adjusted(source, adjust).is_some();
        if !ready && self.recolouring.start(item, source, adjust, &plain) {
            return Some(old);
        }
        let picture = self.adjusted(source, adjust)?;
        let shown = Coloured { source: source.into(), adjust: *adjust, picture: picture.clone() };
        self.recolouring.shown.insert(item, shown);
        Some(picture)
    }
}
