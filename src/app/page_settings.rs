//! Page > Settings: the page's background (colour, picture, tiling, transparency) and its size
//! (presets, width, height, units, resolution), changed together as one step to undo.
//!
//! What the original does, and where this differs, is in `research/page-settings.md`.

use std::path::{Path, PathBuf};

use egui::{
    Color32, ComboBox, CornerRadius, Frame, Grid, Id, Key, Margin, Mesh, Modifiers, Rect, Response,
    RichText, Role, Sense, Shape, Slider, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, WidgetInfo,
    pos2, vec2,
};

use super::open::Picture;
use super::page_dialogs::{self, PageDialog};
use super::picture_properties::preview::Preview;
use super::plain_window::{buttons, window as plain_window};
use super::preferences::BlankPage;
use super::save::{self, Dialog, Sign};
use super::{App, colour_button, colours, drop, help, picture_picker};
use crate::editor::{BackgroundPicture, PageSettings};
use crate::gallery;
use crate::model::{CM_PER_INCH, Paper, Resolution, Rgba, SizeUnit, stated_length};
use crate::page_render::PLACEHOLDER;

const WINDOW: egui::Vec2 = vec2(400.0, 446.0);
/// How high the preview is.
const PREVIEW: f32 = 170.0;
/// The longest side a page can be given, in pixels.
const MOST_PIXELS: f64 = 30_000.0;
/// The finest resolution a page can be given, in pixels per inch.
const MOST_DPI: f64 = 2400.0;
/// A tile is not drawn smaller than this in the preview, in points: it would be a blur.
const LEAST_TILE: f32 = 3.0;

/// The page sizes to pick from, by name: our own 4K, then the original's, which are all in inches
/// at 200 pixels per inch. After them the list has Custom, for any other size.
pub const PRESETS: [(&str, BlankPage); 14] = [
    ("4K - Wide (3840 x 2160)", BlankPage::FOUR_K),
    ("Large Scrapbook - Square (12 x 12)", inches(12.0, 12.0)),
    ("Regular Scrapbook - Square (8 x 8)", inches(8.0, 8.0)),
    ("Brag Book - Square (6 x 6)", inches(6.0, 6.0)),
    ("Letter - Tall (8.5 x 11)", inches(8.5, 11.0)),
    ("Letter - Wide (11 x 8.5)", LETTER_WIDE),
    ("Large Photo - Tall (8 x 10)", inches(8.0, 10.0)),
    ("Large Photo - Wide (10 x 8 inches)", inches(10.0, 8.0)),
    ("Medium Photo - Tall (5 x 7)", inches(5.0, 7.0)),
    ("Medium Photo - Wide (7 x 5)", inches(7.0, 5.0)),
    ("Small Photo - Tall (4 x 6)", inches(4.0, 6.0)),
    ("Small Photo - Wide (6 x 4)", inches(6.0, 4.0)),
    ("Photo Card - Tall (4 x 8)", inches(4.0, 8.0)),
    ("Photo Card - Wide (8 x 4)", inches(8.0, 4.0)),
];
const LETTER_WIDE: BlankPage = inches(11.0, 8.5);

const fn inches(width: f64, height: f64) -> BlankPage {
    BlankPage { width, height, unit: SizeUnit::Inches, resolution: Resolution::per_inch(200.0) }
}

/// What the list says of a size that is none of them.
pub const CUSTOM: &str = "Custom";

const SIZE_UNITS: [(SizeUnit, &str); 3] = [
    (SizeUnit::Pixels, "Pixels"),
    (SizeUnit::Inches, "Inches"),
    (SizeUnit::Centimeters, "Centimeters"),
];
/// The resolution's units: whether it is per centimetre.
const RESOLUTION_UNITS: [(bool, &str); 2] = [(false, "Pixels/Inch"), (true, "Pixels/Centimeter")];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Background,
    Size,
}

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Settings {
    tab: Tab,
    colour: Rgba,
    picture: Option<BackgroundPicture>,
    /// That picture's file, when it is found, and its width and height in pixels.
    file: Option<(PathBuf, (u32, u32))>,
    /// Reads a picture that was just picked, beside the window, for the page to get at OK.
    reader: Option<Preview>,
    /// OK was pressed, and that picture is still being read: whether what is on the page is to fit
    /// its new size.
    waiting: Option<bool>,
    /// Whether the picture is shown.
    shown: bool,
    tiled: bool,
    /// Percent.
    transparency: u8,
    /// The transparency the page had, and how solid that is to the last bit.
    had: (u8, f64),
    size: SizeFields,
    /// The size the page had: it may stay, even one that could not be given.
    had_size: SizeFields,
}

