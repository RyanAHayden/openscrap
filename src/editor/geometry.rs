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

/// Distance of the rotate handle out from the selected item's top-right corner, along its
/// diagonal, in screen points.
pub const ROTATE_OFFSET: f32 = 18.0;

/// Radius of the rotate handle's circle, in screen points.
pub const ROTATE_RADIUS: f32 = 5.0;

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
    /// The rotate handle: turns the item about its centre.
    Rotate,
}

impl Handle {
    /// The eight resize handles and the rotate handle.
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
