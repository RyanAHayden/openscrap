//! Pages with more picture than vello's atlas holds: the biggest pictures are drawn from
//! scaled-down copies, so that all of them are there.

use std::collections::{HashMap, HashSet};

use image::imageops::{FilterType, resize};
use vello::Scene;
use vello::kurbo::Affine;
use vello::peniko::{Blob, ImageAlphaType, ImageData};

use super::atlas;
use super::pictures::Images;

/// How many copies are made at the same time: each takes some 250 MB while it is made.
const MADE_AT_ONCE: usize = 4;

/// The scaled-down copies [`Images`] keeps, so a page drawn again uses the same ones.
#[derive(Debug, Clone, Default)]
pub(super) struct Copies {
    /// The longest side a picture may have in the scene being made; `None`: any.
    limit: Option<u32>,
    /// Each copy, by its picture's id and longest side.
    made: HashMap<(u64, u32), ImageData>,
    /// The copies in the scene being made.
    used: HashSet<(u64, u32)>,
}

/// The scene `draw` makes, made again with the biggest pictures scaled down when a new atlas
/// would not hold them all.
pub(super) fn fitting_scene(
    images: &mut Images,
    mut draw: impl FnMut(&mut Images) -> Scene,
) -> Scene {
    images.copies.limit = None;
    let mut scene = draw(images);
    let whole = atlas::pictures(&scene);
    if atlas::fits(&whole) {
        return scene;
    }
    // The copies may be placed a little otherwise than foreseen: then the next smaller size.
    while let Some(limit) = atlas::side_that_fits(&whole, images.copies.limit) {
        images.copies.limit = Some(limit);
        images.copies.used.clear();
        images.copies.make(&whole, limit);
        scene = draw(images);
        if atlas::fits(&atlas::pictures(&scene)) {
            break;
        }
    }
    let Copies { limit, made, used } = &mut images.copies;
    *limit = None;
    made.retain(|key, _| used.contains(key));
    scene
}

impl Copies {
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
    /// What to draw for this picture: itself, or a scaled-down copy when the page has too much
    /// picture; and the transform from the pixels of that to the picture's own.
    pub(super) fn fitted(&mut self, image: &ImageData) -> (ImageData, Affine) {
        let Some(limit) = self.copies.limit.filter(|l| image.width.max(image.height) > *l) else {
            return (image.clone(), Affine::IDENTITY);
        };
        let key = (image.data.id(), limit);
        self.copies.used.insert(key);
        let copy = self.copies.made.entry(key).or_insert_with(|| scaled_down(image, limit)).clone();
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
