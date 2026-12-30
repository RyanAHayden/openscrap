//! Object > Properties of a photo, an embellishment and a paper scrap: the window that sets the crop,
//! the picture, its transparency, shape, shadow and colours, all in one step to undo. A new picture
//! goes through it before it is on the page.
//!
//! What the original does, and where this differs, is in `research/picture-properties.md`.

use std::path::{Path, PathBuf};

use egui::{Button, Key, Modifiers, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder};
use egui::{Color32, CornerRadius, Label, Layout, RichText, WidgetInfo, vec2};

use super::image_effects::NOT_FOUND;
use super::page_settings::{group, tab_button, words};
use super::picture_picker::{self, Picker};
use super::plain_window::{buttons, window as plain_window};
use super::save::Dialog;
use super::shadow_settings::{self, ShadowSettings, slider, solid, transparency};
use super::{App, colours, help, icons, text_properties};
use crate::editor::{Editor, PictureProperties, fitting_crop, new_picture_size};
use crate::model::{
    AdjustColour, Crop, ItemId, ItemKind, Mask, PATTERN_AS_IS, Paper, PictureLook, Shadow,
    ShadowStyle, Size,
};
use crate::page_render::{self, Picture};
use crate::project::PictureKind;

pub(super) mod crop;
mod pattern;
pub(super) mod preview;

use preview::first::Masks;
use preview::{ERASER, Preview, SHAPE, Shown};

const WINDOW: egui::Vec2 = vec2(400.0, 566.0);
/// How high the preview is.
const PREVIEW: f32 = 214.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Settings,
    Advanced,
}

/// What the window is of.
#[derive(Debug, Clone, PartialEq)]
enum Of {
    /// An object of the page.
    Item(ItemId),
    /// A new one, that shows this file.
    New(PathBuf),
}

/// The shape that is picked.
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    /// What the page calls it; `None` for a file that is not in the project yet.
    own: Option<String>,
    /// Its file, when it is found.
    file: Option<PathBuf>,
}

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Properties {
    of: Of,
    kind: PictureKind,
    tab: Tab,
    /// The frame's size in inches, for the crop in `base`.
    size: Size,
    base: Crop,
    /// It is pinned: its frame stays as it is.
    pinned: bool,
    /// The page is still reading the picture, beside the window.
    loading: bool,
    /// Why there is no picture, when the page's could not be read.
    unreadable: Option<&'static str>,
    /// The picture's own size; `None` while there is none, or it is not found.
    pixels: Option<(u32, u32)>,
    /// An empty photo frame.
    empty: bool,
    /// The file it is to show instead.
    changed: Option<PathBuf>,
    /// All but the shape of a photo or a paper scrap, which is in the next three.
    look: PictureLook,
    shape: Option<Shape>,
    shaped: bool,
    invert: bool,
    /// What the page's global shadows share.
    shared: ShadowStyle,
    /// Shadow Settings was answered.
    shadow_set: bool,
    /// Whether Crop is on.
    cropping: bool,
    keep_aspect: bool,
    drag: Option<crop::Drag>,
    preview: Preview,
    /// OK was pressed, and the new picture or shape is still being read.
    waiting: bool,
    /// The window a new picture was picked in, until that is read: it is back when that fails.
    picked_in: Option<Box<Picker>>,
    /// The Shadow Settings window, when it is open over this one.
    shadow: Option<ShadowSettings>,
}

fn title(kind: PictureKind) -> &'static str {
    match kind {
        PictureKind::Embellishment => "Embellishment Properties",
        PictureKind::PaperScrap => "Paper Scrap Properties",
        _ => "Photo Properties",
    }
}

fn frame_of_new(editor: &Editor, kind: PictureKind, (width, height): (u32, u32)) -> Size {
    let (picture, dpi) = ((f64::from(width), f64::from(height)), editor.page.dpi());
    let (width, height) = new_picture_size(kind, picture, editor.page_pixels());
    Size::new(width / dpi, height / dpi)
}

