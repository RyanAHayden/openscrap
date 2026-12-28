//! Effects > Advanced: the Image Effects window. An effect is picked and set, Apply shows the
//! picture with it, and OK gives the object what is shown as a new picture file. The items of the
//! Effects menu that do one effect at once are run here too.
//!
//! The pictures are worked on beside the window ([`job`]), so it never stands still. What the
//! original does, and what was decided here, is in `research/effects.md`.

use std::path::Path;
use std::sync::Arc;

use egui::{
    Align2, Button, Color32, ColorImage, ComboBox, CornerRadius, CursorIcon, FontId, Key, Mesh,
    Modifiers, Rect, Role, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextureHandle,
    TextureOptions, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};
use image::RgbaImage;

use super::drop::checkers;
use super::page_settings::{group, words};
use super::plain_window::window as plain_window;
use super::save::{self, Dialog};
use super::shadow_settings::{named, slider};
use super::{App, colour_button, colours, help};
use crate::editor::{EffectFile, see_through};
use crate::effects::more::NoiseSource;
use crate::gallery;
use crate::model::{AdjustColour, ItemId};
use crate::page_render::{Picture, adjust_picture, picture_from_rgba, read_picture};

pub(super) mod job;
mod kept;
mod table;

use job::Job;
pub use kept::Effects;
use kept::Settings;
use table::{EFFECTS, Field, Kind, colour_of, colour_value};

/// The window's size at first, and the least it can be dragged to.
const WINDOW: Vec2 = vec2(720.0, 540.0);
const LEAST: Vec2 = vec2(600.0, 480.0);
/// How wide the list and the settings are.
const LEFT: f32 = 316.0;
/// How high the settings are: room for the most an effect has.
const SETTINGS: f32 = 132.0;
const ROW: f32 = 20.0;
/// The longest side of what the preview shows, in pixels.
const SIDE: u32 = 900;
/// How many bytes the pictures kept for Undo may take together.
pub(super) const MOST_KEPT: usize = 512 * 1024 * 1024;

const REFUSED: &str = "This effect cannot be applied to images containing transparency.";
const NO_SETTINGS: &str = "There are no settings for this effect.";
pub(super) const WORKING: &str = "Processing image...";
pub(super) const NOT_FOUND: &str = "The object's picture is not found.";

/// A picture the window can go back to.
#[derive(Clone)]
pub(super) struct Shown {
    pub(super) picture: Arc<RgbaImage>,
    see_through: bool,
    /// As the object shows its colours, and no larger than the preview needs.
    pub(super) small: TextureHandle,
}

impl PartialEq for Shown {
    fn eq(&self, other: &Shown) -> bool {
        Arc::ptr_eq(&self.picture, &other.picture)
    }
}

impl std::fmt::Debug for Shown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Shown")
    }
}

impl Shown {
    /// `adjust`: the colours the object has, which stay over the effect.
    pub(super) fn new(ctx: &egui::Context, picture: RgbaImage, adjust: &AdjustColour) -> Shown {
        let small = small_picture(&picture, adjust);
        Shown {
            see_through: see_through(&picture),
            small: ctx.load_texture("image effects preview", small, TextureOptions::LINEAR),
            picture: Arc::new(picture),
        }
    }
}

/// This picture no larger than a preview needs, with these colours, which the object has.
pub(super) fn small_picture(picture: &RgbaImage, adjust: &AdjustColour) -> ColorImage {
    let long = picture.width().max(picture.height());
    let side = |own: u32| (u64::from(own) * u64::from(SIDE) / u64::from(long)).max(1) as u32;
    let small = if long > SIDE {
        let (width, height) = (side(picture.width()), side(picture.height()));
        image::imageops::thumbnail(picture, width, height)
    } else {
        picture.clone()
    };
    let mut small = picture_from_rgba(small);
    if adjust.enabled {
        small = adjust_picture(&small, adjust);
    }
    let size = [small.width as usize, small.height as usize];
    ColorImage::from_rgba_unmultiplied(size, small.data.data.data())
}

/// A new picture file, with its picture as the page draws it.
pub(super) type Made = (EffectFile, Picture);

/// What the window waits for.
#[derive(Debug, Clone, PartialEq)]
enum Doing {
    Open(Job<Shown>),
    Apply(Job<(Shown, NoiseSource)>),
    Save(Job<Made>),
}

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Window {
    item: ItemId,
    /// The place in [`EFFECTS`] of the effect that is picked.
    effect: usize,
    settings: Settings,
    adjust: AdjustColour,
    /// Whether the object shows its picture mirrored: left to right, top to bottom.
    flips: (bool, bool),
    /// The picture as it was, always the first, and after each effect; the last one is shown. When
    /// they take too much room, the ones after the first go.
    pictures: Vec<Shown>,
    doing: Option<Doing>,
    size: Vec2,
}

