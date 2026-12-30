//! Pages with more picture than vello's atlas holds: the biggest pictures are drawn from
//! scaled-down copies, so that all of them are there.

use std::collections::{HashMap, HashSet};

use image::imageops::{FilterType, resize};
use vello::Scene;
use vello::kurbo::Affine;
use vello::peniko::{Blob, ImageAlphaType, ImageData};

use super::atlas;
use super::pictures::Images;
use super::steps::{Step, during};

/// How many copies are made at the same time: each takes some 250 MB while it is made.
const MADE_AT_ONCE: usize = 4;
/// How many copies that the page no longer has are kept, for an Undo or a switch back.
const KEPT_UNUSED: usize = 8;
/// For how many longest sides the copies of the page's pictures are kept.
const KEPT_SIDES: usize = 3;

/// The scaled-down copies [`Images`] keeps, so a page drawn again uses the same ones.
#[derive(Debug, Clone, Default)]
pub(super) struct Copies {
    /// The longest side a picture may have in the scene being made; `None`: any.
    limit: Option<u32>,
    /// Each copy, by its picture's id and longest side.
    made: HashMap<(u64, u32), ImageData>,
    /// The copies in the scene being made.
    used: HashSet<(u64, u32)>,
    /// The longest side in the last scene made; `None` when its pictures all fitted.
    last_limit: Option<u32>,
    /// The longest side found for the last scene whose pictures did not all fit, and their sizes.
    /// Another scene with pictures of these sizes gets the same, without trying the larger ones.
    found: Option<(Vec<Shape>, u32)>,
    /// The longest sides tried last, the newest at the end. A shadow that grows and shrinks in a
    /// resize can have the page go to and fro between two.
    tried: Vec<u32>,
}

/// A picture's width and height, and which picture of its scene first had the same pixels.
type Shape = (u32, u32, usize);

/// A picture's scaled-down copy, made apart from the scene that will use it.
pub(super) struct Copy {
    key: (u64, u32),
    image: ImageData,
}

impl Copy {
    /// The copy the page will have of this picture when its longest side may be `limit`; `None`
    /// when it is drawn from the picture itself. Can take half a second.
    pub(super) fn of(image: &ImageData, limit: Option<u32>) -> Option<Copy> {
        let limit = limit.filter(|limit| image.width.max(image.height) > *limit)?;
        Some(Copy { key: (image.data.id(), limit), image: scaled_down(image, limit) })
    }
}

/// The scene `draw` makes, made again with the biggest pictures scaled down when a new atlas
/// would not hold them all.
pub(super) fn fitting_scene(
    images: &mut Images,
    mut draw: impl FnMut(&mut Images) -> Scene,
) -> Scene {
    images.copies.limit = None;
    let mut scene = draw(images);
    if images.only_from_card() {
        // It has room for them. What the page needs once it is sharp is seen to then.
        return scene;
    }
    let whole = images.pictures_of(&scene);
    if atlas::fits(&whole) {
        images.copies.last_limit = None;
        return scene;
    }
    let shapes = shapes(&whole);
    let mut known =
        images.copies.found.as_ref().filter(|(was, _)| *was == shapes).map(|(_, limit)| *limit);
    // The copies may be placed a little otherwise than foreseen: then the next smaller size.
    while let Some(limit) =
        known.take().or_else(|| atlas::side_that_fits(&whole, images.copies.limit))
    {
        images.copies.limit = Some(limit);
        images.copies.tried.retain(|side| *side != limit);
        images.copies.tried.push(limit);
        images.copies.used.clear();
        // For the screen they are made beside the window.
        if !images.loading.on() && !images.loading.follows() {
            images.copies.make(&whole, limit);
        }
        scene = draw(images);
        if atlas::fits(&images.pictures_of(&scene)) {
            break;
        }
    }
    let on_card = images.ids_on_card();
    let Copies { limit, made, used, last_limit, found, tried } = &mut images.copies;
    *last_limit = limit.take();
    *found = last_limit.map(|limit| (shapes, limit));
    tried.drain(..tried.len().saturating_sub(KEPT_SIDES));
    let shown: HashSet<u64> = used.iter().map(|(id, _)| *id).collect();
    let mut spare = KEPT_UNUSED;
    made.retain(|key, copy| {
        // One the graphics card has may be all it has of its picture: a full card can be given no other.
        let there = on_card.contains(&copy.data.id());
        there || (shown.contains(&key.0) && tried.contains(&key.1)) || {
            let keep = Some(key.1) == *last_limit && spare > 0;
            spare -= usize::from(keep);
            keep
        }
    });
    scene
}

