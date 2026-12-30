//! The editor's geometry: turned frames, hit tests and what resizing and turning do to a
//! placement. Plain functions on [`Placement`], with no window or GPU, so they are tested alone.

use egui::{Pos2, Rect, Vec2, vec2};

use super::scroll::BAR;
use crate::model::{ItemKind, Placement, Size, TextKind};

/// The least stage left free on each side of the page, in screen points, as in the original.
pub const STAGE_MARGIN: f32 = 6.0;

/// Where the page stands on the stage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StageLayout {
    /// The part of the window the page is seen through, scroll bars left out.
    pub view: Rect,
    /// The page's top-left corner on the screen.
    pub origin: Pos2,
    /// How far right and down the page is scrolled, in screen points; less than nothing towards an
    /// object left of or above it.
    pub scroll: Vec2,
    /// The least it can be scrolled.
    pub least: Vec2,
    /// How far it can be scrolled from there.
    pub reach: Vec2,
    /// Whether there is a horizontal and a vertical scroll bar.
    pub bars: [bool; 2],
}

/// Put a page of this size (screen points) on the part of the window `room`: in the middle where
/// it fits, else scrolled this far, as far as it goes, with a scroll bar that takes room itself.
pub fn lay_out_stage(room: Rect, page: Vec2, scroll: Vec2) -> StageLayout {
    lay_out_with_objects(room, page, Rect::NOTHING, |_| scroll)
}

/// [`lay_out_stage`] for a page with its objects in this box (screen points from the page's
/// corner), which can be scrolled to where it is out of view. The page stands where it would
/// without them. `scroll` is told where the page's corner stands in the view when nothing is
/// scrolled.
pub(super) fn lay_out_with_objects(
    room: Rect,
    page: Vec2,
    objects: Rect,
    scroll: impl FnOnce(Vec2) -> Vec2,
) -> StageLayout {
    let whole = page + Vec2::splat(2.0 * STAGE_MARGIN);
    // A hair too big is no reason to scroll: Fit All comes out so by rounding.
    let over = |whole: f32, room: f32| whole > room + 0.5;
    let mut across = over(whole.x, room.width());
    let mut down = over(whole.y, room.height() - if across { BAR } else { 0.0 });
    across = across || (down && over(whole.x, room.width() - BAR));
    let view = |across: bool, down: bool| {
        let bars = vec2(if down { BAR } else { 0.0 }, if across { BAR } else { 0.0 });
        (room.size() - bars).max(Vec2::ZERO)
    };
    let before = ((view(across, down) - page) / 2.0).max(Vec2::splat(STAGE_MARGIN));
    // All there is to see, from the view's corner while nothing is scrolled.
    let all = Rect::from_min_size(Pos2::ZERO, page).union(objects);
    let all = all.expand(STAGE_MARGIN).translate(before);
    let out = |from: f32, to: f32, shown: f32| from < -0.5 || over(to, shown);
    // The bar of one direction can hide what the other then has to scroll to.
    for _ in 0..2 {
        let shown = view(across, down);
        across = across || out(all.left(), all.right(), shown.x);
        down = down || out(all.top(), all.bottom(), shown.y);
    }
    let shown = view(across, down);
    let least = all.min.to_vec2().min(Vec2::ZERO);
    let most = (all.max.to_vec2() - shown).max(Vec2::ZERO);
    let scroll = scroll(before).clamp(least, most);
    StageLayout {
        view: Rect::from_min_size(room.min, shown),
        origin: room.min + before - scroll,
        scroll,
        least,
        reach: most - least,
        bars: [across, down],
    }
}

/// The screen points per inch at which a page of this size (inches) just fits a room of this size.
pub fn fit_scale(room: Vec2, page: Vec2) -> f32 {
    let free = room - Vec2::splat(2.0 * STAGE_MARGIN);
    (free.x / page.x).min(free.y / page.y).max(0.01)
}

/// The upright box round a placement's turned frame, in inches: its top-left and bottom-right.
pub fn bounds(p: &Placement) -> [(f64, f64); 2] {
    let c = corners(p);
    let ends = |v: [f64; 4]| {
        (v.into_iter().fold(f64::MAX, f64::min), v.into_iter().fold(f64::MIN, f64::max))
    };
    let (left, right) = ends(c.map(|c| c.0));
    let (top, bottom) = ends(c.map(|c| c.1));
    [(left, top), (right, bottom)]
}

