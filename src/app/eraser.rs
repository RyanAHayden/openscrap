//! Effects > Eraser: parts of the picture are rubbed out, or brought back, with a brush. The
//! picture file stays as it is: what is erased is kept as a mask beside it.
//!
//! What the original does is in `research/picture-look.md` and `research/project-format.md`; what
//! was decided here is in `research/effects.md`, section 10.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use egui::{
    Button, Color32, ColorImage, CornerRadius, CursorIcon, Key, Modifiers, PointerButton, Rect,
    Role, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};
use image::GrayImage;
use image::imageops::FilterType;

use super::colours::windows;
use super::drop::checkers;
use super::icons::{self, Icon};
use super::image_effects::job::Job;
use super::image_effects::{self, NOT_FOUND, not_kept, small_picture};
use super::open::Browsing;
use super::page_settings::{group, words};
use super::picture_view::PictureView;
use super::plain_window::{buttons, window as plain_window};
use super::publish_images::box_with_cancel;
use super::save::{Dialog, replace_file};
use super::shadow_settings::slider;
use super::{App, help};
use crate::editor::{EffectFile, grey_png};
use crate::gallery;
use crate::model::ItemId;

mod brush;

use brush::Brush;

/// The window's size at first.
const WINDOW: Vec2 = vec2(720.0, 620.0);
/// The largest brush, in pixels of the picture.
const MOST_SIZE: i32 = 500;
/// The brush preview's side.
const SAMPLE: f32 = 78.0;
/// The name Save offers.
const FILE: &str = "eraser.png";
/// What is over the erased part while Preview is not ticked.
const ERASED: [u8; 3] = [230, 30, 30];

/// What a file is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// A new file, to save an eraser in.
    Save,
    /// A file to load one from.
    Load,
}

/// What the Eraser window works with.
#[derive(Debug, Clone)]
pub struct Eraser {
    /// Asks for a file with this file window, starting in this folder.
    pub browse: fn(rfd::AsyncFileDialog, Wanted, Option<&Path>) -> Browsing,
    /// The file window's answer, while it is open.
    browsing: Option<Browsing>,
}

impl Default for Eraser {
    fn default() -> Eraser {
        Eraser { browse: ask_system, browsing: None }
    }
}

fn ask_system(dialog: rfd::AsyncFileDialog, wanted: Wanted, folder: Option<&Path>) -> Browsing {
    let mut dialog = dialog;
    if let Some(folder) = folder.filter(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    match wanted {
        Wanted::Save => {
            let dialog = dialog.set_title("Save Eraser").set_file_name(FILE);
            Browsing::wait_for(dialog.add_filter("PNG pictures (*.png)", &["png"]).save_file())
        }
        Wanted::Load => {
            let kinds = ["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff"];
            let dialog = dialog.set_title("Load Eraser").add_filter("Pictures", &kinds);
            Browsing::wait_for(dialog.add_filter("All files (*.*)", &["*"]).pick_file())
        }
    }
}

/// A picture that was opened, and its eraser's mask, of the same size.
struct Opened {
    size: (u32, u32),
    small: ColorImage,
    mask: GrayImage,
}

/// What the window waits for.
#[derive(Debug, Clone, PartialEq)]
enum Doing {
    Open(Job<Opened>),
    /// The system's file window is open.
    Pick(Wanted),
    Load(Job<GrayImage>),
    Save(Job<()>),
    Keep(Job<EffectFile>),
}

/// A picture on the graphics card.
#[derive(Clone, PartialEq)]
struct Drawn(TextureHandle);

impl std::fmt::Debug for Drawn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Drawn")
    }
}

