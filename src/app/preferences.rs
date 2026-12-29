//! Edit > Preferences: what the person sets for the whole app, on six pages. OK puts all of it in
//! force and keeps it in the settings file ([`super::settings`]).
//!
//! What the original does, and where this differs, is in `research/preferences.md`.

use egui::{
    Button, Checkbox, CornerRadius, DragValue, FontId, Grid, Key, Mesh, Modifiers, Rect, Role,
    ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, vec2,
};

use super::drop::AddAs;
use super::page_settings::{SizeFields, choice, field_ids, group, size_tab, words};
use super::plain_window::window as plain_window;
use super::save::Dialog;
use super::spelling::{self, SpellingOptions};
use super::{App, colour_button, colours, help, settings};
use crate::editor::EditorPreferences;
use crate::model::{Resolution, SizeUnit};
use crate::online_search::photos::Keys;
use crate::page_render::Sampling;
use crate::project::PictureKind;

/// The most Undo levels, minutes between auto-saves, and auto-saves kept that can be set.
pub const MOST_UNDO_LEVELS: usize = 100;
pub const MOST_MINUTES: u32 = 999;
pub const MOST_KEPT: usize = 100;

const WINDOW: egui::Vec2 = vec2(640.0, 440.0);
/// How wide the list of pages is.
const PAGES_WIDE: f32 = 170.0;

/// Everything Preferences sets. The defaults are the original's, but for [`EditorPreferences`]' ways
/// to draw pictures.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Preferences {
    pub autosave: AutoSaving,
    /// Undo levels, outline and stage colours, and how pictures are drawn.
    pub editor: EditorPreferences,
    /// What a picture dropped on the page becomes; `None` asks each time.
    pub drop_as: Option<AddAs>,
    pub content: OriginalContent,
    /// Only the fonts openscrap comes with are in the font lists.
    pub template_safe_fonts: bool,
    pub blank_page: BlankPage,
    pub spelling: SpellingOptions,
    /// The user's own keys for the stock photo search. Only in the settings file, not the window.
    pub photo_keys: Keys,
    /// Whether View > Dark Mode is ticked. It counts only while that extra is on.
    pub dark_mode: bool,
}

/// When copies of a changed scrapbook are made, and how many are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoSaving {
    pub enabled: bool,
    /// Minutes from one to the next.
    pub interval: u32,
    /// How many are kept: the oldest go first.
    pub purge_level: usize,
}

impl Default for AutoSaving {
    fn default() -> AutoSaving {
        AutoSaving { enabled: true, interval: 30, purge_level: 5 }
    }
}

/// What is shown of the original's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OriginalContent {
    /// The scrapbooks made with it, in the user's documents.
    pub projects: bool,
}

impl Default for OriginalContent {
    fn default() -> OriginalContent {
        OriginalContent { projects: true }
    }
}

/// The page a blank scrapbook starts with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlankPage {
    /// Width and height, in `unit`.
    pub width: f64,
    pub height: f64,
    pub unit: SizeUnit,
    pub resolution: Resolution,
}

impl Default for BlankPage {
    fn default() -> BlankPage {
        BlankPage::FOUR_K
    }
}

impl BlankPage {
    /// As many pixels as a 4K screen has. In print it is 9.6 by 5.4 inches.
    pub(super) const FOUR_K: BlankPage = BlankPage {
        width: 3840.0,
        height: 2160.0,
        unit: SizeUnit::Pixels,
        resolution: Resolution { pixels: 400.0, per_cm: false },
    };

    /// The default there was before. A settings file from then has no line for what was at it.
    pub(super) const BEFORE: BlankPage = BlankPage {
        width: 8.0,
        height: 8.0,
        unit: SizeUnit::Inches,
        resolution: Resolution { pixels: 200.0, per_cm: false },
    };

    /// Give a project's page this size.
    pub(super) fn give(&self, page: &mut crate::project::Page) {
        let per_unit = self.unit.pixels(self.resolution);
        page.width = (self.width * per_unit).round();
        page.height = (self.height * per_unit).round();
        page.size = crate::project::PageSizeData {
            width: self.width,
            height: self.height,
            resolution: self.resolution.pixels,
            resolution_unit: i32::from(self.resolution.per_cm),
            height_width_unit: match self.unit {
                SizeUnit::Pixels => 0,
                SizeUnit::Inches => 1,
                SizeUnit::Centimeters => 2,
            },
        };
    }

    /// The same, when a page can have this size; what is wrong with it when not.
    pub(super) fn checked(self) -> Result<BlankPage, String> {
        SizeFields::of_blank(&self).blank()
    }
}

