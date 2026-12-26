//! The editor's geometry: turned frames, hit tests and what resizing and turning do to a
//! placement. Plain functions on [`Placement`], with no window or GPU, so they are tested alone.

use crate::model::{ItemKind, Placement};

/// The four corners of a placement, in inches, turned clockwise about its centre.
pub fn corners(p: &Placement) -> [(f64, f64); 4] {
    let (w, h) = (p.size.width, p.size.height);
    let (cx, cy) = (p.x + w / 2.0, p.y + h / 2.0);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let turn = |dx: f64, dy: f64| (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
    [
        turn(-w / 2.0, -h / 2.0),
        turn(w / 2.0, -h / 2.0),
        turn(w / 2.0, h / 2.0),
        turn(-w / 2.0, h / 2.0),
    ]
}

/// Whether a page point (inches) is inside a placement's turned frame.
pub fn contains(p: &Placement, point: (f64, f64)) -> bool {
    let (w, h) = (p.size.width, p.size.height);
    let (cx, cy) = (p.x + w / 2.0, p.y + h / 2.0);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let (dx, dy) = (point.0 - cx, point.1 - cy);
    // Turn the point back by the rotation, into the item's own frame.
    let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
    lx.abs() <= w / 2.0 && ly.abs() <= h / 2.0
}

/// Radius of a drawn resize handle (a white circle), in screen points. The original's handles
/// are circles about 9 pixels across (`research/ui-inventory.md`, "Selection handles").
pub const HANDLE_RADIUS: f32 = 4.5;

/// How far from a resize handle's centre the pointer still grabs it, in screen points.
pub const HANDLE_REACH: f32 = 6.0;

/// How far either side of the selected item's outline the pointer grabs that side, in screen
/// points: in the original the whole side resizes, not only its middle handle.
pub const EDGE_REACH: f32 = 4.0;

/// How far out from a corner or a side's middle handle the pointer turns the item, in screen
/// points. The original has no rotate knob: just outside each corner, beyond both sides, and in a
/// half disc outside each middle handle, the pointer turns the item.
pub const ROTATE_REACH: f32 = 16.0;

/// How many moves, resizes and rotations Undo can take back: the original's default undo levels
/// (Preferences, 10). See `research/ui-inventory.md`.
pub const UNDO_LEVELS: usize = 10;

/// The smallest width or height a resize leaves an item, in inches.
pub const MIN_SIDE: f64 = 0.05;

/// A handle on the selected item's outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    /// A corner: 0 top-left, 1 top-right, 2 bottom-right, 3 bottom-left (of the unturned frame).
    /// Resizes from the opposite corner.
    Corner(usize),
    /// The middle of a side: 0 top, 1 right, 2 bottom, 3 left. Resizes from the opposite side.
    Side(usize),
    /// Just outside a corner, or outside a side's middle handle: turns the item about its
    /// centre. Not drawn.
    Rotate,
}

impl Handle {
    /// The eight resize handles and the rotate zone.
    pub const ALL: [Handle; 9] = [
        Handle::Corner(0),
        Handle::Corner(1),
        Handle::Corner(2),
        Handle::Corner(3),
        Handle::Side(0),
        Handle::Side(1),
        Handle::Side(2),
        Handle::Side(3),
        Handle::Rotate,
    ];

    /// Which way the handle points from the item's centre in its own frame: -1, 0 or 1 on each
    /// axis (x right, y down).
    fn signs(self) -> (f64, f64) {
        match self {
            Handle::Corner(0) => (-1.0, -1.0),
            Handle::Corner(1) => (1.0, -1.0),
            Handle::Corner(2) => (1.0, 1.0),
            Handle::Corner(_) => (-1.0, 1.0),
            Handle::Side(0) => (0.0, -1.0),
            Handle::Side(1) => (1.0, 0.0),
            Handle::Side(2) => (0.0, 1.0),
            Handle::Side(_) => (-1.0, 0.0),
            Handle::Rotate => (1.0, -1.0),
        }
    }
}

/// The handle under the screen point `p` of an item whose turned corners are drawn at `c`
/// (top-left, top-right, bottom-right, bottom-left), as the original's selection answers the
/// pointer: a corner handle within [`HANDLE_REACH`] of its centre; else [`Handle::Rotate`] in the
/// half disc outside each side's middle handle, within [`ROTATE_REACH`] of it (this covers the
/// handle's outer half, upright or turned); else a side handle within [`HANDLE_REACH`], else a
/// side within [`EDGE_REACH`] of the outline, else [`Handle::Rotate`] just outside a corner,
/// beyond both of its sides and within [`ROTATE_REACH`] of it.
pub fn handle_under(c: [egui::Pos2; 4], p: egui::Pos2) -> Option<Handle> {
    let mid = |a: egui::Pos2, b: egui::Pos2| a + (b - a) / 2.0;
    if let Some(i) = c.iter().position(|corner| (p - *corner).length() <= HANDLE_REACH) {
        return Some(Handle::Corner(i));
    }
    // The point in the item's own frame, from its top-left corner, in screen points.
    let (across, down) = (c[1] - c[0], c[3] - c[0]);
    let (w, h) = (across.length(), down.length());
    let local = (w > 0.0 && h > 0.0).then(|| {
        let d = p - c[0];
        (d.dot(across / w), d.dot(down / h))
    });
    if let Some((a, b)) = local {
        // On or beyond each side's outline (top, right, bottom, left), with a little slack so
        // the middle handle's centre counts as on the outline.
        const ON: f32 = 1e-3;
        let beyond = [b <= ON, a >= w - ON, b >= h - ON, a <= ON];
        for i in 0..4 {
            if beyond[i] && (p - mid(c[i], c[(i + 1) % 4])).length() <= ROTATE_REACH {
                return Some(Handle::Rotate);
            }
        }
    }
    for i in 0..4 {
        if (p - mid(c[i], c[(i + 1) % 4])).length() <= HANDLE_REACH {
            return Some(Handle::Side(i));
        }
    }
    let (a, b) = local?;
    let along_w = (0.0..=w).contains(&a);
    let along_h = (0.0..=h).contains(&b);
    if along_w && b.abs() <= EDGE_REACH {
        return Some(Handle::Side(0));
    }
    if along_h && (a - w).abs() <= EDGE_REACH {
        return Some(Handle::Side(1));
    }
    if along_w && (b - h).abs() <= EDGE_REACH {
        return Some(Handle::Side(2));
    }
    if along_h && a.abs() <= EDGE_REACH {
        return Some(Handle::Side(3));
    }
    let outside = !(0.0..=w).contains(&a) && !(0.0..=h).contains(&b);
    if outside && c.iter().any(|corner| (p - *corner).length() <= ROTATE_REACH) {
        return Some(Handle::Rotate);
    }
    None
}

