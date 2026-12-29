//! Drawing a text item: journal text, a caption, ribbon text.
//!
//! A text is laid out as one or more [`Unit`]s, as the original paints it: each line of journal
//! text, each letter of ribbon text, a whole caption. A unit's fill covers its outline, and a
//! see-through fill shows no outline under it (`research/text-look.md`).

use parley::{Layout, PositionedLayoutItem};
use vello::kurbo::{Affine, BezPath, Join, Point, Rect, Shape, Stroke};
use vello::peniko::{
    BlendMode, Brush, Color, Compose, Extend, Fill, Gradient, ImageBrush, ImageQuality, Mix,
};
use vello::{Glyph, Scene};

use crate::model::{Placement, TextAlign, TextFill, TextItem, TextKind};

use super::bend::{bend, blend};
use super::fonts::TextLayouts;
use super::glyphs::{EM, Letters, Rule};
use super::pictures::Images;
use super::ribbon::{ribbon_units, smooth_ribbon_path};
use super::shadow::ink_box;
use super::{PAPER_TILE_DPI, POINTS_PER_INCH, color};

/// How far an outline, of any width, moves journal text right and down, in letter pixels.
const OUTLINED_TEXT_INSET: f64 = 2.5;

/// Letters painted as one, in the item's frame (inches), and where a colour blend starts and ends.
#[derive(Debug, Clone)]
pub(super) struct Unit {
    pub path: BezPath,
    pub top: Point,
    pub bottom: Point,
    /// From the highest to the lowest of the text's letters.
    pub height: f64,
}

/// Draw a laid-out text's glyph runs, placed by `t` (from layout points to page pixels).
pub(super) fn draw_layout(s: &mut Scene, t: Affine, layout: &Layout<()>, colour: Color) {
    let runs = layout.lines().flat_map(|line| line.items().collect::<Vec<_>>());
    for item in runs {
        let PositionedLayoutItem::GlyphRun(run) = item else { continue };
        let font_run = run.run();
        let coords: Vec<i16> = font_run.normalized_coords().iter().map(|c| c.to_bits()).collect();
        s.draw_glyphs(font_run.font())
            .font_size(font_run.font_size())
            .transform(t)
            .normalized_coords(&coords)
            .brush(colour)
            .draw(
                Fill::NonZero,
                run.positioned_glyphs().map(|g| Glyph { id: g.id, x: g.x, y: g.y }),
            );
    }
}

/// A text's letters laid out over its w x h box (inches): journal text wrapped inside the box
/// from its top, only the lines that end inside the box, a caption stretched to fill the box,
/// or between its two lines when it is bendable, ribbon text along its curve.
pub(super) fn text_units(text: &TextItem, w: f64, h: f64, layouts: &mut TextLayouts) -> Vec<Unit> {
    // Ribbon text's box may be flat: its curve is then a straight line.
    let flat = w <= 0.0 || h <= 0.0;
    if text.text.trim().is_empty() || (flat && text.kind != TextKind::Ribbon) {
        return Vec::new();
    }
    let letters = layouts.letters(text);
    // Inches on the page per pixel of the letters.
    let scale = text.point_size.max(0.1) / POINTS_PER_INCH / EM;
    match text.kind {
        TextKind::Journal => journal_units(text, &letters, scale, w, h),
        TextKind::Caption => caption_unit(text, &letters, w, h).into_iter().collect(),
        TextKind::Ribbon => {
            let style = &text.style;
            let path = smooth_ribbon_path(&text.curve, w, h, style.smoothness, style.closed);
            ribbon_units(text, &letters, scale, &path)
        }
    }
}

/// The letters of `line` in one path, in letter pixels, starting at x 0 on the baseline at y 0,
/// with the lines through and under them; and how far the line runs.
pub(super) fn line_path(
    text: &TextItem,
    letters: &Letters,
    line: std::ops::Range<usize>,
) -> BezPath {
    let (mut path, rules) = line_paths(text, letters, line);
    path.extend(rules);
    path
}

