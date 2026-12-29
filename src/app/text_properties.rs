//! Object > Caption, Ribbon Text and Journal Text, and Properties of one: the window with a text's
//! words, font, fill, outline, spacing and curve, all in one step to undo. A new text goes through it
//! before it is on the page.
//!
//! What the original does, and where this differs, is in `research/text-properties.md`.

use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use egui::text::CCursorRange;
use egui::{
    Button, Color32, ColorImage, CornerRadius, DragValue, Id, Key, Modifiers, Rect, RichText, Role,
    ScrollArea, Sense, Slider, Stroke, StrokeKind, TextEdit, TextureHandle, TextureOptions, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
};

use super::font_picker::{self, Fonts};
use super::page_settings::{choice, group, tab_button, words};
use super::picture_properties::preview::{Object, Preview};
use super::plain_window::{buttons, window as plain_window};
use super::save::Dialog;
use super::shadow_settings::{self, ShadowSettings, solid, transparency};
use super::spelling::{self, as_you_type};
use super::{App, colours, drop, fill_picker, help, icons, picture_picker};
use crate::editor::{CAPTION_WORDS, Editor, JOURNAL_WORDS, RIBBON_WORDS, TextProperties};
use crate::model::{
    CaptionLines, ItemId, ItemKind, OverlapMode, PictureLook, Placement, Shadow, ShadowStyle,
    TextAlign, TextFill, TextItem, TextKind,
};
use crate::page_render::{Picture, text_ink, text_picture};

/// How wide the window is, and how high for one line of words.
const WIDTH: f32 = 540.0;
const HEIGHT: f32 = 560.0;
/// How high the preview is.
const PREVIEW: f32 = 150.0;
/// How many lines of journal text the box to type it in shows, and how high they are.
const ROWS: usize = 4;
const WORDS: f32 = 62.0;
/// The size new journal text has, in points.
const JOURNAL_SIZE: f64 = 12.0;
/// The sizes and lengths that can be set. A larger one that was saved stays.
const SIZES: RangeInclusive<f64> = 1.0..=1000.0;
const THICKNESS: RangeInclusive<f64> = 0.0..=10.0;
const SPACING: RangeInclusive<f64> = 0.0..=10.0;
/// The name the preview has for the fill's picture.
const FILL: &str = "fill";

/// The font scripts of Windows, as the file numbers them.
const SCRIPTS: [(i32, &str); 18] = [
    (1, "Default"),
    (0, "Western"),
    (2, "Symbol"),
    (238, "Central European"),
    (204, "Cyrillic"),
    (161, "Greek"),
    (162, "Turkish"),
    (177, "Hebrew"),
    (178, "Arabic"),
    (186, "Baltic"),
    (163, "Vietnamese"),
    (222, "Thai"),
    (128, "Japanese"),
    (129, "Korean"),
    (130, "Korean (Johab)"),
    (134, "Chinese Simplified"),
    (136, "Chinese Traditional"),
    (255, "OEM/DOS"),
];
const MODES: [(OverlapMode, &str); 4] = [
    (OverlapMode::AdjacentCharacters, "Between adjacent characters (Default)"),
    (OverlapMode::WithinWords, "Within each word"),
    (OverlapMode::AdjacentWords, "Between adjacent words"),
    (OverlapMode::WholeText, "Throughout entire text"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Settings,
    Advanced,
}

/// The window: what is set in it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Properties {
    /// The object of the page; `None` for a new one.
    of: Option<ItemId>,
    tab: Tab,
    text: TextItem,
    /// The lines of a caption while it is bendable.
    lines: CaptionLines,
    shadow: Shadow,
    /// What the page's global shadows share.
    shared: ShadowStyle,
    /// Shadow Settings was answered.
    shadow_set: bool,
    /// The file it is to be filled with instead.
    image: Option<PathBuf>,
    /// OK was pressed, and that file is still being read.
    waiting: bool,
    fonts: Fonts,
    /// The frame, and the text it is of.
    frame: Option<(TextItem, Placement)>,
    preview: Preview,
    plain: Plain,
    /// The words are to be typed over: the window is new.
    select_words: bool,
    /// The Shadow Settings window, when it is open over this one.
    shadow_window: Option<ShadowSettings>,
    spelling: as_you_type::InText,
}

