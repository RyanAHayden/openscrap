//! The box in the preview that says which part of the picture is kept, while Crop is on.

use egui::{
    Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

use crate::model::Crop;

/// The least share of the picture's width and height that can be kept.
const LEAST: f64 = 0.02;
/// How near a handle counts as on it, and how big one is drawn, in points.
const REACH: f32 = 9.0;
const HANDLE: f32 = 7.0;
/// How much one notch of the wheel changes the box, and how many points a notch is.
const NOTCH: f64 = 1.05;
const POINTS_PER_NOTCH: f32 = 120.0;

/// What of the box is dragged: its left (-1) or right (1) side, its top (-1) or bottom (1) one, a
/// corner, or with 0 for both the whole box.
type Grip = (i8, i8);

/// The eight handles.
const HANDLES: [Grip; 8] = [(-1, -1), (1, -1), (1, 1), (-1, 1), (0, -1), (1, 0), (0, 1), (-1, 0)];

/// A drag of the box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::app) struct Drag {
    grip: Grip,
    start: Crop,
    from: Pos2,
}

/// The box after a drag by this share of the picture's width and height. With `keep`, it keeps its
/// shape; the side or corner across from the one dragged stays. As in the original, a side also
/// takes from the right or the bottom then.
fn dragged(start: Crop, (gx, gy): Grip, (dx, dy): (f64, f64), keep: bool) -> Crop {
    let (right, bottom) = (start.x + start.width, start.y + start.height);
    if (gx, gy) == (0, 0) {
        let x = (start.x + dx).clamp(0.0, (1.0 - start.width).max(0.0));
        let y = (start.y + dy).clamp(0.0, (1.0 - start.height).max(0.0));
        return Crop { x, y, ..start };
    }
    // Along one axis: the room up to the picture's edge, and the new length.
    let room_x = if gx < 0 { right } else { 1.0 - start.x };
    let room_y = if gy < 0 { bottom } else { 1.0 - start.y };
    let length = |by: f64, was: f64, grip: i8, room: f64| {
        if grip == 0 { was } else { (was + by * f64::from(grip)).clamp(LEAST, room.max(LEAST)) }
    };
    let mut width = length(dx, start.width, gx, room_x);
    let mut height = length(dy, start.height, gy, room_y);
    if keep {
        let (across, down) = (width / start.width, height / start.height);
        let by = match (gx, gy) {
            (0, _) => down,
            (_, 0) => across,
            _ => across.max(down),
        };
        let most = (room_x / start.width).min(room_y / start.height);
        let least = LEAST / start.width.min(start.height);
        let by = by.min(most).max(least);
        (width, height) = (start.width * by, start.height * by);
    }
    let x = if gx < 0 { right - width } else { start.x };
    let y = if gy < 0 { bottom - height } else { start.y };
    Crop { x, y, width, height }
}

/// The box this many times as large, about its middle, as far as the picture goes.
fn scaled(start: Crop, by: f64) -> Crop {
    let most = (1.0 / start.width).min(1.0 / start.height);
    let least = LEAST / start.width.min(start.height);
    let by = by.min(most).max(least);
    let (width, height) = (start.width * by, start.height * by);
    let middle =
        |from: f64, was: f64, now: f64| (from + (was - now) / 2.0).clamp(0.0, (1.0 - now).max(0.0));
    let x = middle(start.x, start.width, width);
    let y = middle(start.y, start.height, height);
    Crop { x, y, width, height }
}

/// Where the box is on the screen, on a picture shown here.
fn on_screen(picture: Rect, crop: Crop) -> Rect {
    let at = |x: f64, y: f64| picture.min + picture.size() * vec2(x as f32, y as f32);
    Rect::from_min_max(at(crop.x, crop.y), at(crop.x + crop.width, crop.y + crop.height))
}

fn handle(frame: Rect, (gx, gy): Grip) -> Pos2 {
    let half = frame.size() / 2.0;
    frame.center() + vec2(half.x * f32::from(gx), half.y * f32::from(gy))
}

fn grip_at(frame: Rect, at: Pos2, whole: bool) -> Option<Grip> {
    let near = |grip: &Grip| handle(frame, *grip).distance(at);
    let nearest = HANDLES.into_iter().min_by(|a, b| near(a).total_cmp(&near(b)));
    let nearest = nearest.filter(|grip| near(grip) <= REACH && !whole);
    nearest.or((whole || frame.contains(at)).then_some((0, 0)))
}

