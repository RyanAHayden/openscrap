//! An empty photo frame: its fill and the prompt it shows.

use parley::Alignment;
use vello::Scene;
use vello::kurbo::Affine;
use vello::peniko::Color;

use super::POINTS_PER_INCH;
use super::fonts::TextLayouts;
use super::text::draw_layout;

/// The fill of an empty photo frame (a template's photo slot with no file chosen yet): the
/// original's light grey, read from its own page images (the crafty template's `_pgImage_0.jpg`
/// shows 201,201,201 inside both frames).
pub const EMPTY_FRAME: [u8; 4] = [201, 201, 201, 255];

/// The prompt an empty photo frame shows, in two centred lines. It turns with its frame, about
/// the frame's centre, as the running original draws it (T30).
pub const EMPTY_FRAME_PROMPT: &str = "Double-click to\nselect a photo";

/// The prompt's colour: 128 grey, as the running original draws it at 100% zoom
/// (`research/empty-frame-prompt.md`).
pub const EMPTY_FRAME_PROMPT_COLOUR: [u8; 4] = [128, 128, 128, 255];

/// The prompt's font: the running original's prompt has Arial's shapes and widths (Liberation
/// Sans, its metric twin, where Arial is not installed; the default sans-serif when neither is).
pub const EMPTY_FRAME_PROMPT_FONT: &str = "Arial, Liberation Sans";

/// The prompt's size in points in a frame of the crafty template's size: the running original's
/// prompt at 100% zoom is 71 page pixels to the em (its first line's ink 457 pixels wide) on a 200
/// pixels per inch page. In a frame of another size it is scaled ([`EMPTY_FRAME_PROMPT_BOX`]).
pub const EMPTY_FRAME_PROMPT_POINTS: f32 = 25.6;

/// The box (inches, width and height) the prompt at [`EMPTY_FRAME_PROMPT_POINTS`] fills: the
/// prompt is scaled with its frame, as if it were a 4:3 picture fitted inside it, keeping its
/// shape. The crafty template's 1038.4-pixel (5.192-inch) square frames give it full size; in the
/// running original (T27) a 727-pixel square frame draws it at 0.70, a 519-pixel one at 0.50, a
/// frame 1038 wide and 519 tall at 0.665 and one 519 wide and 1038 tall at 0.50. Bigger frames
/// scale it up the same way (T30): a 1500-pixel square frame draws it at 1.446, one 1400 wide and
/// 900 tall at 1.151. A turned frame scales it by its own sides, not by the box around it.
pub const EMPTY_FRAME_PROMPT_BOX: (f64, f64) = (5.192, 5.192 * 0.75);

/// The distance between the prompt's two baselines, a multiple of its size: 67 page pixels in the
/// running original, which is 0.942 of the 71.1 page pixels of 25.6 pt at 200 per inch: less than
/// the font's own line height.
pub const EMPTY_FRAME_PROMPT_LINE_SPACING: f32 = 0.942;

/// How far below the frame's centre the point midway between the prompt's two baselines sits, a
/// multiple of its size, less [`EMPTY_FRAME_PROMPT_DROP_LESS`]: in the running original at full
/// size the first baseline is 16 page pixels above the centre and the second 51 below (17.5 below
/// in all; T27 found F24's reading 27 pixels too high). Measured in six frames (T27, T30), the
/// midpoint sits 7.5 page pixels below at 0.50 of full size, 11 at 0.665, 11.5 at 0.70, 21.5 at
/// 1.151 and 27 at 1.446: a straight line of 0.29 of the prompt's size less 2.8 page pixels fits
/// all six within 0.6 pixels (T27's plain 0.24 of the size is out by 2.3 at 1.446, and the best
/// plain multiple, 0.252, by up to 1.5).
pub const EMPTY_FRAME_PROMPT_DROP: f64 = 0.29;

/// What the prompt's drop below its frame's centre comes short of
/// [`EMPTY_FRAME_PROMPT_DROP`], in inches whatever the prompt's scale: 2.8 page pixels at 200 per
/// inch, measured at 100% zoom (whether it is a fixed distance on the screen instead was not
/// tried).
pub const EMPTY_FRAME_PROMPT_DROP_LESS: f64 = 0.014;
/// How much an empty frame `w` by `h` inches scales its prompt: the largest that fits
/// [`EMPTY_FRAME_PROMPT_BOX`] inside it, keeping its shape.
pub fn empty_frame_prompt_scale(w: f64, h: f64) -> f64 {
    let (bw, bh) = EMPTY_FRAME_PROMPT_BOX;
    (w.abs() / bw).min(h.abs() / bh)
}

/// Draw an empty photo frame's prompt, centred on the frame's centre (`centre`, in inches on the
/// page), scaled by `scale` ([`empty_frame_prompt_scale`]) and turned with the frame
/// (`turn_degrees`, clockwise on the page, about its centre).
pub(super) fn draw_prompt(
    s: &mut Scene,
    centre: (f64, f64),
    scale: f64,
    turn_degrees: f64,
    pixels_per_inch: f64,
    tl: &mut TextLayouts,
) {
    let l = tl.layout(
        EMPTY_FRAME_PROMPT,
        EMPTY_FRAME_PROMPT_FONT,
        EMPTY_FRAME_PROMPT_POINTS,
        false,
        Some(EMPTY_FRAME_PROMPT_LINE_SPACING),
        None,
        Alignment::Center,
    );
    // Placed by its baselines: their midpoint a little below the frame's centre.
    let baselines: Vec<f64> = l.lines().map(|line| f64::from(line.metrics().baseline)).collect();
    let middle = match (baselines.first(), baselines.last()) {
        (Some(a), Some(b)) => (a + b) / 2.0,
        _ => 0.0,
    };
    let drop = EMPTY_FRAME_PROMPT_DROP * f64::from(EMPTY_FRAME_PROMPT_POINTS);
    let lw = f64::from(l.width());
    let t = Affine::scale(pixels_per_inch)
        * Affine::translate(centre)
        * Affine::rotate(turn_degrees.to_radians())
        * Affine::translate((0.0, -EMPTY_FRAME_PROMPT_DROP_LESS))
        * Affine::scale(scale / POINTS_PER_INCH)
        * Affine::translate((-lw / 2.0, -middle + drop));
    let [r, g, b, a] = EMPTY_FRAME_PROMPT_COLOUR;
    draw_layout(s, t, &l, Color::from_rgba8(r, g, b, a));
}