impl Properties {
    /// The properties an object of the page has. `None` when it is no picture.
    fn of_item(editor: &mut Editor, id: ItemId) -> Option<Properties> {
        let item = editor.page.get(id)?.clone();
        let kind = PictureKind::of(&item.kind)?;
        let source = match &item.kind {
            ItemKind::Photo { source }
            | ItemKind::Embellishment { source }
            | ItemKind::Paper { paper: Paper::Image(source) } => source.clone(),
            ItemKind::Paper { paper: Paper::Solid(_) } | ItemKind::Text(_) => return None,
        };
        let look = item.look;
        let preview = Preview::default();
        let find = |name: &str, mask: &Option<Mask>| {
            let file = editor.images.resolve(&mask.as_ref()?.source)?;
            preview.use_mask(name, &file);
            Some(file)
        };
        find(ERASER, &look.eraser);
        let file = find(SHAPE, &look.shape);
        let shape = look.shape.as_ref();
        let mut properties = Properties {
            of: Of::Item(id),
            kind,
            tab: Tab::Settings,
            size: item.placement.size,
            base: look.crop,
            pinned: editor.page.is_pinned(id),
            loading: true,
            unreadable: None,
            pixels: None,
            empty: source.is_empty(),
            changed: None,
            shaped: shape.is_some(),
            invert: shape.is_some_and(|shape| shape.invert),
            shape: shape.map(|shape| Shape { own: Some(shape.source.clone()), file }),
            look,
            shared: editor.page.global_shadow,
            shadow_set: false,
            cropping: false,
            keep_aspect: true,
            drag: None,
            preview,
            waiting: false,
            picked_in: None,
            shadow: None,
        };
        properties.take_picture(editor);
        Some(properties)
    }

    /// Get the object's picture from the page, unless that is still reading it: then it is asked
    /// for again in the next frame.
    fn take_picture(&mut self, editor: &mut Editor) {
        let Of::Item(id) = self.of else { return };
        let Some(item) = editor.page.get(id).filter(|_| self.loading) else { return };
        let known = |mask: &Option<Mask>| mask.as_ref().map(|mask| editor.images.known_mask(mask));
        // An embellishment is not cut by its shape.
        let shape = item.look.shape.clone().filter(|_| self.has_shape());
        let (shape_known, eraser_known) = (known(&shape), known(&item.look.eraser));
        // It is shown cut from the start.
        let cut_later = [&shape_known, &eraser_known].into_iter().any(|m| matches!(m, Some(None)));
        if editor.images.is_read_beside(item) || cut_later && editor.images.item_waits(id) {
            return;
        }
        let with = |known: Option<Option<Option<Picture>>>, mask: &Option<Mask>| {
            known.flatten().flatten().zip(mask.as_ref().map(|mask| mask.invert))
        };
        let masks = Masks {
            shape: with(shape_known, &shape),
            eraser: with(eraser_known, &item.look.eraser),
        };
        self.loading = false;
        let Some(source) = page_render::item_source(item).map(str::to_string) else { return };
        let file = editor.images.resolve(&source);
        match editor.images.get(&source) {
            Some(picture) => {
                self.pixels = Some(picture.own_size);
                self.preview.use_picture(&picture, file);
                self.preview.cut_first_by(masks);
            }
            None if file.is_none() => self.unreadable = Some(NOT_FOUND),
            None => self.unreadable = Some("The picture cannot be read."),
        }
    }

