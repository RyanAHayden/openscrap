//! Snapping: what is moved stops with its edges and its middle on those of the other objects and
//! of the page when they come close, and a guide line shows each line it stopped on. So does the
//! edge or corner dragged in a resize. The rules are in `research/snapping.md`, "Snapping to
//! objects and middles" and "Snapping while resizing".

use std::sync::Arc;

use egui::{Modifiers, Painter, Stroke, pos2};

use super::geometry::MIN_SIDE;
use super::{Editor, Gesture, Handle, colour};
use crate::model::{ItemId, Placement};

/// How close a line of what is moved or resized must come to another to snap to it, in screen
/// points: the same at every zoom.
pub const SNAP_REACH: f32 = 8.0;

/// The colour of the guide lines, RGBA: far from every outline's, and seen on light and dark.
pub const SNAP_GUIDE: [u8; 4] = [236, 0, 140, 255];

/// Lines this close (inches) are the same line: far less than a pixel, more than rounding.
const SAME_LINE: f64 = 1e-6;

/// How far to move so that one of `own` lines is on one of `lines`: the nearest two, and only when
/// they are less than `reach` apart. `None` when none are.
pub fn snap_offset(own: [f64; 3], lines: impl IntoIterator<Item = f64>, reach: f64) -> Option<f64> {
    let gaps = lines.into_iter().flat_map(|line| own.map(|own| line - own));
    gaps.filter(|gap| gap.abs() < reach).min_by(|a, b| a.abs().total_cmp(&b.abs()))
}

/// A guide line: it shows a line that what is moved or resized has snapped to, between these page
/// points (inches). It goes along both that and what it snapped to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapGuide {
    pub from: (f64, f64),
    pub to: (f64, f64),
}

/// A line to snap to: where it is in one direction, and from where to where it goes in the other.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Target {
    at: f64,
    from: f64,
    to: f64,
}

/// The lines to snap to: across the page, then down it. The page's come first.
type Targets = (Vec<Target>, Vec<Target>);

/// The lines of these boxes.
fn targets(boxes: &[[(f64, f64); 2]]) -> Targets {
    let (mut across, mut down) = (Vec::new(), Vec::new());
    for [a, b] in boxes {
        across.extend(lines(a.0, b.0).map(|at| Target { at, from: a.1, to: b.1 }));
        down.extend(lines(a.1, b.1).map(|at| Target { at, from: a.0, to: b.0 }));
    }
    (across, down)
}

/// The start, middle and end of a box in one direction.
fn lines(from: f64, to: f64) -> [f64; 3] {
    [from, (from + to) / 2.0, to]
}

/// The snapping of a move in progress. Each pair is the direction across the page, then down it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Snapping {
    /// The upright box round what is moved, where the pointer alone would have it (inches).
    free: [(f64, f64); 2],
    /// How far from there it is snapped; `None` when it is not.
    by: (Option<f64>, Option<f64>),
    /// The lines to snap to: nothing but what is moved changes during the move.
    targets: Arc<Targets>,
}

impl Snapping {
    /// The snapping of a move of what is in the box `free`, to the lines of these boxes.
    fn new(free: [(f64, f64); 2], boxes: &[[(f64, f64); 2]]) -> Snapping {
        Snapping { free, by: (None, None), targets: Arc::new(targets(boxes)) }
    }

    /// The step (inches) to move by when the pointer moved by `step`. `reach` says how close snaps
    /// across and down the page: `None` leaves that way as it is.
    pub(super) fn step(
        &mut self,
        step: (f64, f64),
        reach: (Option<f64>, Option<f64>),
    ) -> (f64, f64) {
        for corner in &mut self.free {
            *corner = (corner.0 + step.0, corner.1 + step.1);
        }
        let [from, to] = self.free;
        let was = self.by;
        let at = |target: &Target| target.at;
        if let Some(reach) = reach.0 {
            self.by.0 = snap_offset(lines(from.0, to.0), self.targets.0.iter().map(at), reach);
        }
        if let Some(reach) = reach.1 {
            self.by.1 = snap_offset(lines(from.1, to.1), self.targets.1.iter().map(at), reach);
        }
        let change = |now: Option<f64>, was: Option<f64>| now.unwrap_or(0.0) - was.unwrap_or(0.0);
        (step.0 + change(self.by.0, was.0), step.1 + change(self.by.1, was.1))
    }

