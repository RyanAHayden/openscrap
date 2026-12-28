//! The Fill group of the text Properties windows: a plain colour, a blend of two or a picture, and
//! how see-through it is. A picture's place is changed with the mouse in the preview.

use egui::{
    Button, CursorIcon, Event, MouseWheelUnit, Pos2, Rect, Response, Role, Sense, Ui, WidgetInfo,
    vec2,
};

use super::page_settings::{choice, group};
use super::shadow_settings::{slider, solid, transparency};
use super::{colour_button, icons};
use crate::model::{Rgba, TextFill, TextItem, TextKind};
use crate::page_render::{Images, letters_height};

const STYLES: [(TextFill, &str); 3] = [
    (TextFill::Solid, "Solid Color"),
    (TextFill::Blend, "Color Blend"),
    (TextFill::Image, "Image/Pattern"),
];
/// How much one notch of the wheel changes the picture's size, and how many points a notch is.
const NOTCH: f64 = 1.05;
const POINTS_PER_NOTCH: f32 = 120.0;
/// A picture's pixels to an inch of the page.
const PIXELS_PER_INCH: f64 = 200.0;

/// Show the group. `named`: the text has a fill picture. Returns whether to ask for one.
pub(super) fn show(ui: &mut Ui, text: &mut TextItem, named: bool) -> bool {
    let mut select = false;
    group(ui, "Fill", |ui| {
        ui.horizontal(|ui| {
            match choice(ui, "Style:", text.style.fill, &STYLES) {
                // There is none yet: ask which. It is the style once one is picked.
                Some(TextFill::Image) if !named => select = true,
                Some(fill) => text.style.fill = fill,
                None => {}
            }
            // A picture is only see-through as the first colour is.
            let fill = text.style.fill;
            ui.add_enabled_ui(fill != TextFill::Image, |ui| {
                colour(ui, "Fill color", &mut text.colour);
            });
            ui.add_enabled_ui(fill == TextFill::Blend, |ui| {
                colour(ui, "Second fill color", &mut text.style.colour_two);
            });
            let there = fill == TextFill::Image;
            select |= icon_button(ui, there, "Select Image...", icons::gallery);
        });
        let now = transparency(f64::from(text.colour.a));
        if let Some(set) = slider(ui, "Transparency:", now, 0..=100, " %") {
            text.colour.a = solid(set);
        }
    });
    select
}

/// A button with an icon before its name. Whether it was clicked.
pub(super) fn icon_button(ui: &mut Ui, enabled: bool, name: &str, icon: icons::Icon) -> bool {
    let response = ui.add_enabled(enabled, Button::new(format!("      {name}")));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    let left = response.rect.left_center() + vec2(5.0, -icons::SIZE / 2.0);
    let at = Rect::from_min_size(left, vec2(icons::SIZE, icons::SIZE));
    icons::draw(ui.painter(), at, icon, enabled);
    response.clicked()
}

/// A button for a colour. How solid it is stays.
pub(super) fn colour(ui: &mut Ui, name: &str, colour: &mut Rgba) {
    let mut rgb = [colour.r, colour.g, colour.b];
    colour_button::show(ui, name, &mut rgb);
    let [r, g, b] = rgb;
    *colour = Rgba { r, g, b, a: colour.a };
}

/// Change the fill picture's place with the mouse in the preview `at`, where the text's frame is
/// `frame`, `wide` inches across: Ctrl and a drag moves it, Alt and a drag turns it, Ctrl and the
/// wheel makes it larger or smaller.
pub(super) fn place_picture(
    ui: &mut Ui,
    at: Rect,
    frame: Rect,
    wide: f64,
    text: &mut TextItem,
    images: &Images,
) {
    let response = ui.interact(at, ui.scope_id().with("fill picture"), Sense::drag());
    // Picture pixels to a point of the screen.
    let pixels = wide * PIXELS_PER_INCH / f64::from(frame.width().max(1.0));
    let from_frame = |to: Pos2| {
        let to = to - frame.min;
        (f64::from(to.x) * pixels, f64::from(to.y) * pixels)
    };
    // It is repeated from the frame's corner, or where the ribbon's curve or the bent top line starts.
    let start = match text.curve.first().or(text.lines.top.first()) {
        Some((x, y)) => (*x as f32, *y as f32),
        None if text.kind == TextKind::Ribbon => (0.0, 1.0),
        None => (0.0, 0.0),
    };
    let mut start = from_frame(frame.min + frame.size() * vec2(start.0, start.1));
    if text.kind == TextKind::Ribbon {
        // A letter's height above the curve.
        start.1 -= letters_height(text, images) * PIXELS_PER_INCH;
    }
    let middle = from_frame(frame.center());
    let middle = (middle.0 - start.0, middle.1 - start.1);
    with_mouse(ui, &response, frame, pixels, middle, &mut text.style.fill_place);
}

/// Change a picture's place with the mouse over a preview, where what it fills is at `frame`, with
/// this many picture pixels to a point. `middle`: what it is turned and zoomed about, from where it
/// is repeated, in picture pixels.
pub(super) fn with_mouse(
    ui: &Ui,
    response: &Response,
    frame: Rect,
    pixels: f64,
    middle: (f64, f64),
    place: &mut [f64; 6],
) {
    let held = ui.input(|input| input.modifiers);
    let by = response.drag_delta();
    if response.dragged()
        && by != egui::Vec2::ZERO
        && let Some(now) = response.interact_pointer_pos()
    {
        if held.command {
            place[4] += f64::from(by.x) * pixels;
            place[5] += f64::from(by.y) * pixels;
        } else if held.alt {
            let angle = |at: Pos2| f64::from((at - frame.center()).angle());
            let (sin, cos) = (angle(now) - angle(now - by)).sin_cos();
            *place = about(*place, middle, [cos, sin, -sin, cos]);
        }
    }
    let Some(_) = response.hover_pos() else { return };
    let notches: f32 = ui.input(|input| {
        let notches = input.events.iter().map(|event| match event {
            Event::MouseWheel { unit, delta, modifiers, .. } if modifiers.command => {
                let points = *unit == MouseWheelUnit::Point;
                if points { delta.y / POINTS_PER_NOTCH } else { delta.y }
            }
            _ => 0.0,
        });
        notches.sum()
    });
    if notches != 0.0 {
        let by = NOTCH.powf(f64::from(notches));
        *place = about(*place, middle, [by, 0.0, 0.0, by]);
    }
    if held.command || held.alt {
        let turns = held.alt && !held.command;
        ui.ctx().set_cursor_icon(if turns { CursorIcon::Grab } else { CursorIcon::Move });
    }
}

/// This place, then turned or made larger about a point: x' = a x + c y, y' = b x + d y.
fn about(place: [f64; 6], (mx, my): (f64, f64), [a, b, c, d]: [f64; 4]) -> [f64; 6] {
    let to = |x: f64, y: f64| (a * x + c * y, b * x + d * y);
    let ((sx, shy), (shx, sy)) = (to(place[0], place[1]), to(place[2], place[3]));
    let (x, y) = to(place[4] - mx, place[5] - my);
    [sx, shy, shx, sy, x + mx, y + my]
}
