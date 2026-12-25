//! Drawing a text item: journal text, a caption, ribbon text.

use parley::{Alignment, Layout, PositionedLayoutItem};
use vello::kurbo::Affine;
use vello::peniko::{Color, Fill};
use vello::{Glyph, Scene};

use crate::model::{TextItem, TextKind};

use super::POINTS_PER_INCH;
use super::color;
use super::fonts::TextLayouts;
use super::ribbon::{draw_on_path, ribbon_path};

/// Journal text's line spacing, a multiple of the font size: the original's default
/// (`<Spacing LineSpacing="1.2"/>`).
pub const JOURNAL_LINE_SPACING: f32 = 1.2;
/// Draw a laid-out text's glyph runs, placed by `t` (from layout points to page pixels).
pub(super) fn draw_layout(s: &mut Scene, t: Affine, layout: &Layout<()>, colour: Color) {
    draw_lines(s, t, layout, colour, f32::INFINITY);
}

/// Draw a laid-out text's lines whose baseline is no lower than `bottom` (layout points), and
/// always the first.
fn draw_lines(s: &mut Scene, t: Affine, layout: &Layout<()>, colour: Color, bottom: f32) {
    for (n, line) in layout.lines().enumerate() {
        if n > 0 && line.metrics().baseline > bottom {
            break;
        }
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(run) = item else { continue };
            let font_run = run.run();
            let coords: Vec<i16> =
                font_run.normalized_coords().iter().map(|c| c.to_bits()).collect();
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
}

/// Draw a text item over its w x h box (inches) placed by `t`: journal text wrapped inside the
/// box from its top, only the lines whose baseline is inside the box (the original's page images
/// show whole lines, the words that do not fit left out), a caption
/// stretched to fill the box, ribbon text along its curve.
pub(super) fn draw_text(
    s: &mut Scene,
    t: Affine,
    w: f64,
    h: f64,
    text: &TextItem,
    tl: &mut TextLayouts,
) {
    if text.text.trim().is_empty() {
        return;
    }
    let points = text.point_size.max(0.1) as f32;
    let colour = color(text.colour);
    // From layout points to the item's frame in inches.
    let to_inches = Affine::scale(1.0 / POINTS_PER_INCH);
    match text.kind {
        TextKind::Journal => {
            let wrap = (w * POINTS_PER_INCH) as f32;
            let l = tl.layout(
                &text.text,
                &text.font,
                points,
                false,
                Some(JOURNAL_LINE_SPACING),
                Some(wrap),
                Alignment::Start,
            );
            // Lines that end inside the box are drawn whole; the rest of the words are not shown.
            let bottom = (h * POINTS_PER_INCH) as f32;
            draw_lines(s, t * to_inches, &l, colour, bottom);
        }
        TextKind::Caption => {
            let l = tl.layout(&text.text, &text.font, points, true, None, None, Alignment::Start);
            let (lw, lh) = (f64::from(l.width()), f64::from(l.height()));
            if lw <= 0.0 || lh <= 0.0 {
                return;
            }
            let fill = Affine::scale_non_uniform(w / lw, h / lh);
            draw_layout(s, t * fill, &l, colour);
        }
        TextKind::Ribbon => {
            let l = tl.layout(&text.text, &text.font, points, false, None, None, Alignment::Start);
            let path = ribbon_path(&text.curve, w, h);
            draw_on_path(s, t, &l, colour, &path);
        }
    }
}
