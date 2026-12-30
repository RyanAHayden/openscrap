//! Which pictures vello's atlas holds. vello keeps the pictures of the last drawings in one
//! texture of limited size, and leaves out, without a word, those of a new drawing that no longer
//! fit beside them. [`Atlas`] goes through the same steps, so it knows beforehand.

use std::collections::HashSet;

use vello::Scene;
use vello::kurbo::Affine;
use vello::low_level::vello_encoding::{Patch, Resolver};
use vello::peniko::{Blob, ImageData};

use super::copies::scaled_size;

/// The pictures of a scene, in the order vello finds a place for them.
pub(super) fn pictures(scene: &Scene) -> Vec<ImageData> {
    let patches = &scene.encoding().resources.patches;
    let picture = |patch: &Patch| match patch {
        Patch::Image { image, .. } => Some(image.clone()),
        _ => None,
    };
    patches.iter().filter_map(picture).collect()
}

/// Whether a new atlas holds all these pictures.
pub(super) fn fits(pictures: &[ImageData]) -> bool {
    let ids: Vec<u64> = pictures.iter().map(|picture| picture.data.id()).collect();
    Atlas::default().place(pictures, &ids)
}

/// The longest side, less than `below`, to scale bigger pictures down to so that a new atlas holds
/// them all. `None` when there is none.
pub(super) fn side_that_fits(pictures: &[ImageData], below: Option<u32>) -> Option<u32> {
    let mut seen = HashSet::new();
    let once: Vec<_> = pictures.iter().filter(|picture| seen.insert(picture.data.id())).collect();
    let longest = once.iter().map(|picture| picture.width.max(picture.height)).max()?;
    let mut side = below.unwrap_or(longest);
    while side > 1 {
        side = (side * 19 / 20).max(1);
        // Only their sizes count here, so they have no pixels.
        let scaled = |picture: &&ImageData| {
            let (width, height) = scaled_size((picture.width, picture.height), side);
            ImageData { data: Blob::from(Vec::new()), width, height, ..(*picture).clone() }
        };
        if fits(&once.iter().map(scaled).collect::<Vec<_>>()) {
            return Some(side);
        }
    }
    None
}

/// The atlas of one vello renderer. It must be told of each drawing of that renderer, in order.
#[derive(Default)]
pub(super) struct Atlas {
    /// The same code that hands out the places in the renderer.
    resolver: Resolver,
    /// Whether there was a drawing.
    used: bool,
    /// How wide and high it is, in pixels, and how many bytes of pictures are in it.
    side: u32,
    bytes: usize,
    /// The pictures in the atlas.
    held: HashSet<u64>,
    /// Whether a drawing had no room in it. It was not made, and the places found here are no longer
    /// the renderer's: from then on nothing can be added.
    full: bool,
    /// The pictures of the last drawing, when a new atlas could not hold them all either.
    too_many: Option<Vec<u64>>,
}

impl Atlas {
    /// The ids of the pictures in it.
    pub(super) fn held(&self) -> &HashSet<u64> {
        &self.held
    }

    /// Tell of a drawing with these pictures. False when a picture would be left out (or that
    /// cannot be ruled out) and a new renderer may do better: this one must not make it.
    pub(super) fn draw(&mut self, pictures: &[ImageData]) -> bool {
        let ids: Vec<u64> = pictures.iter().map(|picture| picture.data.id()).collect();
        if self.full {
            return ids.iter().all(|id| self.held.contains(id));
        }
        let was_new = !std::mem::replace(&mut self.used, true);
        let had = if was_new { None } else { Some(self.held.clone()) };
        let all_held = self.place(pictures, &ids);
        if all_held {
            self.too_many = None;
            return true;
        }
        let Some(had) = had else {
            self.too_many = Some(ids);
            return true;
        };
        // Drawn once more, as while the page is scrolled: a new renderer would not help.
        if self.too_many.as_ref() == Some(&ids) {
            return true;
        }
        // The drawing is not made, so the renderer still has what it had.
        self.held = had;
        self.full = true;
        false
    }

    /// Whether all these are in it.
    pub(super) fn holds(&self, pictures: &[ImageData]) -> bool {
        pictures.iter().all(|picture| self.held.contains(&picture.data.id()))
    }

    /// Whether only pictures that are in it can be drawn: there was no room for others.
    pub(super) fn is_full(&self) -> bool {
        self.full
    }

    /// Whether so many bytes of pictures more surely find a place in it as it is.
    pub(super) fn has_room_for(&self, bytes: usize) -> bool {
        let all = self.side as usize * self.side as usize * 4;
        // Between pictures of many sizes some is left over.
        !self.full && self.bytes + bytes <= all / 4 * 3
    }

    /// Whether these surely find a place in it as it is. Asking changes nothing, other than
    /// [`Atlas::draw`]: after that says no, nothing can be added.
    pub(super) fn has_place_for(&self, pictures: &[ImageData]) -> bool {
        if self.held.is_empty() {
            return !self.full && fits(pictures);
        }
        let new = pictures.iter().filter(|picture| !self.held.contains(&picture.data.id()));
        let bytes = new.map(|picture| picture.width as usize * picture.height as usize * 4).sum();
        bytes == 0 || self.has_room_for(bytes)
    }

    /// Find each picture its place, as the renderer will. Whether all surely have one.
    fn place(&mut self, pictures: &[ImageData], ids: &[u64]) -> bool {
        let mut scene = Scene::new();
        for picture in pictures {
            scene.draw_image(picture, Affine::IDENTITY);
        }
        let (_, _, placed) = self.resolver.resolve(scene.encoding(), &mut Vec::new());
        // vello throws old pictures out in no fixed order, and the room that leaves depends on
        // it: from then on the renderer's places may be others than the ones found here.
        if placed.evicted > 0 {
            return false;
        }
        self.side = placed.width;
        for (image, ..) in placed.images {
            // One that is only moved was there already.
            if self.held.insert(image.data.id()) {
                self.bytes += image.width as usize * image.height as usize * 4;
            }
        }
        ids.iter().all(|id| self.held.contains(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_render::picture_from_rgba;

    #[test]
    fn it_has_room_as_it_is_until_it_must_grow() {
        let picture = |side| picture_from_rgba(image::RgbaImage::new(side, side)).data;
        let mut atlas = Atlas::default();
        assert!(!atlas.has_room_for(1));
        assert!(atlas.has_place_for(&[picture(8000)]));
        assert!(!atlas.has_place_for(&[picture(8000), picture(8000)]));
        let first = picture(500);
        assert!(atlas.draw(std::slice::from_ref(&first)));
        // vello's first room is 1024 x 1024.
        assert!(atlas.has_room_for(2_000_000) && !atlas.has_room_for(3_000_000));
        // Drawn again it takes no more.
        assert!(atlas.draw(&[first]) && atlas.has_room_for(2_000_000));
        // Asked for too much it still takes what fits.
        assert!(!atlas.has_place_for(&[picture(8000)]) && atlas.has_place_for(&[picture(700)]));
        assert!(atlas.draw(&[picture(1500)]));
        assert!(atlas.has_room_for(2_500_000) && !atlas.has_room_for(4_000_000));
    }
}