    /// What is said over the preview when it has no picture to show.
    fn says(&self) -> Option<&'static str> {
        let loading = self.loading || self.preview.read().is_none();
        if loading { Some("Loading the picture...") } else { self.unreadable }
    }

    /// The properties a new item of this kind starts with, its file picked in that window. An error
    /// when the file is no picture.
    fn of_new(
        editor: &Editor,
        ctx: &egui::Context,
        kind: PictureKind,
        file: &Path,
        picked_in: Box<Picker>,
    ) -> Result<Properties, String> {
        let (preview, own) = Preview::of_file(ctx, file)?;
        let shadow = Shadow { style: editor.page.global_shadow, ..Shadow::default() };
        Ok(Properties {
            of: Of::New(file.to_path_buf()),
            kind,
            tab: Tab::Settings,
            size: frame_of_new(editor, kind, own),
            base: Crop::WHOLE,
            pinned: false,
            loading: false,
            unreadable: None,
            pixels: Some(own),
            empty: false,
            changed: None,
            look: PictureLook { shadow, ..PictureLook::default() },
            shape: None,
            shaped: false,
            invert: false,
            shared: editor.page.global_shadow,
            shadow_set: false,
            cropping: false,
            keep_aspect: true,
            drag: None,
            preview,
            waiting: false,
            picked_in: Some(picked_in),
            shadow: None,
        })
    }

    /// Show this file's picture instead, picked in that window. Its middle part fills the frame; a
    /// paper scrap repeats it. An error when it is no picture.
    pub(super) fn change_picture(
        &mut self,
        editor: &Editor,
        ctx: &egui::Context,
        file: &Path,
        picked_in: Box<Picker>,
    ) -> Result<(), String> {
        // A preview of its own: the properties that `picked_in` goes back to keep the old one.
        let (preview, own) = Preview::of_file(ctx, file)?;
        self.preview = preview;
        self.picked_in = Some(picked_in);
        match &self.shape {
            Some(Shape { own: Some(_), file: Some(file) }) => self.preview.use_mask(SHAPE, file),
            Some(Shape { own: None, file: Some(file) }) => {
                // One that is gone or broken by now is told at OK.
                let _ = self.preview.use_shape(ctx, file);
            }
            _ => {}
        }
        if let Of::New(new) = &mut self.of {
            *new = file.to_path_buf();
            self.size = frame_of_new(editor, self.kind, own);
            self.look.crop = Crop::WHOLE;
        } else {
            self.changed = Some(file.to_path_buf());
            self.size = self.frame();
            if self.kind != PictureKind::PaperScrap {
                self.look.crop = fitting_crop((f64::from(own.0), f64::from(own.1)), self.size);
            }
        }
        self.base = self.look.crop;
        self.pixels = Some(own);
        (self.loading, self.unreadable) = (false, None);
        self.empty = false;
        self.cropping = false;
        // What was erased was of the other picture, and so was the pattern's place.
        self.look.eraser = None;
        self.look.pattern = PATTERN_AS_IS;
        Ok(())
    }

    /// Cut the picture by the shape in this file. An error when it is no picture.
    pub(super) fn use_shape(&mut self, ctx: &egui::Context, file: &Path) -> Result<(), String> {
        self.preview.use_shape(ctx, file)?;
        self.shape = Some(Shape { own: None, file: Some(file.to_path_buf()) });
        self.shaped = true;
        Ok(())
    }

    /// The frame's size, in inches. A crop to another shape takes the frame along, inside the one it
    /// had, so that the picture is not stretched by it.
    fn frame(&self) -> Size {
        let shape = |crop: Crop| crop.height / crop.width;
        let taller = shape(self.look.crop) / shape(self.base);
        let Size { width, height } = self.size;
        if self.pinned || !taller.is_finite() || taller <= 0.0 || (taller - 1.0).abs() < 1e-9 {
            self.size
        } else if taller > 1.0 {
            Size::new(width / taller, height)
        } else {
            Size::new(width, height * taller)
        }
    }

    /// The help's topic for the window on top: this one, or Shadow Settings over it.
    pub(super) fn help_topic(&self) -> &'static str {
        if self.shadow.is_some() { "Shadow Settings" } else { "Picture Properties" }
    }

    /// Whether the window has Custom shape. An embellishment's shape is kept, but never shown.
    fn has_shape(&self) -> bool {
        self.kind != PictureKind::Embellishment
    }

    /// The look that is set, with its shape and eraser under these names, or under their own.
    fn look_with(&self, names: Option<(&str, &str)>) -> PictureLook {
        let mut look = self.look.clone();
        if self.has_shape() {
            let shape = self.shape.as_ref().filter(|_| self.shaped);
            look.shape = shape.map(|shape| Mask {
                source: shape.own.clone().unwrap_or_default(),
                invert: self.invert,
            });
        }
        if let Some((shape, eraser)) = names {
            for (mask, name) in [(&mut look.shape, shape), (&mut look.eraser, eraser)] {
                if let Some(mask) = mask {
                    mask.source = name.to_string();
                }
            }
            // As it is set in the window over this one.
            if let Some(shadow) = &self.shadow {
                look.shadow = shadow.shadow();
            }
        }
        look
    }

    /// The file of the shape that is set, when it is not in the project yet.
    fn new_shape(&self) -> Option<PathBuf> {
        let shape = self.shape.as_ref().filter(|shape| self.shaped && shape.own.is_none());
        shape.and_then(|shape| shape.file.clone())
    }

    /// What to give the item, with [`Properties::new_shape`] and the mask that was read from it.
    fn given(&self, shape: Option<(PathBuf, Picture)>) -> PictureProperties {
        PictureProperties {
            look: self.look_with(None),
            shape,
            shadow_set: self.shadow_set,
            size: self.frame(),
        }
    }
}