impl App {
    /// The preferences in force.
    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    /// Put these preferences in force. They are not kept for the next start.
    pub fn use_preferences(&mut self, preferences: Preferences) {
        self.editor.set_preferences(preferences.editor);
        self.drops.always = preferences.drop_as;
        self.pictures.photos.services.keys = preferences.photo_keys.clone();
        self.preferences = preferences;
    }
}

/// Put the preferences in the settings file in force. Gives back what in it could not be used.
pub fn load(app: &mut App) -> Vec<String> {
    let Some(file) = &app.settings else { return Vec::new() };
    let (preferences, problems) = settings::read(file);
    app.use_preferences(preferences);
    problems
}

/// Put these preferences in force and keep them for the next start.
fn set(app: &mut App, preferences: Preferences) -> Result<(), String> {
    app.use_preferences(preferences);
    match &app.settings {
        Some(file) => settings::keep(file, &app.preferences),
        None => Ok(()),
    }
}

/// Make this of every picture dropped from now on, with no question.
pub(super) fn always_add(app: &mut App, choice: AddAs) -> Result<(), String> {
    set(app, Preferences { drop_as: Some(choice), ..app.preferences.clone() })
}

/// Tick or untick View > Dark Mode.
pub(super) fn set_dark_mode(app: &mut App, dark_mode: bool) -> Result<(), String> {
    set(app, Preferences { dark_mode, ..app.preferences.clone() })
}

/// What to say when the settings file could not be written.
pub(super) fn not_kept(why: &str) -> String {
    format!("Your preferences are set, but could not be kept for the next start.\n{why}")
}

/// One of the window's pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    Document,
    Environment,
    Content,
    SpellChecker,
    BlankProject,
    DisplayQuality,
}

/// The pages, in the original's order.
const PAGES: [(Shown, &str); 6] = [
    (Shown::Document, "Document"),
    (Shown::Environment, "Environment"),
    (Shown::Content, "Content"),
    (Shown::SpellChecker, "Spell Checker"),
    (Shown::BlankProject, "Blank Project Defaults"),
    (Shown::DisplayQuality, "Display Quality"),
];

/// The window: what is set in it so far.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Window {
    shown: Shown,
    preferences: Preferences,
    blank_page: SizeFields,
    /// What dropped pictures become when that is ticked: what the assistant was told, or what it
    /// offers first.
    drop_choice: AddAs,
    spelling: spelling::page::Page,
}

/// Edit > Preferences.
pub(super) fn open(app: &mut App) {
    app.editor.end_drag();
    let preferences = app.preferences.clone();
    let blank_page = SizeFields::of_blank(&preferences.blank_page);
    let drop_choice = preferences.drop_as.unwrap_or(AddAs::Item(PictureKind::Photo));
    let spelling = spelling::page::Page::new(app);
    let window = Window { shown: Shown::Document, preferences, blank_page, drop_choice, spelling };
    app.save.show(Dialog::Preferences(Box::new(window)));
}

/// Show the window and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut window: Box<Window>, fresh: bool) {
    let answer = draw(ctx, &mut window, true, fresh);
    if answer.is_some() {
        ctx.request_repaint();
    }
    if let Some(wrong) = spelling::page::browse(app, ctx, &mut window.spelling) {
        return app.save.notice(&wrong, Some(Dialog::Preferences(window)));
    }
    if matches!(answer, Some(Answer::Ok | Answer::Cancel)) {
        spelling::page::close(app);
    }
    if answer == Some(Answer::Ok)
        && let Err(wrong) = window.spelling.give(&mut window.preferences.spelling)
    {
        window.shown = Shown::SpellChecker;
        return app.save.notice(&wrong, Some(Dialog::Preferences(window)));
    }
    match answer {
        Some(Answer::Ok) => match window.blank_page.blank() {
            Ok(blank_page) => {
                app.save.close();
                let preferences = Preferences { blank_page, ..window.preferences };
                let spelling_set = preferences.spelling != app.preferences.spelling;
                if let Err(why) = set(app, preferences) {
                    app.save.notice(&not_kept(&why), None);
                } else if spelling_set
                    && let problems = spelling::prepare(app)
                    && !problems.is_empty()
                {
                    let text = "Your preferences are set, but not every dictionary can be used.";
                    app.save.notice(&format!("{text}\n{}", problems.join("\n")), None);
                }
            }
            Err(wrong) => {
                window.shown = Shown::BlankProject;
                app.save.notice(&wrong, Some(Dialog::Preferences(window)));
            }
        },
        Some(Answer::Cancel) => app.save.close(),
        Some(Answer::Help) | None => {
            app.save.keep(Dialog::Preferences(window));
            if answer.is_some() {
                help::open_topic(app, "Preferences");
            }
        }
    }
}