/// The picture that is worked on.
#[derive(Debug, Clone, PartialEq)]
struct Canvas {
    /// The picture's own size, and the mask's.
    size: (u32, u32),
    /// The picture as the object shows its colours, no larger than the window needs.
    small: Arc<ColorImage>,
    mask: Arc<GrayImage>,
    /// `small` with the mask on it.
    drawn: Drawn,
}

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Window {
    item: ItemId,
    /// Whether the object shows its picture mirrored: left to right, top to bottom.
    flips: (bool, bool),
    canvas: Option<Canvas>,
    /// The brush erases; else it brings back.
    erase: bool,
    brush: Brush,
    /// The brush as its preview shows it, and which one that is.
    sample: Option<(Brush, Drawn)>,
    /// Whether the erased part is not shown at all; else it is shown under red.
    preview: bool,
    /// Shared, as the mask is: the open window is copied for every frame.
    stroke: Option<Arc<brush::Stroke>>,
    /// Whether anything was done to the mask.
    changed: bool,
    doing: Option<Doing>,
    size: Vec2,
}

/// Effects > Eraser.
pub(super) fn open(app: &mut App) {
    app.editor.end_drag();
    let Some(id) = app.editor.effect_target() else { return };
    let Some(look) = app.editor.page.get(id).map(|item| &item.look) else { return };
    let window = Window {
        item: id,
        flips: (look.flip_x, look.flip_y),
        canvas: None,
        erase: true,
        brush: Brush::default(),
        sample: None,
        preview: true,
        stroke: None,
        changed: false,
        doing: None,
        size: WINDOW,
    };
    app.save.show(Dialog::Eraser(Box::new(window)));
}

/// The mask in this file, stretched to this size.
pub(super) fn read_mask(
    file: &Path,
    invert: bool,
    (width, height): (u32, u32),
) -> Result<GrayImage, String> {
    let picture = gallery::open_picture(file).map_err(|why| why.to_string())?;
    let mut mask = if picture.color().has_alpha() {
        let grey = picture.to_luma_alpha8();
        GrayImage::from_fn(grey.width(), grey.height(), |x, y| {
            let [light, solid] = grey.get_pixel(x, y).0;
            image::Luma([(u16::from(light) * u16::from(solid) / 255) as u8])
        })
    } else {
        picture.into_luma8()
    };
    if invert {
        image::imageops::invert(&mut mask);
    }
    if mask.dimensions() != (width, height) {
        mask = image::imageops::resize(&mask, width, height, FilterType::Triangle);
    }
    Ok(mask)
}

/// The file of the mask an item has, and whether it is inverted.
pub(super) fn mask_file(app: &App, item: ItemId) -> Option<(PathBuf, bool)> {
    let mask = app.editor.page.get(item)?.look.eraser.as_ref()?;
    // One that is not found erases nothing on the page, either.
    Some((app.editor.images.resolve(&mask.source)?, mask.invert))
}

/// A mask that erases nothing.
fn all_kept((width, height): (u32, u32)) -> GrayImage {
    GrayImage::from_pixel(width, height, image::Luma([255]))
}

impl Canvas {
    fn new(ctx: &egui::Context, opened: Opened, preview: bool) -> Canvas {
        let Opened { size, small, mask } = opened;
        let texture = ctx.load_texture("eraser", small.clone(), TextureOptions::LINEAR);
        let (small, mask, drawn) = (Arc::new(small), Arc::new(mask), Drawn(texture));
        let mut canvas = Canvas { size, small, mask, drawn };
        canvas.draw_all(preview);
        canvas
    }

    fn draw_all(&mut self, preview: bool) {
        let whole = vec2(self.size.0 as f32, self.size.1 as f32);
        self.draw_part(Rect::from_min_size(egui::Pos2::ZERO, whole), preview);
    }

