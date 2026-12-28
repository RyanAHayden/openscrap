//! Smaller pictures for the screen: a picture that shows at half its size or less is drawn from a
//! copy of half its width and height, or a half of that, never smaller than it shows. Which one
//! goes only by the size it shows at, so a page looks the same however it came to be drawn, and
//! dragging one object changes nothing for the others. Exports and prints draw the pictures
//! themselves.

use std::collections::{HashMap, HashSet};

use vello::kurbo::Affine;
use vello::peniko::{Blob, ImageAlphaType, ImageData};

use super::pictures::Images;
use super::steps::{Step, during};

/// How many pictures that the page no longer has keep their halves, for an Undo or a switch back.
const KEPT_UNUSED: usize = 8;

/// The halves [`Images`] keeps.
#[derive(Debug, Clone, Default)]
pub(super) struct Halves {
    /// Whether the scene being made is for the screen.
    on: bool,
    /// By the id of the picture they were made from: each is half the one before it.
    made: HashMap<u64, Vec<ImageData>>,
    /// The pictures in the scene being made that are drawn from a half.
    used: HashSet<u64>,
}

impl Halves {
    pub(super) fn start_screen(&mut self) {
        self.on = true;
        self.used.clear();
    }

    /// The scene for the screen is made: let go of what it does not need.
    pub(super) fn end_screen(&mut self) {
        self.on = false;
        let mut spare = KEPT_UNUSED;
        let used = &self.used;
        self.made.retain(|id, _| {
            used.contains(id) || {
                let keep = spare > 0;
                spare -= usize::from(keep);
                keep
            }
        });
    }

    /// Have these halves of a picture ready for the next scene.
    pub(super) fn add(&mut self, picture: &ImageData, halves: Vec<ImageData>) {
        self.made.insert(picture.data.id(), halves);
    }

    /// The picture halved this many times.
    fn of(&mut self, picture: &ImageData, times: usize) -> ImageData {
        if times == 0 {
            return picture.clone();
        }
        let id = picture.data.id();
        self.used.insert(id);
        let made = self.made.entry(id).or_default();
        while made.len() < times {
            let next = during(Step::Fit, || halved(made.last().unwrap_or(picture)));
            made.push(next);
        }
        made[times - 1].clone()
    }
}

impl Images {
    /// Whether the scene being made is for the screen.
    pub(super) fn for_screen(&self) -> bool {
        self.halves.on
    }

    /// What to draw for a picture that `to_page` takes from its own pixels to the page's: itself or
    /// a smaller copy; and the transform from the pixels of that to the picture's own.
    pub(super) fn sized(&mut self, picture: &ImageData, to_page: Affine) -> (ImageData, Affine) {
        let times = if self.halves.on { halvings(picture, to_page) } else { 0 };
        let half = self.halves.of(picture, times);
        let (image, back) = self.fitted(&half);
        let whole = Affine::scale_non_uniform(
            f64::from(picture.width) / f64::from(half.width),
            f64::from(picture.height) / f64::from(half.height),
        );
        (image, whole * back)
    }
}

/// All halves of a picture that can be needed, for one made beside the window.
pub(super) fn all_halves(picture: &ImageData) -> Vec<ImageData> {
    let mut halves: Vec<ImageData> = Vec::new();
    while halves.last().unwrap_or(picture).width.max(halves.last().unwrap_or(picture).height) > 1 {
        halves.push(halved(halves.last().unwrap_or(picture)));
    }
    halves
}

/// How often a picture can be halved and still have a pixel for each one it covers.
fn halvings(picture: &ImageData, to_page: Affine) -> usize {
    let [a, b, c, d, ..] = to_page.as_coeffs();
    let shown = a.hypot(b).max(c.hypot(d));
    // A hair more, so that a picture at just half its size does not go to and fro while it turns.
    let times = (1.0 / shown + 1e-6).log2().floor().max(0.0) as usize;
    let most = picture.width.max(picture.height).max(1).next_power_of_two().trailing_zeros();
    times.min(most as usize)
}