/// The four corners of a placement, in inches, turned clockwise about its centre.
pub fn corners(p: &Placement) -> [(f64, f64); 4] {
    p.corners()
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

/// How far a page point is from a placement's turned frame, in inches: 0 inside it.
pub fn distance(p: &Placement, point: (f64, f64)) -> f64 {
    let (w, h) = (p.size.width, p.size.height);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let (dx, dy) = (point.0 - p.x - w / 2.0, point.1 - p.y - h / 2.0);
    // The point turned back by the rotation, into the item's own frame.
    let (lx, ly) = (dx * cos + dy * sin, -dx * sin + dy * cos);
    (lx.abs() - w / 2.0).max(0.0).hypot((ly.abs() - h / 2.0).max(0.0))
}

/// Whether the upright rectangle between two page points (inches) touches a placement's turned
/// frame.
pub fn touches(p: &Placement, from: (f64, f64), to: (f64, f64)) -> bool {
    let frame = corners(p);
    let rect = [from, (to.0, from.1), to, (from.0, to.1)];
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    // Two such shapes are apart only when they are apart along a side of one of them.
    [(1.0, 0.0), (0.0, 1.0), (cos, sin), (-sin, cos)].into_iter().all(|(ax, ay)| {
        let reach = |points: [(f64, f64); 4]| {
            let along = points.map(|(x, y)| x * ax + y * ay);
            (along.into_iter().fold(f64::MAX, f64::min), along.into_iter().fold(f64::MIN, f64::max))
        };
        let (a, b) = (reach(frame), reach(rect));
        a.0 <= b.1 && b.0 <= a.1
    })
}

/// Radius of a drawn resize handle (a white circle), in screen points. The original's handles
/// are circles about 9 pixels across (`research/ui-inventory.md`, "Selection handles").
pub const HANDLE_RADIUS: f32 = 4.5;

/// How far from a corner handle's centre the pointer still grabs it, in screen points. A side's
/// middle handle has no reach of its own: it grabs like the rest of its side ([`EDGE_REACH`]).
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
    pub(super) fn signs(self) -> (f64, f64) {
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
/// handle's outer half, upright or turned); else a side within [`EDGE_REACH`] of the outline, its
/// middle handle included, else [`Handle::Rotate`] just outside a corner, beyond both of its sides
/// and within [`ROTATE_REACH`] of it.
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

/// Whether an item resizes only while Shift is held: ribbon text and bendable captions, whose
/// handles are for bending them, as in the original.
pub fn resizes_with_shift_only(kind: &ItemKind) -> bool {
    matches!(kind, ItemKind::Text(text) if text.kind == TextKind::Ribbon || text.bendable)
}

/// Whether a resize by this handle keeps the item's aspect: corner handles keep it for pictures
/// and papers, side handles do not; captions and journal text keep it on neither. Shift flips the
/// rule. What resizes only with Shift always keeps it, also once Shift is let go. All as in the
/// original (`research/snapping.md`, "Resize rules").
pub fn keeps_aspect(kind: &ItemKind, handle: Handle, shift: bool) -> bool {
    if resizes_with_shift_only(kind) {
        return true;
    }
    let by_default = matches!(handle, Handle::Corner(_)) && !matches!(kind, ItemKind::Text(_));
    by_default != shift
}

/// Whether a resize that started with Shift held goes on as if it still were once Shift is let
/// go: a caption's does, and journal text's and a picture's do not, as in the original
/// (`research/snapping.md`, "Same drags on Windows").
pub(super) fn keeps_shift(kind: &ItemKind) -> bool {
    matches!(kind, ItemKind::Text(text) if text.kind == TextKind::Caption)
}

/// Whether a resize goes on from the shape the item has when Shift is let go, not from its shape at
/// the start: a picture's, a paper's and journal text's do (`research/snapping.md`, "openscrap", says
/// which of these were measured in the original).
pub(super) fn shape_when_shift_let_go(kind: &ItemKind) -> bool {
    !matches!(kind, ItemKind::Text(text) if text.kind != TextKind::Journal)
}

/// The placement after dragging `handle` of an item placed at `start` to the page point `to`
/// (inches). The opposite corner or side stays where it was; the turn is kept. A side that keeps
/// the aspect grows the other way from the item's top or left side, as in the original.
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
        // Ribbon text bent flat has almost no height: a side that thin tells nothing of the scale.
        let grown = |now: f64, was: f64| if was < MIN_SIDE { 0.0 } else { now / was };
        let scale = match (sx == 0.0, sy == 0.0) {
            (true, _) if h < MIN_SIDE => 1.0,
            (_, true) if w < MIN_SIDE => 1.0,
            (true, _) => nh / h,
            (_, true) => nw / w,
            _ => grown(nw, w).max(grown(nh, h)),
        };
        // The smallest scale that leaves both sides at least MIN_SIDE, so the shape is kept.
        let least = |side: f64| if side < MIN_SIDE { 0.0 } else { MIN_SIDE / side };
        let scale = scale.max(least(w)).max(least(h));
        nw = w * scale;
        nh = h * scale;
    }
    // The new centre in the item's frame: the fixed point plus half the new size towards the
    // handle, and for a side handle the top or left side plus half the new size.
    let ncx = if sx == 0.0 { (nw - w) / 2.0 } else { ax + sx * nw / 2.0 };
    let ncy = if sy == 0.0 { (nh - h) / 2.0 } else { ay + sy * nh / 2.0 };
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

/// Where items placed at `starts` go when `handle` of the box `frame` round them is dragged to the
/// page point `to` (inches). They all grow or shrink by one scale and keep their turn. The box's
/// opposite corner stays where it was; for a side, the box's top or left end of the opposite one.
pub fn resized_together(
    frame: &Placement,
    starts: &[Placement],
    handle: Handle,
    to: (f64, f64),
) -> Vec<Placement> {
    let wanted = resized(frame, handle, to, true).size.width / frame.size.width;
    // No item gets smaller than one resized alone can.
    let least = starts.iter().map(|p| MIN_SIDE / p.size.width.min(p.size.height));
    let scale = wanted.max(least.fold(0.0, f64::max).min(1.0));
    let (sx, sy) = handle.signs();
    let fixed_x = if sx < 0.0 { frame.x + frame.size.width } else { frame.x };
    let fixed_y = if sy < 0.0 { frame.y + frame.size.height } else { frame.y };
    let place = |p: &Placement| Placement {
        x: fixed_x + (p.x - fixed_x) * scale,
        y: fixed_y + (p.y - fixed_y) * scale,
        size: Size::new(p.size.width * scale, p.size.height * scale),
        rotation: p.rotation,
    };
    starts.iter().map(place).collect()
}

/// Where items placed at `starts` go when they are turned as one about the centre of `frame`,
/// grabbed at the page point `from` and dragged to `to` (inches).
pub fn turned_together(
    frame: &Placement,
    starts: &[Placement],
    from: (f64, f64),
    to: (f64, f64),
) -> Vec<Placement> {
    let degrees = rotated(frame, from, to).rotation - frame.rotation;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (cx, cy) = (frame.x + frame.size.width / 2.0, frame.y + frame.size.height / 2.0);
    let place = |p: &Placement| {
        let (w, h) = (p.size.width, p.size.height);
        let (dx, dy) = (p.x + w / 2.0 - cx, p.y + h / 2.0 - cy);
        let (x, y) = (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
        Placement::new(x - w / 2.0, y - h / 2.0, w, h).rotated(p.rotation + degrees)
    };
    starts.iter().map(place).collect()
}

#[cfg(test)]
mod tests {
    use egui::pos2;

    use super::*;

    #[test]
    fn only_objects_out_of_view_make_a_scroll_bar_and_the_page_stays_in_its_place() {
        let room = Rect::from_min_size(pos2(10.0, 20.0), vec2(300.0, 200.0));
        let lay = |from: (f32, f32), to: (f32, f32), scroll: f32| {
            let objects = Rect::from_min_max(from.into(), to.into());
            lay_out_with_objects(room, vec2(100.0, 50.0), objects, |_| vec2(scroll, 0.0))
        };
        let alone = lay_out_stage(room, vec2(100.0, 50.0), Vec2::ZERO);
        assert_eq!(lay((-60.0, -40.0), (150.0, 90.0), 0.0), alone);
        let left = lay((-160.0, 0.0), (-120.0, 20.0), 0.0);
        assert_eq!((left.bars, left.origin), ([true, false], alone.origin));
        // As far as it goes, the object's edge is in view; the other way there is nothing.
        let left = lay((-160.0, 0.0), (-120.0, 20.0), -1e6);
        assert_eq!(left.origin.x - 160.0, room.left() + STAGE_MARGIN);
        assert_eq!(lay((-160.0, 0.0), (-120.0, 20.0), 1e6).origin, alone.origin);
        // Below the page, its bar takes room from the view's width only.
        let below = lay((0.0, 100.0), (20.0, 300.0), 0.0);
        assert_eq!((below.bars, below.origin), ([false, true], alone.origin));
    }
}