/// The pointer the original shows over a resize handle of an item turned by `rotation` degrees:
/// a two-way arrow along the way the handle pulls (up-down, left-right or a diagonal), turned
/// with the item to the nearest of the four. [`Handle::Rotate`] has no system pointer (the editor
/// draws its curved arrow) and gets `None`.
pub fn resize_cursor(handle: Handle, rotation: f64) -> Option<egui::CursorIcon> {
    let (sx, sy) = match handle {
        Handle::Rotate => return None,
        h => h.signs(),
    };
    // The handle's direction on the screen (y down), in degrees, folded to 0..180.
    let angle = sy.atan2(sx).to_degrees() + rotation;
    let step = ((angle.rem_euclid(180.0) / 45.0).round() as i64) % 4;
    Some(match step {
        0 => egui::CursorIcon::ResizeHorizontal,
        1 => egui::CursorIcon::ResizeNwSe,
        2 => egui::CursorIcon::ResizeVertical,
        _ => egui::CursorIcon::ResizeNeSw,
    })
}

/// Whether a resize by this handle keeps the item's aspect: corner handles keep it for pictures
/// and papers, side handles do not; text keeps it on neither. Shift flips the rule, as in the
/// original (`research/ui-inventory.md`, section 6).
pub fn keeps_aspect(kind: &ItemKind, handle: Handle, shift: bool) -> bool {
    let by_default = matches!(handle, Handle::Corner(_)) && !matches!(kind, ItemKind::Text(_));
    by_default != shift
}

/// The placement after dragging `handle` of an item placed at `start` to the page point `to`
/// (inches). The opposite corner or side stays where it was; the turn is kept.
pub fn resized(start: &Placement, handle: Handle, to: (f64, f64), keep_aspect: bool) -> Placement {
    let (w, h) = (start.size.width, start.size.height);
    let (cx, cy) = (start.x + w / 2.0, start.y + h / 2.0);
    let (sin, cos) = start.rotation.to_radians().sin_cos();
    // The pointer in the item's own frame, from its centre.
    let (dx, dy) = (to.0 - cx, to.1 - cy);
    let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
    let (sx, sy) = handle.signs();
    // The fixed point: the opposite corner, or the middle of the opposite side.
    let (ax, ay) = (-sx * w / 2.0, -sy * h / 2.0);
    let mut nw = if sx == 0.0 { w } else { (sx * (lx - ax)).max(MIN_SIDE) };
    let mut nh = if sy == 0.0 { h } else { (sy * (ly - ay)).max(MIN_SIDE) };
    if keep_aspect {
        let scale = match (sx == 0.0, sy == 0.0) {
            (true, _) => nh / h,
            (_, true) => nw / w,
            _ => (nw / w).max(nh / h),
        };
        // The smallest scale that leaves both sides at least MIN_SIDE, so the shape is kept.
        let scale = scale.max(MIN_SIDE / w).max(MIN_SIDE / h);
        nw = w * scale;
        nh = h * scale;
    }
    // The new centre in the item's frame: the fixed point plus half the new size towards the
    // handle (a side handle keeps the centre line).
    let (ncx, ncy) = (ax + sx * nw / 2.0, ay + sy * nh / 2.0);
    let (ncx, ncy) = (if sx == 0.0 { 0.0 } else { ncx }, if sy == 0.0 { 0.0 } else { ncy });
    let (gx, gy) = (cx + ncx * cos - ncy * sin, cy + ncx * sin + ncy * cos);
    Placement::new(gx - nw / 2.0, gy - nh / 2.0, nw, nh).rotated(start.rotation)
}

/// Where a resize handle sits on a placement, in inches on the page.
pub(super) fn handle_point(p: &Placement, handle: Handle) -> (f64, f64) {
    let (w, h) = (p.size.width, p.size.height);
    let (cx, cy) = (p.x + w / 2.0, p.y + h / 2.0);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let (sx, sy) = handle.signs();
    let (lx, ly) = (sx * w / 2.0, sy * h / 2.0);
    (cx + lx * cos - ly * sin, cy + lx * sin + ly * cos)
}

/// The placement after turning an item placed at `start` with the rotate handle, grabbed at the
/// page point `from` and dragged to `to` (inches): it turns about its centre by the angle the
/// pointer swept round it.
pub fn rotated(start: &Placement, from: (f64, f64), to: (f64, f64)) -> Placement {
    let (cx, cy) = (start.x + start.size.width / 2.0, start.y + start.size.height / 2.0);
    let a0 = (from.1 - cy).atan2(from.0 - cx);
    let a1 = (to.1 - cy).atan2(to.0 - cx);
    start.rotated(start.rotation + (a1 - a0).to_degrees())
}