fn shapes(pictures: &[ImageData]) -> Vec<Shape> {
    let mut first = HashMap::new();
    let shape = |(at, picture): (usize, &ImageData)| {
        (picture.width, picture.height, *first.entry(picture.data.id()).or_insert(at))
    };
    pictures.iter().enumerate().map(shape).collect()
}

impl Copies {
    /// The longest side a picture may have on the page as it was last drawn.
    pub(super) fn last_limit(&self) -> Option<u32> {
        self.last_limit
    }

    /// The longest side a picture may have in the scene being made; `None`: any.
    pub(super) fn limit(&self) -> Option<u32> {
        self.limit
    }

    /// Whether this picture needs no copy in the scene being made.
    fn small_enough(&self, image: &ImageData) -> bool {
        self.limit.is_none_or(|limit| image.width.max(image.height) <= limit)
    }

    /// Whether this picture needs no copy in the scene being made, or that is there.
    pub(super) fn is_there(&mut self, image: &ImageData) -> bool {
        let Some(limit) = self.limit.filter(|_| !self.small_enough(image)) else { return true };
        let key = (image.data.id(), limit);
        // Kept from the moment it comes.
        self.used.insert(key);
        self.made.contains_key(&key)
    }

    /// The copies there are of these pictures.
    pub(super) fn made_of(&self, pictures: &[ImageData]) -> Vec<ImageData> {
        let of = |id: u64| pictures.iter().any(|picture| picture.data.id() == id);
        let made = self.made.iter().filter(|((id, _), _)| of(*id));
        made.map(|(_, copy)| copy.clone()).collect()
    }

    /// Have this copy ready for the next scene.
    pub(super) fn add(&mut self, copy: Copy) {
        self.made.insert(copy.key, copy.image);
    }

    /// Whether the copy of this picture is there, or none is needed.
    #[cfg(test)]
    pub(super) fn has(&self, image: &ImageData) -> bool {
        self.last_limit.is_none_or(|limit| {
            image.width.max(image.height) <= limit
                || self.made.contains_key(&(image.data.id(), limit))
        })
    }

    /// Make the copies these pictures need, a few at a time side by side: one alone takes about
    /// half a second.
    fn make(&mut self, pictures: &[ImageData], limit: u32) {
        let mut seen = HashSet::new();
        let needed: Vec<_> = pictures
            .iter()
            .filter(|picture| picture.width.max(picture.height) > limit)
            .map(|picture| ((picture.data.id(), limit), picture))
            .filter(|(key, _)| seen.insert(*key) && !self.made.contains_key(key))
            .collect();
        for some in needed.chunks(MADE_AT_ONCE) {
            let copies: Vec<_> = std::thread::scope(|threads| {
                let start = |(_, picture): &(_, &ImageData)| {
                    let picture = (*picture).clone();
                    threads.spawn(move || scaled_down(&picture, limit))
                };
                let started: Vec<_> = some.iter().map(start).collect();
                started.into_iter().map(|thread| thread.join().ok()).collect()
            });
            // One that failed is made when it is drawn.
            let done = some.iter().zip(copies).filter_map(|((key, _), copy)| Some((*key, copy?)));
            self.made.extend(done);
        }
    }
}

impl Images {
    /// The pictures of a scene just made, those of one for the screen as they will be.
    fn pictures_of(&mut self, scene: &Scene) -> Vec<ImageData> {
        if self.for_screen() { self.wanted() } else { atlas::pictures(scene) }
    }

    /// What to draw for this picture: itself, or a scaled-down copy when the page has too much
    /// picture; and the transform from the pixels of that to the picture's own.
    pub(super) fn fitted(&mut self, image: &ImageData) -> (ImageData, Affine) {
        let Some(limit) = self.copies.limit.filter(|l| image.width.max(image.height) > *l) else {
            return (image.clone(), Affine::IDENTITY);
        };
        let key = (image.data.id(), limit);
        self.copies.used.insert(key);
        let copy = self
            .copies
            .made
            .entry(key)
            .or_insert_with(|| during(Step::Fit, || scaled_down(image, limit)));
        let copy = copy.clone();
        let back = Affine::scale_non_uniform(
            f64::from(image.width) / f64::from(copy.width),
            f64::from(image.height) / f64::from(copy.height),
        );
        (copy, back)
    }
}

