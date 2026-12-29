//! The Shadow Settings window, opened from an object's Properties: the shadow's angle, colour,
//! distance, transparency and blur, and whether it shares the page's settings.
//!
//! What the original does, and where this differs, is in `research/picture-properties.md`.

use egui::{
    Align, DragValue, Key, Layout, Modifiers, Role, Sense, Slider, Stroke, Ui, UiBuilder,
    WidgetInfo, vec2,
};

use super::colour_button;
use super::colours::{parts, windows};
use super::page_settings::words;
use super::plain_window::{buttons, window as plain_window};
use crate::model::{Rgba, Shadow, ShadowStyle};
use crate::page_render::shadow_offset;

const WINDOW: egui::Vec2 = vec2(330.0, 316.0);
/// How far the sliders go, in page pixels.
const MOST_DISTANCE: i32 = 100;
const MOST_BLUR: i32 = 50;
/// The dial's width.
const DIAL: f32 = 56.0;
/// How wide the names at the left are.
const NAMES: f32 = 92.0;

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ShadowSettings {
    shadow: Shadow,
    /// What the page's global shadows share.
    shared: ShadowStyle,
    /// The page's pixels per inch: lengths are shown in pixels.
    dpi: f64,
}

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Answer {
    Ok,
    Cancel,
    Help,
}

/// How solid something is with this much transparency, in percent. As the original saves it: a
/// whole number of 255ths, cut down.
pub(super) fn solid(transparency: i32) -> u8 {
    (255 * (100 - transparency.clamp(0, 100)) / 100) as u8
}

/// The transparency, in percent, of what is this solid (0 to 255).
pub(super) fn transparency(solid: f64) -> i32 {
    ((1.0 - solid / 255.0) * 100.0).round() as i32
}

impl ShadowSettings {
    /// The settings of this shadow, on a page whose global shadows share that style.
    pub(super) fn new(mut shadow: Shadow, shared: ShadowStyle, dpi: f64) -> ShadowSettings {
        if shadow.global {
            shadow.style = shared;
        }
        ShadowSettings { shadow, shared, dpi }
    }

    /// The shadow as it is set now.
    pub(super) fn shadow(&self) -> Shadow {
        self.shadow
    }
}

/// A row with a slider and its number. Returns what it was changed to: what is only shown rounded
/// stays as it is.
pub(super) fn slider(
    ui: &mut Ui,
    name: &str,
    now: i32,
    range: std::ops::RangeInclusive<i32>,
    unit: &str,
) -> Option<i32> {
    named(ui, name, |ui, label| {
        ui.spacing_mut().slider_width = 130.0;
        let mut value = now;
        // One that is out of the usual range can stay.
        let range = (*range.start()).min(now)..=(*range.end()).max(now);
        let slider = ui.add(Slider::new(&mut value, range).suffix(unit)).labelled_by(label);
        (slider.changed() && value != now).then_some(value)
    })
}

/// A row with its name at the left. `contents` gets the name's id.
pub(super) fn named<T>(
    ui: &mut Ui,
    name: &str,
    contents: impl FnOnce(&mut Ui, egui::Id) -> T,
) -> T {
    ui.horizontal(|ui| {
        let size = vec2(NAMES, ui.spacing().interact_size.y);
        let layout = Layout::left_to_right(Align::Center);
        let label = ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.set_min_width(NAMES);
            ui.label(words(name)).id
        });
        contents(ui, label.inner)
    })
    .inner
}

