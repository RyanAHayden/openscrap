//! Where a paper scrap's pattern is, in the `Preadjust` matrix of its picture: the picture is
//! mirrored about its own size, then moved, turned and zoomed (`research/picture-properties.md`).

use super::{as_written, write_shown_part};
use crate::model::{Crop, PATTERN_AS_IS};
use crate::project::{Matrix, Transforms};

/// A matrix with less area than this cannot be told from a flat one.
const FLAT: f64 = 1e-9;

/// First `m`, then this place.
fn after([a, b, c, d, e, f]: [f64; 6], m: &Matrix) -> [f64; 6] {
    let turned = |x: f64, y: f64| (a * x + c * y, b * x + d * y);
    let (across, down, at) = (turned(m.sx, m.shy), turned(m.shx, m.sy), turned(m.tx, m.ty));
    [across.0, across.1, down.0, down.1, at.0 + e, at.1 + f]
}

/// The matrix that only mirrors a picture of this size.
fn mirror((flip_x, flip_y): (bool, bool), (w, h): (f64, f64)) -> Matrix {
    let side = |flip: bool, length: f64| if flip { (-1.0, length) } else { (1.0, 0.0) };
    let ((sx, tx), (sy, ty)) = (side(flip_x, w), side(flip_y, h));
    Matrix { sx, sy, tx, ty, ..Matrix::IDENTITY }
}

fn size(t: &Transforms) -> (f64, f64) {
    (t.source_width.unwrap_or(0.0), t.source_height.unwrap_or(0.0))
}

/// Whether a paper scrap's picture is mirrored left to right and top to bottom, and its pattern's
/// place after that.
pub(super) fn read(t: &Transforms) -> ((bool, bool), [f64; 6]) {
    let m = &t.preadjust_matrix;
    let signs = (m.sx < 0.0, m.sy < 0.0);
    let area = m.sx * m.sy - m.shy * m.shx;
    let flat = !area.is_finite() || area.abs() < FLAT || !(m.tx + m.ty).is_finite();
    // The matrix tells a plain mirror, not the flags, as for every picture.
    let straight = (m.shy, m.shx, m.sx.abs(), m.sy.abs()) == (0.0, 0.0, 1.0, 1.0);
    let (w, h) = size(t);
    let still = |flip: bool, by: f64, length: f64| by == 0.0 || (flip && by == length);
    if flat || (straight && still(signs.0, m.tx, w) && still(signs.1, m.ty, h)) {
        return (signs, PATTERN_AS_IS);
    }
    // A turned pattern does not show which way it was mirrored, only whether: the flags tell.
    let mirrored = area < 0.0;
    let flags = (t.flip_x, t.flip_y);
    let flips = if (flags.0 != flags.1) == mirrored { flags } else { (mirrored, false) };
    let place = [m.sx, m.shy, m.shx, m.sy, m.tx, m.ty];
    // Mirroring twice is none.
    (flips, after(place, &mirror(flips, (w, h))))
}

/// Make a paper scrap's transform show this part of its picture, mirrored so and placed so.
pub(super) fn write(t: &mut Transforms, flips: (bool, bool), crop: Crop, place: [f64; 6]) {
    if place == PATTERN_AS_IS && read(t).1 == PATTERN_AS_IS {
        return write_shown_part(t, (flips.0, flips.1, crop));
    }
    t.preadjust_matrix = Matrix::IDENTITY;
    write_shown_part(t, (flips.0, flips.1, crop));
    (t.flip_x, t.flip_y) = flips;
    let [sx, shy, shx, sy, tx, ty] = after(place, &mirror(flips, size(t))).map(as_written);
    t.preadjust_matrix = Matrix { sx, shy, shx, sy, tx, ty };
}
