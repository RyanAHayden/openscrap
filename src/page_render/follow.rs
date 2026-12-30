//! The window does not stand still while the page is zoomed or an object is resized, turned or bent:
//! what is drawn at a new size at every notch of the wheel, and the shadow of an object at every step
//! of the drag, is drawn from what is there already, stretched. The sharp shadows and pictures follow
//! once the zoom or the drag stops: they are made beside the window ([`super::loading`]) and given to
//! the graphics card a few at a time. In the end the page is as it would be drawn anew. Exports and
//! prints wait for what they need.

use std::collections::{HashMap, HashSet};

use vello::kurbo::Affine;
use vello::peniko::ImageData;

use super::next_card::ForNextCard;
use super::pictures::Images;
use super::reshaped::Shape;
use super::shadow::ShadowPicture;

/// How many bytes of new pictures one drawing gives the graphics card, or one picture when that is
/// larger: some 3 ms.
const SENT_AT_ONCE: usize = 16 << 20;
/// The longest side of what is drawn for a picture the graphics card has in no size yet, while
/// others go first.
const SMALL: u32 = 256;

/// How far, as a part of its width and in page pixels, the blur of a stretched shadow may be off before a
/// small one is made.
const BLUR_OFF: f64 = 1.0 / 32.0;
const BLUR_OFF_PIXELS: f64 = 1.0;
/// How many places of pictures are read for the small shadows of one drawing, at most: some
/// 4 ms.
pub(super) const READ_AT_ONCE: usize = 400_000;

/// The pictures on the graphics card.
#[derive(Debug, Clone, Default)]
pub(crate) struct OnCard {
    /// The ids of their pixels.
    pub(crate) pictures: HashSet<u64>,
    /// Whether it has no room for others.
    pub(crate) full: bool,
}

/// What [`Images`] keeps of the scene for the screen that is being made.
#[derive(Debug, Clone, Default)]
pub(super) struct Follow {
    /// Whether the page is being zoomed: nothing is made or sent that can wait.
    zooming: bool,
    /// Whether an object is being changed: no shadow is made that can wait.
    changing: bool,
    /// What the graphics card has; `None` when it must be given all of the page's pictures anew.
    card: Option<OnCard>,
    /// The pictures this scene gives it, and how many bytes these are.
    sent: HashSet<u64>,
    sent_bytes: usize,
    /// How many places of pictures were read for small shadows.
    read: usize,
    /// The pictures the scene would have if it did not wait for any.
    wanted: Vec<ImageData>,
    /// Whether something is drawn from another size than it will be.
    rough: bool,
    /// Whether that is only because enough was sent already.
    more: bool,
}

/// How far the last scene for the screen is from what it will be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Unfinished {
    /// Something in it is stretched.
    pub rough: bool,
    /// It gets sharper by being drawn once more.
    pub again: bool,
}

impl Images {
    /// Before a scene for the screen: whether the page is being zoomed, and the pictures the graphics
    /// card still has from its last drawing of the page, if it has.
    pub(crate) fn follow(&mut self, zooming: bool, card: Option<OnCard>) {
        self.follow = Follow { zooming, card, ..Follow::default() };
        if zooming {
            self.loading.drop_sharper();
        }
    }

    /// After [`Images::follow`]: whether an object is being changed by a drag.
    pub(crate) fn follow_change(&mut self, changing: bool) {
        self.follow.changing = changing;
    }

    /// After a scene for the screen: what it still lacks. The next scenes are not for the screen.
    pub fn unfinished(&mut self) -> Unfinished {
        let Follow { rough, more, .. } = std::mem::take(&mut self.follow);
        if !rough {
            self.small_shadows.clear();
        }
        Unfinished { rough, again: more }
    }

    /// The scene is begun, or begun again.
    pub(super) fn start_following(&mut self) {
        let Follow { zooming, changing, card, .. } = std::mem::take(&mut self.follow);
        self.follow = Follow { zooming, changing, card, ..Follow::default() };
    }