fn title(kind: TextKind) -> &'static str {
    match kind {
        TextKind::Caption => "Caption Properties",
        TextKind::Ribbon => "Ribbon Text Properties",
        TextKind::Journal => "Journal Text Properties",
    }
}

/// A caption's lines with a point in the middle of each to bend it at.
fn bendable_lines() -> CaptionLines {
    let line = |y: f64| vec![(0.0, y), (0.5, y), (1.0, y)];
    CaptionLines { top: line(0.0), bottom: line(1.0), bottom_smoothness: None }
}

impl Properties {
    fn new(app: &App, of: Option<ItemId>, text: TextItem, shadow: Shadow) -> Properties {
        let images = &app.editor.images;
        let preview = Preview::default();
        preview.use_fonts_of(&app.editor);
        preview.use_fill(FILL, images.resolve(&text.style.fill_image));
        let lines = if text.bendable { text.lines.clone() } else { bendable_lines() };
        Properties {
            of,
            tab: Tab::Settings,
            lines,
            shadow,
            shared: app.editor.page.global_shadow,
            shadow_set: false,
            image: None,
            waiting: false,
            fonts: Fonts::find(images, &app.content, app.preferences().template_safe_fonts),
            frame: None,
            preview,
            plain: Plain::default(),
            select_words: true,
            shadow_window: None,
            spelling: as_you_type::InText::default(),
            text,
        }
    }

    /// Fill the text with this file's picture. An error when it is no picture.
    pub(super) fn use_image(
        &mut self,
        editor: &Editor,
        ctx: &egui::Context,
        file: &Path,
    ) -> Result<(), String> {
        self.preview = self.preview.with_fill(ctx, editor, FILL, file)?;
        self.image = Some(file.to_path_buf());
        self.text.style.fill = TextFill::Image;
        self.text.style.fill_place = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        Ok(())
    }

    /// The help's topic for the window on top: this one, or one over it.
    pub(super) fn help_topic(&self) -> &'static str {
        if self.shadow_window.is_some() {
            "Shadow Settings"
        } else if self.spelling.check.is_some() {
            "Spelling window"
        } else {
            "Text Properties"
        }
    }

    fn has_image(&self) -> bool {
        self.image.is_some() || !self.text.style.fill_image.is_empty()
    }

    /// The frame the text gets.
    fn frame(&mut self, editor: &Editor) -> Placement {
        if let Some((text, frame)) = &self.frame
            && *text == self.text
        {
            return *frame;
        }
        let there = self.of.and_then(|id| editor.changed_text_frame(id, &self.text));
        let frame = there.unwrap_or_else(|| editor.new_text_frame(&self.text));
        self.frame = Some((self.text.clone(), frame));
        frame
    }

    /// What to give the text, with what was read from the new picture's file.
    fn given(&self, picture: Option<Picture>) -> TextProperties {
        TextProperties {
            text: self.text.clone(),
            image: self.image.clone().zip(picture),
            shadow: self.shadow,
            shadow_set: self.shadow_set,
        }
    }
}

/// Object > Caption, Ribbon Text or Journal Text: the window of a new one.
pub(super) fn add(app: &mut App, kind: TextKind) {
    app.editor.end_drag();
    let text = match kind {
        TextKind::Caption => TextItem::caption(CAPTION_WORDS),
        TextKind::Ribbon => TextItem::ribbon(RIBBON_WORDS),
        TextKind::Journal => TextItem::new(JOURNAL_WORDS, "", JOURNAL_SIZE),
    };
    let shadow = Shadow { style: app.editor.page.global_shadow, ..Shadow::default() };
    // What is wrong with the dictionaries is told when the Spelling button is pressed.
    spelling::prepare_beside(app);
    let properties = Properties::new(app, None, text, shadow);
    app.save.show(Dialog::Text(Box::new(properties)));
}

