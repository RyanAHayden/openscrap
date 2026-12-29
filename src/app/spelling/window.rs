//! The Spelling window, over the text's Properties: the wrong words of the text one by one, each to
//! be changed, ignored or added to the custom dictionary.

use std::ops::Range;

use egui::text::{CCursorRange, LayoutJob, TextFormat};
use egui::{
    Button, CornerRadius, FontId, Id, Key, Modifiers, Rect, Role, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, Ui, UiBuilder, WidgetInfo, vec2,
};

use super::super::App;
use super::super::colours;
use super::super::page_settings::words as label;
use super::super::plain_window::window as plain_window;
use super::as_you_type::{InText, Picked};
use super::{add_word, no_dictionary, prepare, words};

const WINDOW: egui::Vec2 = vec2(440.0, 330.0);
/// How wide the buttons are.
const BUTTON: f32 = 96.0;
/// How much of the text is shown before and after the wrong word, in letters.
const AROUND: usize = 60;

/// The wrong word the window is at.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::app) struct Check {
    /// Where it is in the text, in bytes.
    at: Range<usize>,
    word: String,
    change_to: String,
    /// `None` until they are asked for.
    suggestions: Option<Vec<String>>,
    /// The field is not selected yet.
    new: bool,
}

impl Check {
    /// The first wrong word from here on.
    fn next(app: &App, text: &str, from: usize) -> Option<Check> {
        let options = &app.preferences.spelling;
        let wrong = app.spelling.wrong(text, options);
        let at = wrong.into_iter().find(|word| word.start >= from)?;
        let word = text[at.clone()].to_string();
        let mut check = Check { at, change_to: word.clone(), word, suggestions: None, new: true };
        if options.always_suggest {
            check.suggest(app);
        }
        Some(check)
    }

    fn suggest(&mut self, app: &App) {
        let suggestions = app.spelling.suggestions(&self.word, &app.preferences.spelling);
        if let Some(first) = suggestions.first() {
            self.change_to.clone_from(first);
        }
        self.suggestions = Some(suggestions);
        self.new = true;
    }
}

/// The Spelling button: open the window at the first wrong word. Returns what to say when there is
/// none.
pub(in crate::app) fn start(app: &mut App, text: &str, state: &mut InText) -> Option<String> {
    let problems = prepare(app);
    state.look_again();
    if !app.spelling.has_dictionary() {
        return Some(no_dictionary(&problems));
    }
    state.check = Check::next(app, text, 0);
    state.check.is_none().then(complete)
}

fn complete() -> String {
    "The spelling check is complete.".to_string()
}

/// Do what was picked in the right-click menu of the box. Returns what to say.
pub(in crate::app) fn picked(
    app: &mut App,
    text: &str,
    state: &mut InText,
    picked: Picked,
) -> Option<String> {
    state.look_again();
    match picked {
        Picked::IgnoreAll(word) => app.spelling.ignored.push(super::plain(&word)),
        Picked::Add(word) => return add_word(app, &word).err().map(|why| not_added(&why)),
        Picked::CheckSpelling => return start(app, text, state),
    }
    None
}

fn not_added(why: &str) -> String {
    format!("The word could not be added to the custom dictionary.\n{why}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ignore,
    IgnoreAll,
    Change,
    ChangeAll,
    Add,
    Suggest,
    Close,
}

/// Show the window and do what is answered. Returns what to say.
pub(in crate::app) fn show(
    app: &mut App,
    ctx: &egui::Context,
    text: &mut String,
    state: &mut InText,
    fresh: bool,
) -> Option<String> {
    let check = state.check.as_mut()?;
    let answer = draw(ctx, text, check, fresh)?;
    // What it leads to is drawn next, without waiting for the pointer.
    ctx.request_repaint();
    let mut from = check.at.end;
    match answer {
        Answer::Close => {
            state.check = None;
            return None;
        }
        Answer::Suggest => {
            check.suggest(app);
            return None;
        }
        Answer::Ignore => {}
        Answer::IgnoreAll => app.spelling.ignored.push(super::plain(&check.word)),
        Answer::Add => {
            if let Err(why) = add_word(app, &check.word) {
                return Some(not_added(&why));
            }
        }
        Answer::Change | Answer::ChangeAll => {
            if answer == Answer::ChangeAll {
                // From the last one back, so that the places of the others stay right.
                let same = words::words(text, &app.preferences.spelling);
                let same = same.into_iter().filter(|at| at.start >= from);
                let same: Vec<_> = same.filter(|at| text[at.clone()] == check.word).collect();
                for at in same.into_iter().rev() {
                    text.replace_range(at, &check.change_to);
                }
            }
            text.replace_range(check.at.clone(), &check.change_to);
            from = check.at.start + check.change_to.len();
        }
    }
    state.look_again();
    state.check = Check::next(app, text, from);
    state.check.is_none().then(complete)
}

fn field_id() -> Id {
    Id::unique("spelling change to")
}

fn draw(ctx: &egui::Context, text: &str, check: &mut Check, fresh: bool) -> Option<Answer> {
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    // Enter on a focused button or suggestion is that one's.
    let focused = ctx.memory(|memory| memory.focused());
    let free = !fresh && focused.is_none_or(|at| at == field_id());
    let enter = free && ctx.input(|input| input.key_pressed(Key::Enter));
    let answer = plain_window(ctx, "Spelling", WINDOW, |ui| {
        let all = ui.max_rect();
        let (left, right) = all.split_left_right_at_x(all.right() - BUTTON);
        let left = left.with_max_x(left.right() - 12.0);
        let mut answer = None;
        ui.scope_builder(UiBuilder::new().max_rect(left), |ui| answer = word(ui, text, check));
        let changes = !check.change_to.trim().is_empty();
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
            ui.add_space(18.0);
            let mut button = |ui: &mut Ui, enabled: bool, name: &str, picked: Answer| {
                let button = Button::new(name).min_size(vec2(BUTTON, 26.0));
                if ui.add_enabled(enabled, button).clicked() {
                    answer = Some(picked);
                }
            };
            button(ui, true, "Ignore", Answer::Ignore);
            button(ui, true, "Ignore All", Answer::IgnoreAll);
            button(ui, true, "Add", Answer::Add);
            ui.add_space(12.0);
            button(ui, changes, "Change", Answer::Change);
            button(ui, changes, "Change All", Answer::ChangeAll);
            button(ui, check.suggestions.is_none(), "Suggest", Answer::Suggest);
            ui.add_space(12.0);
            button(ui, true, "Close", Answer::Close);
        });
        answer.or((enter && changes).then_some(Answer::Change))
    });
    escape.then_some(Answer::Close).or(answer)
}

