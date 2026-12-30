//! Opening a page beside the window: what a page that was just opened is drawn from is read and made
//! on threads of its own, several at once. Until a picture is there a light stand-in is drawn for
//! it. This is only for the screen, and only until the page is whole: a picture changed or added
//! later is read when it is drawn, so that it does not flicker. Only those of objects pasted from
//! another scrapbook are read as on a page just opened. The sharp shadows and the scaled-down
//! copies a zoomed page waits for are made here too ([`super::follow`]). Everything else that draws a
//! page (an export, a print, a thumbnail) waits for each picture.

use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvError, TryRecvError, channel};

use vello::Scene;
use vello::kurbo::{Affine, Rect};
use vello::peniko::{Color, Fill, ImageData};

use super::copies::Copy;
use super::halves::all_halves;
use super::pictures::{Images, Picture, any_see_through, read_mask, read_picture};
use super::shadow::ShadowPicture;
use crate::model::{Item, ItemId, ItemKind, Mask, Page, TextFill};

/// What is drawn for a picture that is not read yet: a light grey, seen on white too.
const STAND_IN: Color = Color::from_rgb8(NOT_READ, NOT_READ, NOT_READ);
/// Its red, its green and its blue.
pub(crate) const NOT_READ: u8 = 228;
/// The halves of a picture of at most this many pixels are made at once: that takes a moment.
const AT_ONCE: u64 = 256 * 256;

/// Tells the window to draw again.
pub(super) type Wake = Arc<dyn Fn() + Send + Sync>;

/// Something a page is drawn from, that is read or made beside the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum What {
    /// The picture of this source.
    Picture(String),
    /// The mask of this source, inverted or not.
    Mask(String, bool),
    /// The halves of the picture with these pixels.
    Halves(u64),
    /// The shadow of this name.
    Shadow(String),
    /// The copy of the picture with these pixels, with this longest side.
    Copy(u64, u32),
}

/// What came of it.
pub(super) enum Made {
    /// A picture or a mask; `None` when it cannot be read.
    Read(Option<Prepared>),
    Halves(Prepared),
    /// A shadow and its halves: a page with too much picture may be drawn from one of them.
    Shadow(ShadowPicture, Vec<ImageData>),
    Copy(Copy),
}

/// A picture with what the window needs to draw it without delay.
pub(super) struct Prepared {
    picture: Picture,
    halves: Vec<ImageData>,
    see_through: bool,
}

impl Prepared {
    fn of(picture: Picture) -> Prepared {
        let halves = all_halves(&picture.data);
        let see_through = any_see_through(&picture.data);
        Prepared { picture, halves, see_through }
    }
}

struct Job {
    what: What,
    made: Receiver<Made>,
    /// Does it, until it is started.
    work: Option<Box<dyn FnOnce() + Send>>,
}

/// How far the page on the screen is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum State {
    /// Another page is shown, and was not drawn yet.
    #[default]
    New,
    /// Something of it is still read or made.
    Loading,
    /// It was drawn whole.
    Whole,
}

/// What [`Images`] keeps of the page being opened.
#[derive(Default)]
pub(super) struct Loading {
    /// Set while the page is drawn for the screen.
    wake: Option<Wake>,
    state: State,
    /// The items that were not drawn whole yet.
    items: HashSet<ItemId>,
    /// Whether the background was not either.
    background: bool,
    /// The item being drawn, when it is one of these.
    item: Option<ItemId>,
    /// Whether something of it is not there.
    item_waits: bool,
    /// Whether something of the page is not there.
    page_waits: bool,
    /// Whether what is there is not drawn yet, as the graphics card has no room for it so far.
    held: bool,
    /// The items and the background that waited before the last scene was made.
    before: (HashSet<ItemId>, bool),
    /// Whether a thread failed: then nothing of this page is made beside the window any more.
    failed: bool,
    jobs: Vec<Job>,
}

/// A copy of [`Images`] draws elsewhere: it starts with nothing on the screen.
impl Clone for Loading {
    fn clone(&self) -> Loading {
        Loading::default()
    }
}

impl std::fmt::Debug for Loading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = f.debug_struct("Loading");
        out.field("state", &self.state).field("jobs", &self.jobs.len()).finish_non_exhaustive()
    }
}

/// How much is read or made at the same time. Reading a large photo takes some 200 MB.
fn side_by_side() -> usize {
    std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(2, 8))
}