/// The window as it stands, under a box that is open over it.
pub(super) fn behind(ctx: &egui::Context, window: &Window) {
    draw(ctx, &mut window.clone(), false, false);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ok,
    Cancel,
    Help,
}

/// Draw the window. `live`: it takes keys and clicks.
fn draw(ctx: &egui::Context, window: &mut Window, live: bool, fresh: bool) -> Option<Answer> {
    // An open list or colour picker has its keys to itself.
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    // Enter on a focused button, checkbox or number is that one's.
    let focused = ctx.memory(|memory| memory.focused());
    let free =
        focused.is_none_or(|at| field_ids().contains(&at) || at == spelling::page::field_id());
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    for (key, by) in [(Key::ArrowUp, -1), (Key::ArrowDown, 1)] {
        let pressed = keys
            && focused.is_none()
            && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let at = PAGES.iter().position(|(page, _)| *page == window.shown).unwrap_or(0);
        if let Some((page, _)) = at.checked_add_signed(by).and_then(|to| PAGES.get(to))
            && pressed
        {
            window.shown = *page;
        }
    }
    let answer = plain_window(ctx, "Preferences", WINDOW, |ui| {
        let all = ui.max_rect();
        let (left, right) = all.split_left_right_at_x(all.left() + PAGES_WIDE);
        let (list, foot) = left.split_top_bottom_at_y(left.bottom() - 34.0);
        page_list(ui, list, &mut window.shown);
        let answer = foot_buttons(ui, foot.with_min_y(foot.bottom() - 26.0));
        let right = right.with_min_x(right.left() + 12.0);
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
            let title = PAGES.iter().find(|(page, _)| *page == window.shown);
            title_bar(ui, title.map_or("", |(_, name)| name));
            ui.add_space(8.0);
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| page(ui, window));
        });
        answer
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    answer.or(key).filter(|_| live)
}

/// The names of the pages, the one shown picked.
fn page_list(ui: &mut Ui, at: Rect, shown: &mut Shown) {
    let colours = colours::windows::of(ui.ctx());
    ui.painter().rect_filled(at, CornerRadius::ZERO, colours.field);
    let edge = Stroke::new(1.0, colours.edge);
    ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
    ui.scope_builder(UiBuilder::new().max_rect(at.shrink(3.0)), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (page, name) in PAGES {
            let picked = *shown == page;
            let (row, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::click());
            response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, picked, name));
            let ink = if picked { colours.picked_words } else { colours.words };
            if picked {
                ui.painter().rect_filled(row, CornerRadius::ZERO, colours.picked);
            }
            if response.has_focus() {
                let edge = Stroke::new(1.0, colours.words);
                ui.painter().rect_stroke(row, CornerRadius::ZERO, edge, StrokeKind::Inside);
            }
            let from = row.left_center() + vec2(6.0, 0.0);
            let font = FontId::proportional(12.0);
            ui.painter().text(from, egui::Align2::LEFT_CENTER, name, font, ink);
            if response.clicked() {
                *shown = page;
            }
        }
    });
}

/// OK, Cancel and Help, under the list of pages as in the original.
fn foot_buttons(ui: &mut Ui, at: Rect) -> Option<Answer> {
    let mut answer = None;
    ui.scope_builder(UiBuilder::new().max_rect(at), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let width = (at.width() - 8.0) / 3.0;
            let names = [("OK", Answer::Ok), ("Cancel", Answer::Cancel), ("Help", Answer::Help)];
            for (name, picked) in names {
                if ui.add(Button::new(name).min_size(vec2(width, 26.0))).clicked() {
                    answer = Some(picked);
                }
            }
        });
    });
    answer
}