/// Object > Properties of the text that is selected.
pub(super) fn open(app: &mut App) {
    app.editor.end_drag();
    spelling::prepare_beside(app);
    let Some(id) = app.editor.text_selected() else { return };
    let Some(item) = app.editor.page.get(id) else { return };
    let ItemKind::Text(text) = &item.kind else { return };
    let properties = Properties::new(app, Some(id), text.clone(), item.look.shadow);
    app.save.show(Dialog::Text(Box::new(properties)));
}

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ok,
    Cancel,
    Help,
    SelectImage,
    ShadowSettings,
    Spelling,
}

/// Show the window and do what is answered.
pub(super) fn show(
    app: &mut App,
    ctx: &egui::Context,
    mut properties: Box<Properties>,
    fresh: bool,
) {
    if spelling::arrived(app, ctx) {
        properties.spelling.look_again();
    }
    if properties.shadow_window.is_some() {
        return show_shadow(app, ctx, properties, fresh);
    }
    if properties.spelling.check.is_some() {
        return show_spelling(app, ctx, properties, fresh);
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
    if let Some(picked) = properties.spelling.picked.take() {
        ctx.request_repaint();
        let Properties { text, spelling, .. } = &mut *properties;
        let say = spelling::window::picked(app, &text.text, spelling, picked);
        if say.is_none() && properties.spelling.check.is_none() {
            // The caret stays where it is.
            return app.save.keep(Dialog::Text(properties));
        }
        return after_spelling(app, properties, say);
    }
    match answer {
        None => app.save.keep(Dialog::Text(properties)),
        Some(Answer::Spelling) => {
            let Properties { text, spelling, .. } = &mut *properties;
            let say = spelling::window::start(app, &text.text, spelling);
            after_spelling(app, properties, say);
        }
        Some(Answer::Ok) => apply(app, ctx, properties),
        Some(Answer::Cancel) => app.save.close(),
        Some(Answer::Help) => {
            app.save.keep(Dialog::Text(properties));
            help::open_topic(app, "Text Properties");
        }
        Some(Answer::SelectImage) => picture_picker::fill_text(app, properties),
        Some(Answer::ShadowSettings) => {
            // What was answered there before is not on the page yet.
            let set = properties.shadow_set && properties.shadow.global;
            let shared = if set { properties.shadow.style } else { properties.shared };
            let dpi = app.editor.page.dpi();
            properties.shadow_window = Some(ShadowSettings::new(properties.shadow, shared, dpi));
            app.save.show(Dialog::Text(properties));
        }
    }
}

/// The Spelling window, over the window it was opened from.
fn show_spelling(app: &mut App, ctx: &egui::Context, mut properties: Box<Properties>, fresh: bool) {
    window(app, ctx, &mut properties, false, false);
    let Properties { text, spelling, .. } = &mut *properties;
    let say = spelling::window::show(app, ctx, &mut text.text, spelling, fresh);
    if say.is_none() && properties.spelling.check.is_some() {
        return app.save.keep(Dialog::Text(properties));
    }
    after_spelling(app, properties, say);
}

/// Show the text's window again, or the one over it, after what there is to say.
fn after_spelling(app: &mut App, mut properties: Box<Properties>, say: Option<String>) {
    properties.spelling.go_back = properties.spelling.check.is_none();
    let back = Dialog::Text(properties);
    match say {
        Some(say) => app.save.notice(&say, Some(back)),
        None => app.save.show(back),
    }
}

/// Shadow Settings, over the window it was opened from.
fn show_shadow(app: &mut App, ctx: &egui::Context, mut properties: Box<Properties>, fresh: bool) {
    window(app, ctx, &mut properties, false, false);
    let Some(settings) = &mut properties.shadow_window else { return };
    let answer = shadow_settings::show(ctx, settings, fresh);
    if answer.is_some() {
        ctx.request_repaint();
    }
    match answer {
        Some(shadow_settings::Answer::Ok) => {
            properties.shadow = settings.shadow();
            properties.shadow_set = true;
        }
        Some(shadow_settings::Answer::Cancel) => {}
        Some(shadow_settings::Answer::Help) | None => {
            app.save.keep(Dialog::Text(properties));
            if answer.is_some() {
                help::open_topic(app, "Shadow Settings");
            }
            return;
        }
    }
    properties.shadow_window = None;
    app.save.show(Dialog::Text(properties));
}

/// Give the text what is set, once its new picture is read.
fn apply(app: &mut App, ctx: &egui::Context, mut properties: Box<Properties>) {
    if properties.text.text.trim().is_empty() {
        return app.save.notice("Please enter some text.", Some(Dialog::Text(properties)));
    }
    let one = &mut *properties;
    let images = &mut app.editor.images;
    let read = one.image.as_deref().map(|file| one.preview.whole(ctx, file, one.waiting, images));
    one.waiting = matches!(read, Some(None));
    if one.waiting {
        return app.save.keep(Dialog::Text(properties));
    }
    let given = read.flatten().transpose().map(|picture| one.given(picture));
    let editor = &mut app.editor;
    let done = given.and_then(|given| match one.of {
        Some(id) => editor.set_text_properties(id, given),
        None => editor.add_text_with(given).map(|_| ()),
    });
    let what = if one.of.is_some() { "changed" } else { "added" };
    ctx.request_repaint();
    match done {
        Ok(()) => app.save.close(),
        Err(why) => {
            let text = format!("The text could not be {what}.\n{why}");
            app.save.notice(&text, Some(Dialog::Text(properties)));
        }
    }
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, properties: &Properties) {
    window(app, ctx, &mut properties.clone(), false, false);
}

/// The id of the box the words are typed in.
fn words_id() -> Id {
    Id::unique("text properties words")
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(
    app: &App,
    ctx: &egui::Context,
    properties: &mut Properties,
    live: bool,
    fresh: bool,
) -> Option<Answer> {
    let lines = properties.text.kind == TextKind::Journal;
    // An open list or colour picker has its keys to itself.
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    // Enter on a focused button, checkbox or number is that one's, and in journal text a new line.
    let focused = ctx.memory(|memory| memory.focused());
    let free = focused.is_none_or(|at| at == words_id() && !lines);
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    let size = vec2(WIDTH, if lines { HEIGHT + WORDS } else { HEIGHT });
    let answer = plain_window(ctx, title(properties.text.kind), size, |ui| {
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
            ui.add_space(2.0);
            match properties.tab {
                Tab::Settings => answer = settings_tab(app, ui, properties),
                Tab::Advanced => advanced_tab(ui, properties, app.editor.page.dpi()),
            }
        });
        let foot = foot.with_min_y(foot.bottom() - 26.0);
        let button = buttons(ui, foot, &["OK", "Cancel", "Help"]);
        button.map(|at| [Answer::Ok, Answer::Cancel, Answer::Help][at]).or(answer)
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    answer.or(key).filter(|_| live)
}

/// Draw the text as it will be, not turned.
fn preview(app: &App, ui: &mut Ui, at: Rect, properties: &mut Properties) {
    let size = properties.frame(&app.editor).size;
    let mut shadow = properties.shadow;
    // As it is set in the window over this one.
    if let Some(settings) = &properties.shadow_window {
        shadow = settings.shadow();
    }
    let mut text = properties.text.clone();
    if properties.has_image() {
        text.style.fill_image = FILL.to_string();
    }
    // All of its letters, and its frame: ribbon text stands above it.
    let frame = Placement::new(0.0, 0.0, size.width, size.height);
    let [from, to] = text_ink(&frame, &text, &app.editor.images)
        .unwrap_or([(0.0, 0.0), (size.width, size.height)]);
    let view = [(from.0.min(0.0), from.1.min(0.0)), (to.0.max(size.width), to.1.max(size.height))];
    let object = Object {
        kind: ItemKind::Text(text),
        look: PictureLook { shadow, ..PictureLook::default() },
        size,
        view,
        resolution: app.editor.page.resolution,
        editor: &app.editor,
    };
    // The page is about to be drawn: it must not wait for a preview nobody will see.
    properties.preview.hold(properties.waiting);
    let (frame, drawn) = properties.preview.draw_object(ui, at, object);
    if !drawn {
        let scale = f64::from(frame.width()) / size.width.max(1e-6);
        properties.plain.draw(ui, at, frame, scale, size, &properties.text, &app.editor);
    }
    if properties.tab == Tab::Settings && properties.text.style.fill == TextFill::Image {
        fill_picker::place_picture(
            ui,
            at,
            frame,
            size.width,
            &mut properties.text,
            &app.editor.images,
        );
    }
    let edge = Stroke::new(1.0, colours::windows::of(ui.ctx()).preview_edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
}

/// What the preview shows without a graphics card: the letters in their colour, with no outline,
/// shadow, blend or picture. Its copies share what they drew.
#[derive(Clone, Default)]
struct Plain(Arc<Mutex<Option<Drawn>>>);

/// What it was drawn from, and the picture: none when no letter shows.
type Drawn = (PlainOf, Option<TextureHandle>);

/// What was drawn: the text, its frame's size and place, and the picture's size in pixels.
type PlainOf = (TextItem, crate::model::Size, (f32, f32), (u32, u32));

impl PartialEq for Plain {
    fn eq(&self, other: &Plain) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for Plain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Plain")
    }
}

impl Plain {
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &self,
        ui: &Ui,
        at: Rect,
        frame: Rect,
        scale: f64,
        size: crate::model::Size,
        text: &TextItem,
        editor: &Editor,
    ) {
        drop::checkers(ui.painter(), at);
        let sharp = ui.pixels_per_point();
        let corner = (frame.min - at.min) * sharp;
        let pixels = (at.size() * sharp).ceil().max(vec2(1.0, 1.0));
        let pixels = (pixels.x as u32, pixels.y as u32);
        let wanted = (text.clone(), size, (corner.x, corner.y), pixels);
        let mut shown = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if shown.as_ref().is_none_or(|(drawn, _)| *drawn != wanted) {
            let corner = (f64::from(corner.x), f64::from(corner.y));
            let per_inch = scale * f64::from(sharp);
            let made = text_picture(text, size, per_inch, corner, pixels, &editor.images);
            let texture = made.map(|made| {
                let size = [made.width() as usize, made.height() as usize];
                let made = ColorImage::from_rgba_unmultiplied(size, made.as_raw());
                ui.ctx().load_texture("text preview", made, TextureOptions::LINEAR)
            });
            *shown = Some((wanted, texture));
        }
        if let Some((_, Some(texture))) = &*shown {
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let colour = text.colour;
            let ink = Color32::from_rgba_unmultiplied(colour.r, colour.g, colour.b, colour.a);
            ui.painter().image(texture.id(), at, whole, ink);
        }
    }
}

fn settings_tab(app: &App, ui: &mut Ui, properties: &mut Properties) -> Option<Answer> {
    let mut answer = None;
    if group(ui, "Text", |ui| words_box(app, ui, properties)) {
        answer = Some(Answer::Spelling);
    }
    ui.columns(2, |columns| {
        group(&mut columns[0], "Font", |ui| {
            ui.set_min_height(54.0);
            let (text, fonts) = (&mut properties.text, &properties.fonts);
            let width = ui.available_width();
            let images = &app.editor.images;
            if let Some(font) = font_picker::show(ui, width, &text.font, fonts, images) {
                text.font = font;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let style = &mut text.style;
                let plain = |letter: &str| RichText::new(letter).size(13.0);
                toggle(ui, "Bold", plain("b").strong(), &mut style.bold);
                toggle(ui, "Italic", plain("i").italics(), &mut style.italic);
                toggle(ui, "Underline", plain("u").underline(), &mut style.underline);
                let through = plain("s").strikethrough();
                toggle(ui, "Strikethrough", through, &mut style.strikethrough);
                // The original's captions have no size: they are stretched to their frame.
                if text.kind != TextKind::Caption {
                    ui.add_space(12.0);
                    let label = ui.label(words("Size:"));
                    ui.add_space(4.0);
                    let most = SIZES.end().max(text.point_size);
                    let least = SIZES.start().min(text.point_size);
                    let size = DragValue::new(&mut text.point_size).range(least..=most);
                    ui.add(size.speed(0.5).max_decimals(2)).labelled_by(label.id);
                }
            });
        });
        group(&mut columns[1], "Options", |ui| {
            ui.set_min_height(54.0);
            ui.horizontal(|ui| {
                let shadow = &mut properties.shadow;
                let ticked = ui.checkbox(&mut shadow.enabled, words("Shadow")).changed();
                if ticked && shadow.enabled && shadow.global && !properties.shadow_set {
                    // One that was off may have missed what the others were given.
                    shadow.style = properties.shared;
                }
                if ui.button("Settings...").clicked() {
                    answer = Some(Answer::ShadowSettings);
                }
            });
            if properties.text.kind == TextKind::Caption {
                bendable(ui, properties);
            }
        });
    });
    let named = properties.has_image();
    if fill_picker::show(ui, &mut properties.text, named) {
        answer = Some(Answer::SelectImage);
    }
    answer
}