    /// Draw this part anew, in pixels of the picture.
    fn draw_part(&mut self, part: Rect, preview: bool) {
        let [across, down] = self.small.resolution();
        let (width, height) = self.size;
        let scale = vec2(across as f32 / width as f32, down as f32 / height as f32);
        let from = (part.min.to_vec2() * scale).floor();
        let to = (part.max.to_vec2() * scale).ceil();
        let (left, top) = (from.x.max(0.0) as usize, from.y.max(0.0) as usize);
        let (right, bottom) = ((to.x as usize).min(across), (to.y as usize).min(down));
        if left >= right || top >= bottom {
            return;
        }
        let own = |at: usize, small: usize, own: u32| {
            ((at as u64 * 2 + 1) * u64::from(own) / (small as u64 * 2)) as u32
        };
        let mut pixels = Vec::with_capacity((right - left) * (bottom - top));
        for y in top..bottom {
            for x in left..right {
                let keep = self.mask.get_pixel(own(x, across, width), own(y, down, height))[0];
                let colour = self.small.pixels()[y * across + x];
                pixels.push(if preview {
                    colour.gamma_multiply_u8(keep)
                } else {
                    let [r, g, b] = ERASED;
                    let over = ((255 - u16::from(keep)) * 3 / 5) as u8;
                    colour.blend(Color32::from_rgba_unmultiplied(r, g, b, over))
                });
            }
        }
        let picture = ColorImage::new([right - left, bottom - top], pixels);
        self.drawn.0.set_partial([left, top], picture, TextureOptions::LINEAR);
    }
}

impl Window {
    /// Work with this mask from now on.
    fn use_mask(&mut self, mask: GrayImage) {
        if let Some(canvas) = &mut self.canvas {
            canvas.mask = Arc::new(mask);
            canvas.draw_all(self.preview);
            self.changed = true;
        }
    }
}

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Pick(Wanted),
    Reset,
    Ok,
    Cancel,
    Help,
}

/// Show the window and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut window: Box<Window>, fresh: bool) {
    if window.canvas.is_none() && window.doing.is_none() {
        let Some(file) = app.editor.picture_file(window.item) else {
            ctx.request_repaint();
            return app.save.notice(NOT_FOUND, None);
        };
        window.doing = Some(Doing::Open(start_open(app, ctx, window.item, file)));
    }
    if let Some(Doing::Pick(wanted)) = window.doing {
        return pick(app, ctx, window, wanted, fresh);
    }
    if let Err((why, back)) = take_done(app, ctx, &mut window) {
        ctx.request_repaint();
        return app.save.notice(&why, back.then_some(Dialog::Eraser(window)));
    }
    if !app.save.is_open() {
        // What was made is on the page now.
        ctx.request_repaint();
        return;
    }
    // The copy that is kept goes first: a mask that two hold is copied whole for every move of the
    // brush, which is slow on a large picture.
    app.save.close();
    let answer = draw(ctx, &mut window, true, fresh);
    if answer.is_some() {
        ctx.request_repaint();
    }
    match answer {
        Some(Answer::Pick(wanted)) => {
            let folder = app.publishing.pictures.as_deref();
            app.eraser.browsing =
                Some((app.eraser.browse)(app.file_window.clone(), wanted, folder));
            window.doing = Some(Doing::Pick(wanted));
            return app.save.show(Dialog::Eraser(window));
        }
        Some(Answer::Reset) => {
            if let Some(size) = window.canvas.as_ref().map(|canvas| canvas.size) {
                window.use_mask(all_kept(size));
            }
        }
        Some(Answer::Ok) => match keep_mask(app, ctx, &window) {
            Ok(Some(job)) => window.doing = Some(Doing::Keep(job)),
            Ok(None) => return app.save.close(),
            Err(why) => {
                return app.save.notice(&not_kept(&why), Some(Dialog::Eraser(window)));
            }
        },
        Some(Answer::Cancel) => return app.save.close(),
        Some(Answer::Help) => help::open_topic(app, "Eraser"),
        None => {}
    }
    app.save.keep(Dialog::Eraser(window));
}

fn start_open(app: &App, ctx: &egui::Context, item: ItemId, file: PathBuf) -> Job<Opened> {
    let look = app.editor.page.get(item).map(|item| item.look.clone()).unwrap_or_default();
    let eraser = mask_file(app, item);
    Job::start(ctx, move || {
        let picture = image_effects::read(&file)?;
        let size = picture.dimensions();
        let mask = eraser.and_then(|(file, invert)| read_mask(&file, invert, size).ok());
        let mask = mask.unwrap_or_else(|| all_kept(size));
        Ok(Opened { size, small: small_picture(&picture, &look.adjust), mask })
    })
}

