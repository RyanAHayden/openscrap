//! Effects > Red Eye Removal: a box is dragged over an eye, Apply takes the red in it away, and OK
//! gives the object what is shown as a new picture file.
//!
//! What was decided here is in `research/effects.md`, section 9.

use egui::{
    Align, Button, Color32, CornerRadius, CursorIcon, Key, Layout, Modifiers, Pos2, Rect, Role,
    Sense, Shape, Slider, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::colours::windows;
use super::drop::checkers;
use super::image_effects::job::Job;
use super::image_effects::{self, MOST_KEPT, Made, NOT_FOUND, Shown};
use super::page_settings::{group, words};
use super::picture_view::PictureView;
use super::plain_window::{buttons, window as plain_window};
use super::save::Dialog;
use super::{App, help};
use crate::effects::red_eye::{Area, RedEye, red_eye};
use crate::model::{AdjustColour, ItemId};

/// The window's size at first.
const WINDOW: Vec2 = vec2(760.0, 560.0);
/// How wide the zoomed view and the settings are.
const LEFT: f32 = 316.0;
/// How wide the settings' names are.
const NAMES: f32 = 122.0;
/// How far Color range goes, in degrees.
const MOST_RANGE: u32 = 60;
/// The least side of the box, in pixels of the picture.
const LEAST_SIDE: u32 = 4;
/// How near a corner of the box it is taken hold of, in points.
const REACH: f32 = 9.0;

const NO_RED: &str =
    "No red was found in the selection.\nMove the selection over the red, or change the settings.";

/// What the window waits for.
#[derive(Debug, Clone, PartialEq)]
enum Doing {
    Open(Job<Shown>),
    /// `None` when there was nothing to change.
    Apply(Job<Option<Shown>>),
    Save(Job<Made>),
}

/// What the pointer holds of the box.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Held {
    /// All of it, this far from its top-left corner, in pixels of the picture.
    All(Vec2),
    /// A corner: whether it is the right one, and whether it is the bottom one.
    Corner(bool, bool),
}

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Window {
    item: ItemId,
    settings: RedEye,
    adjust: AdjustColour,
    /// Whether the object shows its picture mirrored: left to right, top to bottom.
    flips: (bool, bool),
    /// The picture as it was, always the first, and after each Apply; the last one is shown.
    pictures: Vec<Shown>,
    /// The box, in pixels of the picture.
    area: Area,
    held: Option<Held>,
    /// What is in the box, and of which box and picture that is.
    zoomed: Option<(Area, Shown, Shown)>,
    doing: Option<Doing>,
    size: Vec2,
}

/// Effects > Red Eye Removal.
pub(super) fn open(app: &mut App) {
    app.editor.end_drag();
    let Some(id) = app.editor.effect_target() else { return };
    let Some(look) = app.editor.page.get(id).map(|item| &item.look) else { return };
    let window = Window {
        item: id,
        settings: RedEye::default(),
        adjust: look.adjust,
        flips: (look.flip_x, look.flip_y),
        pictures: Vec::new(),
        area: Area { x: 0, y: 0, width: 1, height: 1 },
        held: None,
        zoomed: None,
        doing: None,
        size: WINDOW,
    };
    app.save.show(Dialog::RedEye(Box::new(window)));
}

/// The box at first: in the middle, a fifth of the picture's shorter side.
fn first_area((width, height): (u32, u32)) -> Area {
    let side = (width.min(height) / 5).max(LEAST_SIDE);
    let (across, down) = (side.min(width), side.min(height));
    Area { x: (width - across) / 2, y: (height - down) / 2, width: across, height: down }
}

impl Window {
    fn picture_size(&self) -> (u32, u32) {
        self.pictures.last().map_or((1, 1), |shown| shown.picture.dimensions())
    }

    /// Put the box's top-left corner here, or as near as the picture's edges let it.
    fn move_to(&mut self, corner: Pos2) {
        let (width, height) = self.picture_size();
        let one = |to: f32, side: u32, all: u32| (to.round().max(0.0) as u32).min(all - side);
        self.area.x = one(corner.x, self.area.width, width);
        self.area.y = one(corner.y, self.area.height, height);
    }

    /// Put this corner of the box here. The one across from it stays.
    fn stretch_to(&mut self, (right, bottom): (bool, bool), to: Pos2) {
        let (width, height) = self.picture_size();
        let one = |from: u32, side: u32, end: bool, to: f32, all: u32| {
            let (to, far, least) = (to.round().max(0.0) as u32, from + side, LEAST_SIDE.min(side));
            if end {
                (from, to.clamp(from + least, all) - from)
            } else {
                let from = to.min(far - least);
                (from, far - from)
            }
        };
        let area = &mut self.area;
        (area.x, area.width) = one(area.x, area.width, right, to.x, width);
        (area.y, area.height) = one(area.y, area.height, bottom, to.y, height);
    }