/// The box to type the words in, and what is beside or under it. Whether Spelling was pressed.
fn words_box(app: &App, ui: &mut Ui, properties: &mut Properties) -> bool {
    let spelling = |ui: &mut Ui| fill_picker::icon_button(ui, true, "Spelling", icons::spelling);
    let text = &mut properties.text;
    let mut field = |ui: &mut Ui, edit: fn(&mut String) -> TextEdit<'_>, width: f32| {
        let edit = edit(&mut text.text).id(words_id()).desired_width(width);
        let mut shown = edit.show(ui);
        shown
            .response
            .widget_info(|| WidgetInfo::labeled(Role::TextInput, ui.is_enabled(), "Text"));
        if std::mem::take(&mut properties.select_words) {
            let all = CCursorRange::select_all(&shown.galley);
            shown.state.cursor.set_char_range(Some(all));
            shown.state.clone().store(ui.ctx(), shown.response.id);
            shown.response.request_focus();
        }
        as_you_type::check(app, ui, &mut shown, &mut text.text, &mut properties.spelling);
    };
    if text.kind != TextKind::Journal {
        let row = ui.horizontal(|ui| {
            let width = ui.available_width() - 96.0;
            field(ui, |text| TextEdit::singleline(text), width);
            spelling(ui)
        });
        return row.inner;
    }
    let row = ui.text_style_height(&egui::TextStyle::Body);
    let height = row * ROWS as f32 + 4.0;
    ScrollArea::vertical().max_height(height).min_scrolled_height(height).show(ui, |ui| {
        field(ui, |text| TextEdit::multiline(text).desired_rows(ROWS), f32::INFINITY);
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (align, name, icon) in [
            (TextAlign::Left, "Align text left", icons::text_left as icons::Icon),
            (TextAlign::Centre, "Center text", icons::text_center),
            (TextAlign::Right, "Align text right", icons::text_right),
        ] {
            let mut on = text.style.align == align;
            let button = toggle(ui, name, RichText::new(""), &mut on);
            let size = vec2(icons::SIZE, icons::SIZE);
            icons::draw(ui.painter(), Rect::from_center_size(button.center(), size), icon, true);
            if on {
                text.style.align = align;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), spelling).inner
    })
    .inner
}

