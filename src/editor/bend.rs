//! Bending text on the page: the control dots of a bendable caption's two lines and of ribbon
//! text's curve, dragging them, adding one, and the Bendable command (`research/bending.md`).

use egui::{Color32, Pos2, Shape, Stroke};
use vello::kurbo::{BezPath, Point, Shape as _};

use super::input::Gesture;
use super::{EDGE_REACH, Editor, Handle, MIN_SIDE, contains, resizes_with_shift_only};
use crate::model::{CaptionLines, Item, ItemId, ItemKind, Placement, Size, TextItem, TextKind};
use crate::page_render::{nearest_on_ribbon, smooth_ribbon_path};
use crate::project_model::{ribbon_box, ribbon_points};

/// Radius of a drawn control dot, in screen points: a little larger than a resize handle's.
pub const DOT_RADIUS: f32 = 5.0;

/// How far from a control dot's centre the pointer still grabs it, in screen points. It leaves a
/// ring of the rotate zone free outside the dots on a text's corners.
pub const DOT_REACH: f32 = 9.0;

/// The white ring round a control dot, so that it shows on any picture.
const DOT_RING: f32 = 1.5;

/// A line that text bends along.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendLine {
    /// Ribbon text's curve.
    Ribbon,
    /// A bendable caption's top line.
    Top,
    /// A bendable caption's bottom line.
    Bottom,
}

/// A control dot: the line it is on, and which of the line's dots it is, from its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlDot {
    pub line: BendLine,
    pub index: usize,
}

/// What a drag that bends text holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Grab {
    Dot(ControlDot),
    /// A caption's whole line.
    Line(BendLine),
}

/// A line of an item, on the page.
#[derive(Debug, Clone)]
struct Bend {
    line: BendLine,
    /// Its control points, in inches.
    points: Vec<(f64, f64)>,
    smoothness: f64,
    closed: bool,
}

impl Bend {
    /// The smooth line through the points, as many short straight pieces.
    fn path(&self) -> Vec<(f64, f64)> {
        smooth_ribbon_path(&self.points, 1.0, 1.0, self.smoothness, self.closed)
    }

    /// The place on the line nearest to this page point: where a new control point there goes
    /// among the others, the place, and how far it is.
    fn nearest(&self, to: (f64, f64)) -> Option<(usize, (f64, f64), f64)> {
        nearest_on_ribbon(&self.points, self.smoothness, self.closed, to)
    }
}

/// The lines an item bends along: ribbon text's curve, or a bendable caption's top and bottom
/// line. None for anything else.
fn bends(item: &Item) -> Vec<Bend> {
    let ItemKind::Text(text) = &item.kind else { return Vec::new() };
    let round = text.style.smoothness;
    let caption = |line, points: &[(f64, f64)], y: f64, smoothness| {
        // A line that was never bent has a dot at each end and one in the middle.
        let edge = [(0.0, y), (0.5, y), (1.0, y)];
        let points = if points.len() >= 2 { points } else { &edge };
        Bend { line, points: ribbon_points(&item.placement, points), smoothness, closed: false }
    };
    match text.kind {
        TextKind::Ribbon => vec![Bend {
            line: BendLine::Ribbon,
            points: ribbon_points(&item.placement, &text.curve),
            smoothness: round,
            closed: text.style.closed,
        }],
        TextKind::Caption if text.bendable => {
            let CaptionLines { top, bottom, bottom_smoothness } = &text.lines;
            vec![
                caption(BendLine::Top, top, 0.0, round),
                caption(BendLine::Bottom, bottom, 1.0, bottom_smoothness.unwrap_or(round)),
            ]
        }
        _ => Vec::new(),
    }
}

/// The frame and the text of an item once it bends along these lines.
fn bent(item: &Item, lines: &[Bend]) -> Option<(Placement, TextItem)> {
    let ItemKind::Text(mut text) = item.kind.clone() else { return None };
    match lines {
        [curve] => {
            let (frame, curve) = ribbon_box(&curve.points);
            text.curve = curve;
            Some((frame, text))
        }
        [top, bottom] => {
            let was = bends(item);
            let ends = |line: &Bend| (line.points.first().copied(), line.points.last().copied());
            let same = was.iter().map(ends).eq(lines.iter().map(ends));
            let frame = if same { item.placement } else { caption_frame(top, bottom)? };
            text.lines.top = fractions(&frame, &top.points);
            text.lines.bottom = fractions(&frame, &bottom.points);
            Some((frame, text))
        }
        _ => None,
    }
}