/// Show the window. `fresh`: the key that opened it is not meant for it.
pub(super) fn show(
    ctx: &egui::Context,
    settings: &mut ShadowSettings,
    fresh: bool,
) -> Option<Answer> {
    // An open colour picker has its keys to itself.
    let keys = !fresh && !egui::Popup::is_any_open(ctx);
    // Enter on a focused button, checkbox or number is that one's, and so is its Escape.
    let free = ctx.memory(|memory| memory.focused()).is_none();
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    let answer = plain_window(ctx, "Shadow Settings", WINDOW, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 37.0);
        ui.scope_builder(UiBuilder::new().max_rect(above), |ui| fields(ui, settings));
        let button = buttons(ui, foot.with_min_y(foot.bottom() - 26.0), &["OK", "Cancel", "Help"]);
        button.map(|at| [Answer::Ok, Answer::Cancel, Answer::Help][at])
    });
    answer.or(escape.then_some(Answer::Cancel)).or(enter.then_some(Answer::Ok))
}

fn fields(ui: &mut Ui, settings: &mut ShadowSettings) {
    let ShadowSettings { shadow, shared, dpi } = settings;
    let dpi = *dpi;
    let style = &mut shadow.style;
    ui.spacing_mut().item_spacing.y = 8.0;
    named(ui, "Angle:", |ui, label| {
        dial(ui, style);
        ui.add_space(8.0);
        let now = style.angle.round() as i32;
        let mut angle = now;
        let number = DragValue::new(&mut angle).range(0..=360);
        ui.add(number).labelled_by(label);
        if angle != now {
            style.angle = f64::from(angle).rem_euclid(360.0);
        }
    });
    named(ui, "Color:", |ui, _| {
        let Rgba { r, g, b, a } = style.colour;
        let mut rgb = [r, g, b];
        colour_button::show(ui, "Shadow color", &mut rgb);
        let [r, g, b] = rgb;
        style.colour = Rgba { r, g, b, a };
    });
    let pixels = |inches: f64| (inches * dpi).round() as i32;
    let now = pixels(style.distance);
    if let Some(set) = slider(ui, "Distance:", now, 0..=MOST_DISTANCE, " px") {
        style.distance = f64::from(set) / dpi;
    }
    let now = transparency(f64::from(style.colour.a));
    if let Some(set) = slider(ui, "Transparency:", now, 0..=100, " %") {
        style.colour.a = solid(set);
    }
    let now = pixels(style.blur);
    if let Some(set) = slider(ui, "Blur:", now, 0..=MOST_BLUR, "") {
        style.blur = f64::from(set) / dpi;
    }
    let ticked = ui
        .checkbox(&mut shadow.global, words("Global"))
        .on_hover_text("Share these settings with every other global shadow on the page");
    if ticked.changed() && shadow.global {
        shadow.style = *shared;
    }
}

/// The dial: a dot on the side the light comes from, as in the original; the shadow falls on the
/// other. A click or drag turns it.
fn dial(ui: &mut Ui, style: &mut ShadowStyle) {
    let (at, response) = ui.allocate_exact_size(vec2(DIAL, DIAL), Sense::click_and_drag());
    if let Some(to) = response.interact_pointer_pos() {
        let to = to - at.center();
        if to.length() > 1.0 {
            // Light from the top is 0, from the right 90.
            let angle = f64::from(to.angle().to_degrees()) + 90.0;
            style.angle = angle.round().rem_euclid(360.0);
        }
    }
    let angle = style.angle.round();
    response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), angle, "Angle dial"));
    let radius = DIAL / 2.0 - 1.0;
    let (parts, colours) = (parts::of(ui.ctx()), windows::of(ui.ctx()));
    let edge = if response.hovered() { parts.dial_edge_lit } else { colours.preview_edge };
    ui.painter().circle(at.center(), radius, colours.field, Stroke::new(1.0, edge));
    let (x, y) = shadow_offset(&ShadowStyle { distance: 1.0, ..*style });
    let dot = at.center() - vec2(x as f32, y as f32) * (radius - 8.0);
    ui.painter().line_segment([at.center(), dot], Stroke::new(1.5, colours.preview_edge));
    ui.painter().circle_filled(dot, 4.5, parts.dial_dot);
    ui.ctx().accesskit_node_builder(response.id, |node| node.set_role(Role::Slider));
}