/// Start to write the mask to a file of the scrapbook. `None` when that is not needed: nothing was
/// done, or nothing is erased.
fn keep_mask(
    app: &mut App,
    ctx: &egui::Context,
    window: &Window,
) -> Result<Option<Job<EffectFile>>, String> {
    let Some(canvas) = window.canvas.as_ref().filter(|_| window.changed) else { return Ok(None) };
    if canvas.mask.as_raw().iter().all(|keep| *keep == 255) {
        app.editor.use_eraser(window.item, None);
        return Ok(None);
    }
    let mut file = app.editor.eraser_file(&app.effects.waiting)?;
    let mask = canvas.mask.clone();
    Ok(Some(Job::start(ctx, move || {
        file.write_mask(&mask)?;
        Ok(file)
    })))
}

/// Take what the work gave, if it is done. Once the mask is kept the window is closed. An error
/// says what to tell, and whether the window can go on.
fn take_done(
    app: &mut App,
    ctx: &egui::Context,
    window: &mut Window,
) -> Result<(), (String, bool)> {
    let done = match window.doing.clone() {
        None | Some(Doing::Pick(_)) => return Ok(()),
        Some(Doing::Open(job)) => job.take().map(|done| {
            let why = |why| (format!("The picture could not be opened.\n{why}"), false);
            window.canvas = Some(Canvas::new(ctx, done.map_err(why)?, window.preview));
            Ok(())
        }),
        Some(Doing::Load(job)) => job.take().map(|done| {
            let why = |why| (format!("The eraser could not be loaded.\n{why}"), true);
            window.use_mask(done.map_err(why)?);
            Ok(())
        }),
        Some(Doing::Save(job)) => job.take().map(|done| {
            done.map_err(|why| (format!("The eraser could not be saved.\n{why}"), true))
        }),
        Some(Doing::Keep(job)) => job.take().map(|done| {
            let file = done.map_err(|why| (not_kept(&why), true))?;
            app.editor.use_eraser(window.item, Some(file));
            app.save.close();
            Ok(())
        }),
    };
    if done.is_some() {
        window.doing = None;
    }
    done.unwrap_or(Ok(()))
}

/// Wait for the system's file window, then save or load the mask.
fn pick(app: &mut App, ctx: &egui::Context, mut window: Box<Window>, wanted: Wanted, fresh: bool) {
    behind(ctx, &window);
    let mut answer = app.eraser.browsing.as_ref().map_or(Some(None), Browsing::answer);
    if answer.is_none() {
        ctx.request_repaint_after(Duration::from_millis(100));
        let (title, text) = match wanted {
            Wanted::Save => ("Save Eraser", "Pick a place and a name in the file window."),
            Wanted::Load => ("Load Eraser", "Pick a picture in the file window."),
        };
        if box_with_cancel(ctx, title, fresh, |ui| drop(ui.label(words(text)))) {
            answer = Some(None);
        }
    }
    let Some(file) = answer else { return app.save.keep(Dialog::Eraser(window)) };
    app.eraser.browsing = None;
    window.doing = None;
    ctx.request_repaint();
    if let (Some(file), Some(canvas)) = (file, &window.canvas) {
        let (size, mask) = (canvas.size, canvas.mask.clone());
        window.doing = Some(match wanted {
            Wanted::Load => Doing::Load(Job::start(ctx, move || read_mask(&file, false, size))),
            Wanted::Save => Doing::Save(Job::start(ctx, move || save_mask(file, &mask))),
        });
    }
    app.save.show(Dialog::Eraser(window));
}