impl Loading {
    /// Another page is shown.
    pub(super) fn another_page(&mut self) {
        self.state = State::New;
        self.failed = false;
    }

    /// These items are new on the page shown, with pictures that were never read.
    fn items_added(&mut self, items: impl IntoIterator<Item = ItemId>) {
        if self.failed {
            return;
        }
        if self.state == State::Whole {
            self.state = State::Loading;
            self.items.clear();
            self.background = false;
        }
        self.items.extend(items);
    }

    pub(super) fn start_screen(&mut self, page: &Page, wake: Wake) {
        self.wake = Some(wake);
        self.page_waits = false;
        if self.state == State::New {
            self.state = State::Loading;
            self.items = page.items().iter().map(|item| item.id).collect();
            self.background = true;
        }
        self.items.retain(|id| page.get(*id).is_some());
        self.before = (self.items.clone(), self.background);
    }

    /// The last scene was not drawn: what was new in it waits as before.
    fn undo_scene(&mut self) {
        (self.items, self.background) = self.before.clone();
        self.state = State::Loading;
    }

    /// The scene for the screen is made. Whether it must be made again at once.
    fn end_screen(&mut self) -> bool {
        let wake = self.wake.take();
        if self.state != State::Loading {
            return false;
        }
        if !self.page_waits {
            self.state = State::Whole;
            return false;
        }
        // Nothing is on its way: make what is missing while the page is drawn.
        let stuck = self.jobs.is_empty() && !self.held;
        if let Some(wake) = wake.filter(|_| stuck) {
            self.state = State::Whole;
            wake();
        }
        stuck
    }

    /// Whether the scene being made is for the screen, of a page that is not whole yet.
    pub(super) fn on(&self) -> bool {
        self.wake.is_some() && self.state == State::Loading
    }

    /// Whether what is being drawn can be drawn stretched until the sharp one is made beside the
    /// window: on the screen, and not in an item the page still waits for.
    pub(super) fn follows(&self) -> bool {
        self.wake.is_some() && !self.failed && self.item.is_none()
    }

    /// The page is zoomed: the sharper shadows and copies that are on their way are for a zoom that
    /// is over.
    pub(super) fn drop_sharper(&mut self) {
        if self.state == State::Whole {
            self.jobs.retain(|job| !matches!(job.what, What::Shadow(_) | What::Copy(..)));
        }
    }

    /// The thread for something failed: what is missing is made while the page is drawn.
    fn give_up(&mut self) {
        self.state = State::Whole;
        self.failed = true;
    }

    /// Something of the page is not there: have it made by [`Images::start_loading`], unless it is
    /// being done or enough else is. It is asked for again when something is done, as the page is drawn
    /// again then.
    fn want(&mut self, what: What, work: impl FnOnce() -> Made + Send + 'static) {
        self.page_waits = true;
        let busy = self.jobs.len() >= side_by_side() || self.jobs.iter().any(|j| j.what == what);
        let Some(wake) = self.wake.clone().filter(|_| !busy) else { return };
        let (done, made) = channel();
        let work = move || {
            // The window is told when the work fails, too: it finds the channel closed.
            let made = catch_unwind(AssertUnwindSafe(work));
            // Nobody waits for it when the file changed or the scrapbook was closed.
            let waited_for = made.map_or(true, |made| done.send(made).is_ok());
            drop(done);
            if waited_for {
                wake();
            }
        };
        self.jobs.push(Job { what, made, work: Some(Box::new(work)) });
    }

    /// Whether anything but copies is on its way: what comes may change how small they must be.
    fn more_to_come(&self) -> bool {
        !self.items.is_empty() || self.jobs.iter().any(|job| !matches!(job.what, What::Copy(..)))
    }

    /// The file `source` names is another one now.
    pub(super) fn file_changed(&mut self, source: &str) {
        self.jobs.retain(|job| match &job.what {
            What::Picture(name) | What::Mask(name, _) => name != source,
            What::Shadow(_) => false,
            What::Halves(_) | What::Copy(..) => true,
        });
    }

    /// Files are looked for elsewhere now.
    pub(super) fn folders_changed(&mut self) {
        self.jobs.retain(|job| matches!(job.what, What::Halves(_) | What::Copy(..)));
    }
}