/// The Size tab's fields, as typed. Preferences has the same for new scrapbooks.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct SizeFields {
    width: String,
    height: String,
    unit: SizeUnit,
    resolution: String,
    per_cm: bool,
}

/// A number above zero, typed with a point or a comma.
pub(super) fn number(text: &str) -> Option<f64> {
    let number: f64 = text.trim().replace(',', ".").parse().ok()?;
    (number.is_finite() && number > 0.0).then_some(number)
}

impl SizeFields {
    /// The fields with this size in them.
    pub(super) fn of_blank(page: &BlankPage) -> SizeFields {
        SizeFields {
            width: page.width.to_string(),
            height: page.height.to_string(),
            unit: page.unit,
            resolution: page.resolution.pixels.to_string(),
            per_cm: page.resolution.per_cm,
        }
    }

    /// The size typed; what is wrong with it when it is none.
    pub(super) fn blank(&self) -> Result<BlankPage, String> {
        if let Some(wrong) = self.wrong() {
            return Err(wrong);
        }
        let sides = number(&self.width).zip(number(&self.height)).zip(self.resolution());
        let ((width, height), resolution) = sides.ok_or("Enter a width and a height.")?;
        Ok(BlankPage { width, height, unit: self.unit, resolution })
    }

    fn resolution(&self) -> Option<Resolution> {
        let resolution = Resolution { pixels: number(&self.resolution)?, per_cm: self.per_cm };
        (resolution.dpi() > 0.0).then_some(resolution)
    }

    /// The width and height in pixels, whole ones.
    fn pixels(&self) -> Option<(f64, f64)> {
        let per_unit = self.unit.pixels(self.resolution()?);
        let side = |text: &str| {
            let pixels = (number(text)? * per_unit).round();
            (pixels >= 1.0).then_some(pixels)
        };
        Some((side(&self.width)?, side(&self.height)?))
    }

    /// What is wrong with what was typed, if anything.
    fn wrong(&self) -> Option<String> {
        let fine = |one: Resolution| (1.0..=MOST_DPI).contains(&one.dpi());
        if !self.resolution().is_some_and(fine) {
            return Some(format!("Enter a resolution of 1 to {MOST_DPI} pixels per inch."));
        }
        let text = format!("Enter a width and a height of 1 to {MOST_PIXELS} pixels.");
        let small = |(width, height): (f64, f64)| width.max(height) <= MOST_PIXELS;
        (!self.pixels().is_some_and(small)).then_some(text)
    }

    /// Give the same size in this unit.
    fn use_unit(&mut self, unit: SizeUnit) {
        if let Some(((width, height), resolution)) = self.pixels().zip(self.resolution()) {
            let per_unit = unit.pixels(resolution);
            self.width = stated_length(width, per_unit).to_string();
            self.height = stated_length(height, per_unit).to_string();
        }
        self.unit = unit;
    }

    /// Give the same resolution per centimetre or per inch, to two decimals as the original does.
    fn use_per_cm(&mut self, per_cm: bool) {
        if let Some(now) = number(&self.resolution).filter(|_| per_cm != self.per_cm) {
            let new = if per_cm { now / CM_PER_INCH } else { now * CM_PER_INCH };
            self.resolution = ((new * 100.0).round() / 100.0).to_string();
        }
        self.per_cm = per_cm;
    }

    /// The place in [`PRESETS`] of the size that is set. Letter - Wide has its name at 400 pixels per
    /// inch too: a blank scrapbook started with that for a while.
    fn preset(&self) -> Option<usize> {
        let mut size = self.blank().ok()?;
        if size == (BlankPage { resolution: Resolution::per_inch(400.0), ..LETTER_WIDE }) {
            size = LETTER_WIDE;
        }
        PRESETS.iter().position(|(_, one)| *one == size)
    }
}