    /// Whether the graphics card has no room for another picture.
    pub(super) fn card_is_full(&self) -> bool {
        self.follow.card.as_ref().is_some_and(|card| card.full)
    }

    pub(super) fn zooming(&self) -> bool {
        self.follow.zooming
    }

    /// Whether the scene is drawn from what the graphics card has, so that all of it has room there.
    pub(super) fn only_from_card(&self) -> bool {
        self.follow.zooming && self.follow.card.is_some()
    }

    /// Something in the scene is not as it will be.
    pub(super) fn note_rough(&mut self) {
        self.follow.rough = true;
    }

    /// The scene has this picture, or will.
    pub(super) fn note_wanted(&mut self, image: &ImageData) {
        if self.for_screen() {
            self.follow.wanted.push(image.clone());
        }
    }

    /// The pictures the scene for the screen has once nothing is stretched any more.
    pub(super) fn wanted(&self) -> Vec<ImageData> {
        self.follow.wanted.clone()
    }

    /// What a graphics card that starts anew is to have: the pictures of the scene, and as far as it
    /// has the room all others of the page and the shadows, for when they come into view.
    pub(crate) fn for_next_card(&self) -> ForNextCard {
        let mut shadows: HashMap<&str, &ShadowPicture> = HashMap::new();
        for (name, shadow) in self.shadows_of("") {
            let same = name.rsplit_once('|').map_or(name.as_str(), |(same, _)| same);
            let least = shadows.entry(same).or_insert(shadow);
            if shadow.pixels_per_inch < least.pixels_per_inch {
                *least = shadow;
            }
        }
        let shadows: Vec<ImageData> =
            shadows.into_values().map(|shadow| shadow.image.clone()).collect();
        let others = [4 * SMALL, 2 * SMALL, SMALL].map(|side| {
            let mut others = self.halves.small_ones(side);
            others.extend(shadows.iter().cloned());
            others
        });
        ForNextCard { pictures: self.wanted(), others, wide: self.page_loads() }
    }

    /// Whether a shadow made for this very zoom can be drawn now. While the page is zoomed, or the
    /// graphics card is full, one that is not there waits; else shadows come one by one anyway.
    pub(super) fn can_draw_now(&self, shadow: &ImageData) -> bool {
        !(self.follow.zooming || self.card_is_full()) || self.is_on_card(shadow)
    }

    /// The ids of the pictures the graphics card is known to have, for a scene for the screen.
    pub(super) fn ids_on_card(&self) -> HashSet<u64> {
        self.follow.card.as_ref().map(|card| card.pictures.clone()).unwrap_or_default()
    }

    fn is_on_card(&self, image: &ImageData) -> bool {
        let id = image.data.id();
        self.follow.card.as_ref().is_none_or(|card| card.pictures.contains(&id))
            || self.follow.sent.contains(&id)
    }

    /// Whether this picture can be in the scene: the graphics card has it, or can be given it now.
    pub(super) fn card_takes(&mut self, image: &ImageData) -> bool {
        if self.is_on_card(image) {
            return true;
        }
        let bytes = image.width as usize * image.height as usize * 4;
        let waits = self.follow.zooming || self.card_is_full();
        let first = self.follow.sent_bytes == 0;
        if !waits && (first || self.follow.sent_bytes + bytes <= SENT_AT_ONCE) {
            self.send(image);
            return true;
        }
        self.follow.rough = true;
        self.follow.more |= !waits;
        false
    }

    fn send(&mut self, image: &ImageData) {
        self.follow.sent.insert(image.data.id());
        self.follow.sent_bytes += image.width as usize * image.height as usize * 4;
    }