impl Images {
    /// Whether the page on the screen still waits for a picture, or for something made from one.
    pub fn page_loads(&self) -> bool {
        self.loading.state == State::Loading
    }

    /// Whether another page is shown, and was not drawn yet.
    pub(crate) fn is_new_page(&self) -> bool {
        self.loading.state == State::New
    }

    /// Whether the pictures of a page being opened that were not drawn yet still wait for room on the
    /// graphics card: until then each has its stand-in.
    pub(crate) fn hold_loaded(&mut self, held: bool) {
        self.loading.held = held;
    }

    /// The scene made last is not drawn, as the graphics card has no room for what is new in it.
    pub(crate) fn undo_loading_scene(&mut self) {
        self.loading.undo_scene();
    }

    /// These items were pasted on the page shown from another scrapbook: as on a page just opened,
    /// their pictures are read beside the window, and each has a stand-in until then.
    pub(crate) fn items_pasted(&mut self, items: impl IntoIterator<Item = ItemId>) {
        self.loading.items_added(items);
    }

    /// Whether the picture of this item is still being read, or waits for its turn.
    pub(crate) fn is_read_beside(&self, item: &Item) -> bool {
        let unread = |source| self.kept_picture(source).is_none();
        self.page_loads()
            && self.loading.items.contains(&item.id)
            && item_source(item).is_some_and(unread)
    }

    /// Whether the page shows a stand-in for this item, as something of it is not there yet.
    pub(crate) fn item_waits(&self, id: ItemId) -> bool {
        self.page_loads() && self.loading.items.contains(&id)
    }

    /// The mask, inverted as it says, when it was looked for: `None` inside when it cannot be read.
    pub(crate) fn known_mask(&self, mask: &Mask) -> Option<Option<Picture>> {
        self.kept_mask(&(mask.source.clone(), mask.invert))
    }

    /// Take in one of the things read and made since the last time, so that no frame has to give
    /// the graphics card many. [`Images::generation`] changes when there is one. True when there may
    /// be more: draw another frame.
    pub fn take_loaded(&mut self) -> bool {
        for at in 0..self.loading.jobs.len() {
            let made = match self.loading.jobs[at].made.try_recv() {
                Ok(made) => Ok(made),
                Err(TryRecvError::Disconnected) => Err(RecvError),
                Err(TryRecvError::Empty) => continue,
            };
            let what = self.loading.jobs.remove(at).what;
            self.take_in(what, made);
            self.redraw();
            return !self.loading.jobs.is_empty();
        }
        false
    }

    /// Whether something the page is drawn from is still read or made beside the window.
    pub(crate) fn makes_more(&self) -> bool {
        !self.loading.jobs.is_empty()
    }

    /// Start reading and making what the scene from [`super::screen_scene`] has no picture for. To be
    /// called once that is drawn: the threads take so much memory at once that the graphics card's
    /// driver waits for its own.
    pub fn start_loading(&mut self) {
        let mut failed = false;
        self.loading.jobs.retain_mut(|job| {
            let Some(work) = job.work.take() else { return true };
            let started = std::thread::Builder::new().name("page loading".into()).spawn(work);
            if let Err(e) = &started {
                eprintln!("page loading: {e}");
                failed = true;
            }
            started.is_ok()
        });
        if failed {
            self.loading.give_up();
            self.redraw();
        }
    }

    /// Wait for this when it is on its way. Whether it was.
    pub(super) fn wait_for(&mut self, what: &What) -> bool {
        self.start_loading();
        let Some(at) = self.loading.jobs.iter().position(|job| job.what == *what) else {
            return false;
        };
        let Job { what, made, .. } = self.loading.jobs.remove(at);
        self.take_in(what, made.recv());
        self.redraw();
        true
    }

    fn take_in(&mut self, what: What, made: Result<Made, RecvError>) {
        match (what, made) {
            (What::Picture(source), made) => {
                let picture = made.ok().and_then(|made| self.take_prepared(made));
                self.keep_picture(source, picture);
            }
            (What::Mask(source, invert), made) => {
                let mask = made.ok().and_then(|made| self.take_prepared(made));
                self.keep_mask((source, invert), mask);
            }
            (What::Shadow(name), Ok(Made::Shadow(shadow, halves))) => {
                self.halves.add(&shadow.image, halves);
                self.keep_shadow(name, shadow);
            }
            (_, Ok(Made::Copy(copy))) => self.copies.add(copy),
            (_, Ok(made)) => {
                self.take_prepared(made);
            }
            (_, Err(_)) => self.loading.give_up(),
        }
    }