/// A copy of half the width and height, each pixel the mean of four, mixed by how solid they are.
fn halved(picture: &ImageData) -> ImageData {
    let (width, height) = (picture.width as usize, picture.height as usize);
    let (half_width, half_height) = (width.div_ceil(2), height.div_ceil(2));
    let pixels = picture.data.data().as_chunks::<4>().0;
    let straight =
        picture.alpha_type == ImageAlphaType::Alpha && pixels.iter().any(|px| px[3] < 255);
    let mut out = vec![0u8; half_width * half_height * 4];
    for (y, row) in out.chunks_exact_mut((half_width * 4).max(1)).enumerate() {
        let line = |y: usize| pixels[y.min(height - 1) * width..][..width].chunks(2);
        let fours = line(y * 2).zip(line(y * 2 + 1));
        for (out, (above, below)) in row.as_chunks_mut::<4>().0.iter_mut().zip(fours) {
            let last = above.len() - 1;
            let four = [above[0], above[last], below[0], below[last]];
            *out = if straight { mean_by_alpha(four) } else { mean(four) };
        }
    }
    ImageData {
        data: Blob::from(out),
        format: picture.format,
        alpha_type: ImageAlphaType::AlphaPremultiplied,
        width: half_width as u32,
        height: half_height as u32,
    }
}

fn mean(four: [[u8; 4]; 4]) -> [u8; 4] {
    std::array::from_fn(|c| ((four.iter().map(|px| u32::from(px[c])).sum::<u32>() + 2) / 4) as u8)
}

/// The mean of straight colours, premultiplied.
fn mean_by_alpha(four: [[u8; 4]; 4]) -> [u8; 4] {
    let mut out = mean(four);
    for (c, out) in out.iter_mut().enumerate().take(3) {
        let sum: u32 = four.iter().map(|px| u32::from(px[c]) * u32::from(px[3])).sum();
        *out = ((sum + 510) / 1020) as u8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_render::picture_from_rgba;

    fn plain(width: u32, height: u32) -> ImageData {
        let colour = image::Rgba([200, 100, 50, 255]);
        picture_from_rgba(image::RgbaImage::from_pixel(width, height, colour)).data
    }

    #[test]
    fn a_picture_is_never_drawn_from_fewer_pixels_than_it_shows_at() {
        let picture = plain(1000, 600);
        for (scale, times) in [(2.0, 0), (1.0, 0), (0.51, 0), (0.5, 1), (0.26, 1), (0.25, 2)] {
            assert_eq!(halvings(&picture, Affine::scale(scale)), times, "{scale}");
            let turned = Affine::rotate(0.7) * Affine::scale(scale);
            assert_eq!(halvings(&picture, turned), times, "{scale}, turned");
        }
        // Squeezed: by the side that shows larger.
        assert_eq!(halvings(&picture, Affine::scale_non_uniform(0.1, 0.6)), 0);
        assert_eq!(halvings(&picture, Affine::scale(0.0)), 10);
    }

    #[test]
    fn halves_go_down_to_one_pixel_and_keep_the_colour() {
        let halves = all_halves(&plain(7, 3));
        let sizes: Vec<_> = halves.iter().map(|half| (half.width, half.height)).collect();
        assert_eq!(sizes, [(4, 2), (2, 1), (1, 1)]);
        assert!(halves.iter().all(|h| h.data.data().chunks(4).all(|px| px == [200, 100, 50, 255])));
    }

    #[test]
    fn the_colour_of_clear_pixels_does_not_show() {
        let mut pixels = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 255, 255, 0]));
        pixels.put_pixel(0, 0, image::Rgba([200, 100, 0, 255]));
        let half = halved(&picture_from_rgba(pixels).data);
        assert_eq!(half.data.data(), [50, 25, 0, 64]);
        assert_eq!(half.alpha_type, ImageAlphaType::AlphaPremultiplied);
    }

    #[test]
    fn only_a_page_for_the_screen_is_drawn_from_halves() {
        let (picture, small) = (plain(64, 64), Affine::scale(0.25));
        let mut images = Images::new();
        assert_eq!(images.sized(&picture, small).0.width, 64);
        images.halves.start_screen();
        let (half, back) = images.sized(&picture, small);
        assert_eq!((half.width, back), (16, Affine::scale(4.0)));
        images.halves.end_screen();
        assert_eq!(images.sized(&picture, small).0.width, 64);
    }
}
