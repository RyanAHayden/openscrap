//! What the text Properties windows ask of the page renderer: whether a text's words all fit where
//! they are, the fonts there are, and small pictures of text made without a graphics card.

use image::RgbaImage;
use resvg::tiny_skia::{self, FillRule, Paint, PathBuilder, Pixmap, Transform};
use vello::kurbo::{Affine, BezPath, PathEl, Shape};

use super::glyphs::EM;
use super::ink::with_fonts;
use super::text::{journal_line, line_path, text_units};
use super::{Images, POINTS_PER_INCH};
use crate::model::{Size, TextItem, TextKind};

/// How high a box this wide must be to show every line of a journal text, in inches: 0 when it has
/// no words.
pub fn journal_height(text: &TextItem, width: f64, images: &Images) -> f64 {
    with_fonts(images, |layouts| {
        let letters = layouts.letters(text);
        let scale = text.point_size.max(0.1) / POINTS_PER_INCH / EM;
        let (mut at, mut y, mut height) = (0, 0.0, 0.0_f64);
        while at < letters.letters.len() {
            let Some((line, next)) = journal_line(&letters, at, width / scale) else { break };
            let boxes = line.map(|i| letters.letters[i].bounds);
            let (top, bottom) =
                boxes.fold((0.0_f64, 0.0_f64), |(t, b), one| (t.min(one[1]), b.max(one[3])));
            height = height.max(y + bottom - top);
            y += letters.height * text.style.line_spacing;
            at = next;
        }
        height * scale
    })
}

/// From the top of a text's highest letter to the bottom of its lowest, `|y` counted in, in inches.
pub fn letters_height(text: &TextItem, images: &Images) -> f64 {
    let scale = text.point_size.max(0.1) / POINTS_PER_INCH / EM;
    with_fonts(images, |layouts| layouts.letters(text).height) * scale
}

/// Whether every word shows in a frame of this size: journal text drops the lines below its box, and
/// ribbon text the letters past its curve's end. A caption always fits.
pub fn text_fits(text: &TextItem, size: Size, images: &Images) -> bool {
    match text.kind {
        TextKind::Caption => true,
        TextKind::Journal => {
            journal_height(text, size.width, images) <= size.height.max(0.0) + 1e-9
        }
        TextKind::Ribbon => with_fonts(images, |layouts| {
            // The lines under and through the letters are drawn as more of them.
            let mut words = text.clone();
            words.style.underline = false;
            words.style.strikethrough = false;
            let letters = layouts.letters(&words);
            let wanted = letters.letters.iter().filter(|one| !one.path.is_empty()).count();
            text_units(&words, size.width, size.height, layouts).len() >= wanted
        }),
    }
}

/// The font families a page with these pictures can be written in, by name: this machine's and those
/// of the content folders.
pub fn font_families(images: &Images) -> Vec<String> {
    let mut names: Vec<String> = with_fonts(images, |layouts| {
        layouts.fonts.collection.family_names().map(str::to_string).collect()
    });
    // Those the system keeps for itself, and Windows' sideways ones.
    names.retain(|name| !name.trim().is_empty() && !name.starts_with(['.', '@']));
    names.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names
}

/// A font's name written in that font, white on nothing, for a list of fonts: `em` pixels big, on a
/// picture of this size. `None` when the font has no outlines to draw it with.
pub fn font_sample(font: &str, em: f64, size: (u32, u32), images: &Images) -> Option<RgbaImage> {
    let text = TextItem::new(font, font, 12.0);
    let path = with_fonts(images, |layouts| {
        let letters = layouts.letters(&text);
        let count = letters.letters.len();
        line_path(&text, &letters, 0..count)
    });
    let baseline = (f64::from(size.1) + em * 0.7) / 2.0;
    let place = Affine::translate((1.0, baseline)) * Affine::scale(em / EM);
    drawn(&(place * path), size)
}

/// A text's letters in one colour, white on nothing, as they are in a frame of `size` inches whose
/// corner is at `corner` (pixels) of a picture of `pixels`. `None` when it shows none. It has no
/// outline, shadow or fill.
pub fn text_picture(
    text: &TextItem,
    size: Size,
    pixels_per_inch: f64,
    corner: (f64, f64),
    pixels: (u32, u32),
    images: &Images,
) -> Option<RgbaImage> {
    let units = with_fonts(images, |layouts| text_units(text, size.width, size.height, layouts));
    let mut path = BezPath::new();
    for unit in units {
        path.extend(unit.path);
    }
    let place = Affine::translate(corner) * Affine::scale(pixels_per_inch);
    drawn(&(place * path), pixels)
}

/// This shape filled with white.
fn drawn(path: &BezPath, (width, height): (u32, u32)) -> Option<RgbaImage> {
    if path.is_empty() || !path.bounding_box().is_finite() {
        return None;
    }
    let mut lines = PathBuilder::new();
    for piece in path {
        let at = |p: vello::kurbo::Point| (p.x as f32, p.y as f32);
        match piece {
            PathEl::MoveTo(p) => lines.move_to(at(p).0, at(p).1),
            PathEl::LineTo(p) => lines.line_to(at(p).0, at(p).1),
            PathEl::QuadTo(a, p) => lines.quad_to(at(a).0, at(a).1, at(p).0, at(p).1),
            PathEl::CurveTo(a, b, p) => {
                lines.cubic_to(at(a).0, at(a).1, at(b).0, at(b).1, at(p).0, at(p).1);
            }
            PathEl::ClosePath => lines.close(),
        }
    }
    let mut canvas = Pixmap::new(width, height)?;
    let mut paint = Paint::default();
    paint.set_color(tiny_skia::Color::WHITE);
    canvas.fill_path(&lines.finish()?, &paint, FillRule::Winding, Transform::identity(), None);
    // White, as solid as the shape covers each pixel.
    let pixels = canvas.pixels().iter().flat_map(|pixel| [255, 255, 255, pixel.alpha()]);
    RgbaImage::from_raw(width, height, pixels.collect())
}