    fn take_prepared(&mut self, made: Made) -> Option<Picture> {
        let (Made::Read(Some(prepared)) | Made::Halves(prepared)) = made else { return None };
        let Prepared { picture, halves, see_through } = prepared;
        self.note_see_through(&picture.data, see_through);
        self.halves.add(&picture.data, halves);
        Some(picture)
    }

    pub(super) fn end_loading_scene(&mut self) {
        if self.loading.end_screen() {
            self.redraw();
        }
    }

    /// Whether the background's picture can be drawn now.
    pub(super) fn background_is_there(&mut self, source: &str) -> bool {
        if !self.loading.on() || !self.loading.background {
            return true;
        }
        let there = self.picture_is_there(source);
        self.loading.page_waits |= self.loading.held;
        self.loading.background = !there || self.loading.held;
        !self.loading.background
    }

    /// An item is drawn next, until [`Images::end_item`]. Whether all its pictures are there.
    pub(super) fn start_item(&mut self, item: &Item) -> bool {
        self.loading.item = None;
        if !self.loading.on() || !self.loading.items.contains(&item.id) {
            return true;
        }
        self.loading.item = Some(item.id);
        self.loading.item_waits = false;
        // All are asked for, not only the first that is not there.
        let source = item_source(item);
        let mut there = source.is_none_or(|source| self.picture_is_there(source));
        for mask in [&item.look.eraser, &item.look.shape].into_iter().flatten() {
            there &= self.mask_is_there(mask);
        }
        let recoloured = source.filter(|_| there && item.look.adjust.enabled);
        if let Some(source) = recoloured.filter(|_| !matches!(item.kind, ItemKind::Text(_))) {
            let picture = self.item_picture(item.id, source, &item.look.adjust);
            there = picture.is_none_or(|picture| self.is_prepared(&picture));
        }
        if self.loading.held && (source.is_some() || item.look.shadow.enabled) {
            self.loading.page_waits = true;
            there = false;
        }
        self.loading.item_waits = !there;
        there
    }

    /// The item was drawn, or its stand-in.
    pub(super) fn end_item(&mut self) {
        if let Some(item) = self.loading.item.take()
            && !self.loading.item_waits
        {
            self.loading.items.remove(&item);
        }
    }

    fn picture_is_there(&mut self, source: &str) -> bool {
        if let Some(found) = self.kept_picture(source) {
            return found.is_none_or(|picture| self.is_prepared(&picture));
        }
        let Some(path) = self.resolve(source) else {
            self.keep_picture(source.to_string(), None);
            return true;
        };
        self.loading.want(What::Picture(source.to_string()), move || {
            Made::Read(read_picture(&path).ok().map(Prepared::of))
        });
        false
    }

    fn mask_is_there(&mut self, mask: &Mask) -> bool {
        let key = (mask.source.clone(), mask.invert);
        if let Some(found) = self.kept_mask(&key) {
            return found.is_none_or(|picture| self.is_prepared(&picture));
        }
        let Some(path) = self.resolve(&mask.source) else {
            self.keep_mask(key, None);
            return true;
        };
        let invert = mask.invert;
        self.loading.want(What::Mask(key.0, invert), move || {
            Made::Read(read_mask(&path, invert).ok().map(Prepared::of))
        });
        false
    }

    /// Whether the picture's halves are there. They are let go of when another page is shown.
    fn is_prepared(&mut self, picture: &Picture) -> bool {
        if u64::from(picture.width) * u64::from(picture.height) <= AT_ONCE
            || self.halves.has_all(&picture.data)
        {
            return true;
        }
        let picture = picture.clone();
        self.loading.want(What::Halves(picture.data.data.id()), move || {
            Made::Halves(Prepared::of(picture))
        });
        false
    }

    /// Whether the item being drawn is one the page still waits for: its shadow is made beside the
    /// window.
    pub(super) fn item_waits_for_shadow(&self) -> bool {
        self.loading.item.is_some() && self.loading.on()
    }

    /// Have a shadow made beside the window.
    pub(super) fn want_shadow(
        &mut self,
        name: &str,
        make: impl FnOnce() -> ShadowPicture + Send + 'static,
    ) {
        self.loading.item_waits = true;
        self.loading.want(What::Shadow(name.to_string()), move || {
            let shadow = make();
            let halves = all_halves(&shadow.image);
            Made::Shadow(shadow, halves)
        });
    }

