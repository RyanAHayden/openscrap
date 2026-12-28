//! The spell checker in the box the words are typed in: wrong words get a red wave under them, a
//! right-click offers what may have been meant, and slips are put right once the word is typed.

use std::ops::Range;

use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditOutput;
use egui::{Button, Color32, Event, Key, Pos2, Shape, Stroke, Ui, pos2};

use super::super::App;
use super::corrections;
use super::window::Check;

const WAVE: Color32 = Color32::from_rgb(214, 30, 30);
/// The most suggestions in the right-click menu.
const OFFERED: usize = 5;

/// What the spell checker keeps of a text window.
#[derive(Debug, Clone, PartialEq, Default)]
pub(in crate::app) struct InText {
    /// The text that was looked up last, and where its wrong words are, in bytes.
    marks: Option<(String, Vec<Range<usize>>)>,
    /// The wrong word that was right-clicked.
    menu: Option<Menu>,
    /// What was picked in the right-click menu for the whole app.
    pub picked: Option<Picked>,
    /// The Spelling window, when it is open over the text's.
    pub check: Option<Check>,
    /// The keyboard goes back to the box, at the end of its text.
    pub go_back: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Menu {
    at: Range<usize>,
    word: String,
    suggestions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::app) enum Picked {
    IgnoreAll(String),
    Add(String),
    CheckSpelling,
}

impl InText {
    /// Look the words up again: other ones are right now.
    pub fn look_again(&mut self) {
        self.marks = None;
    }
}

/// How many bytes of the text come before this many letters.
fn bytes(text: &str, letters: usize) -> usize {
    text.char_indices().nth(letters).map_or(text.len(), |(at, _)| at)
}

fn letters(text: &str, bytes: usize) -> usize {
    text[..bytes].chars().count()
}

/// Put the caret after this many letters.
fn put_caret(ui: &Ui, shown: &mut TextEditOutput, at: usize) {
    let range = CCursorRange::one(CCursor::new(at));
    shown.state.cursor.set_char_range(Some(range));
    shown.state.clone().store(ui.ctx(), shown.response.id);
}

/// Check what is in the box, after it is drawn.
pub(in crate::app) fn check(
    app: &App,
    ui: &mut Ui,
    shown: &mut TextEditOutput,
    text: &mut String,
    state: &mut InText,
) {
    put_right(app, ui, shown, text);
    if std::mem::take(&mut state.go_back) {
        put_caret(ui, shown, text.chars().count());
        shown.response.request_focus();
    }
    let options = &app.preferences.spelling;
    if !options.as_you_type {
        state.marks = None;
        return;
    }
    if state.marks.as_ref().is_none_or(|(of, _)| of != text) {
        state.marks = Some((text.clone(), app.spelling.wrong(text, options)));
    }
    let wrong = state.marks.as_ref().map_or(&[][..], |(_, wrong)| wrong);
    // What is drawn is the text before a slip was put right: its marks come with the next frame.
    if shown.galley.text() == text {
        // The word that is being typed is not finished.
        let caret =
            shown.cursor_range.filter(|range| range.is_empty() && shown.response.has_focus());
        let caret = caret.map(|range| bytes(text, range.primary.index.0));
        for word in wrong.iter().filter(|word| Some(word.end) != caret) {
            underline(ui, shown, letters(text, word.start)..letters(text, word.end));
        }
    }
    if shown.response.secondary_clicked()
        && let Some(at) = shown.response.interact_pointer_pos()
    {
        let at = shown.galley.cursor_from_pos(at - shown.galley_pos);
        let at = bytes(text, at.index.0);
        let word = wrong.iter().find(|word| (word.start..=word.end).contains(&at));
        state.menu = word.map(|at| {
            let word = text[at.clone()].to_string();
            let mut suggestions = app.spelling.suggestions(&word, options);
            suggestions.truncate(OFFERED);
            Menu { at: at.clone(), word, suggestions }
        });
    }
    let mut changed = None;
    shown.response.context_menu(|ui| changed = menu(ui, state));
    if let Some((at, word)) = changed
        && text.get(at.clone()).is_some()
    {
        text.replace_range(at.clone(), &word);
        put_caret(ui, shown, letters(text, at.start + word.len()));
        shown.response.request_focus();
        ui.ctx().request_repaint();
    }
}

/// The right-click menu. Returns the word to change, and to what.
fn menu(ui: &mut Ui, state: &mut InText) -> Option<(Range<usize>, String)> {
    let mut changed = None;
    if let Some(menu) = &state.menu {
        for suggestion in &menu.suggestions {
            if ui.button(suggestion).clicked() {
                changed = Some((menu.at.clone(), suggestion.clone()));
            }
        }
        if menu.suggestions.is_empty() {
            ui.add_enabled(false, Button::new("(no suggestions)"));
        }
        ui.separator();
        if ui.button("Ignore All").clicked() {
            state.picked = Some(Picked::IgnoreAll(menu.word.clone()));
        }
        if ui.button("Add to Dictionary").clicked() {
            state.picked = Some(Picked::Add(menu.word.clone()));
        }
        ui.separator();
    }
    if ui.button("Check Spelling...").clicked() {
        state.picked = Some(Picked::CheckSpelling);
    }
    changed
}

/// Draw a wave under these letters.
fn underline(ui: &Ui, shown: &TextEditOutput, word: Range<usize>) {
    let painter = ui.painter().with_clip_rect(shown.text_clip_rect.expand2(egui::vec2(0.0, 2.0)));
    let from = shown.galley_pos.to_vec2();
    // A word that is longer than the box goes on in the next line.
    let mut lines: Vec<(Pos2, Pos2)> = Vec::new();
    for at in word {
        let start = CCursor { index: at.into(), prefer_next_row: true };
        let end = CCursor { index: (at + 1).into(), prefer_next_row: false };
        let start = shown.galley.pos_from_cursor(start).left_bottom() + from;
        let end = shown.galley.pos_from_cursor(end).left_bottom() + from;
        match lines.last_mut().filter(|(_, last)| last.y == end.y) {
            Some((_, last)) => *last = end,
            None => lines.push((start, end)),
        }
    }
    for (start, end) in lines {
        let steps = ((end.x - start.x) / 2.0).ceil().max(1.0) as usize;
        let point = |step: usize| {
            let up = if step.is_multiple_of(2) { 0.0 } else { 1.5 };
            pos2((start.x + step as f32 * 2.0).min(end.x), start.y - up)
        };
        let points = (0..=steps).map(point).collect();
        painter.add(Shape::line(points, Stroke::new(1.0, WAVE)));
    }
}

/// Put right the word that was ended just now. Undo in the box takes that back.
fn put_right(app: &App, ui: &Ui, shown: &mut TextEditOutput, text: &mut String) {
    let typed = shown.response.changed()
        && ui.input(|input| {
            input.events.iter().any(|event| match event {
                Event::Text(typed) => typed.ends_with(corrections::ends_word),
                Event::Key { key: Key::Enter, pressed, .. } => *pressed,
                _ => false,
            })
        });
    let Some(range) = shown.cursor_range.filter(|range| typed && range.is_empty()) else { return };
    let caret = range.primary.index.0;
    let before = &text[..bytes(text, caret)];
    let options = &app.preferences.spelling;
    let Some((at, word)) = corrections::correct(&app.spelling, options, before) else { return };
    let mut undoer = shown.state.undoer();
    undoer.add_undo(&(range, text.clone()));
    shown.state.set_undoer(undoer);
    let was = text[at.clone()].chars().count();
    text.replace_range(at, &word);
    put_caret(ui, shown, caret + word.chars().count() - was);
    ui.ctx().request_repaint();
}