impl Settings {
    /// The settings the page shown has.
    fn of_page(app: &App) -> Settings {
        let (page, look) = (&app.editor.page, &app.editor.page.background_look);
        let (own, shown) = match &page.background {
            Paper::Image(source) => (Some(source), true),
            Paper::Solid(_) => (look.turned_off.as_ref(), false),
        };
        let own = own.filter(|source| !source.is_empty()).cloned();
        let found = own.as_ref().and_then(|source| app.editor.images.resolve(source));
        let (width, height) = app.editor.page_pixels();
        let per_unit = page.size_unit.pixels(page.resolution);
        let size = SizeFields {
            width: stated_length(width, per_unit).to_string(),
            height: stated_length(height, per_unit).to_string(),
            unit: page.size_unit,
            resolution: page.resolution.pixels.to_string(),
            per_cm: page.resolution.per_cm,
        };
        let transparency = ((1.0 - look.opacity.clamp(0.0, 1.0)) * 100.0).round() as u8;
        Settings {
            tab: Tab::Background,
            colour: page.colour(),
            file: found.and_then(with_size),
            reader: None,
            waiting: None,
            shown: shown && own.is_some(),
            picture: own.map(BackgroundPicture::Own),
            tiled: page.background_tiled,
            transparency,
            had: (transparency, look.opacity),
            had_size: size.clone(),
            size,
        }
    }

    /// Show this picture file as the background. A large one is read beside the window, and OK tells
    /// when that fails. An error when the file is seen to be no picture before that.
    pub(super) fn use_file(&mut self, ctx: &egui::Context, file: &Path) -> Result<(), String> {
        let (reader, size) = Preview::of_file(ctx, file)?;
        self.reader = Some(reader);
        self.picture = Some(BackgroundPicture::File(file.to_path_buf()));
        self.file = Some((file.to_path_buf(), size));
        self.shown = true;
        Ok(())
    }

    /// 1 is solid. As the original saves it: a whole number of 255ths, cut down.
    fn opacity(&self) -> f64 {
        if self.transparency == self.had.0 {
            return self.had.1;
        }
        f64::from(255 * (100 - u32::from(self.transparency.min(100))) / 100) / 255.0
    }

    /// What to give the page; `None` while a size typed is wrong.
    fn done(&self, fit: bool) -> Option<PageSettings> {
        Some(PageSettings {
            colour: self.colour,
            picture: self.picture.clone(),
            shown: self.shown,
            tiled: self.tiled,
            opacity: self.opacity(),
            pixels: self.size.pixels()?,
            size_unit: self.size.unit,
            resolution: self.size.resolution()?,
            fit,
        })
    }
}

fn with_size(file: PathBuf) -> Option<(PathBuf, (u32, u32))> {
    let size = gallery::picture_size(&file).ok()?;
    Some((file, size))
}

/// Page > Settings.
pub(super) fn settings(app: &mut App) {
    app.editor.end_drag();
    let settings = Settings::of_page(app);
    back_to(app, Box::new(settings));
}

/// Show the window as it was left, after one that was open over it.
pub(super) fn back_to(app: &mut App, settings: Box<Settings>) {
    page_dialogs::open(app, PageDialog::Settings(settings));
}

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ok,
    Cancel,
    Help,
    /// Pick the background picture.
    Select,
}

