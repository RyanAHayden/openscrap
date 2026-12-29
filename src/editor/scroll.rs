//! The page editor's scroll bars, with the original's look: a light track, a white thumb and an
//! arrow button at each end.

use egui::{
    CornerRadius, Pos2, Rect, Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2,
    vec2,
};

use super::geometry::StageLayout;
use crate::app::colours::page_editor;

/// A scroll bar's width.
pub const BAR: f32 = 17.0;
/// The shortest a thumb gets.
const SHORTEST: f32 = 12.0;
/// How far a press on an arrow button scrolls.
const ARROW_STEP: f32 = 24.0;

/// Show the scroll bars this layout needs along the right and bottom of `room`. Returns the
/// scroll they are at now.
pub(super) fn bars(ui: &mut Ui, room: Rect, laid: &StageLayout) -> Vec2 {
    let mut scroll = laid.scroll;
    let view = laid.view;
    if laid.bars[0] {
        let rect = Rect::from_min_max(view.left_bottom(), pos2(view.right(), room.bottom()));
        scroll.x = laid.least.x
            + bar(ui, false, rect, view.width(), laid.reach.x, scroll.x - laid.least.x);
    }
    if laid.bars[1] {
        let rect = Rect::from_min_max(view.right_top(), pos2(room.right(), view.bottom()));
        scroll.y = laid.least.y
            + bar(ui, true, rect, view.height(), laid.reach.y, scroll.y - laid.least.y);
    }
    if laid.bars == [true, true] {
        let corner = Rect::from_min_max(view.max, room.max);
        let track = page_editor::of(ui.ctx()).track;
        ui.painter().rect_filled(corner, CornerRadius::ZERO, track);
    }
    scroll
}

/// One scroll bar: `shown` points of the page are in view, `reach` more can be scrolled to, and
/// `at` of them are. Returns where it is after what the pointer did.
fn bar(ui: &mut Ui, down: bool, rect: Rect, shown: f32, reach: f32, at: f32) -> f32 {
    let name = if down { "Vertical scroll bar" } else { "Horizontal scroll bar" };
    let along = |p: Pos2| if down { p.y } else { p.x };
    let part = |from: f32, to: f32| {
        if down {
            Rect::from_min_max(pos2(rect.left(), from), pos2(rect.right(), to))
        } else {
            Rect::from_min_max(pos2(from, rect.top()), pos2(to, rect.bottom()))
        }
    };
    let (start, end) = (along(rect.min), along(rect.max));
    let button = BAR.min((end - start) / 2.0);
    let track = (end - start - 2.0 * button).max(0.0);
    let length = (track * shown / (shown + reach)).max(SHORTEST).min(track);
    let travel = track - length;
    let thumb_at = |at: f32| start + button + travel * at / reach;

    let id = ui.make_persistent_id(name);
    let response = ui.interact(rect, id, Sense::click_and_drag());
    response.widget_info(|| WidgetInfo {
        role: Role::ScrollBar,
        ..WidgetInfo::slider(true, f64::from(at), name)
    });

    let mut at = at;
    let before = thumb_at(at);
    if response.drag_started() {
        // How far into the thumb it was grabbed; nothing when it was not.
        let pressed = ui.ctx().input(|i| i.pointer.press_origin()).map(along);
        let grabbed = pressed.map(|p| p - before).filter(|p| (0.0..=length).contains(p));
        ui.ctx().data_mut(|data| data.insert_temp(id, grabbed));
    }
    // An arrow button and the track answer the press, not the release.
    let pressed =
        response.is_pointer_button_down_on() && ui.ctx().input(|i| i.pointer.primary_pressed());
    if let Some(pointer) = response.interact_pointer_pos().map(along) {
        if response.dragged() {
            let grabbed: Option<f32> = ui.ctx().data(|data| data.get_temp(id)).flatten();
            if let Some(grabbed) = grabbed.filter(|_| travel > 0.0) {
                at = (pointer - grabbed - start - button) / travel * reach;
            }
        } else if pressed {
            at += if pointer < start + button {
                -ARROW_STEP
            } else if pointer >= end - button {
                ARROW_STEP
            } else if pointer < before {
                -shown
            } else if pointer > before + length {
                shown
            } else {
                0.0
            };
        }
    }
    let at = at.clamp(0.0, reach);

    let painter = ui.painter();
    let colours = page_editor::of(ui.ctx());
    painter.rect_filled(rect, CornerRadius::ZERO, colours.track);
    let edge = Stroke::new(1.0, colours.thumb_edge);
    let thumb = thumb_at(at);
    let ends = [part(start, start + button), part(end - button, end)];
    for face in [part(thumb, thumb + length), ends[0], ends[1]] {
        painter.rect(face, CornerRadius::same(1), colours.thumb, edge, StrokeKind::Inside);
    }
    for (face, way) in ends.into_iter().zip([-1.0, 1.0]) {
        let turn = |x: f32, y: f32| if down { vec2(y, x) } else { vec2(x, y) };
        let middle = face.center();
        let arrow = [turn(-2.0 * way, -4.0), turn(2.0 * way, 0.0), turn(-2.0 * way, 4.0)];
        let arrow = arrow.map(|corner| middle + corner).to_vec();
        painter.add(Shape::line(arrow, Stroke::new(1.0, colours.arrow)));
    }
    at
}