pub(super) fn read(file: &Path) -> Result<RgbaImage, String> {
    let picture = gallery::open_picture(file).map_err(|why| why.to_string())?;
    Ok(picture.into_rgba8())
}

pub(super) fn write(mut file: EffectFile, picture: &RgbaImage) -> Result<Made, String> {
    file.write(picture)?;
    let drawn = read_picture(file.path())?;
    Ok((file, drawn))
}

/// Effects > Advanced.
pub(super) fn open(app: &mut App) {
    app.editor.end_drag();
    let Some(id) = app.editor.effect_target() else { return };
    let Some(look) = app.editor.page.get(id).map(|item| &item.look) else { return };
    let window = Window {
        item: id,
        effect: 0,
        settings: app.effects.settings.clone(),
        adjust: look.adjust,
        flips: (look.flip_x, look.flip_y),
        pictures: Vec::new(),
        doing: None,
        size: WINDOW,
    };
    app.save.show(Dialog::ImageEffects(Box::new(window)));
}

impl Window {
    fn values(&self) -> &[i32] {
        &self.settings[self.effect]
    }

    /// Whether the effect that is picked cannot be used on the picture shown.
    fn refused(&self) -> bool {
        EFFECTS[self.effect].opaque_only && self.pictures.last().is_some_and(|p| p.see_through)
    }

    /// Keep this picture as the one shown.
    fn show_next(&mut self, next: Shown) {
        self.pictures.push(next);
        let bytes = |shown: &Shown| shown.picture.as_raw().len();
        while self.pictures.len() > 2 && self.pictures.iter().map(bytes).sum::<usize>() > MOST_KEPT
        {
            self.pictures.remove(1);
        }
    }

    fn undo(&mut self) {
        if self.pictures.len() > 1 {
            self.pictures.pop();
        }
    }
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
        let work = move || Ok(Shown::new(&of, read(&file)?, &adjust));
        window.doing = Some(Doing::Open(Job::start(ctx, work)));
    }
    if let Err((why, back)) = take_done(app, &mut window) {
        ctx.request_repaint();
        return app.save.notice(&why, back.then_some(Dialog::ImageEffects(window)));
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
        Some(Answer::Apply) => apply(app, ctx, &mut window),
        Some(Answer::Default) => {
            window.settings[window.effect] = EFFECTS[window.effect].defaults();
        }
        Some(Answer::Undo) => window.undo(),
        Some(Answer::Ok) if window.pictures.len() < 2 => return app.save.close(),
        Some(Answer::Ok) => {
            let file = app.editor.effect_file(window.item, &app.effects.waiting);
            match file.map(|file| (file, window.pictures.last().cloned())) {
                Ok((file, Some(shown))) => {
                    let work = move || write(file, &shown.picture);
                    window.doing = Some(Doing::Save(Job::start(ctx, work)));
                }
                Ok((_, None)) => {}
                Err(why) => {
                    return app.save.notice(&not_kept(&why), Some(Dialog::ImageEffects(window)));
                }
            }
        }
        Some(Answer::Cancel) => return app.save.close(),
        Some(Answer::Help) => help::open_topic(app, "Image Effects"),
        None => {}
    }
    app.save.keep(Dialog::ImageEffects(window));
}

pub(super) fn not_kept(why: &str) -> String {
    format!("The new picture could not be saved.\n{why}")
}

