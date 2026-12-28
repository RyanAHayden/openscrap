//! Which pictures vello's atlas holds. vello keeps the pictures of the last drawings in one
//! texture of limited size, and leaves out, without a word, those of a new drawing that no longer
//! fit beside them. [`Atlas`] goes through the same steps, so it knows beforehand.

use std::collections::{HashMap, HashSet};

use vello::Scene;
use vello::kurbo::Affine;
use vello::low_level::vello_encoding::{Patch, Resolver};
use vello::peniko::ImageData;

/// vello may throw a picture out once it was in none of this many drawings before the one it needs
/// the room for. It never does so sooner.
const KEPT_DRAWINGS: u64 = 2;

/// The pictures of a scene, in the order vello finds a place for them.
pub(super) fn pictures(scene: &Scene) -> Vec<ImageData> {
    let patches = &scene.encoding().resources.patches;
    let picture = |patch: &Patch| match patch {
        Patch::Image { image, .. } => Some(image.clone()),
        _ => None,
    };
    patches.iter().filter_map(picture).collect()
}

/// The atlas of one vello renderer. It must be told of each drawing of that renderer, in order.
#[derive(Default)]
pub(super) struct Atlas {
    /// The same code that hands out the places in the renderer.
    resolver: Resolver,
    /// How many drawings there were.
    drawings: u64,
    /// The pictures known to be in the atlas, and the drawing each was last in.
    held: HashMap<u64, u64>,
    /// The pictures of the last drawing, when a new atlas could not hold them all either.
    too_many: Option<Vec<u64>>,
}

impl Atlas {
    /// Tell of a drawing with these pictures. False when a picture would be left out (or that
    /// cannot be ruled out) and a new renderer may do better.
    pub(super) fn draw(&mut self, pictures: &[ImageData]) -> bool {
        let ids: Vec<u64> = pictures.iter().map(|picture| picture.data.id()).collect();
        let was_new = self.drawings == 0;
        let all_held = self.place(pictures, &ids);
        if all_held {
            self.too_many = None;
            return true;
        }
        if was_new {
            self.too_many = Some(ids);
            return true;
        }
        // Drawn once more, as while the page is scrolled: a new renderer would not help.
        self.too_many.as_ref() == Some(&ids)
    }

    /// Find each picture its place, as the renderer will. Whether all surely have one.
    fn place(&mut self, pictures: &[ImageData], ids: &[u64]) -> bool {
        self.drawings += 1;
        let mut scene = Scene::new();
        for picture in pictures {
            scene.draw_image(picture, Affine::IDENTITY);
        }
        let (_, _, placed) = self.resolver.resolve(scene.encoding(), &mut Vec::new());
        if placed.evicted > 0 {
            let now = self.drawings;
            self.held.retain(|_, last| now - *last <= KEPT_DRAWINGS);
        }
        let new: HashSet<u64> = placed.images.iter().map(|(image, ..)| image.data.id()).collect();
        let mut all = true;
        for id in ids {
            if new.contains(id) || self.held.contains_key(id) {
                self.held.insert(*id, self.drawings);
            } else {
                all = false;
            }
        }
        all
    }
}