    /// The corner that is taken hold of here, on the screen.
    fn corner_at(&self, view: &PictureView, at: Pos2) -> Option<((bool, bool), Pos2)> {
        let place = box_on_screen(view, self.area);
        // The middle of a small box still moves it.
        let within = place.size().min_elem() / 4.0;
        let reach = if place.contains(at) { REACH.min(within) } else { REACH };
        let far = |corner: &((bool, bool), Pos2)| view.on_screen(corner.1).distance(at);
        let near = corners(self.area).into_iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        near.filter(|corner| far(corner) <= reach)
    }

    /// What the pointer takes hold of here, on the screen. A press beside the box brings it there.
    fn take_hold(&mut self, view: &PictureView, at: Pos2) -> Held {
        if let Some(((right, bottom), _)) = self.corner_at(view, at) {
            return Held::Corner(right, bottom);
        }
        let place = view.in_picture(at);
        if !box_on_screen(view, self.area).contains(at) {
            let half = vec2(self.area.width as f32, self.area.height as f32) / 2.0;
            self.move_to(place - half);
        }
        Held::All(place - pos2(self.area.x as f32, self.area.y as f32))
    }
}

/// The box's corners, each with whether it is a right one and a bottom one.
fn corners(area: Area) -> [((bool, bool), Pos2); 4] {
    [(false, false), (true, false), (true, true), (false, true)].map(|(right, bottom)| {
        let x = area.x + if right { area.width } else { 0 };
        let y = area.y + if bottom { area.height } else { 0 };
        ((right, bottom), pos2(x as f32, y as f32))
    })
}

/// The box on the screen.
fn box_on_screen(view: &PictureView, area: Area) -> Rect {
    let [(_, one), _, (_, other), _] = corners(area);
    Rect::from_two_pos(view.on_screen(one), view.on_screen(other))
}

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Apply,
    Default,
    Undo,
    Ok,
    Cancel,
    Help,
}

/// Show the window and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut window: Box<Window>, fresh: bool) {
    if window.pictures.is_empty() && window.doing.is_none() {
        let Some(file) = app.editor.picture_file(window.item) else {
            ctx.request_repaint();
            return app.save.notice(NOT_FOUND, None);
        };
        let (of, adjust) = (ctx.clone(), window.adjust);
        let work = move || Ok(Shown::new(&of, image_effects::read(&file)?, &adjust));
        window.doing = Some(Doing::Open(Job::start(ctx, work)));
    }
    if let Err((why, back)) = take_done(app, &mut window) {
        ctx.request_repaint();
        return app.save.notice(&why, back.then_some(Dialog::RedEye(window)));
    }
    if !app.save.is_open() {
        // What was made is on the page now.
        ctx.request_repaint();
        return;
    }
    let answer = draw(ctx, &mut window, true, fresh);
    if answer.is_some() {
        ctx.request_repaint();
    }
    match answer {
        Some(Answer::Apply) => apply(ctx, &mut window),
        Some(Answer::Default) => window.settings = RedEye::default(),
        Some(Answer::Undo) => {
            if window.pictures.len() > 1 {
                window.pictures.pop();
            }
        }
        Some(Answer::Ok) if window.pictures.len() < 2 => return app.save.close(),
        Some(Answer::Ok) => {
            let file = app.editor.effect_file(window.item, &app.effects.waiting);
            match (file, window.pictures.last().cloned()) {
                (Ok(file), Some(shown)) => {
                    let work = move || image_effects::write(file, &shown.picture);
                    window.doing = Some(Doing::Save(Job::start(ctx, work)));
                }
                (Ok(_), None) => {}
                (Err(why), _) => {
                    let why = image_effects::not_kept(&why);
                    return app.save.notice(&why, Some(Dialog::RedEye(window)));
                }
            }
        }
        Some(Answer::Cancel) => return app.save.close(),
        Some(Answer::Help) => help::open_topic(app, "Red Eye Removal"),
        None => {}
    }
    app.save.keep(Dialog::RedEye(window));
}