    /// The guide lines of where it is now: one for each line that a line of what is moved is on, in
    /// the directions it is snapped in.
    fn guides(&self) -> Vec<SnapGuide> {
        let (x, y) = (self.by.0.unwrap_or(0.0), self.by.1.unwrap_or(0.0));
        let [from, to] = self.free.map(|corner| (corner.0 + x, corner.1 + y));
        let mut guides = Vec::new();
        if self.by.0.is_some() {
            let met = met(lines(from.0, to.0), (from.1, to.1), &self.targets.0);
            guides.extend(met.map(|t| SnapGuide { from: (t.at, t.from), to: (t.at, t.to) }));
        }
        if self.by.1.is_some() {
            let met = met(lines(from.1, to.1), (from.0, to.0), &self.targets.1);
            guides.extend(met.map(|t| SnapGuide { from: (t.from, t.at), to: (t.to, t.at) }));
        }
        guides
    }
}

/// The snapping of a resize in progress.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ResizeSnapping {
    /// The lines to snap to: nothing but what is resized changes during the resize.
    targets: Arc<Targets>,
    /// The guide lines of where the dragged edge or corner is now.
    guides: Vec<SnapGuide>,
}

impl ResizeSnapping {
    /// The page point to drag `handle` of `frame` to, for the pointer's `to`: the one that puts
    /// the dragged edge or corner on the lines less than `reach` (inches) from where `to` alone
    /// has it. What keeps its shape (`keep`) goes to the nearest one line. `shape` tells the frame
    /// that a drag to a point gives. A turned frame does not snap.
    fn drag(
        &mut self,
        (frame, handle): (&Placement, Handle),
        to: (f64, f64),
        keep: bool,
        reach: f64,
        shape: impl Fn((f64, f64)) -> Placement,
    ) -> (f64, f64) {
        self.guides.clear();
        if reach <= 0.0 || frame.rotation != 0.0 || handle == Handle::Rotate {
            return to;
        }
        let far = |p: &Placement| (p.x + p.size.width, p.y + p.size.height);
        let sign = handle.signs();
        // The edges that a drag of the handle moves, and those across from them, which stay.
        let dragged = |p: &Placement| {
            let end = far(p);
            (if sign.0 < 0.0 { p.x } else { end.0 }, if sign.1 < 0.0 { p.y } else { end.1 })
        };
        let start = dragged(frame);
        let end = far(frame);
        let stays = (
            if sign.0 < 0.0 { end.0 } else { frame.x },
            if sign.1 < 0.0 { end.1 } else { frame.y },
        );
        let free = dragged(&shape(to));
        // No line may make it smaller than a resize can.
        let least = shape(stays).size;
        let snap = |sign: f64, at: f64, stays: f64, least: f64, targets: &[Target]| {
            let fits = |line: &f64| (line - stays) * sign > least - SAME_LINE;
            let lines = targets.iter().map(|target| target.at).filter(fits);
            (sign != 0.0).then(|| snap_offset([at; 3], lines, reach)).flatten()
        };
        let across = snap(sign.0, free.0, stays.0, least.width, &self.targets.0);
        let down = snap(sign.1, free.1, stays.1, least.height, &self.targets.1);
        let to = if keep {
            // A side almost without length tells nothing of the scale.
            let across = across.filter(|_| frame.size.width >= MIN_SIDE);
            let down = down.filter(|_| frame.size.height >= MIN_SIDE);
            let by_width = |by: f64| (free.0 + by - stays.0) / (start.0 - stays.0);
            let by_height = |by: f64| (free.1 + by - stays.1) / (start.1 - stays.1);
            let scale = match (across, down) {
                (Some(x), Some(y)) if y.abs() < x.abs() => by_height(y),
                (Some(x), _) => by_width(x),
                (None, Some(y)) => by_height(y),
                (None, None) => return to,
            };
            (stays.0 + (start.0 - stays.0) * scale, stays.1 + (start.1 - stays.1) * scale)
        } else {
            (across.map_or(to.0, |by| free.0 + by), down.map_or(to.1, |by| free.1 + by))
        };
        let now = shape(to);
        let (edge, end) = (dragged(&now), far(&now));
        if sign.0 != 0.0 {
            let met = met([edge.0], (now.y, end.1), &self.targets.0);
            self.guides.extend(met.map(|t| SnapGuide { from: (t.at, t.from), to: (t.at, t.to) }));
        }
        if sign.1 != 0.0 {
            let met = met([edge.1], (now.x, end.0), &self.targets.1);
            self.guides.extend(met.map(|t| SnapGuide { from: (t.from, t.at), to: (t.to, t.at) }));
        }
        to
    }
}