/// A caption's frame goes by the ends of its lines. Lines that lie on each other still leave it
/// the smallest size.
fn caption_frame(top: &Bend, bottom: &Bend) -> Option<Placement> {
    let corners = [
        *top.points.first()?,
        *top.points.last()?,
        *bottom.points.last()?,
        *bottom.points.first()?,
    ];
    let frame = Placement::from_corners(corners, 1.0);
    let (x, y) = frame.centre();
    let size = Size::new(frame.size.width.max(MIN_SIDE), frame.size.height.max(MIN_SIDE));
    let (left, top) = (x - size.width / 2.0, y - size.height / 2.0);
    Some(Placement::new(left, top, size.width, size.height).rotated(frame.rotation))
}

/// Page points as fractions of a frame's width and height, from its own top-left corner.
fn fractions(frame: &Placement, points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let (sin, cos) = frame.rotation.to_radians().sin_cos();
    let (cx, cy) = frame.centre();
    let place = |&(x, y): &(f64, f64)| {
        let (dx, dy) = (x - cx, y - cy);
        let (across, down) = (dx * cos + dy * sin, -dx * sin + dy * cos);
        (across / frame.size.width + 0.5, down / frame.size.height + 0.5)
    };
    points.iter().map(place).collect()
}

/// Whether a page point (inches) is on an item: in its turned frame, or on bent text where that
/// stands outside its frame.
pub(super) fn holds(item: &Item, point: (f64, f64)) -> bool {
    if contains(&item.placement, point) {
        return true;
    }
    let ItemKind::Text(text) = &item.kind else { return false };
    match &bends(item)[..] {
        [curve] => on_letters(&curve.path(), text.point_size / 72.0, point),
        [top, bottom] => {
            let mut round = top.path();
            round.extend(bottom.path().into_iter().rev());
            let mut area = BezPath::new();
            for (i, at) in round.into_iter().enumerate() {
                if i == 0 { area.move_to(at) } else { area.line_to(at) }
            }
            area.close_path();
            area.contains(point.into())
        }
        _ => false,
    }
}

/// Whether a point is above a line (to its left hand), at most `height` from it.
fn on_letters(path: &[(f64, f64)], height: f64, point: (f64, f64)) -> bool {
    let point = Point::from(point);
    path.windows(2).any(|ends| {
        let (from, to) = (Point::from(ends[0]), Point::from(ends[1]));
        let (way, off) = (to - from, point - from);
        let along = (off.dot(way) / way.hypot2()).clamp(0.0, 1.0);
        way.cross(off) <= 0.0 && (off - way * along).hypot() <= height
    })
}

impl Editor {
    /// The text whose control dots show: the one selected item, unless it is pinned or locked. While
    /// Shift is held it has the box with the resize handles instead.
    fn bending(&self) -> Option<&Item> {
        let dots = match &self.gesture {
            Some(Gesture::Bend { .. }) => true,
            Some(Gesture::Handle { handle, .. }) if *handle != Handle::Rotate => false,
            _ => !self.shift,
        };
        if !dots || self.several() {
            return None;
        }
        let id = self.selected?;
        let free = !self.page.is_pinned(id) && !self.page.is_locked(id);
        self.page.get(id).filter(|item| free && resizes_with_shift_only(&item.kind))
    }

    fn bends_shown(&self) -> Vec<Bend> {
        self.bending().map(bends).unwrap_or_default()
    }

    /// The control dots shown, and where each is drawn, in screen points (as drawn last frame).
    /// Empty unless one ribbon text or bendable caption is selected, with Shift not held.
    pub fn control_dots(&self) -> Vec<(ControlDot, Pos2)> {
        let mut dots = Vec::new();
        for Bend { line, points, .. } in self.bends_shown() {
            let on_line = points.into_iter().enumerate();
            dots.extend(
                on_line.map(|(index, at)| (ControlDot { line, index }, self.to_screen(at))),
            );
        }
        dots
    }