fn pointer(grip: Grip) -> CursorIcon {
    match grip {
        (0, 0) => CursorIcon::Move,
        (0, _) => CursorIcon::ResizeVertical,
        (_, 0) => CursorIcon::ResizeHorizontal,
        (x, y) if x == y => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}

/// Draw the box over the whole picture, shown at `picture` in the preview `at`, and change it with
/// the mouse: a handle sizes it, a drag inside or with Ctrl moves it, and Ctrl with the wheel makes
/// it larger or smaller.
pub(in crate::app) fn show(
    ui: &mut Ui,
    at: Rect,
    picture: Rect,
    crop: &mut Crop,
    keep: bool,
    drag: &mut Option<Drag>,
) {
    let response = ui.interact(at, ui.scope_id().with("crop box"), Sense::drag());
    let ctrl = ui.input(|input| input.modifiers.command);
    if response.drag_started() {
        let from = ui.input(|input| input.pointer.press_origin());
        *drag = from.and_then(|from| {
            let grip = grip_at(on_screen(picture, *crop), from, ctrl)?;
            Some(Drag { grip, start: *crop, from })
        });
    }
    if let Some(held) = drag
        && let Some(now) = response.interact_pointer_pos()
    {
        let by = (now - held.from) / picture.size();
        *crop = dragged(held.start, held.grip, (f64::from(by.x), f64::from(by.y)), keep);
    }
    let grip = drag.map(|held| held.grip);
    if !response.dragged() {
        *drag = None;
    }
    if let Some(over) = response.hover_pos() {
        let notches: f32 = ui.input(|input| {
            let notches = input.events.iter().map(|event| match event {
                egui::Event::MouseWheel { unit, delta, modifiers, .. }
                    if modifiers.command || modifiers.ctrl =>
                {
                    let points = *unit == egui::MouseWheelUnit::Point;
                    if points { delta.y / POINTS_PER_NOTCH } else { delta.y }
                }
                _ => 0.0,
            });
            notches.sum()
        });
        if notches != 0.0 {
            *crop = scaled(*crop, NOTCH.powf(f64::from(notches)));
        }
        if let Some(grip) = grip.or_else(|| grip_at(on_screen(picture, *crop), over, ctrl)) {
            ui.ctx().set_cursor_icon(pointer(grip));
        }
    }

    let frame = on_screen(picture, *crop);
    let painter = ui.painter_at(at);
    let cut = Color32::from_black_alpha(130);
    for part in [
        Rect::from_min_max(picture.min, pos2(picture.right(), frame.top())),
        Rect::from_min_max(pos2(picture.left(), frame.bottom()), picture.max),
        Rect::from_min_max(pos2(picture.left(), frame.top()), frame.left_bottom()),
        Rect::from_min_max(frame.right_top(), pos2(picture.right(), frame.bottom())),
    ] {
        painter.rect_filled(part, CornerRadius::ZERO, cut);
    }
    // Two lines, so it shows on any picture. It lies on the picture: Dark Mode does not change it.
    let dark = Stroke::new(1.0, Color32::BLACK);
    painter.rect_stroke(frame.expand(1.0), CornerRadius::ZERO, dark, StrokeKind::Middle);
    let light = Stroke::new(1.0, Color32::WHITE);
    painter.rect_stroke(frame, CornerRadius::ZERO, light, StrokeKind::Middle);
    for grip in HANDLES {
        let square = Rect::from_center_size(handle(frame, grip), vec2(HANDLE, HANDLE));
        painter.rect(square, CornerRadius::ZERO, Color32::WHITE, dark, StrokeKind::Inside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Crop, b: (f64, f64, f64, f64)) {
        let pairs = [(a.x, b.0), (a.y, b.1), (a.width, b.2), (a.height, b.3)];
        assert!(pairs.iter().all(|(a, b)| (a - b).abs() < 1e-9), "{a:?} is not {b:?}");
    }

    #[test]
    fn a_kept_shape_is_cut_as_the_original_cuts_it() {
        // Its top and left handles (research/project-format.md, R19).
        near(dragged(Crop::WHOLE, (0, -1), (0.3, 0.25), true), (0.0, 0.25, 0.75, 0.75));
        near(dragged(Crop::WHOLE, (-1, 0), (0.25, 0.3), true), (0.25, 0.0, 0.75, 0.75));
    }

    #[test]
    fn a_free_box_stays_in_the_picture() {
        near(dragged(Crop::WHOLE, (1, 1), (-0.5, 0.4), false), (0.0, 0.0, 0.5, 1.0));
        let part = Crop { x: 0.2, y: 0.2, width: 0.5, height: 0.5 };
        near(dragged(part, (0, 0), (9.0, -9.0), false), (0.5, 0.0, 0.5, 0.5));
        near(dragged(part, (1, 1), (9.0, 0.0), true), (0.2, 0.2, 0.8, 0.8));
        near(dragged(part, (-1, -1), (9.0, 9.0), false), (0.68, 0.68, LEAST, LEAST));
        near(scaled(part, 1.2), (0.15, 0.15, 0.6, 0.6));
        near(scaled(part, 9.0), (0.0, 0.0, 1.0, 1.0));
    }
}