/// Write the mask to the file that was picked. The file window asked whether that may be replaced,
/// but not when the name had no ending.
fn save_mask(mut file: PathBuf, mask: &GrayImage) -> Result<(), String> {
    if !file.extension().is_some_and(|end| end.eq_ignore_ascii_case("png")) {
        file.as_mut_os_string().push(".png");
        if file.exists() {
            return Err(format!("This file already exists:\n{}", file.display()));
        }
    }
    replace_file(&file, &grey_png(mask)?).map_err(|why| format!("{}: {why}", file.display()))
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
    let answer = plain_window(ctx, "Eraser", window.size, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 37.0);
        let (above, brush) = above.split_top_bottom_at_y(above.bottom() - 122.0);
        let (picture, tools) = above.split_top_bottom_at_y(above.bottom() - 38.0);
        canvas(ui, picture, window);
        let mut answer = None;
        ui.scope_builder(UiBuilder::new().max_rect(tools.shrink2(vec2(0.0, 6.0))), |ui| {
            answer = tool_row(ui, window);
        });
        ui.scope_builder(UiBuilder::new().max_rect(brush), |ui| brush_settings(ui, window));
        let foot = foot.with_min_y(foot.bottom() - 26.0);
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

/// The picture on checkers, and the strokes made on it.
fn canvas(ui: &mut Ui, at: Rect, window: &mut Window) {
    checkers(ui.painter(), at);
    let response = ui.interact(at, ui.scope_id().with("picture"), Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, "Picture"));
    let ready = window.doing.is_none();
    if let Some(canvas) = &mut window.canvas {
        let view = PictureView::fit(at.shrink(8.0), canvas.size, window.flips);
        let down = response.is_pointer_button_down_on();
        // The button may go up in the frame of the last move, or in the one it went down in.
        let up = response.drag_stopped() || response.clicked_by(PointerButton::Primary);
        if let (true, Some(to)) = ((down || up) && ready, response.interact_pointer_pos()) {
            // Where the button went down: the pointer may have gone on since.
            let from = ui.input(|input| input.pointer.press_origin()).unwrap_or(to);
            let stroke = window.stroke.get_or_insert_with(|| {
                let from = view.in_picture(from);
                Arc::new(brush::Stroke::new(&canvas.mask, window.brush, window.erase, from))
            });
            let part =
                Arc::make_mut(stroke).go_to(Arc::make_mut(&mut canvas.mask), view.in_picture(to));
            canvas.draw_part(part, window.preview);
            window.changed = true;
        }
        if !down {
            window.stroke = None;
        }
        view.draw(ui.painter(), canvas.drawn.0.id());
        if let Some(over) = response.hover_pos().filter(|_| ready) {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            brush_edge(ui, at, over, window.brush, view.scale());
        }
    }
    let edge = Stroke::new(1.0, windows::of(ui.ctx()).edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
    if window.doing.as_ref().is_some_and(|doing| !matches!(doing, Doing::Pick(_))) {
        image_effects::working(ui, at);
    }
}

/// The brush's outline where the pointer is, seen on dark and on light.
fn brush_edge(ui: &Ui, inside: Rect, at: egui::Pos2, brush: Brush, scale: f32) {
    let painter = ui.painter().with_clip_rect(inside);
    let half = brush.size as f32 / 2.0 * scale;
    for (out, colour) in [(0.0, Color32::BLACK), (1.0, Color32::WHITE)] {
        let edge = Stroke::new(1.0, colour);
        if brush.round {
            painter.circle_stroke(at, half + out, edge);
        } else {
            let square = Rect::from_center_size(at, Vec2::splat(half + out) * 2.0);
            painter.rect_stroke(square, CornerRadius::ZERO, edge, StrokeKind::Middle);
        }
    }
}

/// The tools, Preview, and Save, Load and Reset.
fn tool_row(ui: &mut Ui, window: &mut Window) -> Option<Answer> {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (erase, name, icon) in
            [(true, "Erase", icons::eraser as Icon), (false, "Un-Erase", icons::un_erase)]
        {
            if tool(ui, name, icon, window.erase == erase) {
                window.erase = erase;
            }
        }
        ui.add_space(10.0);
        for (round, name, icon) in [
            (true, "Round brush", icons::round_brush as Icon),
            (false, "Square brush", icons::square_brush),
        ] {
            if tool(ui, name, icon, window.brush.round == round) {
                window.brush.round = round;
            }
        }
        ui.add_space(12.0);
        if ui.checkbox(&mut window.preview, words("Preview")).changed()
            && let Some(canvas) = &mut window.canvas
        {
            canvas.draw_all(window.preview);
        }
        let left = ui.available_width() - 3.0 * 76.0 - 2.0 * 8.0;
        ui.add_space(left.max(8.0) - 4.0);
        ui.spacing_mut().item_spacing.x = 8.0;
        let ready = window.doing.is_none() && window.canvas.is_some();
        let mut answer = None;
        for (name, does) in [
            ("Save", Answer::Pick(Wanted::Save)),
            ("Load", Answer::Pick(Wanted::Load)),
            ("Reset", Answer::Reset),
        ] {
            let button = Button::new(name).min_size(vec2(76.0, 26.0));
            if ui.add_enabled(ready, button).clicked() {
                answer = Some(does);
            }
        }
        answer
    })
    .inner
}