    /// What to draw for a picture in place of `wanted`, which the graphics card cannot be given yet:
    /// the nearest size it has, or a small one. And the transform from the pixels of that to the
    /// picture's own.
    pub(super) fn for_now(
        &mut self,
        picture: &ImageData,
        wanted: &ImageData,
    ) -> (ImageData, Affine) {
        let long = |image: &ImageData| image.width.max(image.height);
        let mut sizes = vec![picture.clone()];
        sizes.extend(self.halves.made_of(picture).iter().cloned());
        let copies = self.copies.made_of(&sizes);
        sizes.extend(copies);
        let there = sizes.iter().filter(|size| self.is_on_card(size));
        let need = long(wanted);
        // The smallest that is large enough, else the largest.
        let best = there.min_by_key(|size| {
            let side = long(size);
            if side >= need { (false, side) } else { (true, u32::MAX - side) }
        });
        let image = match best {
            Some(image) => image.clone(),
            None => {
                let small = (need > SMALL).then(|| self.small_half(picture, SMALL));
                let image = small.unwrap_or_else(|| wanted.clone());
                self.send(&image);
                image
            }
        };
        let back = Affine::scale_non_uniform(
            f64::from(picture.width) / f64::from(image.width),
            f64::from(picture.height) / f64::from(image.height),
        );
        (image, back)
    }

    /// Whether a shadow in the scene can be drawn otherwise until the sharp one is there.
    pub(super) fn can_be_rough(&self) -> bool {
        self.loading.follows()
    }

    /// Whether there is no shadow that looks like this, of any size and turn, or none that can be drawn
    /// as the graphics card has no room for it.
    pub(super) fn lacks_shadow(&self, look: &str) -> bool {
        let full = self.card_is_full();
        !self.shadows_of(look).any(|(_, shadow)| !full || self.is_on_card(&shadow.image))
    }

    /// Whether to make a small shadow now, for a picture whose blur is this many page pixels wide: those
    /// there are would be stretched so far that the blur is seen to be too wide or too narrow. Making it
    /// reads `reads` places of pictures; while the page is zoomed, the graphics card has no room, or
    /// enough were read for this drawing, it is not made.
    pub(super) fn wants_small_shadow(
        &mut self,
        look: &str,
        shape: &Shape,
        blur: f64,
        reads: usize,
    ) -> bool {
        if !self.can_be_rough() || self.zooming() || self.card_is_full() {
            return false;
        }
        let there = self.shadows_of(look).map(|(_, shadow)| shadow);
        let off = there.chain(self.small_shadows.of(look)).map(|made| made.shape.blur_off(shape));
        // With none at all, the sharp one is waited for.
        let Some(off) = off.reduce(f64::min) else { return false };
        if off <= BLUR_OFF || off * blur <= BLUR_OFF_PIXELS {
            return false;
        }
        self.reads_now(reads)
    }

    /// Whether so many places may still be read for the small shadows of this drawing. They then count
    /// as read.
    pub(super) fn reads_now(&mut self, reads: usize) -> bool {
        if self.follow.read + reads > READ_AT_ONCE {
            return false;
        }
        self.follow.read += reads;
        true
    }