/// Whether Object > Properties can open: the dominant object is a picture that is not locked.
pub(super) fn can_open(app: &App) -> bool {
    app.editor.picture_selected().is_some()
}

/// Object > Properties.
pub(super) fn open(app: &mut App) {
    open_on(app, Tab::Settings);
}

/// Effects > Adjust Color: the same window, on its colours.
pub(super) fn open_colours(app: &mut App) {
    open_on(app, Tab::Advanced);
}

fn open_on(app: &mut App, tab: Tab) {
    app.editor.end_drag();
    let id = app.editor.picture_selected();
    if let Some(mut properties) = id.and_then(|id| Properties::of_item(&mut app.editor, id)) {
        properties.tab = tab;
        app.save.show(Dialog::Properties(Box::new(properties)));
    }
}

/// An object was double-clicked: an empty photo frame asks for its photo, another picture and a text
/// show their properties.
pub(super) fn double_clicked(app: &mut App, id: ItemId) {
    let kind = app.editor.page.get(id).map(|item| &item.kind);
    if matches!(kind, Some(ItemKind::Photo { source }) if source.is_empty()) {
        picture_picker::fill(app, id);
    } else if app.editor.picture_selected() == Some(id) {
        open(app);
    } else if app.editor.text_selected() == Some(id) {
        text_properties::open(app);
    }
}

/// The window of a new item that shows this file, picked in that window. An error when it is no
/// picture.
pub(super) fn of_new(
    app: &App,
    ctx: &egui::Context,
    kind: PictureKind,
    file: &Path,
    picked_in: Box<Picker>,
) -> Result<Box<Properties>, String> {
    Properties::of_new(&app.editor, ctx, kind, file, picked_in).map(Box::new)
}

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ok,
    Cancel,
    Help,
    ChangePicture,
    SelectShape,
    ShadowSettings,
}