    /// Whether this can be drawn: false when the page has too much picture and waits for the
    /// scaled-down copy.
    pub(super) fn copy_is_there(&mut self, image: &ImageData) -> bool {
        let opening = self.loading.on();
        if !(opening || self.loading.follows()) || self.copies.is_there(image) {
            return true;
        }
        self.note_rough();
        self.loading.page_waits = true;
        if (opening || !self.zooming())
            && !self.loading.more_to_come()
            && let Some(limit) = self.copies.limit()
        {
            let image = image.clone();
            let what = What::Copy(image.data.id(), limit);
            // Longer than the limit, or it would be there.
            self.loading.want(what, move || match Copy::of(&image, Some(limit)) {
                Some(copy) => Made::Copy(copy),
                None => Made::Read(None),
            });
        }
        false
    }

    /// The sources of the page's pictures that were looked for and not found.
    pub(crate) fn known_missing(&self, page: &Page) -> Vec<String> {
        let mut sources = super::sources(page);
        sources.retain(|source| matches!(self.kept_picture(source), Some(None)));
        sources
    }
}

/// The picture an item is drawn from, or its letters are filled with.
pub(crate) fn item_source(item: &Item) -> Option<&str> {
    use crate::model::Paper;
    let source = match &item.kind {
        ItemKind::Photo { source }
        | ItemKind::Embellishment { source }
        | ItemKind::Paper { paper: Paper::Image(source) } => source,
        ItemKind::Text(text) if text.style.fill == TextFill::Image => &text.style.fill_image,
        ItemKind::Text(_) | ItemKind::Paper { .. } => return None,
    };
    Some(source.as_str()).filter(|source| !source.is_empty())
}

/// Draw the stand-in for a picture in a w x h frame (inches) placed by `t`, this see-through.
pub(super) fn draw_stand_in(s: &mut Scene, t: Affine, (w, h): (f64, f64), opacity: f64) {
    let colour = STAND_IN.multiply_alpha(opacity.clamp(0.0, 1.0) as f32);
    s.fill(Fill::NonZero, t, colour, None, &Rect::new(0.0, 0.0, w, h));
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::model::{Placement, Size};
    use crate::page_render::{atlas, picture_from_rgba, screen_scene};

    /// What is there waits with its stand-in for the graphics card, and is drawn when that has room.
    #[test]
    fn a_picture_waits_for_room_on_the_graphics_card() {
        let mut images = Images::new();
        let photo = image::RgbaImage::new(8, 8);
        images.picture_added("photo", None, picture_from_rgba(photo));
        let mut page = Page::new(Size::new(4.0, 4.0));
        let kind = ItemKind::Photo { source: "photo".into() };
        page.add(kind, Placement::new(1.0, 1.0, 2.0, 2.0));
        let pictures =
            |images: &mut Images| atlas::pictures(&screen_scene(&page, images, 50.0, || {})).len();
        assert!(images.is_new_page());
        images.hold_loaded(true);
        assert_eq!([pictures(&mut images), pictures(&mut images)], [0, 0]);
        assert!(images.page_loads() && !images.is_new_page());
        images.hold_loaded(false);
        assert_eq!(pictures(&mut images), 1);
        assert!(!images.page_loads());
        // The graphics card had no room for that scene.
        images.undo_loading_scene();
        images.hold_loaded(true);
        assert_eq!(pictures(&mut images), 0);
        assert!(images.page_loads());
        images.hold_loaded(false);
        assert_eq!(pictures(&mut images), 1);
        assert!(!images.page_loads());
    }

    /// The window is told, and draws the page without waiting for it.
    #[test]
    fn work_that_fails_does_not_keep_the_page_waiting() {
        let (tell, told) = channel();
        let mut images = Images::new();
        let wake = move || tell.send(()).unwrap();
        images.loading.start_screen(&Page::new(Size::new(1.0, 1.0)), Arc::new(wake));
        images.loading.want(What::Halves(1), || panic!("on purpose"));
        images.end_loading_scene();
        assert!(images.page_loads());
        images.start_loading();
        told.recv_timeout(Duration::from_secs(60)).expect("the window is told");
        images.take_loaded();
        assert!(!images.page_loads());
    }
}