    /// The same shadow as it was made for another zoom, or for another size or turn of its object, to
    /// be stretched: one the graphics card has before others, then the one that is stretched least.
    /// `None` where the sharp one is waited for.
    pub(super) fn near_shadow(
        &mut self,
        look: &str,
        shape: &Shape,
        pixels_per_inch: f64,
    ) -> Option<ShadowPicture> {
        if !self.loading.follows() {
            return None;
        }
        let off = |shadow: &ShadowPicture| {
            let on_card = self.is_on_card(&shadow.image);
            let zoomed = (shadow.pixels_per_inch / pixels_per_inch).ln().abs();
            (!on_card, zoomed + shadow.shape.apart(shape))
        };
        let nearer = |a: &(bool, f64), b: &(bool, f64)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1));
        let near = self.shadows_of(look).map(|(name, shadow)| (off(shadow), name));
        let near = near.min_by(|(a, _), (b, _)| nearer(a, b));
        // A small one is sent in no time.
        let can_send = !self.zooming() && !self.card_is_full();
        let small = self.small_shadows.of(look).map(|shadow| {
            let (not_there, far) = off(shadow);
            ((not_there && !can_send, far), shadow)
        });
        let small = small.min_by(|(a, _), (b, _)| nearer(a, b));
        if let Some((how, small)) = small
            && near.as_ref().is_none_or(|(near, _)| nearer(&how, near).is_lt())
        {
            return Some(small.clone());
        }
        let name = near?.1.clone();
        // It is kept, as it is drawn.
        self.kept_shadow(&name)
    }

    /// A stretched shadow is drawn: have the sharp one made beside the window, once the zoom or the
    /// change stops.
    pub(super) fn shadow_follows(
        &mut self,
        name: &str,
        make: impl FnOnce() -> ShadowPicture + Send + 'static,
    ) {
        self.note_rough();
        if !self.zooming() && !self.follow.changing {
            self.want_shadow(name, make);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_render::{all_halves, picture_from_rgba};

    fn picture(side: u32) -> ImageData {
        picture_from_rgba(image::RgbaImage::new(side, side)).data
    }

    fn has<'a>(pictures: impl IntoIterator<Item = &'a ImageData>) -> Option<OnCard> {
        let pictures = pictures.into_iter().map(|picture| picture.data.id()).collect();
        Some(OnCard { pictures, full: false })
    }

    #[test]
    fn a_full_card_is_sent_nothing_and_drawing_again_does_not_help() {
        let picture = picture(8);
        let mut images = Images::new();
        images.follow(false, Some(OnCard { full: true, ..OnCard::default() }));
        assert!(!images.card_takes(&picture));
        assert_eq!(images.unfinished(), Unfinished { rough: true, again: false });
    }

    #[test]
    fn a_drawing_sends_the_card_only_so_much_and_the_next_one_more() {
        // Two of them are nearly as much as is sent at once.
        let pictures = [picture(1400), picture(1400), picture(1400)];
        let mut images = Images::new();
        images.follow(false, has([]));
        let taken: Vec<bool> = pictures.iter().map(|p| images.card_takes(p)).collect();
        assert_eq!(taken, [true, true, false]);
        // One that is there costs nothing.
        assert!(images.card_takes(&pictures[0]));
        assert_eq!(images.unfinished(), Unfinished { rough: true, again: true });
        images.follow(false, has(&pictures[..2]));
        assert!(pictures.iter().all(|p| images.card_takes(p)));
        assert_eq!(images.unfinished(), Unfinished::default());
        // One that is larger goes alone.
        images.follow(false, has([]));
        assert!(images.card_takes(&picture(3000)) && !images.card_takes(&pictures[0]));
    }

    #[test]
    fn while_zooming_a_picture_is_drawn_from_the_nearest_size_the_card_has() {
        let whole = picture(1024);
        let halves = all_halves(&whole);
        let mut images = Images::new();
        images.halves_made(&whole, halves.clone());
        for (there, wanted, drawn) in
            [(vec![0, 2], 1, 512), (vec![1, 2], 0, 256), (vec![2, 3], 0, 128)]
        {
            let on_card = has(there.iter().map(|at: &usize| &halves[*at]));
            images.follow(true, on_card);
            assert!(!images.card_takes(&halves[wanted]));
            let (image, back) = images.for_now(&whole, &halves[wanted]);
            assert_eq!(image.width, drawn);
            assert_eq!(back, Affine::scale(1024.0 / f64::from(drawn)));
            assert_eq!(images.unfinished(), Unfinished { rough: true, again: false });
        }
        // In no size: a small one, which is soon there.
        images.follow(true, has([]));
        assert_eq!(images.for_now(&whole, &halves[0]).0.width, SMALL);
    }
}