/// One tool's button. Returns whether it was clicked.
fn tool(ui: &mut Ui, name: &str, icon: Icon, picked: bool) -> bool {
    let button = Button::selectable(picked, "").min_size(vec2(28.0, 26.0));
    let response = ui.add(button).on_hover_text(name);
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, picked, name));
    let at = Rect::from_center_size(response.rect.center(), Vec2::splat(icons::SIZE));
    icons::draw(ui.painter(), at, icon, true);
    if picked {
        let edge = Stroke::new(1.0, windows::of(ui.ctx()).edge);
        ui.painter().rect_stroke(response.rect, CornerRadius::same(2), edge, StrokeKind::Inside);
    }
    response.clicked()
}

/// The brush's settings, and what it looks like.
fn brush_settings(ui: &mut Ui, window: &mut Window) {
    group(ui, "Brush:", |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(330.0);
                let Brush { size, softness, transparency, .. } = &mut window.brush;
                for (name, value, range, unit) in [
                    ("Size:", size, 1..=MOST_SIZE, " px"),
                    ("Softness:", softness, 0..=100, " %"),
                    ("Transparency:", transparency, 0..=100, " %"),
                ] {
                    if let Some(set) = slider(ui, name, *value as i32, range, unit) {
                        *value = set as u32;
                    }
                }
            });
            let (at, response) = ui.allocate_exact_size(Vec2::splat(SAMPLE), Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, "Brush preview"));
            sample(ui, at, window);
        });
    });
}

/// The brush in its own size, or as large as fits: the darker, the more it erases.
fn sample(ui: &Ui, at: Rect, window: &mut Window) {
    let brush = window.brush;
    if window.sample.as_ref().is_none_or(|(of, _)| *of != brush) {
        let side = SAMPLE as usize * 2;
        let pixel = (1.0 / side as f32) * (brush.size as f32 + 2.0).max(SAMPLE);
        let picture = ColorImage::from_gray_iter(
            [side, side],
            (0..side * side).map(|i| {
                let off = vec2((i % side) as f32, (i / side) as f32) + Vec2::splat(0.5);
                let does = brush.touch((off - Vec2::splat(side as f32 / 2.0)) * pixel);
                (255.0 * (1.0 - does)).round() as u8
            }),
        );
        let texture = ui.ctx().load_texture("eraser brush", picture, TextureOptions::LINEAR);
        window.sample = Some((brush, Drawn(texture)));
    }
    if let Some((_, Drawn(texture))) = &window.sample {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(texture.id(), at, whole, Color32::WHITE);
    }
    let edge = Stroke::new(1.0, windows::of(ui.ctx()).edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
}