/// Take what the work gave, if it is done. After a save the window is closed. An error says why it
/// failed, and whether the window can go on.
fn take_done(app: &mut App, window: &mut Window) -> Result<(), (String, bool)> {
    let done = match &window.doing {
        None => return Ok(()),
        Some(Doing::Open(job)) => job.take().map(|done| {
            let why = |why| (format!("The picture could not be opened.\n{why}"), false);
            done.map(|shown| window.pictures.push(shown)).map_err(why)
        }),
        Some(Doing::Apply(job)) => job.take().map(|done| {
            let (shown, noise) =
                done.map_err(|why| (format!("The effect could not be applied.\n{why}"), true))?;
            app.effects.noise = noise;
            window.show_next(shown);
            Ok(())
        }),
        Some(Doing::Save(job)) => job.take().map(|done| {
            let (file, picture) = done.map_err(|why| (not_kept(&why), true))?;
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

fn apply(app: &mut App, ctx: &egui::Context, window: &mut Window) {
    let Some(shown) = window.pictures.last().cloned() else { return };
    app.effects.used(window.effect, window.values());
    let (of, adjust, values) = (ctx.clone(), window.adjust, window.values().to_vec());
    let (effect, mut noise) = (&EFFECTS[window.effect], app.effects.noise.clone());
    let work = move || {
        let made = effect.run(&shown.picture, &values, &mut noise);
        Ok((Shown::new(&of, made, &adjust), noise))
    };
    window.doing = Some(Doing::Apply(Job::start(ctx, work)));
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(ctx: &egui::Context, window: &Window) {
    draw(ctx, &mut window.clone(), false, false);
}

/// Draw the window. `live`: it takes keys and clicks.
fn draw(ctx: &egui::Context, window: &mut Window, live: bool, fresh: bool) -> Option<Answer> {
    // An open list or colour picker has its keys to itself.
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    let pressed = |key| keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let (escape, help) = (pressed(Key::Escape), pressed(Key::F1));
    // Enter and the arrows on a focused button, slider or number are that one's.
    let free = ctx.memory(|memory| memory.focused()).is_none();
    let busy = window.doing.is_some();
    let enter = keys && free && !busy && ctx.input(|input| input.key_pressed(Key::Enter));
    let mut moved = fresh;
    for (key, by) in [(Key::ArrowUp, -1), (Key::ArrowDown, 1)] {
        let to = window.effect.checked_add_signed(by).filter(|to| *to < EFFECTS.len());
        if free && pressed(key) {
            window.effect = to.unwrap_or(window.effect);
            moved = true;
        }
    }
    let answer = plain_window(ctx, "Image Effects", window.size, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 37.0);
        let (left, right) = above.split_left_right_at_x(above.left() + LEFT);
        let mut answer = None;
        ui.scope_builder(UiBuilder::new().max_rect(left), |ui| {
            answer = effect_side(ui, window, moved);
        });
        let right = right.with_min_x(right.left() + 14.0);
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
            ui.label(words("Preview:"));
            let at = Rect::from_min_max(ui.cursor().min, right.max);
            preview(ui, at, window);
        });
        let answer = foot_buttons(ui, foot, window).or(answer);
        grip(ui, all, &mut window.size);
        answer
    });
    let key = escape.then_some(Answer::Cancel).or(help.then_some(Answer::Help));
    answer.or(key).or(enter.then_some(Answer::Ok)).filter(|_| live)
}

/// A button at this place.
pub(super) fn button(ui: &mut Ui, at: Rect, name: &str, enabled: bool) -> bool {
    ui.add_enabled_ui(enabled, |ui| ui.put(at, Button::new(name)).clicked()).inner
}

/// Undo at the left, and OK, Cancel and Help at the right.
fn foot_buttons(ui: &mut Ui, foot: Rect, window: &Window) -> Option<Answer> {
    let place = |left: f32| Rect::from_min_size(pos2(left, foot.bottom() - 26.0), vec2(76.0, 26.0));
    let ready = window.doing.is_none();
    let right = foot.right();
    let all = [
        (place(foot.left()), "Undo", ready && window.pictures.len() > 1, Answer::Undo),
        (place(right - 244.0), "OK", ready, Answer::Ok),
        (place(right - 160.0), "Cancel", true, Answer::Cancel),
        (place(right - 76.0), "Help", true, Answer::Help),
    ];
    let mut clicked = None;
    for (at, name, enabled, answer) in all {
        if button(ui, at, name, enabled) {
            clicked = Some(answer);
        }
    }
    clicked
}

/// The corner that is dragged to change the window's size. The window stays in the middle, so it
/// grows on both sides.
pub(super) fn grip(ui: &mut Ui, inside: Rect, size: &mut Vec2) {
    let corner = inside.max + vec2(11.0, 11.0);
    let at = Rect::from_min_max(corner - vec2(14.0, 14.0), corner);
    let response = ui.interact(at, ui.scope_id().with("grip"), Sense::drag());
    let response = response.on_hover_and_drag_cursor(CursorIcon::ResizeNwSe);
    response.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, "Resize"));
    if let Some(to) = response.interact_pointer_pos().filter(|_| response.dragged()) {
        let app = ui.ctx().content_rect();
        let room = (app.size() - vec2(16.0, 16.0)).max(LEAST);
        // From where it is, not by how far it went: a frame can be laid out twice.
        *size = ((to + at.size() / 2.0 - app.center()) * 2.0).clamp(LEAST, room);
    }
    let colours = colours::windows::of(ui.ctx());
    let line = Stroke::new(1.0, if response.hovered() { colours.grip_lit } else { colours.grip });
    for from in [3.0, 6.5, 10.0] {
        let ends = [corner - vec2(from, 2.0), corner - vec2(2.0, from)];
        ui.painter().line_segment(ends, line);
    }
}