/// Those of a box's `own` lines that are on a target. Each goes along the box, which is this `long`
/// in the other direction, and all the targets there.
fn met<const N: usize>(
    own: [f64; N],
    long: (f64, f64),
    targets: &[Target],
) -> impl Iterator<Item = Target> {
    own.into_iter().filter_map(move |at| {
        let here = targets.iter().filter(|target| (target.at - at).abs() < SAME_LINE);
        here.copied()
            .reduce(|a, b| Target { from: a.from.min(b.from), to: a.to.max(b.to), ..a })
            .map(|all| Target { from: all.from.min(long.0), to: all.to.max(long.1), ..all })
    })
}

impl Editor {
    /// The snapping of a move of these objects: one box round them all, a turned picture by its
    /// corners and a text by its letters, not its frame. They snap to the page and to every other
    /// object, each measured the same way.
    pub(super) fn snapping(&self, items: &[ItemId]) -> Snapping {
        let moved = items.iter().filter_map(|id| self.extent(*id));
        let all = moved
            .reduce(|[a, b], [c, d]| [(a.0.min(c.0), a.1.min(c.1)), (b.0.max(d.0), b.1.max(d.1))]);
        // With nothing to move there is nothing to snap.
        let Some(all) = all else { return Snapping::new([(0.0, 0.0); 2], &[]) };
        Snapping::new(all, &self.boxes_to_snap_to(items))
    }

    /// The snapping of a resize of these objects, to the lines a move of them snaps to.
    pub(super) fn resize_snapping(&self, items: &[ItemId]) -> ResizeSnapping {
        let targets = Arc::new(targets(&self.boxes_to_snap_to(items)));
        ResizeSnapping { targets, guides: Vec::new() }
    }

    /// The page's box and that of every object but these.
    fn boxes_to_snap_to(&self, items: &[ItemId]) -> Vec<[(f64, f64); 2]> {
        let mut boxes = vec![[(0.0, 0.0), (self.page.size.width, self.page.size.height)]];
        let others = self.page.objects().into_iter().filter(|id| !items.contains(id));
        boxes.extend(others.filter_map(|id| self.extent(id)));
        boxes
    }

    /// How close snaps now, in inches: nothing does with Ctrl held or the switch off.
    pub(super) fn snap_reach(&self, held: Modifiers) -> f64 {
        let free = held.command || !self.snap;
        f64::from(if free { 0.0 } else { SNAP_REACH / self.points_per_inch })
    }

    /// The snapping of the resize in progress.
    fn resize_in_progress(&mut self) -> Option<&mut ResizeSnapping> {
        match &mut self.gesture {
            Some(Gesture::Handle { snapping, .. } | Gesture::Together { snapping, .. }) => {
                Some(snapping)
            }
            _ => None,
        }
    }

    /// Where the resize in progress drags its handle for the pointer's `to`, snapped
    /// ([`ResizeSnapping::drag`]).
    pub(super) fn snap_resize(
        &mut self,
        dragged: (&Placement, Handle),
        to: (f64, f64),
        keep: bool,
        held: Modifiers,
        shape: impl Fn((f64, f64)) -> Placement,
    ) -> (f64, f64) {
        let reach = self.snap_reach(held);
        match self.resize_in_progress() {
            Some(snapping) => snapping.drag(dragged, to, keep, reach, shape),
            None => to,
        }
    }

    /// Show no guide lines for the resize in progress: it is back where it started.
    pub(super) fn clear_resize_guides(&mut self) {
        if let Some(snapping) = self.resize_in_progress() {
            snapping.guides.clear();
        }
    }

    /// The guide lines to show now: one for each line that what is being moved or resized has
    /// snapped to.
    pub fn snap_guides(&self) -> Vec<SnapGuide> {
        match &self.gesture {
            Some(Gesture::Move { snapping, .. }) => snapping.guides(),
            Some(Gesture::Handle { snapping, .. } | Gesture::Together { snapping, .. }) => {
                snapping.guides.clone()
            }
            _ => Vec::new(),
        }
    }

    /// Draw the guide lines in the window, on pixel centres so that they are thin and crisp.
    pub(super) fn draw_snap_guides(&self, painter: &Painter) {
        let ends = |at| {
            let at = self.to_screen(at);
            pos2(painter.round_to_pixel_center(at.x), painter.round_to_pixel_center(at.y))
        };
        for guide in self.snap_guides() {
            let stroke = Stroke::new(1.0, colour(SNAP_GUIDE));
            painter.line_segment([ends(guide.from), ends(guide.to)], stroke);
        }
    }
}