/// A button that stays down while `on`. Gives back where it is.
fn toggle(ui: &mut Ui, name: &str, letter: RichText, on: &mut bool) -> Rect {
    let ink = colours::windows::of(ui.ctx()).words;
    let button = Button::new(letter.color(ink)).selected(*on);
    let response = ui.add(button.min_size(vec2(24.0, 22.0))).on_hover_text(name);
    if response.clicked() {
        *on = !*on;
    }
    let (enabled, on) = (ui.is_enabled(), *on);
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, name));
    response.rect
}

/// The Bendable tick, which both tabs have.
fn bendable(ui: &mut Ui, properties: &mut Properties) {
    let text = &mut properties.text;
    if ui.checkbox(&mut text.bendable, words("Bendable")).changed() {
        // What it was bent to is back when it is ticked again.
        let lines = if text.bendable { properties.lines.clone() } else { CaptionLines::default() };
        text.lines = lines;
    }
}

fn advanced_tab(ui: &mut Ui, properties: &mut Properties, dpi: f64) {
    let kind = properties.text.kind;
    ui.columns(2, |columns| {
        let style = &mut properties.text.style;
        group(&mut columns[0], "Outline", |ui| {
            let outline = &mut style.outline;
            ui.checkbox(&mut outline.visible, words("Show outline"));
            ui.add_enabled_ui(outline.visible, |ui| {
                ui.horizontal(|ui| {
                    name(ui, "Color:");
                    fill_picker::colour(ui, "Outline color", &mut outline.colour);
                });
                let now = outline.thickness * dpi;
                if let Some(set) = decimal(ui, "Thickness:", now, THICKNESS, 1) {
                    outline.thickness = set / dpi;
                }
                let now = f64::from(transparency(f64::from(outline.colour.a)));
                if let Some(set) = decimal(ui, "Transparency:", now, 0.0..=100.0, 0) {
                    outline.colour.a = solid(set as i32);
                }
            });
        });
        let ui = &mut columns[1];
        group(ui, "Spacing", |ui| {
            if let Some(set) = decimal(ui, "Character:", style.character_spacing, SPACING, 1) {
                style.character_spacing = set;
            }
            if kind == TextKind::Journal
                && let Some(set) = decimal(ui, "Line:", style.line_spacing, SPACING, 1)
            {
                style.line_spacing = set;
            }
        });
        group(ui, "Character Set", |ui| {
            ui.horizontal(|ui| {
                if let Some(script) = choice(ui, "Script:", style.script, &SCRIPTS) {
                    style.script = script;
                }
            });
        });
    });
    if kind == TextKind::Journal {
        return;
    }
    group(ui, "Curve Settings", |ui| {
        if kind == TextKind::Caption {
            bendable(ui, properties);
        }
        let text = &mut properties.text;
        let style = &mut text.style;
        ui.add_enabled_ui(kind == TextKind::Ribbon || text.bendable, |ui| {
            if let Some(set) = decimal(ui, "Smoothness:", style.smoothness, 0.0..=1.0, 2) {
                style.smoothness = set;
            }
        });
        if kind == TextKind::Ribbon {
            ui.checkbox(&mut style.closed, words("Connect endpoints"));
            let prevent = words("Prevent overlapping characters");
            ui.checkbox(&mut style.prevent_overlapping, prevent);
            ui.add_enabled_ui(style.prevent_overlapping, |ui| {
                ui.horizontal(|ui| {
                    if let Some(mode) = choice(ui, "Mode:", style.overlap_mode, &MODES) {
                        style.overlap_mode = mode;
                    }
                });
            });
        }
    });
}

/// A row's name, at the left.
fn name(ui: &mut Ui, name: &str) -> Id {
    let size = vec2(82.0, ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let label = ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_width(size.x);
        ui.label(words(name)).id
    });
    label.inner
}

/// A row with a slider and its number, with this many decimals. Returns what it was changed to: what
/// is only shown rounded stays as it is.
fn decimal(
    ui: &mut Ui,
    title: &str,
    now: f64,
    range: RangeInclusive<f64>,
    decimals: usize,
) -> Option<f64> {
    ui.horizontal(|ui| {
        let label = name(ui, title);
        ui.spacing_mut().slider_width = 80.0;
        let to = 10f64.powi(decimals as i32);
        let round = |value: f64| (value * to).round() / to;
        let mut value = round(now);
        // One that is out of the usual range can stay.
        let range = range.start().min(value)..=range.end().max(value);
        let slider = Slider::new(&mut value, range).fixed_decimals(decimals).step_by(1.0 / to);
        let changed = ui.add(slider).labelled_by(label).changed();
        let value = round(value);
        (changed && value != round(now)).then_some(value)
    })
    .inner
}