/// The list of effects, the settings of the one picked, and Apply and Default.
fn effect_side(ui: &mut Ui, window: &mut Window, moved: bool) -> Option<Answer> {
    let all = ui.max_rect();
    let foot = all.with_min_y(all.bottom() - 26.0);
    // The settings' title and the edge round them.
    let settings = foot.top() - 10.0 - SETTINGS - 40.0;
    ui.label(words("Effect:"));
    let list = Rect::from_min_max(ui.cursor().min, pos2(all.right(), settings - 6.0));
    effect_list(ui, list, &mut window.effect, moved);
    let place = Rect::from_min_max(pos2(all.left(), settings), pos2(all.right(), foot.top()));
    let (effect, refused) = (&EFFECTS[window.effect], window.refused());
    ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
        group(ui, "Settings:", |ui| {
            ui.set_min_height(SETTINGS);
            if refused {
                ui.label(words(REFUSED));
            } else if effect.fields.is_empty() {
                ui.label(words(NO_SETTINGS));
            } else {
                let values = &mut window.settings[window.effect];
                // Each effect's rows are its own: a number being typed is not the next one's.
                ui.push_id(effect.name, |ui| {
                    for (field, value) in effect.fields.iter().zip(values) {
                        setting(ui, field, value);
                    }
                });
            }
        });
    });
    let place = |left: f32| Rect::from_min_size(pos2(left, foot.top()), vec2(76.0, 26.0));
    let ready = window.doing.is_none() && !window.pictures.is_empty() && !refused;
    let mut clicked = None;
    if button(ui, place(all.left()), "Apply", ready) {
        clicked = Some(Answer::Apply);
    }
    let settable = !refused && !effect.fields.is_empty();
    if button(ui, place(all.left() + 84.0), "Default", settable) {
        clicked = Some(Answer::Default);
    }
    clicked
}

fn effect_list(ui: &mut Ui, at: Rect, effect: &mut usize, moved: bool) {
    let colours = colours::windows::of(ui.ctx());
    let edge = Stroke::new(1.0, colours.edge);
    ui.painter().rect(at, CornerRadius::ZERO, colours.field, edge, StrokeKind::Inside);
    ui.scope_builder(UiBuilder::new().max_rect(at.shrink(2.0)), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (index, one) in EFFECTS.iter().enumerate() {
                let picked = *effect == index;
                let size = vec2(ui.available_width(), ROW);
                let (row, response) = ui.allocate_exact_size(size, Sense::click());
                response.widget_info(|| {
                    WidgetInfo::selected(Role::ListBoxOption, true, picked, one.name)
                });
                if picked {
                    ui.painter().rect_filled(row, CornerRadius::ZERO, colours.picked);
                    if moved {
                        response.scroll_to_me(None);
                    }
                }
                if response.has_focus() {
                    let edge = Stroke::new(1.0, colours.words);
                    ui.painter().rect_stroke(row, CornerRadius::ZERO, edge, StrokeKind::Inside);
                }
                let ink = if picked { colours.picked_words } else { colours.words };
                let (from, font) = (row.left_center() + vec2(6.0, 0.0), FontId::proportional(12.0));
                ui.painter().text(from, Align2::LEFT_CENTER, one.name, font, ink);
                if response.clicked() {
                    *effect = index;
                }
            }
        });
    });
}

/// One setting's row.
fn setting(ui: &mut Ui, field: &Field, value: &mut i32) {
    let name = format!("{}:", field.name);
    match &field.kind {
        Kind::Number(range, unit) => {
            *value = slider(ui, &name, *value, range.clone(), unit).unwrap_or(*value);
        }
        Kind::Between(range, [from, to]) => {
            *value = slider(ui, &name, *value, range.clone(), "").unwrap_or(*value);
            // Under the ends of the slider.
            ui.horizontal(|ui| {
                ui.add_space(100.0);
                ui.label(words(from));
                ui.add_space(68.0);
                ui.label(words(to));
            });
        }
        Kind::Tick => {
            let mut on = *value != 0;
            ui.checkbox(&mut on, words(field.name));
            *value = on.into();
        }
        Kind::List(names) => {
            named(ui, &name, |ui, label| {
                let shown = names[*value as usize];
                let list = ComboBox::from_id_salt(field.name).selected_text(shown).width(140.0);
                let list = list.show_ui(ui, |ui| {
                    for (at, one) in (0..).zip(names) {
                        ui.selectable_value(value, at, *one);
                    }
                });
                let info = || WidgetInfo::labeled(Role::ComboBox, true, format!("{name} {shown}"));
                list.response.labelled_by(label).widget_info(info);
            });
        }
        Kind::Colour => {
            named(ui, &name, |ui, _| {
                let mut rgb = colour_of(*value);
                colour_button::show(ui, field.name, &mut rgb);
                *value = colour_value(rgb);
            });
        }
    }
}