/// The width and height of a picture scaled down to this longest side, or its own when that is
/// no longer.
pub(super) fn scaled_size((width, height): (u32, u32), limit: u32) -> (u32, u32) {
    let longest = width.max(height);
    if longest <= limit {
        return (width, height);
    }
    let part = f64::from(limit) / f64::from(longest);
    let side = |v: u32| ((f64::from(v) * part).round() as u32).max(1);
    (side(width), side(height))
}

/// A copy of a picture, this long on its longest side.
fn scaled_down(image: &ImageData, limit: u32) -> ImageData {
    let mut pixels = image.data.data().to_vec();
    // Mixed by how solid each pixel is, so the colour of clear pixels does not show at edges.
    if image.alpha_type == ImageAlphaType::Alpha {
        for [r, g, b, a] in pixels.as_chunks_mut::<4>().0 {
            for c in [r, g, b] {
                *c = ((u16::from(*c) * u16::from(*a) + 127) / 255) as u8;
            }
        }
    }
    let Some(pixels) = image::RgbaImage::from_raw(image.width, image.height, pixels) else {
        return image.clone();
    };
    let (width, height) = scaled_size((image.width, image.height), limit);
    let copy = resize(&pixels, width, height, FilterType::Triangle);
    ImageData {
        data: Blob::from(copy.into_raw()),
        format: image.format,
        alpha_type: ImageAlphaType::AlphaPremultiplied,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_render::follow::OnCard;
    use crate::page_render::picture_from_rgba;

    /// The longest side found for a page with too much picture is used again while its pictures
    /// have the same sizes, without trying larger ones (which made their copies anew every frame).
    #[test]
    fn a_page_drawn_again_goes_straight_to_the_side_that_was_found() {
        let picture = || picture_from_rgba(image::RgbaImage::new(4096, 4096)).data;
        let mut pictures: Vec<ImageData> = (0..5).map(|_| picture()).collect();
        let mut images = Images::new();
        let draw = |images: &mut Images, pictures: &[ImageData]| {
            fitting_scene(images, |images| {
                let mut scene = Scene::new();
                for picture in pictures {
                    let (image, back) = images.fitted(picture);
                    scene.draw_image(&image, back);
                }
                scene
            });
            images.copies.last_limit
        };
        let first = draw(&mut images, &pictures).unwrap();
        // Not one it would find by itself.
        images.copies.found.as_mut().unwrap().1 = 100;
        assert_eq!(draw(&mut images, &pictures), Some(100));
        // Those made before are kept for when it goes back.
        let sides: HashSet<u32> = images.copies.made.keys().map(|(_, side)| *side).collect();
        assert!(sides.contains(&100) && sides.contains(&first));
        // Another set of sizes is looked at anew.
        pictures.push(picture_from_rgba(image::RgbaImage::new(8, 8)).data);
        assert!(draw(&mut images, &pictures).unwrap() > 100);
        assert!(first > 100);
    }

    /// The side found goes up and down while a shadow grows and shrinks. A copy that is no longer
    /// needed stays while the graphics card has it: a full card may have nothing else of its picture.
    #[test]
    fn a_copy_the_graphics_card_has_is_kept_when_the_page_needs_it_no_more() {
        let picture = |side| picture_from_rgba(image::RgbaImage::new(side, side)).data;
        let many: Vec<ImageData> = (0..5).map(|_| picture(4096)).collect();
        let copy = |side| Copy { key: (picture(8).data.id(), side), image: picture(4) };
        let (there, gone) = (copy(7), copy(6));
        let (id, there_key, gone_key) = (there.image.data.id(), there.key, gone.key);
        let mut images = Images::new();
        images.copies.add(there);
        images.copies.add(gone);
        images.follow(false, Some(OnCard { pictures: HashSet::from([id]), full: true }));
        fitting_scene(&mut images, |images| {
            let mut scene = Scene::new();
            for picture in &many {
                let (image, back) = images.fitted(picture);
                scene.draw_image(&image, back);
            }
            scene
        });
        assert!(images.copies.made.contains_key(&there_key));
        assert!(!images.copies.made.contains_key(&gone_key));
    }
}