/// [`line_path`]'s letters, and the lines through and under them.
fn line_paths(
    text: &TextItem,
    letters: &Letters,
    line: std::ops::Range<usize>,
) -> (BezPath, BezPath) {
    let mut path = BezPath::new();
    let start = letters.indent(line.start);
    let mut x = start;
    for i in line.clone() {
        if i > line.start {
            x += letters.kerning[i];
        }
        path.extend(Affine::translate((x, 0.0)) * &letters.letters[i].path);
        x += letters.step(i, i + 1 == line.end);
    }
    let from = if text.kind == TextKind::Caption { 0.0 } else { start };
    // PostScript fonts' outlines run the other way round than TrueType's: a bar must run as its
    // letters do, or it cuts holes where it crosses them.
    let turned = path.area() < 0.0;
    let mut rules = BezPath::new();
    let mut rule = |on: bool, rule: Rule| {
        if on && rule.thickness > 0.0 {
            let bar = Rect::new(from, -rule.above, x, -rule.above + rule.thickness);
            let bar = bar.to_path(0.1);
            rules.extend(if turned { bar.reverse_subpaths() } else { bar });
        }
    };
    rule(text.style.underline, letters.underline);
    rule(text.style.strikethrough, letters.strikethrough);
    (path, rules)
}

fn caption_unit(text: &TextItem, letters: &Letters, w: f64, h: f64) -> Option<Unit> {
    let all = 0..letters.letters.len();
    let width = letters.width(all.clone(), true);
    if width <= 0.0 || letters.height <= 0.0 {
        return None;
    }
    // Stretched so that the highest and lowest of the letters (and `|y`) reach the box's edges.
    let place = Affine::scale_non_uniform(w / width, h / letters.height)
        * Affine::translate((0.0, letters.height - letters.below));
    let path = if text.bendable {
        let down = Affine::translate((0.0, letters.height - letters.below));
        let (words, rules) = line_paths(text, letters, all);
        bend(text, &(down * words), &(down * rules), (width, letters.height), (w, h))?
    } else {
        place * line_path(text, letters, all)
    };
    Some(Unit { path, top: Point::ORIGIN, bottom: Point::new(0.0, h), height: h })
}

fn journal_units(text: &TextItem, letters: &Letters, scale: f64, w: f64, h: f64) -> Vec<Unit> {
    let style = &text.style;
    let pitch = letters.height * style.line_spacing;
    let baseline = letters.cap_height.max(letters.ascent);
    let align = match style.align {
        TextAlign::Left => 0.0,
        TextAlign::Centre => 0.5,
        TextAlign::Right => 1.0,
    };
    let edge = if style.outline.visible { OUTLINED_TEXT_INSET } else { 0.0 };
    let count = letters.letters.len();
    let mut units = Vec::new();
    let (mut at, mut y) = (0, 0.0);
    while at < count {
        let Some((line, next)) = journal_line(letters, at, w / scale) else { break };
        let boxes = line.clone().map(|i| letters.letters[i].bounds);
        let (top, bottom) = boxes.fold((0.0_f64, 0.0_f64), |(t, b), l| (t.min(l[1]), b.max(l[3])));
        if (y + bottom - top) * scale > h {
            break;
        }
        if !line.is_empty() {
            let x = w * align - letters.width(line.clone(), true) * scale * align;
            let place = Affine::translate((x, 0.0))
                * Affine::scale(scale)
                * Affine::translate((edge, edge + y + baseline));
            // The blend counts the lines drawn, not the empty ones between them.
            let start = units.len() as f64 * pitch * scale;
            units.push(Unit {
                path: place * line_path(text, letters, line),
                top: Point::new(0.0, start),
                bottom: Point::new(0.0, start + letters.height * scale),
                height: letters.height * scale,
            });
        }
        y += pitch;
        at = next;
        if y * scale > h {
            break;
        }
    }
    units
}

/// The letters of the line that starts at `from`, no wider than `width` letter pixels, and where
/// the next one starts. It ends at a line break, else after the last whole word that fits, else
/// inside a word too long for a line. `None` when not one letter fits.
pub(super) fn journal_line(
    letters: &Letters,
    from: usize,
    width: f64,
) -> Option<(std::ops::Range<usize>, usize)> {
    let count = letters.letters.len();
    let space = |i: usize| letters.letters[i].character.is_whitespace();
    let mut word_end = None;
    let mut end = count;
    let mut next = count;
    for i in from..count {
        if letters.letters[i].character == '\n' {
            (end, next) = (i, i + 1);
            break;
        }
        if space(i) {
            // Spaces the line starts with end no word: a break there would get nowhere.
            if (from..i).any(|j| !space(j)) {
                word_end = Some(i);
            }
        } else if letters.width(from..i + 1, false) > width {
            end = word_end.unwrap_or(i);
            next = end;
            break;
        }
    }
    if end == from && next == from {
        return None;
    }
    // The space a line breaks at belongs to neither line, nor does one after a line break.
    if next < count && letters.letters[next].character == ' ' {
        next += 1;
    }
    while end > from && space(end - 1) {
        end -= 1;
    }
    Some((from..end, next))
}

