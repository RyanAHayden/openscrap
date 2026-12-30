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

    /// Whether all halves of this picture are there; then the scene being made keeps them.
    pub(super) fn has_all(&mut self, picture: &ImageData) -> bool {
        let id = picture.data.id();
        let last = self.made.get(&id).and_then(|made| made.last());
        let all = last.is_some_and(|half| half.width.max(half.height) == 1);
        if all {
            self.used.insert(id);
        }
        all
    }

    /// The page still has this picture, though it is not in the scene being made.
    pub(super) fn keep(&mut self, picture: &ImageData) {
        self.used.insert(picture.data.id());
    }

    /// The halves of this picture that are there.
    pub(super) fn made_of(&self, picture: &ImageData) -> &[ImageData] {
        self.made.get(&picture.data.id()).map_or(&[], Vec::as_slice)
    }

    /// Of each picture that has halves, the largest no longer than this.
    pub(super) fn small_ones(&self, longest: u32) -> Vec<ImageData> {
        let small = |halves: &Vec<ImageData>| {
            halves.iter().find(|half| half.width.max(half.height) <= longest).cloned()
        };
        self.made.values().filter_map(small).collect()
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
    /// These are [`all_halves`] of a picture the page is about to get, made beside the window.
    pub(crate) fn halves_made(&mut self, picture: &ImageData, halves: Vec<ImageData>) {
        self.halves.add(picture, halves);
    }

    /// The shadows that are kept keep their halves too, those not in this scene as well: after an Undo
    /// one is drawn again, and halving a large one takes some 15 ms.
    pub(super) fn keep_halves_of_shadows(&mut self) {
        let shadows: Vec<u64> =
            self.shadows_of("").map(|(_, shadow)| shadow.image.data.id()).collect();
        self.halves.used.extend(shadows);
    }

    /// Whether the scene being made is for the screen.
    pub(super) fn for_screen(&self) -> bool {
        self.halves.on
    }

    /// What to draw for a picture that `to_page` takes from its own pixels to the page's: itself or
    /// a smaller copy; and the transform from the pixels of that to the picture's own.
    pub(super) fn sized(&mut self, picture: &ImageData, to_page: Affine) -> (ImageData, Affine) {
        let times = if self.halves.on { halvings(picture, to_page) } else { 0 };
        if self.halves.on {
            // Also those it is not drawn from now: another zoom needs them at once.
            self.halves.keep(picture);
        }
        let mut half = self.halves.of(picture, times);
        if !self.copy_is_there(&half)
            && let Some(limit) = self.copies.limit()
        {
            // Until it is, a half that is small enough.
            half = self.small_half(picture, limit);
        }
        let (image, back) = self.fitted(&half);
        if self.halves.on {
            self.note_wanted(&image);
            if !self.card_takes(&image) {
                return self.for_now(picture, &image);
            }
        }
        let whole = Affine::scale_non_uniform(
            f64::from(picture.width) / f64::from(half.width),
            f64::from(picture.height) / f64::from(half.height),
        );
        (image, whole * back)
    }

    /// The largest half of a picture that is no longer than this, or the picture when that is not.
    pub(super) fn small_half(&mut self, picture: &ImageData, longest: u32) -> ImageData {
        let mut times = 0;
        loop {
            let half = self.halves.of(picture, times);
            if half.width.max(half.height) <= longest.max(1) {
                return half;
            }
            times += 1;
        }
    }

    /// What to draw for a shadow: itself, or a smaller copy when the page has too much picture; and the
    /// transform from the pixels of that to the shadow's own. `None` when it is waited for. `sharp`:
    /// the shadow this one is drawn in place of, when that is there.
    pub(super) fn shadow_image(
        &mut self,
        shadow: &ImageData,
        sharp: Option<&ImageData>,
    ) -> Option<(ImageData, Affine)> {
        if !self.halves.on {
            return Some(self.fitted(shadow));
        }
        let (image, back) = self.shadow_sized(shadow)?;
        // The room is for the sharp one.
        let wanted = sharp.and_then(|sharp| self.shadow_sized(sharp));
        self.note_wanted(wanted.as_ref().map_or(&image, |(wanted, _)| wanted));
        if !self.can_draw_now(&image) && !self.card_takes(&image) {
            return Some(self.for_now(shadow, &image));
        }
        Some((image, back))
    }

    /// This shadow is there, but not drawn: the graphics card has no room for it until it starts anew.
    pub(super) fn shadow_waits_for_room(&mut self, shadow: &ImageData) {
        self.note_rough();
        if let Some((image, _)) = self.shadow_sized(shadow) {
            self.note_wanted(&image);
        }
    }

    fn shadow_sized(&mut self, shadow: &ImageData) -> Option<(ImageData, Affine)> {
        // Also those it is not drawn from now: the graphics card may have only one of them, and one made
        // anew is another picture to it.
        self.halves.keep(shadow);
        let there = self.copy_is_there(shadow);
        if !there && self.loading.on() {
            return None;
        }
        Some(match self.copies.limit().filter(|_| !there) {
            Some(limit) => {
                let half = self.small_half(shadow, limit);
                let back = Affine::scale_non_uniform(
                    f64::from(shadow.width) / f64::from(half.width),
                    f64::from(shadow.height) / f64::from(half.height),
                );
                (half, back)
            }
            None => self.fitted(shadow),
        })
    }
}