/// Take what the work gave, if it is done. After a save the window is closed. An error says what to
/// tell, and whether the window can go on.
fn take_done(app: &mut App, window: &mut Window) -> Result<(), (String, bool)> {
    let done = match &window.doing {
        None => return Ok(()),
        Some(Doing::Open(job)) => job.take().map(|done| {
            let why = |why| (format!("The picture could not be opened.\n{why}"), false);
            let shown = done.map_err(why)?;
            window.area = first_area(shown.picture.dimensions());
            window.pictures.push(shown);
            Ok(())
        }),
        Some(Doing::Apply(job)) => job.take().map(|done| {
            let made = done
                .map_err(|why| (format!("The red could not be taken away.\n{why}"), true))?
                .ok_or((NO_RED.to_string(), true))?;
            window.pictures.push(made);
            let bytes = |shown: &Shown| shown.picture.as_raw().len();
            while window.pictures.len() > 2
                && window.pictures.iter().map(bytes).sum::<usize>() > MOST_KEPT
            {
                window.pictures.remove(1);
            }
            Ok(())
        }),
        Some(Doing::Save(job)) => job.take().map(|done| {
            let (file, picture) = done.map_err(|why| (image_effects::not_kept(&why), true))?;
            app.editor.use_effect(window.item, file, picture);
            app.save.close();
            Ok(())
        }),
    };
    if done.is_some() {
        window.doing = None;
    }
    done.unwrap_or(Ok(()))
}

fn apply(ctx: &egui::Context, window: &mut Window) {
    let Some(shown) = window.pictures.last().cloned() else { return };
    let (of, adjust, settings, area) = (ctx.clone(), window.adjust, window.settings, window.area);
    let work = move || {
        let made = red_eye(&shown.picture, settings, area);
        Ok((made != *shown.picture).then(|| Shown::new(&of, made, &adjust)))
    };
    window.doing = Some(Doing::Apply(Job::start(ctx, work)));
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(ctx: &egui::Context, window: &Window) {
    draw(ctx, &mut window.clone(), false, false);
}

/// Draw the window. `live`: it takes keys and clicks.
fn draw(ctx: &egui::Context, window: &mut Window, live: bool, fresh: bool) -> Option<Answer> {
    let keys = live && !fresh;
    let pressed = |key| keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let (escape, help) = (pressed(Key::Escape), pressed(Key::F1));
    // Enter on a focused button, slider or number is that one's.
    let free = ctx.memory(|memory| memory.focused()).is_none();
    let ready = window.doing.is_none();
    let enter = keys && free && ready && ctx.input(|input| input.key_pressed(Key::Enter));
    let answer = plain_window(ctx, "Red Eye Removal", window.size, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 37.0);
        let (left, right) = above.split_left_right_at_x(above.left() + LEFT);
        let mut answer = None;
        ui.scope_builder(UiBuilder::new().max_rect(left), |ui| answer = left_side(ui, window));
        let right = right.with_min_x(right.left() + 14.0);
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
            ui.label(words("Preview:"));
            let at = Rect::from_min_max(ui.cursor().min, right.max);
            preview(ui, at, window);
        });
        let foot = foot.with_min_y(foot.bottom() - 26.0);
        let undo = Rect::from_min_size(foot.min, vec2(76.0, 26.0));
        if image_effects::button(ui, undo, "Undo", ready && window.pictures.len() > 1) {
            answer = Some(Answer::Undo);
        }
        let ok = Rect::from_min_size(pos2(foot.right() - 244.0, foot.top()), vec2(76.0, 26.0));
        if image_effects::button(ui, ok, "OK", ready) {
            answer = Some(Answer::Ok);
        }
        if let Some(at) = buttons(ui, foot, &["Cancel", "Help"]) {
            answer = Some([Answer::Cancel, Answer::Help][at]);
        }
        image_effects::grip(ui, all, &mut window.size);
        answer
    });
    let key = escape.then_some(Answer::Cancel).or(help.then_some(Answer::Help));
    answer.or(key).or(enter.then_some(Answer::Ok)).filter(|_| live)
}

/// The zoomed view of the box, and the settings.
fn left_side(ui: &mut Ui, window: &mut Window) -> Option<Answer> {
    let room = ui.max_rect().height() - 190.0;
    group(ui, "Selection:", |ui| {
        let size = vec2(ui.available_width(), room);
        let (at, _) = ui.allocate_exact_size(size, Sense::hover());
        zoomed(ui, at, window);
    });
    ui.add_space(6.0);
    group(ui, "Settings:", |ui| {
        let RedEye { saturation_threshold, color_range } = &mut window.settings;
        let rows = [
            ("Saturation threshold:", saturation_threshold, 100, " %"),
            ("Color range:", color_range, MOST_RANGE, "°"),
        ];
        for (name, value, most, unit) in rows {
            ui.horizontal(|ui| {
                let size = vec2(NAMES, ui.spacing().interact_size.y);
                let layout = Layout::left_to_right(Align::Center);
                let label = ui.allocate_ui_with_layout(size, layout, |ui| {
                    ui.set_min_width(NAMES);
                    ui.label(words(name)).id
                });
                ui.spacing_mut().slider_width = 104.0;
                ui.add(Slider::new(value, 0..=most).suffix(unit)).labelled_by(label.inner);
            });
        }
        ui.add_space(4.0);
        let ready = window.doing.is_none() && !window.pictures.is_empty();
        ui.horizontal(|ui| {
            let button = |name| Button::new(name).min_size(vec2(76.0, 26.0));
            if ui.add_enabled(ready, button("Apply")).clicked() {
                return Some(Answer::Apply);
            }
            ui.add(button("Default")).clicked().then_some(Answer::Default)
        })
        .inner
    })
}

