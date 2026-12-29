//! The Spell Checker page of Preferences: what is looked up and put right, the custom dictionary
//! and the main ones.

use std::path::PathBuf;
use std::time::Duration;

use egui::{Checkbox, Rect, Role, Ui, UiBuilder, WidgetInfo, vec2};
use egui::{Color32, CornerRadius, Id, ScrollArea, Sense, Stroke, StrokeKind, TextEdit};

use super::super::App;
use super::super::fill_picker::icon_button;
use super::super::icons;
use super::super::open::Browsing;
use super::super::page_settings::{group, words};
use super::super::plain_window::EDGE;
use super::window::row;
use super::{SpellingOptions, Wanted, dictionaries, usual_custom, usual_main};

/// What the page keeps while Preferences is open.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::app) struct Page {
    /// The custom dictionary, as it is typed.
    custom: String,
    main: Vec<PathBuf>,
    /// The main dictionary that is picked.
    picked: usize,
    /// The dictionaries on this computer, and those openscrap brings.
    found: Vec<PathBuf>,
    usual_custom: Option<PathBuf>,
    usual_main: Vec<PathBuf>,
    /// The file to ask for.
    wanted: Option<Wanted>,
}

impl Page {
    pub fn new(app: &App) -> Page {
        let options = &app.preferences.spelling;
        // The system's own go before one of the same name that openscrap brings.
        let folders: Vec<PathBuf> =
            app.spelling.folders.iter().chain(&app.spelling.builtin).cloned().collect();
        let found = dictionaries::find(&folders);
        let usual_custom = usual_custom(app);
        let usual_main = usual_main(&app.spelling);
        let custom = options.custom.as_ref().or(usual_custom.as_ref());
        Page {
            custom: custom.map_or(String::new(), |file| file.display().to_string()),
            main: options.main.clone().unwrap_or_else(|| usual_main.clone()),
            picked: 0,
            found,
            usual_custom,
            usual_main,
            wanted: None,
        }
    }

    /// Give the options the dictionaries that are set. The usual ones are not named, so that they
    /// go on following the system's language. An error says what is wrong.
    pub fn give(&self, options: &mut SpellingOptions) -> Result<(), String> {
        let custom = PathBuf::from(self.custom.trim());
        let usual = custom.as_os_str().is_empty() || Some(&custom) == self.usual_custom.as_ref();
        if !usual && (!custom.is_absolute() || custom.is_dir()) {
            return Err("Please enter the custom dictionary's whole path, with its name.".into());
        }
        options.custom = (!usual).then_some(custom);
        options.main = (self.main != self.usual_main).then(|| self.main.clone());
        Ok(())
    }
}

/// The id of the field for the custom dictionary: Enter in it is OK.
pub(in crate::app) fn field_id() -> Id {
    Id::unique("custom dictionary")
}

/// Ask for the file that Browse is for, and take the one that was picked. Returns what is wrong
/// with it.
pub(in crate::app) fn browse(
    app: &mut App,
    ctx: &egui::Context,
    page: &mut Page,
) -> Option<String> {
    if let Some(wanted) = page.wanted.take() {
        let at = match wanted {
            Wanted::Custom => Some(PathBuf::from(page.custom.trim())),
            Wanted::Main => page.main.get(page.picked).or(page.found.first()).cloned(),
        };
        let folder = at.as_deref().and_then(std::path::Path::parent);
        let asked = (app.spelling.browse)(app.file_window.clone(), wanted, folder);
        app.spelling.browsing = Some((wanted, asked));
    }
    let (wanted, asked) = app.spelling.browsing.as_ref()?;
    let Some(answer) = Browsing::answer(asked) else {
        ctx.request_repaint_after(Duration::from_millis(100));
        return None;
    };
    let wanted = *wanted;
    app.spelling.browsing = None;
    ctx.request_repaint();
    let file = answer?;
    match wanted {
        Wanted::Custom => page.custom = file.display().to_string(),
        Wanted::Main => {
            if let Err(why) = dictionaries::read(&file) {
                return Some(format!("The dictionary could not be added.\n{why}"));
            }
            page.add(file);
        }
    }
    None
}