/// Show the window and do what is answered.
pub(super) fn show(
    app: &mut App,
    ctx: &egui::Context,
    mut properties: Box<Properties>,
    fresh: bool,
) {
    let one = &mut *properties;
    one.take_picture(&mut app.editor);
    if let Some((picker, why)) = picture_picker::unreadable(&one.preview, &mut one.picked_in) {
        window(app, ctx, one, false, false);
        return picture_picker::not_added(app, ctx, picker, &why);
    }
    if properties.shadow.is_some() {
        return show_shadow(app, ctx, properties, fresh);
    }
    let answer = if properties.waiting {
        // As it was at OK. It can still be cancelled.
        ctx.set_cursor_icon(egui::CursorIcon::Progress);
        let answer = window(app, ctx, &mut properties.clone(), true, fresh);
        Some(answer.filter(|answer| *answer == Answer::Cancel).unwrap_or(Answer::Ok))
    } else {
        window(app, ctx, &mut properties, true, fresh)
    };
    if answer.is_some_and(|answer| answer == Answer::Cancel || !properties.waiting) {
        // What it leads to is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
    match answer {
        None => app.save.keep(Dialog::Properties(properties)),
        Some(Answer::Ok) => apply(app, ctx, properties),
        Some(Answer::Cancel) => app.save.close(),
        Some(Answer::Help) => {
            app.save.keep(Dialog::Properties(properties));
            help::open_topic(app, "Picture Properties");
        }
        Some(Answer::ChangePicture) => {
            picture_picker::change(app, properties.kind, properties);
        }
        Some(Answer::SelectShape) => picture_picker::shape(app, properties),
        Some(Answer::ShadowSettings) => {
            let shadow = properties.look.shadow;
            // What was answered there before is not on the page yet.
            let set = properties.shadow_set && shadow.global;
            let shared = if set { shadow.style } else { properties.shared };
            let settings = ShadowSettings::new(shadow, shared, app.editor.page.dpi());
            properties.shadow = Some(settings);
            app.save.show(Dialog::Properties(properties));
        }
    }
}

/// Shadow Settings, over the window it was opened from.
fn show_shadow(app: &mut App, ctx: &egui::Context, mut properties: Box<Properties>, fresh: bool) {
    window(app, ctx, &mut properties, false, false);
    let Some(settings) = &mut properties.shadow else { return };
    let answer = shadow_settings::show(ctx, settings, fresh);
    if answer.is_some() {
        ctx.request_repaint();
    }
    match answer {
        Some(shadow_settings::Answer::Ok) => {
            properties.look.shadow = settings.shadow();
            properties.shadow_set = true;
        }
        Some(shadow_settings::Answer::Cancel) => {}
        Some(shadow_settings::Answer::Help) | None => {
            app.save.keep(Dialog::Properties(properties));
            if answer.is_some() {
                help::open_topic(app, "Shadow Settings");
            }
            return;
        }
    }
    properties.shadow = None;
    app.save.show(Dialog::Properties(properties));
}

/// Give the item what is set, once its new picture and its new shape are read.
fn apply(app: &mut App, ctx: &egui::Context, mut properties: Box<Properties>) {
    let one = &mut *properties;
    let file = match &one.of {
        Of::Item(_) => one.changed.as_deref(),
        Of::New(file) => Some(file.as_path()),
    };
    // While `picked_in` is there, the next frame is the one to tell how the reading went.
    let first = one.picked_in.is_some();
    let whole = |file| {
        if first { None } else { one.preview.whole(ctx, file, one.waiting, &mut app.editor) }
    };
    let read = file.map(whole);
    let shape = one.new_shape().map(|shape| {
        let editor = &mut app.editor;
        one.preview.whole_shape(ctx, shape, one.invert, file, one.waiting, editor)
    });
    let unread = matches!(read, Some(None)) || matches!(shape, Some(None));
    // One that is broken is told without waiting for the other.
    let broken = matches!(read, Some(Some(Err(_)))) || matches!(shape, Some(Some(Err(_))));
    one.waiting = unread && !broken;
    if one.waiting {
        return app.save.keep(Dialog::Properties(properties));
    }
    let editor = &mut app.editor;
    let both = read.flatten().transpose().and_then(|picture| {
        let shape = shape.flatten().transpose()?;
        Ok((picture, one.given(shape)))
    });
    let done = both.and_then(|(picture, given)| match &one.of {
        Of::Item(id) => editor.set_picture_properties(*id, file.zip(picture), given),
        Of::New(new) => {
            let picture = picture.ok_or("the picture was not read")?;
            editor.add_picture_with(one.kind, new, picture, given).map(|_| ())
        }
    });
    let what = if matches!(one.of, Of::New(_)) { "added" } else { "changed" };
    ctx.request_repaint();
    match done {
        Ok(()) => app.save.close(),
        Err(why) => {
            let text = format!("The picture could not be {what}.\n{why}");
            app.save.notice(&text, Some(Dialog::Properties(properties)));
        }
    }
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, properties: &Properties) {
    window(app, ctx, &mut properties.clone(), false, false);
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(
    app: &App,
    ctx: &egui::Context,
    properties: &mut Properties,
    live: bool,
    fresh: bool,
) -> Option<Answer> {
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    // Enter on a focused button, checkbox or number is that one's.
    let free = ctx.memory(|memory| memory.focused()).is_none();
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    let answer = plain_window(ctx, title(properties.kind), WINDOW, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 37.0);
        let mut answer = None;
        ui.scope_builder(UiBuilder::new().max_rect(above), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (tab, name) in [(Tab::Settings, "Settings"), (Tab::Advanced, "Advanced")] {
                    if tab_button(ui, name, properties.tab == tab).clicked() {
                        properties.tab = tab;
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(words("Preview"));
            let size = vec2(ui.available_width(), PREVIEW);
            let (at, _) = ui.allocate_exact_size(size, Sense::hover());
            preview(app, ui, at, properties);
            ui.add_space(4.0);
            match properties.tab {
                Tab::Settings => answer = settings_tab(ui, properties),
                Tab::Advanced => advanced_tab(ui, &mut properties.look.adjust),
            }
        });
        let foot = foot.with_min_y(foot.bottom() - 26.0);
        let button = buttons(ui, foot, &["OK", "Cancel", "Help"]);
        button.map(|at| [Answer::Ok, Answer::Cancel, Answer::Help][at]).or(answer)
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    answer.or(key).filter(|_| live)
}

/// Draw the picture as it will be, or with Crop on the whole of it under the crop box.
fn preview(app: &App, ui: &mut Ui, at: Rect, properties: &mut Properties) {
    let mut look = properties.look_with(Some((SHAPE, ERASER)));
    let mut size = properties.frame();
    let whole =
        properties.pixels.filter(|_| properties.cropping && properties.tab == Tab::Settings);
    if let Some((width, height)) = whole {
        look = PictureLook {
            adjust: look.adjust,
            flip_x: look.flip_x,
            flip_y: look.flip_y,
            eraser: look.eraser,
            ..PictureLook::default()
        };
        let dpi = app.editor.page.dpi();
        size = Size::new(f64::from(width) / dpi, f64::from(height) / dpi);
    }
    let shown = Shown {
        kind: properties.kind,
        empty: properties.empty,
        look,
        size,
        resolution: app.editor.page.resolution,
        editor: &app.editor,
        loader: &app.pictures.loader,
    };
    // The page is about to be drawn: it must not wait for a preview nobody will see.
    // Nor is there anything to draw before the page has the picture.
    properties.preview.hold(properties.waiting || properties.loading);
    let frame = properties.preview.draw(ui, at, shown);
    if whole.is_none() && properties.preview.is_first() {
        as_on_page(app, ui, frame, properties);
    }
    if let Some(says) = properties.says() {
        // What is under it is light in dark mode, too.
        let says = RichText::new(says).size(13.0).color(Color32::from_gray(40));
        let middle = Layout::centered_and_justified(egui::Direction::TopDown);
        ui.new_child(UiBuilder::new().max_rect(at).layout(middle))
            .add(Label::new(says).selectable(false));
    }
    if whole.is_some() {
        let (keep, drag) = (properties.keep_aspect, &mut properties.drag);
        crop::show(ui, at, frame, &mut properties.look.crop, keep, drag);
    } else if properties.kind == PictureKind::PaperScrap && properties.pixels.is_some() {
        pattern::place(ui, at, frame, size.width * app.editor.page.dpi(), &mut properties.look);
    }
    let edge = Stroke::new(1.0, colours::windows::of(ui.ctx()).preview_edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
}

/// Until the preview is drawn, the object is shown in this frame as the page has it, if nothing was
/// changed yet and the page shows all of it.
fn as_on_page(app: &App, ui: &Ui, frame: Rect, properties: &Properties) {
    let editor = &app.editor;
    let Of::Item(id) = properties.of else { return };
    let look = properties.look_with(None);
    let same = properties.changed.is_none()
        && properties.shadow.is_none()
        && editor.page.get(id).is_some_and(|item| item.look == look);
    if let Some((texture, corners)) = editor.as_on_page(id).filter(|_| same && !properties.empty) {
        preview::first::paint(ui, frame, texture, corners, Color32::WHITE);
    }
}

fn settings_tab(ui: &mut Ui, properties: &mut Properties) -> Option<Answer> {
    let mut answer = None;
    ui.horizontal(|ui| {
        // The original's paper scraps have no Crop.
        if properties.kind != PictureKind::PaperScrap {
            let there = properties.pixels.is_some();
            if crop_button(ui, there, properties.cropping) {
                properties.cropping = !properties.cropping;
                properties.drag = None;
            }
        }
        if ui.button("Change Picture...").clicked() {
            answer = Some(Answer::ChangePicture);
        }
        if properties.cropping {
            ui.checkbox(&mut properties.keep_aspect, words("Keep aspect"));
        }
    });
    group(ui, "Transparency", |ui| {
        ui.add_enabled_ui(!properties.cropping, |ui| {
            let now = transparency(properties.look.opacity * 255.0);
            if let Some(set) = slider(ui, "Transparency:", now, 0..=100, " %") {
                properties.look.opacity = f64::from(solid(set)) / 255.0;
            }
        });
    });
    group(ui, "Options", |ui| {
        if properties.has_shape() {
            ui.horizontal(|ui| {
                let ticked = ui.checkbox(&mut properties.shaped, words("Custom shape")).changed();
                if ui.button("Select...").clicked() {
                    answer = Some(Answer::SelectShape);
                } else if ticked && properties.shaped && properties.shape.is_none() {
                    // There is none yet: ask which. It is ticked once one is picked.
                    properties.shaped = false;
                    answer = Some(Answer::SelectShape);
                }
            });
            ui.add_enabled_ui(properties.shaped, |ui| {
                ui.checkbox(&mut properties.invert, words("Invert shape"));
            });
        }
        ui.horizontal(|ui| {
            let shadow = &mut properties.look.shadow;
            let ticked = ui.checkbox(&mut shadow.enabled, words("Shadow")).changed();
            if ticked && shadow.enabled && shadow.global && !properties.shadow_set {
                // One that was off may have missed what the others were given.
                shadow.style = properties.shared;
            }
            if ui.button("Settings...").clicked() {
                answer = Some(Answer::ShadowSettings);
            }
        });
    });
    answer
}

/// The button that turns Crop on and off. Whether it was clicked.
fn crop_button(ui: &mut Ui, there: bool, on: bool) -> bool {
    let button = Button::new("      Crop").selected(on);
    let response = ui.add_enabled(there, button).on_hover_text("Crop the image");
    response.widget_info(|| WidgetInfo::selected(Role::Button, there, on, "Crop"));
    let left = response.rect.left_center() + vec2(5.0, -icons::SIZE / 2.0);
    let icon = Rect::from_min_size(left, vec2(icons::SIZE, icons::SIZE));
    icons::draw(ui.painter(), icon, icons::crop, there);
    response.clicked()
}

fn advanced_tab(ui: &mut Ui, adjust: &mut AdjustColour) {
    group(ui, "Color/Tint", |ui| {
        ui.checkbox(&mut adjust.enabled, words("Adjust color"));
        ui.add_enabled_ui(adjust.enabled, |ui| {
            let percent = |share: f64| (share * 100.0).round() as i32;
            ui.horizontal(|ui| {
                let range = if adjust.hue_relative { -180..=180 } else { 0..=360 };
                let now = (adjust.hue * 360.0).round() as i32;
                if let Some(set) = slider(ui, "Hue:", now, range, "") {
                    adjust.hue = f64::from(set) / 360.0;
                }
                if relative(ui, "Relative hue", &mut adjust.hue_relative) {
                    // The same place on the colour circle.
                    let hue = adjust.hue.rem_euclid(1.0);
                    let back = adjust.hue_relative && hue > 0.5;
                    adjust.hue = if back { hue - 1.0 } else { hue };
                }
            });
            ui.horizontal(|ui| {
                let range = if adjust.saturation_relative { -100..=100 } else { 0..=100 };
                if let Some(set) = slider(ui, "Saturation:", percent(adjust.saturation), range, "")
                {
                    adjust.saturation = f64::from(set) / 100.0;
                }
                if relative(ui, "Relative saturation", &mut adjust.saturation_relative) {
                    adjust.saturation = adjust.saturation.max(0.0);
                }
            });
            let now = percent(adjust.lightness);
            if let Some(set) = slider(ui, "Lightness:", now, -100..=100, "") {
                adjust.lightness = f64::from(set) / 100.0;
            }
        });
    });
}

/// A tick that says Relative; `name` tells which to a screen reader. Whether it was changed.
fn relative(ui: &mut Ui, name: &str, ticked: &mut bool) -> bool {
    let response = ui.checkbox(ticked, words("Relative"));
    let (enabled, ticked) = (ui.is_enabled(), *ticked);
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, ticked, name));
    response.changed()
}