/// What is in the box, as large as fits.
fn zoomed(ui: &mut Ui, at: Rect, window: &mut Window) {
    checkers(ui.painter(), at);
    let (area, adjust) = (window.area, window.adjust);
    if let Some(shown) = window.pictures.last() {
        let kept = window.zoomed.as_ref().is_some_and(|(of, from, _)| *of == area && from == shown);
        if !kept {
            let Area { x, y, width, height } = area;
            let part = image::imageops::crop_imm(&*shown.picture, x, y, width, height).to_image();
            let part = Shown::new(ui.ctx(), part, &adjust);
            window.zoomed = Some((area, shown.clone(), part));
        }
    }
    if let Some((_, _, part)) = &window.zoomed {
        let view = PictureView::fit(at.shrink(2.0), part.picture.dimensions(), window.flips);
        view.draw(ui.painter(), part.small.id());
    }
    let edge = Stroke::new(1.0, windows::of(ui.ctx()).edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
}

/// The whole picture, with the box that is dragged over it.
fn preview(ui: &mut Ui, at: Rect, window: &mut Window) {
    checkers(ui.painter(), at);
    if let Some(shown) = window.pictures.last() {
        let view = PictureView::fit(at.shrink(8.0), shown.picture.dimensions(), window.flips);
        view.draw(ui.painter(), shown.small.id());
        // The box's edge can be on the picture's: it is taken from a little outside, too.
        let sense = Sense::click_and_drag();
        let response = ui.interact(view.at.expand(REACH), ui.scope_id().with("selection"), sense);
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, "Selection"));
        hold(ui, &view, window, &response);
        let place = box_on_screen(&view, window.area);
        dotted(ui, place);
        for (_, corner) in corners(window.area) {
            let square = Rect::from_center_size(view.on_screen(corner), vec2(6.0, 6.0));
            let edge = Stroke::new(1.0, Color32::BLACK);
            let (none, fill) = (CornerRadius::ZERO, Color32::WHITE);
            ui.painter().rect(square, none, fill, edge, StrokeKind::Inside);
        }
    }
    let edge = Stroke::new(1.0, windows::of(ui.ctx()).edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
    if window.doing.is_some() {
        image_effects::working(ui, at);
    }
}

/// Move or stretch the box with the pointer.
fn hold(ui: &Ui, view: &PictureView, window: &mut Window, response: &egui::Response) {
    let over = response.hover_pos().map(|at| match window.corner_at(view, at) {
        Some((_, corner)) => {
            // Which way it stretches, on the screen.
            let out = view.on_screen(corner) - box_on_screen(view, window.area).center();
            if out.x * out.y > 0.0 { CursorIcon::ResizeNwSe } else { CursorIcon::ResizeNeSw }
        }
        None => CursorIcon::Move,
    });
    if let Some(cursor) = over {
        ui.ctx().set_cursor_icon(cursor);
    }
    if !response.is_pointer_button_down_on() {
        window.held = None;
        return;
    }
    // Where the button went down: the pointer may have gone on since.
    let from = ui.input(|input| input.pointer.press_origin());
    let (Some(from), Some(to)) = (from, response.interact_pointer_pos()) else { return };
    let held = match window.held {
        Some(held) => held,
        None => window.take_hold(view, from),
    };
    window.held = Some(held);
    let to = view.in_picture(to);
    match held {
        Held::All(grip) => window.move_to(to - grip),
        Held::Corner(right, bottom) => window.stretch_to((right, bottom), to),
    }
}

/// A dotted line round this, seen on dark and on light.
fn dotted(ui: &Ui, place: Rect) {
    let (min, max) = (place.min, place.max);
    let round = [min, pos2(max.x, min.y), max, pos2(min.x, max.y), min];
    ui.painter().add(Shape::line(round.to_vec(), Stroke::new(1.0, Color32::BLACK)));
    let dots = Shape::dashed_line(&round, Stroke::new(1.0, Color32::WHITE), 3.0, 3.0);
    ui.painter().extend(dots);
}