/// Show the window and do what is answered. Returns whether something was.
pub(super) fn show(
    app: &mut App,
    ctx: &egui::Context,
    mut settings: Box<Settings>,
    fresh: bool,
) -> bool {
    if let Some(fit) = settings.waiting {
        // As it was at OK. It can still be cancelled.
        ctx.set_cursor_icon(egui::CursorIcon::Progress);
        let cancelled =
            window(app, ctx, &mut settings.clone(), true, fresh) == Some(Answer::Cancel);
        if cancelled {
            app.save.close();
        } else {
            apply(app, ctx, settings, fit);
        }
        return cancelled;
    }
    let answer = window(app, ctx, &mut settings, true, fresh);
    match answer {
        Some(Answer::Ok) => {
            let changed = settings.size != settings.had_size;
            if let Some(wrong) = settings.size.wrong().filter(|_| changed) {
                settings.tab = Tab::Size;
                let back = Some(PageDialog::Settings(settings));
                page_dialogs::tell(app, crate::NAME, Sign::Warning, &wrong, back);
            } else if settings.size.pixels() != Some(app.editor.page_pixels())
                && !app.editor.page.is_empty()
            {
                page_dialogs::open(app, PageDialog::Fit(settings));
            } else {
                apply(app, ctx, settings, false);
            }
        }
        Some(Answer::Cancel) => app.save.close(),
        Some(Answer::Select) => picture_picker::background(app, settings),
        Some(Answer::Help) | None => {
            app.save.keep(Dialog::Page(PageDialog::Settings(settings)));
            if answer.is_some() {
                help::open_topic(app, "Page Settings");
            }
        }
    }
    answer.is_some()
}

/// Ask whether what is on the page is to fit its new size. Returns whether it was answered.
pub(super) fn show_fit(
    app: &mut App,
    ctx: &egui::Context,
    settings: Box<Settings>,
    fresh: bool,
) -> bool {
    let text = format!(
        "Would you like {} to change the layout of your objects to fit the new page size?",
        crate::NAME
    );
    let buttons = ["Yes", "No", "Cancel"];
    behind(app, ctx, &settings);
    let picked = save::message(ctx, crate::NAME, Sign::Question, &text, &buttons, fresh);
    match picked {
        None => {}
        Some(2) => back_to(app, settings),
        Some(picked) => apply(app, ctx, settings, picked == 0),
    }
    picked.is_some()
}

/// Give the page what is set, once its new background is read.
fn apply(app: &mut App, ctx: &egui::Context, mut settings: Box<Settings>, fit: bool) {
    let asked = settings.waiting.take().is_some();
    let Some(done) = settings.done(fit) else { return back_to(app, settings) };
    let read = match (&settings.picture, &settings.reader) {
        (Some(BackgroundPicture::File(file)), Some(reader)) => {
            let Some(read) = reader.whole(ctx, file, asked, &mut app.editor.images) else {
                settings.waiting = Some(fit);
                return app.save.keep(Dialog::Page(PageDialog::Settings(settings)));
            };
            Some(read)
        }
        _ => None,
    };
    ctx.request_repaint();
    let given = read.transpose().and_then(|read| app.editor.set_page_settings(done, read));
    match given {
        Ok(()) => app.save.close(),
        Err(why) => {
            let text = format!("The background image could not be used.\n{why}");
            let back = Some(PageDialog::Settings(settings));
            page_dialogs::tell(app, crate::NAME, Sign::Warning, &text, back);
        }
    }
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, settings: &Settings) {
    window(app, ctx, &mut settings.clone(), false, false);
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(
    app: &App,
    ctx: &egui::Context,
    settings: &mut Settings,
    live: bool,
    fresh: bool,
) -> Option<Answer> {
    // An open list or colour picker has its keys to itself.
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    // Enter on a focused button or checkbox is that one's.
    let free = ctx.memory(|memory| memory.focused()).is_none_or(|at| field_ids().contains(&at));
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    let answer = plain_window(ctx, "Page Settings", WINDOW, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 37.0);
        let mut answer = None;
        ui.scope_builder(UiBuilder::new().max_rect(above), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (tab, name) in [(Tab::Background, "Background"), (Tab::Size, "Size")] {
                    if tab_button(ui, name, settings.tab == tab).clicked() {
                        settings.tab = tab;
                    }
                }
            });
            ui.add_space(4.0);
            match settings.tab {
                Tab::Background => answer = background_tab(app, ui, settings),
                Tab::Size => size_tab(ui, &mut settings.size),
            }
        });
        let foot = foot.with_min_y(foot.bottom() - 26.0);
        let button = buttons(ui, foot, &["OK", "Cancel", "Help"]);
        button.map(|at| [Answer::Ok, Answer::Cancel, Answer::Help][at]).or(answer)
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    answer.or(key).filter(|_| live)
}