/// All halves of a picture that can be needed, for one made beside the window.
pub(crate) fn all_halves(picture: &ImageData) -> Vec<ImageData> {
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

/// A copy of half the width and height, rounded up, each pixel the mean of what it covers, mixed by
/// how solid that is.
fn halved(picture: &ImageData) -> ImageData {
    let (width, height) = (picture.width as usize, picture.height as usize);
    let (half_width, half_height) = (width.div_ceil(2), height.div_ceil(2));
    let pixels = picture.data.data().as_chunks::<4>().0;
    let straight =
        picture.alpha_type == ImageAlphaType::Alpha && pixels.iter().any(|px| px[3] < 255);
    let mut out = vec![0u8; half_width * half_height * 4];
    let rows = out.chunks_exact_mut((half_width * 4).max(1)).map(|row| row.as_chunks_mut::<4>().0);
    if width.is_multiple_of(2) && height.is_multiple_of(2) {
        for (row, two) in rows.zip(pixels.chunks_exact((width * 2).max(1))) {
            let (above, below) = two.split_at(width);
            let fours = above.as_chunks::<2>().0.iter().zip(below.as_chunks::<2>().0);
            for (out, ([a, b], [c, d])) in row.iter_mut().zip(fours) {
                let four = [*a, *b, *c, *d];
                *out = if straight { mean_by_alpha(four) } else { mean(four) };
            }
        }
    } else {
        // Each covers a little less than two pixels each way, so that the edges stay in place.
        let (across, down) = (covered(width, half_width), covered(height, half_height));
        for (row, (top, tall)) in rows.zip(&down) {
            for (out, (left, wide)) in row.iter_mut().zip(&across) {
                let mut sum = [0u32; 4];
                for (y, tall) in tall.iter().enumerate().filter(|(_, part)| **part > 0) {
                    let line = &pixels[(top + y) * width..][..width];
                    for (x, wide) in wide.iter().enumerate().filter(|(_, part)| **part > 0) {
                        let px = line[left + x];
                        let solid = if straight { u32::from(px[3]) } else { 255 };
                        for c in 0..3 {
                            sum[c] += tall * wide * solid * u32::from(px[c]);
                        }
                        sum[3] += tall * wide * 255 * u32::from(px[3]);
                    }
                }
                let whole = PARTS * PARTS * 255;
                *out = sum.map(|sum| ((sum + whole / 2) / whole) as u8);
            }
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

/// What the parts of one pixel add up to, along one side.
const PARTS: u32 = 256;

/// For each pixel of a side that is made shorter, at most to its half: the first pixel it covers,
/// and how large a part of it that one and the next two are.
fn covered(from: usize, to: usize) -> Vec<(usize, [u32; 3])> {
    let each = from as f64 / to as f64;
    let cover = |i: usize| {
        let (start, end) = (i as f64 * each, (i + 1) as f64 * each);
        // The same number may come out a hair less.
        let first = ((start + 1e-9) as usize).min(from - 1);
        let part = |at: usize| {
            let (left, right) = (at as f64, at as f64 + 1.0);
            let part = (end.min(right) - start.max(left)).max(0.0) / each;
            if at < from { (part * f64::from(PARTS)).round() as u32 } else { 0 }
        };
        let (second, third) = (part(first + 1), part(first + 2));
        (first, [PARTS - second - third, second, third])
    };
    (0..to).map(cover).collect()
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
    use crate::model::{ItemKind, Page, Placement, Shadow, Size};
    use crate::page_render::{picture_from_rgba, screen_scene};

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

    /// Dark to the left and light to the right of its middle, 101 pixels wide: so are its halves.
    #[test]
    fn halves_of_an_odd_side_stay_in_place() {
        let grey = |x: u32| {
            if x < 50 {
                0
            } else if x == 50 {
                128
            } else {
                255
            }
        };
        let drawn =
            image::RgbaImage::from_fn(101, 4, |x, _| image::Rgba([grey(x), grey(x), grey(x), 255]));
        for half in all_halves(&picture_from_rgba(drawn).data).iter().take(5) {
            let row: Vec<f64> = half.data.data().chunks(4).map(|px| f64::from(px[0])).collect();
            let row = &row[..half.width as usize];
            let dark = row.iter().map(|v| 1.0 - v / 255.0).sum::<f64>() / f64::from(half.width);
            assert!((dark - 0.5).abs() < 0.01, "{} wide: {dark}", half.width);
        }
    }

    #[test]
    fn the_colour_of_clear_pixels_does_not_show() {
        let mut pixels = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 255, 255, 0]));
        pixels.put_pixel(0, 0, image::Rgba([200, 100, 0, 255]));
        let half = halved(&picture_from_rgba(pixels).data);
        assert_eq!(half.data.data(), [50, 25, 0, 64]);
        assert_eq!(half.alpha_type, ImageAlphaType::AlphaPremultiplied);
    }

    /// The graphics card may have one of these and not the shadow: made anew it would be another picture,
    /// which a full card has no room for.
    #[test]
    fn a_shadow_on_the_page_keeps_its_halves_while_it_is_drawn_whole() {
        let shadows: Vec<ImageData> = (0..KEPT_UNUSED * 2).map(|_| plain(64, 64)).collect();
        let mut images = Images::new();
        let small = |images: &mut Images| -> Vec<u64> {
            shadows.iter().map(|shadow| images.small_half(shadow, 16).data.id()).collect()
        };
        images.halves.start_screen();
        let before = small(&mut images);
        images.halves.end_screen();
        images.halves.start_screen();
        for shadow in &shadows {
            assert_eq!(images.shadow_image(shadow, None).unwrap().0.width, 64);
        }
        images.halves.end_screen();
        assert_eq!(small(&mut images), before);
    }

    /// A sharp shadow comes with its halves: the window does not wait for them, now or after an Undo.
    #[test]
    fn a_shadow_made_beside_the_window_has_its_halves_and_keeps_them() {
        let mut page = Page::new(Size::new(4.0, 4.0));
        for i in 0..KEPT_UNUSED * 2 {
            let kind = ItemKind::Photo { source: "photo".into() };
            let id = page.add(kind, Placement::new(1.0, 1.0, 1.0 + i as f64 / 10.0, 1.0));
            page.set_shadow(id, Shadow { enabled: true, ..Shadow::default() }).unwrap();
        }
        let mut images = Images::new();
        images.picture_added("photo", None, picture_from_rgba(image::RgbaImage::new(8, 8)));
        let draw = |page: &Page, images: &mut Images| {
            screen_scene(page, images, 50.0, || {});
            images.start_loading();
        };
        let shadows = |images: &Images| -> Vec<ImageData> {
            images.shadows_of("").map(|(_, shadow)| shadow.image.clone()).collect()
        };
        let began = std::time::Instant::now();
        while {
            draw(&page, &mut images);
            images.page_loads()
        } {
            assert!(began.elapsed().as_secs() < 60, "the page loads for ever");
            std::thread::sleep(std::time::Duration::from_millis(1));
            images.take_loaded();
        }
        let made = shadows(&images);
        assert_eq!(made.len(), KEPT_UNUSED * 2);
        assert!(made.iter().all(|shadow| images.halves.has_all(shadow)));
        // Another page is shown, and none of them is on it.
        draw(&Page::new(Size::new(4.0, 4.0)), &mut images);
        assert!(made.iter().all(|shadow| images.halves.has_all(shadow)));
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