/// A page's title, white on a bar that goes from black to grey.
fn title_bar(ui: &mut Ui, title: &str) {
    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let colours = colours::windows::of(ui.ctx());
    let mut mesh = Mesh::default();
    let corners = [bar.left_top(), bar.right_top(), bar.right_bottom(), bar.left_bottom()];
    let [from, to] = colours.title_bar;
    for (at, colour) in corners.into_iter().zip([from, to, to, from]) {
        mesh.colored_vertex(at, colour);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
    let font = FontId::proportional(14.0);
    let at = bar.left_center() + vec2(8.0, 0.0);
    let title = ui.painter().text(at, egui::Align2::LEFT_CENTER, title, font, colours.title);
    ui.advance_cursor_after_rect(bar.union(title));
}

fn page(ui: &mut Ui, window: &mut Window) {
    let set = &mut window.preferences;
    match window.shown {
        Shown::Document => document(ui, set),
        Shown::Environment => environment(ui, set, window.drop_choice),
        Shown::Content => content(ui, set),
        Shown::SpellChecker => {
            spelling::page::show(ui, &mut set.spelling, &mut window.spelling);
        }
        Shown::BlankProject => size_tab(ui, &mut window.blank_page),
        Shown::DisplayQuality => display_quality(ui, &mut set.editor),
    }
}

/// A row with a number, and what it counts.
fn number<T: egui::emath::Numeric>(ui: &mut Ui, name: &str, value: &mut T, most: T, of: &str) {
    let label = ui.label(words(name));
    ui.horizontal(|ui| {
        let least = T::from_f64(1.0);
        ui.add(DragValue::new(value).range(least..=most)).labelled_by(label.id);
        ui.label(words(of));
    });
    ui.end_row();
}

fn rows(ui: &mut Ui, name: &str, contents: impl FnOnce(&mut Ui)) {
    Grid::new(name).num_columns(2).spacing(vec2(10.0, 9.0)).show(ui, contents);
}

fn tick(ui: &mut Ui, on: &mut bool, name: &str) {
    ui.add(Checkbox::new(on, words(name)));
}

fn document(ui: &mut Ui, set: &mut Preferences) {
    group(ui, "Auto-Save", |ui| {
        let auto = &mut set.autosave;
        tick(ui, &mut auto.enabled, "Enabled");
        ui.add_enabled_ui(auto.enabled, |ui| {
            rows(ui, "auto-save", |ui| {
                number(ui, "Interval:", &mut auto.interval, MOST_MINUTES, "Minutes");
                number(ui, "Purge level:", &mut auto.purge_level, MOST_KEPT, "Documents");
            });
        });
    });
    ui.add_space(8.0);
    group(ui, "Undo", |ui| {
        rows(ui, "undo", |ui| {
            let levels = &mut set.editor.undo_levels;
            number(ui, "Undo levels:", levels, MOST_UNDO_LEVELS, "Changes");
        });
    });
}

fn environment(ui: &mut Ui, set: &mut Preferences, drop_choice: AddAs) {
    let colour = |ui: &mut Ui, name: &str, colour: &mut [u8; 4]| {
        ui.label(words(&format!("{name}:")));
        let mut rgb = [colour[0], colour[1], colour[2]];
        colour_button::show(ui, name, &mut rgb);
        colour[..3].copy_from_slice(&rgb);
        ui.end_row();
    };
    let editor = &mut set.editor;
    group(ui, "Selected Object Colors", |ui| {
        rows(ui, "object colors", |ui| {
            colour(ui, "Selected", &mut editor.selected);
            colour(ui, "Grouped", &mut editor.grouped);
            colour(ui, "Pinned", &mut editor.pinned);
        });
    });
    ui.add_space(8.0);
    group(ui, "Stage Colors", |ui| {
        rows(ui, "stage colors", |ui| colour(ui, "Background", &mut editor.stage));
    });
    ui.add_space(8.0);
    group(ui, "Drag and Drop", |ui| {
        let mut always = set.drop_as.is_some();
        tick(ui, &mut always, "Automatically create object (don't ask)");
        set.drop_as = always.then_some(drop_choice);
    });
}

fn content(ui: &mut Ui, set: &mut Preferences) {
    group(ui, "Older Scrapbooks", |ui| {
        tick(ui, &mut set.content.projects, "Show project files");
    });
    ui.add_space(8.0);
    group(ui, "Fonts", |ui| {
        tick(ui, &mut set.template_safe_fonts, "Show only template-safe fonts");
    });
}

/// The lists of ways to draw a picture. The page renderer has three of the original's five.
const SMOOTH: [(Sampling, &str); 3] = [
    (Sampling::Nearest, "nearest neighbor (fastest)"),
    (Sampling::Bilinear, "bilinear (default)"),
    (Sampling::Bicubic, "bicubic (highest quality)"),
];
const SMOOTHEST: [(Sampling, &str); 3] = [
    (Sampling::Nearest, "nearest neighbor (fastest)"),
    (Sampling::Bilinear, "bilinear"),
    (Sampling::Bicubic, "bicubic (highest quality - default)"),
];

fn display_quality(ui: &mut Ui, set: &mut EditorPreferences) {
    group(ui, "Display Quality", |ui| {
        rows(ui, "display quality", |ui| {
            for (name, value, all) in [
                ("When zoomed out:", &mut set.zoomed_out, &SMOOTH),
                ("When zoomed in:", &mut set.zoomed_in, &SMOOTHEST),
                ("For temporary images:", &mut set.temporary, &SMOOTH),
            ] {
                if let Some(picked) = choice(ui, name, *value, all) {
                    *value = picked;
                }
            }
        });
    });
}