/// The words of a window: black, and light in Dark Mode. egui's strong colour is that in each look.
pub(super) fn words(text: &str) -> RichText {
    RichText::new(text).size(12.0).strong()
}

pub(super) fn tab_button(ui: &mut Ui, name: &str, shown: bool) -> Response {
    let button = egui::Button::selectable(shown, words(name)).min_size(vec2(84.0, 22.0));
    let response = ui.add(button);
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, shown, name));
    response
}

/// Some settings with a line round them and a title over them.
pub(super) fn group<T>(ui: &mut Ui, title: &str, contents: impl FnOnce(&mut Ui) -> T) -> T {
    ui.label(words(title));
    let edge = Stroke::new(1.0, colours::windows::of(ui.ctx()).edge);
    let frame = Frame::new().stroke(edge).inner_margin(Margin::same(9));
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        contents(ui)
    });
    shown.inner
}

fn background_tab(app: &App, ui: &mut Ui, settings: &mut Settings) -> Option<Answer> {
    ui.label(words("Preview"));
    let size = vec2(ui.available_width(), PREVIEW);
    let (at, _) = ui.allocate_exact_size(size, Sense::hover());
    preview(app, ui, at, settings);
    ui.add_space(4.0);
    let mut answer = None;
    group(ui, "Background", |ui| {
        ui.horizontal(|ui| {
            ui.label(words("Background color:"));
            let was = settings.colour;
            let mut rgb = [was.r, was.g, was.b];
            colour_button::show(ui, "Background color", &mut rgb);
            let [r, g, b] = rgb;
            settings.colour = Rgba { r, g, b, ..was };
        });
        ui.horizontal(|ui| {
            let ticked = ui.checkbox(&mut settings.shown, words("Background image")).changed();
            if ui.button("Select...").clicked() {
                answer = Some(Answer::Select);
            } else if ticked && settings.shown && settings.picture.is_none() {
                // There is none yet: ask which. It is ticked once one is picked.
                settings.shown = false;
                answer = Some(Answer::Select);
            }
        });
        ui.add_enabled_ui(settings.shown, |ui| {
            ui.checkbox(&mut settings.tiled, words("Tile image"));
            ui.horizontal(|ui| {
                let label = ui.label(words("Transparency:"));
                ui.spacing_mut().slider_width = 170.0;
                let slider = Slider::new(&mut settings.transparency, 0..=100);
                ui.add(slider).labelled_by(label.id);
            });
        });
    });
    answer
}

/// Draw the page's background, as small as fits here.
fn preview(app: &App, ui: &Ui, at: Rect, settings: &Settings) {
    let painter = ui.painter_at(at);
    drop::checkers(&painter, at);
    let (width, height) = settings.size.pixels().unwrap_or(app.editor.page_pixels());
    let (width, height) = (width as f32, height as f32);
    let room = at.shrink(7.0);
    // Points per page pixel.
    let scale = (room.width() / width).min(room.height() / height);
    let page = Rect::from_center_size(at.center(), vec2(width, height) * scale);
    let painter = painter.with_clip_rect(page.intersect(painter.clip_rect()));
    let Rgba { r, g, b, a } = settings.colour;
    let colour = Color32::from_rgba_unmultiplied(r, g, b, a);
    painter.rect_filled(page, CornerRadius::ZERO, colour);
    if settings.shown {
        let opacity = settings.opacity() as f32;
        let file = settings.file.as_ref();
        let picture = file.map(|(file, _)| app.pictures.loader.get(ui.ctx(), file, 280));
        match picture.zip(file) {
            Some((Picture::Shown(texture), (_, own))) => {
                let tile = vec2(own.0 as f32, own.1 as f32) * scale;
                let tile = if settings.tiled { tile } else { page.size() };
                let mesh = tiles(texture.id(), page, tile, Color32::WHITE.gamma_multiply(opacity));
                painter.add(Shape::mesh(mesh));
            }
            Some((Picture::NotRead, _)) => {}
            Some((Picture::Missing, _)) | None => {
                let [r, g, b, _] = PLACEHOLDER;
                let fill = Color32::from_rgb(r, g, b).gamma_multiply(opacity);
                painter.rect_filled(page, CornerRadius::ZERO, fill);
            }
        }
    }
    let edge = Stroke::new(1.0, colours::windows::of(ui.ctx()).preview_edge);
    ui.painter().rect_stroke(page, CornerRadius::ZERO, edge, StrokeKind::Outside);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
}