/// The whole picture on checkers, mirrored and coloured as the object shows it.
fn preview(ui: &mut Ui, at: Rect, window: &Window) {
    checkers(ui.painter(), at);
    if let Some(shown) = window.pictures.last() {
        let own = shown.small.resolution_vec2();
        let room = at.shrink(8.0).size();
        let scale = (room.x / own.x).min(room.y / own.y);
        let place = Rect::from_center_size(at.center(), own * scale);
        let mut part = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        if window.flips.0 {
            (part.min.x, part.max.x) = (1.0, 0.0);
        }
        if window.flips.1 {
            (part.min.y, part.max.y) = (1.0, 0.0);
        }
        let mut mesh = Mesh::with_texture(shown.small.id());
        mesh.add_rect_with_uv(place, part, Color32::WHITE);
        ui.painter().add(Shape::mesh(mesh));
    }
    let edge = Stroke::new(1.0, colours::windows::of(ui.ctx()).edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
    if window.doing.is_some() {
        working(ui, at);
    }
}

/// Say in the middle of a preview that its picture is being worked on.
pub(super) fn working(ui: &mut Ui, at: Rect) {
    let place = Rect::from_center_size(at.center(), vec2(170.0, 34.0));
    let colours = colours::windows::of(ui.ctx());
    let edge = Stroke::new(1.0, colours.edge);
    ui.painter().rect(place, CornerRadius::ZERO, colours.face, edge, StrokeKind::Inside);
    ui.put(place, egui::Label::new(words(WORKING)));
}

/// An effect of the menu that is being worked out.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MenuEffect {
    item: ItemId,
    name: &'static str,
    values: Vec<i32>,
    job: Option<Job<(Made, NoiseSource)>>,
}

/// Run this effect on the selected picture, with these settings or else its defaults.
pub(super) fn run_from_menu(app: &mut App, name: &'static str, values: Option<Vec<i32>>) {
    app.editor.end_drag();
    let Some(item) = app.editor.effect_target() else { return };
    let values = values.unwrap_or_else(|| table::named(name).defaults());
    app.save.show(Dialog::Effect(MenuEffect { item, name, values, job: None }));
}

/// Say that the effect is being worked out, until it is.
pub(super) fn show_working(
    app: &mut App,
    ctx: &egui::Context,
    mut effect: MenuEffect,
    fresh: bool,
) {
    let job = match &effect.job {
        Some(job) => job.clone(),
        None => match start(app, ctx, &effect) {
            Ok(job) => effect.job.insert(job).clone(),
            Err(why) => {
                ctx.request_repaint();
                return app.save.notice(&why, None);
            }
        },
    };
    if let Some(done) = job.take() {
        ctx.request_repaint();
        return match done {
            Ok(((file, picture), noise)) => {
                app.effects.noise = noise;
                app.editor.use_effect(effect.item, file, picture);
                app.save.close();
            }
            Err(why) => app.save.notice(&why, None),
        };
    }
    let cancelled = save::boxed(ctx, crate::NAME, |ui| {
        ui.label(words(WORKING));
        save::button_row(ui, &["Cancel"], false).is_some()
    });
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    if cancelled || escape {
        app.save.close();
        ctx.request_repaint();
    } else {
        app.save.keep(Dialog::Effect(effect));
    }
}

fn start(
    app: &App,
    ctx: &egui::Context,
    wanted: &MenuEffect,
) -> Result<Job<(Made, NoiseSource)>, String> {
    let from = app.editor.picture_file(wanted.item).ok_or(NOT_FOUND)?;
    let to = app.editor.effect_file(wanted.item, &app.effects.waiting);
    let to = to.map_err(|why| not_kept(&why))?;
    let (effect, values) = (table::named(wanted.name), wanted.values.clone());
    let mut noise = app.effects.noise.clone();
    Ok(Job::start(ctx, move || {
        let picture =
            read(&from).map_err(|why| format!("The picture could not be opened.\n{why}"))?;
        if effect.opaque_only && see_through(&picture) {
            return Err(REFUSED.to_string());
        }
        let made = effect.run(&picture, &values, &mut noise);
        Ok((write(to, &made).map_err(|why| not_kept(&why))?, noise))
    }))
}
