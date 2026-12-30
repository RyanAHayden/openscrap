//! Adjust color beside the window: a large picture on the screen is recoloured on a thread of its
//! own, and is drawn in the colours it had until that is done. Everything else that draws a page
//! (a page export, a thumbnail, a preview) waits for the colours, as [`Images::adjusted`] gives them.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use vello::Scene;
use vello::peniko::ImageData;

use super::copies::Copy;
use super::halves::all_halves;
use super::loading::Wake;
use super::pictures::{Images, Picture, adjust_picture};
use crate::model::{AdjustColour, ItemId, Page};

/// A picture of at most this many pixels is recoloured at once: it takes a few milliseconds, and
/// the old colours would only flicker.
const AT_ONCE: u64 = 256 * 256;
/// How many pictures are recoloured at the same time. Each takes up to 64 MB.
const SIDE_BY_SIDE: usize = 4;

/// A picture in the colours of one Adjust color.
#[derive(Clone)]
struct Coloured {
    source: String,
    adjust: AdjustColour,
    picture: Picture,
}

/// Recolours a picture for a page that draws none with a longer side than this.
type Work = Box<dyn FnOnce(Option<u32>) + Send>;

/// A recoloured picture, and what the page may draw it from: its halves, and copies of these when
/// the page has too much picture.
struct Made {
    picture: Picture,
    halves: Vec<ImageData>,
    copies: Vec<Copy>,
}

/// A picture that is being recoloured.
struct Job {
    source: String,
    adjust: AdjustColour,
    /// The item it was first asked for; `None` once another page is shown.
    item: Option<ItemId>,
    made: Receiver<Made>,
}

/// What [`Images`] keeps of the pictures recoloured beside the window.
#[derive(Default)]
pub(super) struct Recolouring {
    /// Set while the page is drawn for the screen.
    wake: Option<Wake>,
    /// The changed colours each item on the screen has now.
    shown: HashMap<ItemId, Coloured>,
    jobs: Vec<Job>,
    /// The work of the newest jobs, until the scene that asked for them is made.
    to_start: Vec<Work>,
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

    /// Have this picture recoloured on a thread of its own once the scene is made, unless it is
    /// being done or enough others are.
    fn want(&mut self, item: ItemId, source: &str, adjust: &AdjustColour, plain: &Picture) {
        // One at a time for each item: a slider dragged along asks for new colours every frame.
        let busy =
            |job: &Job| job.item == Some(item) || (job.source == source && job.adjust == *adjust);
        if self.jobs.len() >= SIDE_BY_SIDE || self.jobs.iter().any(busy) {
            // Asked for again when one is done, as the page is drawn again then.
            return;
        }
        let Some(wake) = self.wake.clone() else { return };
        let (done, made) = channel();
        let (plain, colours) = (plain.clone(), *adjust);
        self.to_start.push(Box::new(move |limit| {
            let picture = adjust_picture(&plain, &colours);
            // These take long too.
            let halves = all_halves(&picture.data);
            let sizes = std::iter::once(&picture.data).chain(&halves);
            let copies = sizes.filter_map(|size| Copy::of(size, limit)).collect();
            // Nobody waits for it when the file changed or the scrapbook was closed.
            if done.send(Made { picture, halves, copies }).is_ok() {
                wake();
            }
        }));
        let (source, adjust) = (source.to_string(), *adjust);
        self.jobs.push(Job { source, adjust, item: Some(item), made });
    }

    /// Start what the scene asked for. `limit`: the longest side it draws a picture with.
    fn start(&mut self, limit: Option<u32>) {
        for work in self.to_start.drain(..) {
            let thread = std::thread::Builder::new().name("adjust color".into());
            // Without a thread the old colours stay until the page is changed again.
            if let Err(e) = thread.spawn(move || work(limit)) {
                eprintln!("adjust color: {e}");
            }
        }
    }
}

/// [`super::scene`] for the window, which must not stand still: a large picture whose colours are
/// not worked out yet has its old ones in it, and on a page just opened a picture that is not read
/// yet has a stand-in: call [`Images::start_loading`] once the scene is drawn. `wake` is called when that changes; then [`Images::take_recoloured`] and
/// [`Images::take_loaded`], and draw again.
pub fn screen_scene(
    page: &Page,
    images: &mut Images,
    pixels_per_inch: f64,
    wake: impl Fn() + Send + Sync + 'static,
) -> Scene {
    let wake: Wake = Arc::new(wake);
    images.loading.start_screen(page, wake.clone());
    images.recolouring.wake = Some(wake);
    images.halves.start_screen();
    let scene = super::scene(page, images, pixels_per_inch);
    images.keep_halves_of_shadows();
    images.halves.end_screen();
    images.end_loading_scene();
    images.recolouring.wake = None;
    let limit = images.copies.last_limit();
    images.recolouring.start(limit);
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
                Ok(Made { picture, halves, copies }) => {
                    self.halves.add(&picture.data, halves);
                    copies.into_iter().for_each(|copy| self.copies.add(copy));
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

    /// Another page is shown: its items have no old colours yet, and what it is drawn from is read
    /// beside the window.
    pub(crate) fn another_page(&mut self) {
        self.loading.another_page();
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
        if !ready {
            self.recolouring.want(item, source, adjust, &plain);
            return Some(old);
        }
        let picture = self.adjusted(source, adjust)?;
        let shown = Coloured { source: source.into(), adjust: *adjust, picture: picture.clone() };
        self.recolouring.shown.insert(item, shown);
        Some(picture)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use super::*;
    use crate::model::{ItemKind, PictureLook, Placement, Size};
    use crate::page_render::{MAX_SIDE, picture_from_rgba};

    /// On a page with too much picture, the copy a recoloured photo is drawn from is there before
    /// the page is drawn with it.
    #[test]
    fn the_scaled_down_copy_is_made_beside_the_window_too() {
        let mut images = Images::new();
        let mut page = Page::new(Size::new(3.0, 2.0));
        let mut last = None;
        for at in 0..6u8 {
            let photo =
                image::RgbaImage::from_pixel(MAX_SIDE, MAX_SIDE, image::Rgba([at, 90, 40, 255]));
            images.picture_added(&at.to_string(), None, picture_from_rgba(photo));
            let kind = ItemKind::Photo { source: at.to_string() };
            last = Some(page.add(kind, Placement::new(f64::from(at % 3), 0.0, 1.0, 1.0)));
        }
        // So large that no smaller half will do.
        let large = f64::from(MAX_SIDE);
        while {
            screen_scene(&page, &mut images, large, || {});
            images.start_loading();
            images.page_loads()
        } {
            std::thread::sleep(Duration::from_millis(5));
            images.take_loaded();
        }
        let adjust = AdjustColour { enabled: true, hue: 0.5, ..AdjustColour::default() };
        let look = PictureLook { adjust, ..PictureLook::default() };
        page.set_look(last.unwrap(), look).unwrap();
        let (tell, told) = channel();
        screen_scene(&page, &mut images, large, move || tell.send(()).unwrap());
        told.recv_timeout(Duration::from_secs(120)).unwrap();
        images.take_recoloured();
        let made = images.kept_adjusted("5", &adjust).unwrap().data.clone();
        assert!(images.copies.last_limit().is_some_and(|limit| limit < MAX_SIDE));
        assert!(images.copies.has(&made));
    }
}
