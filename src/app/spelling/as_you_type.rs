//! The spell checker in the box the words are typed in: wrong words get a red wave under them, a
//! right-click on one offers what may have been meant, and slips are put right once the word is
//! typed.

use std::ops::Range;

use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditOutput;
use egui::{Event, Key, Popup, PopupCloseBehavior, Rect, SetOpenCommand, Shape};
use egui::{Stroke, Ui, pos2};

use super::super::App;
use super::super::{colours, menus};
use super::corrections;
use super::window::Check;

/// The most suggestions in the right-click menu.
const OFFERED: usize = 5;

/// What the spell checker keeps of a text window.
#[derive(Debug, Clone, PartialEq, Default)]
pub(in crate::app) struct InText {
    /// The text that was looked up last, and where its wrong words are, in bytes.
    marks: Option<(String, Vec<Range<usize>>)>,
    /// The wrong word that was right-clicked, while its menu is open.
    menu: Option<Menu>,
    /// What was picked in that menu for the whole app to do.
    pub picked: Option<Picked>,
    /// The Spelling window, when it is open over the text's.
    pub check: Option<Check>,
    /// The keyboard goes back to the box, at the end of its text.
    pub go_back: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Menu {
    /// Where the word is in the text, in bytes.
    at: Range<usize>,
    word: String,
    suggestions: Vec<String>,
}

/// A row of the right-click menu that is not a suggestion.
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
        state.menu = None;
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
    if shown.response.secondary_clicked() {
        let clicked = shown.response.interact_pointer_pos().filter(|_| shown.galley.text() == text);
        // The click moved the caret into the word, so one that was still being typed counts too.
        let word = clicked.and_then(|clicked| {
            wrong.iter().find(|word| {
                let places = places(shown, letters(text, word.start)..letters(text, word.end));
                places.iter().any(|place| place.contains(clicked))
            })
        });
        state.menu = word.map(|at| {
            let word = text[at.clone()].to_string();
            let mut suggestions = app.spelling.suggestions(&word, options);
            suggestions.truncate(OFFERED);
            Menu { at: at.clone(), word, suggestions }
        });
    }
    // The keyboard still types in the box while the menu is open.
    if state.menu.as_ref().is_some_and(|menu| text.get(menu.at.clone()) != Some(&menu.word)) {
        state.menu = None;
    }
    if let Some((at, word)) = menu(shown, state) {
        let caret = letters(text, at.start) + word.chars().count();
        change(ui, shown, text, at, &word, caret);
        shown.response.request_focus();
    }
}

/// Show the right-click menu while it is open. Returns the word to change, and to what.
fn menu(shown: &TextEditOutput, state: &mut InText) -> Option<(Range<usize>, String)> {
    let response = &shown.response.response;
    let set = match &state.menu {
        None => Some(SetOpenCommand::Bool(false)),
        Some(_) if response.secondary_clicked() => Some(SetOpenCommand::Bool(true)),
        Some(_) => None,
    };
    let popup = Popup::context_menu(response)
        .open_memory(set)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .style(menus::menu_look as fn(&mut egui::Style));
    let menu = state.menu.as_ref()?;
    let (mut changed, mut picked) = (None, None);
    let still = popup.show(|ui| {
        let own = ["(no suggestions)", "Ignore All", "Add to Dictionary", "Check Spelling..."];
        let names = own.into_iter().chain(menu.suggestions.iter().map(String::as_str));
        let names: Vec<_> = names.map(|name| (name.to_string(), String::new())).collect();
        ui.set_width(menus::width_of(ui, &names));
        for suggestion in &menu.suggestions {
            if menus::plain_row(ui, suggestion).clicked() {
                changed = Some((menu.at.clone(), suggestion.clone()));
            }
        }
        if menu.suggestions.is_empty() {
            menus::greyed_row(ui, "(no suggestions)");
        }
        menus::line(ui);
        if menus::plain_row(ui, "Ignore All").clicked() {
            picked = Some(Picked::IgnoreAll(menu.word.clone()));
        }
        if menus::plain_row(ui, "Add to Dictionary").clicked() {
            picked = Some(Picked::Add(menu.word.clone()));
        }
        menus::line(ui);
        if menus::plain_row(ui, "Check Spelling...").clicked() {
            picked = Some(Picked::CheckSpelling);
        }
        if changed.is_some() || picked.is_some() {
            ui.close();
        }
    });
    if let Some(shown) = &still
        && response.secondary_clicked()
    {
        // The click brought the text's window to the front, over a menu that was open already.
        response.ctx.move_to_top(shown.response.layer_id);
    }
    if picked.is_some() {
        response.request_focus();
        state.picked = picked;
    }
    if still.is_none() || changed.is_some() || state.picked.is_some() {
        state.menu = None;
    }
    changed
}

/// Where these letters are on the screen, a place for each line they are on.
fn places(shown: &TextEditOutput, word: Range<usize>) -> Vec<Rect> {
    let from = shown.galley_pos.to_vec2();
    // A word that is longer than the box goes on in the next line.
    let mut lines: Vec<Rect> = Vec::new();
    for at in word {
        let start = CCursor { index: at.into(), prefer_next_row: true };
        let end = CCursor { index: (at + 1).into(), prefer_next_row: false };
        let start = shown.galley.pos_from_cursor(start).left_top() + from;
        let end = shown.galley.pos_from_cursor(end).left_bottom() + from;
        match lines.last_mut().filter(|line| line.bottom() == end.y) {
            Some(line) => line.max = end,
            None => lines.push(Rect::from_min_max(start, end)),
        }
    }
    lines
}

/// Draw a wave under these letters.
fn underline(ui: &Ui, shown: &TextEditOutput, word: Range<usize>) {
    let painter = ui.painter().with_clip_rect(shown.text_clip_rect.expand2(egui::vec2(0.0, 2.0)));
    let wave = Stroke::new(1.0, colours::text::of(ui.ctx()).wrong_word);
    for line in places(shown, word) {
        let (start, end) = (line.left_bottom(), line.right_bottom());
        let steps = ((end.x - start.x) / 2.0).ceil().max(1.0) as usize;
        let point = |step: usize| {
            let up = if step.is_multiple_of(2) { 0.0 } else { 1.5 };
            pos2((start.x + step as f32 * 2.0).min(end.x), start.y - up)
        };
        let points = (0..=steps).map(point).collect();
        painter.add(Shape::line(points, wave));
    }
}

/// Put this word in the place of the one there, and the caret after this many letters. Undo in the
/// box takes that back.
fn change(
    ui: &Ui,
    shown: &mut TextEditOutput,
    text: &mut String,
    at: Range<usize>,
    word: &str,
    caret: usize,
) {
    let range = shown.cursor_range.unwrap_or_else(|| CCursorRange::one(CCursor::new(caret)));
    let mut undoer = shown.state.undoer();
    undoer.add_undo(&(range, text.clone()));
    shown.state.set_undoer(undoer);
    text.replace_range(at, word);
    put_caret(ui, shown, caret);
    ui.ctx().request_repaint();
}

/// Put right the word that was ended just now.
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
    let was = text[at.clone()].chars().count();
    change(ui, shown, text, at, &word, caret + word.chars().count() - was);
}