/// The outline drawn round a unit: twice as wide as what shows, the inner half under the fill.
pub(super) fn outline_stroke(text: &TextItem) -> Option<Stroke> {
    let outline = &text.style.outline;
    (outline.visible && outline.thickness > 0.0 && outline.colour.a > 0)
        .then(|| Stroke::new(outline.thickness).with_join(Join::Round))
}

/// Draw a text item placed at `p`: `t` takes its frame (inches) to page pixels.
pub(super) fn draw_text(
    s: &mut Scene,
    t: Affine,
    p: &Placement,
    text: &TextItem,
    units: &[Unit],
    images: &mut Images,
) {
    let style = &text.style;
    let colour = color(text.colour);
    let image = (style.fill == TextFill::Image && !style.fill_image.is_empty())
        .then(|| images.get(&style.fill_image))
        .flatten();
    let around = outline_stroke(text);
    if let Some(pic) = &image
        && let Some(ink) = ink_box(t, around.as_ref(), units)
        && !images.in_view(ink)
    {
        images.halves.keep(&pic.data);
        return;
    }
    let image = image.map(|pic| {
        let alpha = f32::from(text.colour.a) / 255.0;
        let place = image_place(text, p, units);
        let (picture, back) = images.sized(&pic.data, t * place);
        let brush = ImageBrush::new(picture)
            .with_quality(ImageQuality::Medium)
            .with_extend(Extend::Repeat)
            .with_alpha(alpha);
        (Brush::from(brush), place * back)
    });
    let blended = style.fill == TextFill::Blend && style.colour_two != text.colour;
    let solid = image.is_none() && !blended && text.colour.a == 255;
    for unit in units {
        if let Some(line) = outline_stroke(text) {
            let around = color(style.outline.colour);
            if solid {
                s.stroke(&line, t, around, None, &unit.path);
            } else {
                // The outline with the letters cut out of it.
                let room = unit.path.bounding_box().inflate(line.width, line.width);
                s.push_layer(Fill::NonZero, Mix::Normal, 1.0, t, &room);
                s.stroke(&line, t, around, None, &unit.path);
                let cut = BlendMode::new(Mix::Normal, Compose::DestOut);
                s.push_layer(Fill::NonZero, cut, 1.0, t, &room);
                s.fill(Fill::NonZero, t, Color::BLACK, None, &unit.path);
                s.pop_layer();
                s.pop_layer();
            }
        }
        match &image {
            Some((brush, place)) => s.fill(Fill::NonZero, t, brush, Some(*place), &unit.path),
            None if blended && text.bendable => {
                let size = (p.size.width, p.size.height);
                let (brush, place) = blend(text, unit.path.bounding_box(), size);
                s.fill(Fill::NonZero, t, &brush, Some(place), &unit.path);
            }
            None if blended => {
                let stops = [colour, color(style.colour_two)];
                let brush = Gradient::new_linear(unit.top, unit.bottom).with_stops(stops);
                s.fill(Fill::NonZero, t, &brush, None, &unit.path);
            }
            None => s.fill(Fill::NonZero, t, colour, None, &unit.path),
        }
    }
}

/// Where a fill's picture is repeated from, in the item's frame: a picture pixel is a page pixel
/// at [`PAPER_TILE_DPI`], from the box's top-left corner, or a bendable caption's top line's start;
/// for ribbon text level with the page, from
/// a letter's height above the curve's start.
fn image_place(text: &TextItem, p: &Placement, units: &[Unit]) -> Affine {
    let picture = Affine::scale(1.0 / PAPER_TILE_DPI) * Affine::new(text.style.fill_place);
    if text.kind != TextKind::Ribbon {
        let start = text.lines.top.first().filter(|_| text.bendable);
        let (fx, fy) = start.copied().unwrap_or_default();
        return Affine::translate((fx * p.size.width, fy * p.size.height)) * picture;
    }
    let (fx, fy) =
        text.curve.first().copied().filter(|_| text.curve.len() > 1).unwrap_or((0.0, 1.0));
    let height = units.first().map_or(0.0, |u| u.height);
    Affine::translate((fx * p.size.width, fy * p.size.height))
        * Affine::rotate(-p.rotation.to_radians())
        * Affine::translate((0.0, -height))
        * picture
}