/// A picture repeated over the page from its top-left corner, each this large.
fn tiles(texture: egui::TextureId, page: Rect, tile: egui::Vec2, tint: Color32) -> Mesh {
    let tile = tile.max(vec2(LEAST_TILE, LEAST_TILE));
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let mut mesh = Mesh::with_texture(texture);
    // Less a little: rounding is no reason for one more row.
    let count = |page: f32, tile: f32| (page / tile - 1e-3).ceil().max(1.0) as usize;
    for down in 0..count(page.height(), tile.y) {
        for across in 0..count(page.width(), tile.x) {
            let corner = page.min + vec2(across as f32, down as f32) * tile;
            mesh.add_rect_with_uv(Rect::from_min_size(corner, tile), whole, tint);
        }
    }
    mesh
}

/// The ids of the fields to type in: width, height and resolution.
pub(super) fn field_ids() -> [Id; 3] {
    ["width", "height", "resolution"].map(|name| Id::unique(("page settings", name)))
}

pub(super) fn size_tab(ui: &mut Ui, size: &mut SizeFields) {
    let [width_id, height_id, resolution_id] = field_ids();
    group(ui, "Page Size", |ui| {
        Grid::new("page size").num_columns(2).spacing(vec2(10.0, 9.0)).show(ui, |ui| {
            let preset = size.preset();
            let named = preset.map_or(CUSTOM, |at| PRESETS[at].0);
            if let Some(picked) = list(ui, "Presets:", 235.0, named, |ui| {
                let mut picked = None;
                for (at, one) in PRESETS.iter().enumerate() {
                    if ui.selectable_label(preset == Some(at), one.0).clicked() {
                        picked = Some(SizeFields::of_blank(&one.1));
                    }
                }
                // Any size typed is one.
                let _ = ui.selectable_label(preset.is_none(), CUSTOM);
                picked
            }) {
                *size = picked;
            }
            field(ui, "Width:", width_id, &mut size.width);
            field(ui, "Height:", height_id, &mut size.height);
            if let Some(unit) = choice(ui, "Size units:", size.unit, &SIZE_UNITS) {
                size.use_unit(unit);
            }
            field(ui, "Resolution:", resolution_id, &mut size.resolution);
            let units = &RESOLUTION_UNITS;
            if let Some(per_cm) = choice(ui, "Resolution units:", size.per_cm, units) {
                size.use_per_cm(per_cm);
            }
        });
    });
}

/// A row with a field to type a number in.
fn field(ui: &mut Ui, name: &str, id: Id, text: &mut String) {
    let label = ui.label(words(name));
    ui.add(TextEdit::singleline(text).id(id).desired_width(90.0)).labelled_by(label.id);
    ui.end_row();
}

/// A row with a list to pick one of these from. Returns the one picked.
pub(super) fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    now: T,
    all: &[(T, &'static str)],
) -> Option<T> {
    let shown = all.iter().find(|(one, _)| *one == now).map_or("", |(_, name)| name);
    list(ui, name, 140.0, shown, |ui| {
        let mut picked = None;
        for (one, name) in all {
            if ui.selectable_label(*one == now, *name).clicked() {
                picked = Some(*one);
            }
        }
        picked
    })
}

/// A row with a list. Returns what `contents` gives while it is open.
fn list<T>(
    ui: &mut Ui,
    name: &str,
    width: f32,
    shown: &str,
    contents: impl FnOnce(&mut Ui) -> Option<T>,
) -> Option<T> {
    ui.label(words(name));
    let list = ComboBox::from_id_salt(name).selected_text(shown).width(width);
    // The presets and Custom, without scrolling.
    let list = list.height(360.0).show_ui(ui, contents);
    let info = || WidgetInfo::labeled(Role::ComboBox, true, format!("{name} {shown}"));
    list.response.widget_info(info);
    ui.end_row();
    list.inner.flatten()
}