/// The word in its text, what to change it to, and the suggestions.
fn word(ui: &mut Ui, text: &str, check: &mut Check) -> Option<Answer> {
    let mut answer = None;
    ui.label(label("Not in dictionary:"));
    let colours = colours::windows::of(ui.ctx());
    let edge = Stroke::new(1.0, colours.edge);
    let width = ui.available_width();
    let (at, _) = ui.allocate_exact_size(vec2(width, 62.0), Sense::hover());
    ui.painter().rect(at, CornerRadius::ZERO, colours.field, edge, StrokeKind::Inside);
    let inside = UiBuilder::new().max_rect(at.shrink(5.0));
    ui.scope_builder(inside, |ui| {
        ScrollArea::vertical()
            .id_salt("in its text")
            .auto_shrink(false)
            .show(ui, |ui| ui.label(around(ui, text, &check.at)));
    });
    ui.add_space(4.0);
    let name = ui.label(label("Change to:"));
    let edit = TextEdit::singleline(&mut check.change_to).id(field_id()).desired_width(width - 8.0);
    let mut field = edit.show(ui);
    if std::mem::take(&mut check.new) {
        let all = CCursorRange::select_all(&field.galley);
        field.state.cursor.set_char_range(Some(all));
        field.state.store(ui.ctx(), field.response.id);
        field.response.request_focus();
    }
    let _ = field.response.response.clone().labelled_by(name.id);
    ui.add_space(4.0);
    ui.label(label("Suggestions:"));
    let at = Rect::from_min_max(ui.cursor().min, ui.max_rect().max);
    ui.painter().rect(at, CornerRadius::ZERO, colours.field, edge, StrokeKind::Inside);
    ui.scope_builder(UiBuilder::new().max_rect(at.shrink(3.0)), |ui| {
        ScrollArea::vertical().id_salt("suggestions").auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let suggestions = check.suggestions.as_deref().unwrap_or_default();
            for one in suggestions {
                let row = row(ui, one, *one == check.change_to);
                if row.clicked() || row.double_clicked() {
                    check.change_to.clone_from(one);
                }
                if row.double_clicked() {
                    answer = Some(Answer::Change);
                }
            }
            if check.suggestions.as_ref().is_some_and(Vec::is_empty) {
                ui.label(label("(no suggestions)"));
            }
        });
    });
    answer
}

/// One line of a list.
pub(super) fn row(ui: &mut Ui, name: &str, picked: bool) -> egui::Response {
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, picked, name));
    let colours = colours::windows::of(ui.ctx());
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
    let painter = ui.painter().with_clip_rect(row.intersect(ui.clip_rect()));
    painter.text(from, egui::Align2::LEFT_CENTER, name, font, ink);
    response
}

/// The text round the wrong word, which is red.
fn around(ui: &Ui, text: &str, at: &Range<usize>) -> LayoutJob {
    let (before, after) = (&text[..at.start], &text[at.end..]);
    let from = before.char_indices().rev().nth(AROUND - 1).map_or(0, |(at, _)| at);
    let to = after.char_indices().nth(AROUND).map_or(after.len(), |(at, _)| at);
    let ink = colours::windows::of(ui.ctx()).words;
    let wrong = colours::text::of(ui.ctx()).wrong_ink;
    let font = FontId::proportional(13.0);
    let mut job = LayoutJob::default();
    let mut add = |words: &str, ink| {
        job.append(words, 0.0, TextFormat::simple(font.clone(), ink));
    };
    add(if from > 0 { "..." } else { "" }, ink);
    add(&before[from..], ink);
    add(&text[at.clone()], wrong);
    add(&after[..to], ink);
    add(if to < after.len() { "..." } else { "" }, ink);
    job
}
