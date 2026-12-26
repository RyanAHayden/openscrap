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
    for line in layout.lines() {
        draw_line(s, t, &line, colour);
    }
}

/// A font's typographic ascender and descender (OS/2 `sTypoAscender` and `-sTypoDescender`), as
/// fractions of its em; the ascent and descent skrifa reads when the font has no OS/2 table.
fn typo_ascent_descent(data: &[u8], index: u32) -> Option<(f32, f32)> {
    use skrifa::raw::TableProvider;
    let font = skrifa::FontRef::from_index(data, index).ok()?;
    let em = f32::from(font.head().ok()?.units_per_em().max(1));
    if let Ok(os2) = font.os2() {
        let (a, d) = (f32::from(os2.s_typo_ascender()), -f32::from(os2.s_typo_descender()));
        if a + d > 0.0 {
            return Some((a / em, d / em));
        }
    }
    use skrifa::MetadataProvider;
    let m =
        font.metrics(skrifa::instance::Size::unscaled(), skrifa::instance::LocationRef::default());
    Some((m.ascent / em, -m.descent / em))
}

/// Where the original puts journal text's lines down its box, in layout points from the box's
/// top: each line's baseline and how far its descent reaches below it. The first baseline is
/// the font's typographic ascender below the top, and each next one `spacing` times the font's
/// typographic ascender plus descender lower (`research/journal-text.md`). A line with no glyphs
/// takes the line before's font.
fn journal_baselines(layout: &Layout<()>, spacing: f32) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    let (mut ascent, mut descent) = (0.8, 0.2);
    for line in layout.lines() {
        let run = line.items().find_map(|item| match item {
            PositionedLayoutItem::GlyphRun(run) => Some(run),
            _ => None,
        });
        if let Some(run) = run {
            let font_run = run.run();
            let font = font_run.font();
            let size = font_run.font_size();
            let (a, d) = typo_ascent_descent(font.data.data(), font.index).unwrap_or((0.8, 0.2));
            (ascent, descent) = (a * size, d * size);
        }
        let baseline = match out.last() {
            None => ascent,
            Some(&(previous, _)) => previous + spacing * (ascent + descent),
        };
        out.push((baseline, descent));
    }
    out
}

/// Draw one laid-out line's glyph runs, placed by `t`.
fn draw_line(s: &mut Scene, t: Affine, line: &parley::Line<'_, ()>, colour: Color) {
    for item in line.items() {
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

/// Draw a text item over its w x h box (inches) placed by `t`: journal text wrapped inside the
/// box from its top, only the lines that end inside the box (the original's page images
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
            // Each line moved to the original's baseline. Lines that end inside the box, their
            // descent too, are drawn whole (the first always); the rest of the words are not shown.
            let bottom = (h * POINTS_PER_INCH) as f32;
            let baselines = journal_baselines(&l, JOURNAL_LINE_SPACING);
            for (n, (line, (baseline, descent))) in l.lines().zip(baselines).enumerate() {
                if n > 0 && baseline + descent > bottom {
                    break;
                }
                let down = f64::from(baseline - line.metrics().baseline);
                draw_line(s, t * to_inches * Affine::translate((0.0, down)), &line, colour);
            }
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