/// The file window's answer is not waited for any more.
pub(in crate::app) fn close(app: &mut App) {
    app.spelling.browsing = None;
}

impl Page {
    fn add(&mut self, file: PathBuf) {
        let there = self.main.iter().position(|one| *one == file);
        self.picked = there.unwrap_or(self.main.len());
        if there.is_none() {
            self.main.push(file);
        }
    }
}

pub(in crate::app) fn show(ui: &mut Ui, options: &mut SpellingOptions, page: &mut Page) {
    group(ui, "Options", |ui| {
        // Close together, so that the whole page fits.
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.spacing_mut().interact_size.y = 16.0;
        for (on, name) in [
            (&mut options.as_you_type, "Check spelling as you type"),
            (&mut options.auto_correct, "Auto-correct text as you type"),
            (&mut options.always_suggest, "Always suggest corrections"),
            (&mut options.ignore_uppercase, "Ignore words in UPPERCASE"),
            (&mut options.ignore_numbers, "Ignore words with numbers"),
            (&mut options.ignore_addresses, "Ignore Internet and file addresses"),
            (&mut options.two_capitals, "Correct two initial capitals"),
            (&mut options.main_only, "Suggest from main dictionaries only"),
            (&mut options.capitalize_sentences, "Capitalize sentences"),
        ] {
            ui.add(Checkbox::new(on, words(name)));
        }
    });
    ui.add_space(4.0);
    let label = ui.label(words("Custom dictionary:"));
    ui.horizontal(|ui| {
        let width = ui.available_width() - 84.0;
        let field = TextEdit::singleline(&mut page.custom).id(field_id()).desired_width(width);
        ui.add(field).labelled_by(label.id);
        if ui.button("Browse...").clicked() {
            page.wanted = Some(Wanted::Custom);
        }
    });
    ui.add_space(4.0);
    ui.label(words("Main Dictionaries"));
    main_dictionaries(ui, page);
}

/// The list of main dictionaries, and the buttons over it.
fn main_dictionaries(ui: &mut Ui, page: &mut Page) {
    page.picked = page.picked.min(page.main.len().saturating_sub(1));
    let (at, count) = (page.picked, page.main.len());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let add = ui.menu_button("      Add", |ui| {
            let new: Vec<PathBuf> =
                page.found.iter().filter(|one| !page.main.contains(one)).cloned().collect();
            ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                for file in new {
                    let button = ui.button(dictionaries::name(&file));
                    if button.on_hover_text(file.display().to_string()).clicked() {
                        page.add(file);
                    }
                }
            });
            ui.separator();
            if ui.button("From a file...").clicked() {
                page.wanted = Some(Wanted::Main);
            }
        });
        let add = add.response;
        add.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Add"));
        let left = add.rect.left_center() + vec2(5.0, -icons::SIZE / 2.0);
        let left = Rect::from_min_size(left, vec2(icons::SIZE, icons::SIZE));
        icons::draw(ui.painter(), left, icons::new, true);
        if icon_button(ui, count > 0, "Delete", icons::delete) {
            page.main.remove(at);
        }
        if icon_button(ui, at > 0, "Move Up", icons::next_above) {
            page.main.swap(at, at - 1);
            page.picked = at - 1;
        }
        if icon_button(ui, at + 1 < count, "Move Down", icons::next_below) {
            page.main.swap(at, at + 1);
            page.picked = at + 1;
        }
    });
    let (list, _) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), Sense::hover());
    let edge = Stroke::new(1.0, EDGE);
    ui.painter().rect(list, CornerRadius::ZERO, Color32::WHITE, edge, StrokeKind::Inside);
    ui.scope_builder(UiBuilder::new().max_rect(list.shrink(3.0)), |ui| {
        ScrollArea::vertical().id_salt("main dictionaries").auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (at, file) in page.main.iter().enumerate() {
                let row = row(ui, &dictionaries::name(file), at == page.picked);
                if row.on_hover_text(file.display().to_string()).clicked() {
                    page.picked = at;
                }
            }
            if page.main.is_empty() {
                // The list is white in Dark Mode too, for now.
                let none = words("No dictionary was found for your language. Add one.");
                ui.label(none.color(Color32::BLACK));
            }
        });
    });
}