    /// The control dot under this screen point: the nearest one in reach.
    pub fn control_dot_at(&self, screen: Pos2) -> Option<ControlDot> {
        let dots = self.control_dots().into_iter().map(|(dot, at)| (dot, at.distance(screen)));
        let near = dots.filter(|(_, far)| *far <= DOT_REACH);
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(dot, _)| dot)
    }

    /// The line shown under this screen point, and where a new control point there goes.
    fn bend_line_at(&self, screen: Pos2) -> Option<(BendLine, usize, (f64, f64))> {
        let item = self.bending()?;
        let point = self.to_page(screen);
        let scale = f64::from(self.points_per_inch);
        let mut reach = f64::from(EDGE_REACH);
        let lines = bends(item);
        if lines.len() > 1 {
            // The middle of a very low caption still moves it.
            reach = reach.min(item.placement.size.height * scale / 4.0);
        }
        let near = lines.iter().filter_map(|bend| {
            let (index, at, far) = bend.nearest(point)?;
            (far * scale <= reach).then_some((far, (bend.line, index, at)))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, found)| found)
    }

    /// What a drag from this screen point bends, if anything: a control dot, or a caption's whole
    /// line. A drag on ribbon text's curve moves the text.
    pub(super) fn bend_grab(&self, screen: Pos2) -> Option<Grab> {
        if let Some(dot) = self.control_dot_at(screen) {
            return Some(Grab::Dot(dot));
        }
        let (line, ..) = self.bend_line_at(screen)?;
        (line != BendLine::Ribbon).then_some(Grab::Line(line))
    }

    /// Whether this screen point is on a control dot or line shown. A click there keeps the
    /// selection, also where the line is outside the text's frame.
    pub(super) fn on_bend(&self, screen: Pos2) -> bool {
        self.control_dot_at(screen).is_some() || self.bend_line_at(screen).is_some()
    }

    /// Bend an item by what was grabbed, this far (inches) from where it was when the drag began.
    pub(super) fn bend_by(&mut self, id: ItemId, grab: Grab, by: (f64, f64)) {
        let start = self.before_gesture.as_ref().and_then(|page| page.get(id)).cloned();
        let Some(start) = start else { return };
        let mut lines = bends(&start);
        for bend in &mut lines {
            // A connected curve may have its first point again at its end: the two are one dot.
            let last = bend.points.len().saturating_sub(1);
            let joined = bend.closed && bend.points.first() == bend.points.last();
            let one = |index: usize| if joined && index == last { 0 } else { index };
            for (index, point) in bend.points.iter_mut().enumerate() {
                let moves = match grab {
                    Grab::Dot(dot) => dot.line == bend.line && one(dot.index) == one(index),
                    Grab::Line(line) => line == bend.line,
                };
                if moves {
                    *point = (point.0 + by.0, point.1 + by.1);
                }
            }
        }
        if by == (0.0, 0.0) {
            // Back where the drag started: the text is as it was.
            self.place(id, start.placement);
            if let Some(kind) = self.page.kind_mut(id) {
                *kind = start.kind;
            }
        } else {
            self.give_bends(&start, &lines);
        }
    }

    /// Have an item bend along these lines.
    fn give_bends(&mut self, item: &Item, lines: &[Bend]) {
        let Some((frame, text)) = bent(item, lines) else { return };
        self.place(item.id, frame);
        if let Some(kind) = self.page.kind_mut(item.id) {
            *kind = ItemKind::Text(text);
        }
    }

    /// Add a control dot where this screen point is on a line of the text whose dots show. One
    /// change to undo. Returns false, with nothing done, off the lines and on a dot.
    pub fn add_control_dot(&mut self, screen: Pos2) -> bool {
        if self.control_dot_at(screen).is_some() {
            return false;
        }
        let Some((line, index, at)) = self.bend_line_at(screen) else { return false };
        self.end_drag();
        let Some(item) = self.bending().cloned() else { return false };
        let mut lines = bends(&item);
        for bend in lines.iter_mut().filter(|bend| bend.line == line) {
            bend.points.insert(index, at);
        }
        let before = self.page.clone();
        self.give_bends(&item, &lines);
        self.remember_as("add control dot", before);
        true
    }

    /// Whether Bendable can be switched: the dominant object is a caption that is not locked.
    pub fn can_switch_bendable(&self) -> bool {
        self.dominant_text().is_some_and(|text| text.kind == TextKind::Caption)
    }

    /// Whether the dominant object is text that bends: a bendable caption, or any ribbon text.
    pub fn is_bendable(&self) -> bool {
        self.dominant_text().is_some_and(|text| text.kind == TextKind::Ribbon || text.bendable)
    }

    fn dominant_text(&self) -> Option<&TextItem> {
        match &self.page.get(self.text_selected()?)?.kind {
            ItemKind::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Make the dominant caption bendable, or straight again when it is, and the other selected
    /// captions with it. A straight one forgets its bends. One change to undo.
    pub fn switch_bendable(&mut self) {
        if !self.can_switch_bendable() {
            return;
        }
        self.end_drag();
        let bendable = !self.is_bendable();
        let before = self.page.clone();
        for id in self.selection() {
            if self.page.is_locked(id) {
                continue;
            }
            if let Some(ItemKind::Text(text)) = self.page.kind_mut(id)
                && text.kind == TextKind::Caption
                && text.bendable != bendable
            {
                text.bendable = bendable;
                text.lines = CaptionLines::default();
            }
        }
        self.remember_as("change bendable", before);
    }

    /// Draw the lines and control dots shown, in this colour. Returns false when there are none.
    pub(super) fn draw_bends(&self, painter: &egui::Painter, colour: Color32) -> bool {
        let lines = self.bends_shown();
        for bend in &lines {
            let path = bend.path().into_iter().map(|at| self.to_screen(at)).collect();
            painter.add(Shape::line(path, Stroke::new(super::SELECTED_WIDTH, colour)));
        }
        for (_, at) in self.control_dots() {
            painter.circle(at, DOT_RADIUS, colour, Stroke::new(DOT_RING, Color32::WHITE));
        }
        !lines.is_empty()
    }
}
