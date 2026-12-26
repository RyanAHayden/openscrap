//! File > New: the "Create New Scrapbook" window, with the themes of the user's install and a name
//! for the new scrapbook. Also the search for that install when it was not found.
//!
//! What the original does, and where this differs, is in `research/new-scrapbook.md`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use egui::{
    Button, Color32, FontId, Id, Key, Label, Modifiers, Rect, RichText, Stroke, TextEdit, Ui,
    UiBuilder, pos2, vec2,
};

use super::artwork::{self, Lean};
use super::open::{self, Browsing, Picture};
use super::page_dialogs::PageDialog;
use super::save::{self, Dialog};
use super::{App, thumbnails};
use crate::editor::Editor;
use crate::install::{self, ContentKind, Install, SearchEnv};
use crate::project::Document;
use crate::template::{self, Template, TemplateError};

/// How high the line about a missing install is.
const HINT: f32 = 58.0;

/// Where new scrapbooks come from, apart from the window itself.
#[derive(Debug, Clone)]
pub struct New {
    /// The install's Templates folder.
    pub templates: Option<PathBuf>,
    /// Whether the user's install was found.
    pub found: bool,
    /// The settings file an install the person points to is kept in.
    pub settings: Option<PathBuf>,
    /// Asks for the folder the original is installed in.
    pub browse: fn() -> Browsing,
    /// The folder window's answer, while it is open.
    browsing: Option<Browsing>,
}

impl Default for New {
    fn default() -> New {
        New { templates: None, found: false, settings: None, browse: ask_folder, browsing: None }
    }
}

impl New {
    /// Take the themes from this install.
    pub(super) fn use_install(&mut self, install: &Install) {
        self.templates = install.folder(ContentKind::Templates).map(|folder| folder.path.clone());
        self.found = true;
    }

    /// Whether the folder window is open.
    pub(super) fn is_browsing(&self) -> bool {
        self.browsing.is_some()
    }

    /// Ask for the install's folder.
    pub(super) fn find(&mut self) {
        self.browsing = Some((self.browse)());
    }

    /// Wait for the folder window no more.
    pub(super) fn stop_finding(&mut self) {
        self.browsing = None;
    }
}

fn ask_folder() -> Browsing {
    let dialog = rfd::AsyncFileDialog::new().set_title("Find Scrapbook MAX! 2");
    Browsing::wait_for(dialog.pick_folder())
}

/// A theme in the window; one with no file is the empty page openscrap makes itself.
#[derive(Clone, PartialEq)]
struct Theme {
    name: String,
    file: Option<PathBuf>,
    /// Which of the theme's pages it is, in Page > Add's window.
    page: Option<usize>,
    picture: Picture,
}

/// The window's themes, which is picked, and the name typed. Page > Add shows the same window, with
/// the pages of the themes ([`Themes::of_pages`]).
#[derive(Clone, PartialEq)]
pub(super) struct Themes {
    title: &'static str,
    /// What the name box asks.
    asks: &'static str,
    themes: Vec<Theme>,
    picked: usize,
    /// Whether to scroll to the picked one.
    follow: bool,
    /// The new scrapbook's name.
    pub(super) name: String,
}

impl std::fmt::Debug for Themes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.themes.iter().map(|one| one.name.as_str()).collect();
        f.debug_struct("Themes")
            .field("names", &names)
            .field("picked", &self.picked)
            .field("name", &self.name)
            .finish()
    }
}

impl Themes {
    /// The templates in this folder. The blank one is always there.
    fn new(templates: Option<&Path>, name: String) -> Themes {
        let found = templates.map(template::themes).unwrap_or_default();
        let mut themes: Vec<Theme> = found
            .into_iter()
            .map(|one| Theme {
                name: one.name,
                file: Some(one.file),
                page: None,
                picture: Picture::NotRead,
            })
            .collect();
        if !themes.first().is_some_and(|one| one.name.eq_ignore_ascii_case(template::BLANK)) {
            let name = template::BLANK.to_string();
            themes.insert(0, Theme { name, file: None, page: None, picture: Picture::Missing });
        }
        let (title, asks) = ("Create New Scrapbook", "Give Your Scrapbook A Name:");
        Themes { title, asks, themes, picked: 0, follow: false, name }
    }

    /// The pages of the templates in this folder, for Page > Add. The blank one is always there.
    pub(super) fn of_pages(templates: Option<&Path>, name: String) -> Themes {
        let blank = Theme {
            name: "Blank Page".to_string(),
            file: None,
            page: None,
            picture: Picture::Missing,
        };
        let mut themes = vec![blank];
        for one in templates.map(template::themes).unwrap_or_default() {
            // A template that cannot be read has no pages to offer.
            let map = Template::open(&one.file).and_then(|mut t| t.page_map()).unwrap_or_default();
            themes.extend(map.into_iter().enumerate().map(|(at, page)| Theme {
                name: page.template_name,
                file: Some(one.file.clone()),
                page: Some(at),
                picture: Picture::NotRead,
            }));
        }
        let (title, asks) = ("Add Page", "Give Your Page A Name:");
        Themes { title, asks, themes, picked: 0, follow: false, name }
    }

    /// The picked page's template and its place there; `None` for the blank page.
    pub(super) fn picked_page(&self) -> Option<(&Path, usize)> {
        let picked = &self.themes[self.picked];
        picked.file.as_deref().zip(picked.page)
    }

    /// Move the pick by this many, if there is one there.
    fn step(&mut self, by: isize) {
        if let Some(to) = self.picked.checked_add_signed(by).filter(|to| *to < self.themes.len()) {
            self.picked = to;
            self.follow = true;
        }
    }
}

/// Show the themes, the first one picked.
pub(super) fn show_themes(app: &mut App) {
    app.new.browsing = None;
    let themes = Themes::new(app.new.templates.as_deref(), save::FIRST_NAME.to_string());
    app.save.show(Dialog::New(themes));
}

/// Do what the folder window was answered, if it was: use the install in the folder and keep it
/// in the settings. `back` is the window it was opened from. Returns whether there was an answer.
pub(super) fn find_answered(app: &mut App, ctx: &egui::Context, back: &Dialog) -> bool {
    let Some(browsing) = &app.new.browsing else { return false };
    let Some(answer) = browsing.answer() else {
        ctx.request_repaint_after(Duration::from_millis(100));
        return false;
    };
    app.new.browsing = None;
    let Some(folder) = answer else { return false };
    ctx.request_repaint();
    let Ok(found) = install::find_install(Some(&folder), &SearchEnv::default()) else {
        let text = format!(
            "Scrapbook MAX! 2 is not in this folder:\n{}\n\nPick the folder it is installed in. \
             It has the folders Gallery and Templates in it.",
            folder.display()
        );
        app.save.notice(&text, Some(back.clone()));
        return true;
    };
    app.use_install(&found);
    let back = match back {
        Dialog::New(old) => {
            Dialog::New(Themes::new(app.new.templates.as_deref(), old.name.clone()))
        }
        Dialog::Page(PageDialog::Add(old)) => {
            let themes = Themes::of_pages(app.new.templates.as_deref(), old.name.clone());
            Dialog::Page(PageDialog::Add(themes))
        }
        other => other.clone(),
    };
    let kept = app.new.settings.as_deref().map(|file| install::keep_install(file, &found.root));
    match kept {
        Some(Err(why)) => {
            let text = format!(
                "Scrapbook MAX! 2 was found, but its folder could not be kept for the next \
                 start.\n{why}"
            );
            app.save.notice(&text, Some(back));
        }
        _ => app.save.show(back),
    }
    true
}

/// What was done in the window.
pub(super) enum Answer {
    Ok,
    Cancel,
    Find,
}

/// Show the window and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut themes: Themes, fresh: bool) {
    if find_answered(app, ctx, &Dialog::New(themes.clone())) {
        return;
    }
    let answer = window(&app.new, ctx, &mut themes, true, fresh);
    if answer.is_some() {
        // What it leads to is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
    match answer {
        Some(Answer::Ok) => create(app, themes, false),
        Some(Answer::Cancel) => {
            app.new.stop_finding();
            app.save.leave();
        }
        Some(Answer::Find) => {
            app.new.find();
            app.save.keep(Dialog::New(themes));
        }
        None => app.save.keep(Dialog::New(themes)),
    }
}

/// The window as it stands, under a box that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, themes: &Themes) {
    window(&app.new, ctx, &mut themes.clone(), false, false);
}

/// Make the new scrapbook and open it. `overwrite`: a scrapbook that has its name may be replaced.
pub(super) fn create(app: &mut App, themes: Themes, overwrite: bool) {
    let name = themes.name.trim();
    if let Some(wrong) = save::wrong_name(name) {
        return app.save.notice(wrong, Some(Dialog::New(themes)));
    }
    let made = match app.save.folder.as_ref().map(|folder| folder.join(name)) {
        None => Err("There is no documents folder to make it in.".to_string()),
        Some(folder) if folder.exists() && !overwrite => {
            return app.save.show(Dialog::Replace(themes));
        }
        Some(folder) => make(themes.themes[themes.picked].file.as_deref(), &folder),
    };
    let extras = app.editor.extras.clone();
    match made.and_then(|file| Ok((Editor::open(&file, extras)?, file))) {
        Ok((editor, file)) => {
            app.save.welcomed = false;
            app.save.close();
            app.editor.show_instead(editor);
            app.recent.add(&file);
            // The scrapbook is made, with or without a picture of its own.
            if let Err(why) = thumbnails::write(&mut app.editor, &file) {
                eprintln!("the scrapbook's thumbnail could not be saved: {why}");
            }
        }
        Err(why) => {
            let text = format!("The scrapbook could not be made.\n{why}");
            app.save.notice(&text, Some(Dialog::New(themes)));
        }
    }
}

/// Make a scrapbook in this folder from a template, or with one empty page. Gives back its project
/// file.
pub fn make(template: Option<&Path>, folder: &Path) -> Result<PathBuf, String> {
    let Some(file) = template else {
        return save::create(&Document::new_blank(""), folder, |_| Ok(()));
    };
    let why = |e: TemplateError| format!("{}: {e}", file.display());
    let mut template = Template::open(file).map_err(why)?;
    let document = template.new_project(&template::windows_path(file)).map_err(why)?;
    if document.pages.is_empty() {
        return Err(format!("{}: the template has no pages", file.display()));
    }
    save::create(&document, folder, |new| {
        template.unpack(new).map_err(why)?;
        // Kept until a picture of the first page can be drawn.
        match template.thumbnail() {
            Ok(picture) => {
                let to = new.join(template::THUMBNAIL_ENTRY);
                std::fs::write(&to, picture).map_err(|e| format!("{}: {e}", to.display()))
            }
            Err(TemplateError::Missing(_)) => Ok(()),
            Err(e) => Err(why(e)),
        }
    })
}

/// Draw the window. `live`: it takes keys and clicks. While the folder window is open, only
/// Cancel does.
pub(super) fn window(
    new: &New,
    ctx: &egui::Context,
    themes: &mut Themes,
    live: bool,
    fresh: bool,
) -> Option<Answer> {
    let browsing = new.is_browsing();
    let field = Id::unique((themes.title, "name"));
    // Read before the field sees them: Escape would only leave it.
    let keys = live && !fresh;
    let pressed = |key| keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let escape = pressed(Key::Escape);
    let enter = keys && !browsing && ctx.input(|input| input.key_pressed(Key::Enter));
    // In the name, the arrows move the cursor.
    let typing = ctx.memory(|memory| memory.has_focus(field));
    let steps = [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown]
        .map(|key| !typing && !browsing && pressed(key));

    let Themes { title, asks, name, .. } = themes;
    let (title, asks) = (*title, *asks);
    let mut typed = std::mem::take(name);
    let (picked, button) = artwork::window(
        ctx,
        title,
        "Select a Theme:",
        |ui| {
            if browsing {
                ui.disable();
            }
            let columns = open::columns_in(ui);
            let across = columns as isize;
            for (stepped, by) in steps.into_iter().zip([-1, 1, -across, across]) {
                if stepped {
                    themes.step(by);
                }
            }
            panel(ui, themes, columns, new.found)
        },
        |ui| {
            let strip = ui.max_rect();
            let width = (strip.width() - 260.0).clamp(120.0, 354.0);
            let (place, caption) = artwork::name_tab(ui, width, asks);
            let mut picked = None;
            let buttons = Rect::from_min_max(pos2(strip.left() + width + 5.0, strip.top()), {
                strip.right_bottom() + vec2(34.0, 0.0)
            });
            ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
                if browsing {
                    ui.disable();
                }
                // An edge when it has no focus, too.
                let edge = Stroke::new(1.0, Color32::from_gray(160));
                ui.visuals_mut().widgets.inactive.bg_stroke = edge;
                let edit = TextEdit::singleline(&mut typed)
                    .id(field)
                    .font(FontId::proportional(14.0))
                    .desired_width(place.width() - 8.0);
                let mut shown = edit.show(ui);
                if fresh {
                    let all = egui::text::CCursorRange::select_all(&shown.galley);
                    shown.state.cursor.set_char_range(Some(all));
                    shown.state.store(ui.ctx(), shown.response.id);
                    shown.response.request_focus();
                }
                let _ = shown.response.response.clone().labelled_by(caption);
            });
            ui.scope_builder(UiBuilder::new().max_rect(buttons), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.add_enabled_ui(!browsing, |ui| {
                        if artwork::button(ui, "OK", 120.0, Lean::Left) {
                            picked = Some(Answer::Ok);
                        }
                    });
                    if artwork::button(ui, "Cancel", 120.0, Lean::Right) {
                        picked = Some(Answer::Cancel);
                    }
                });
            });
            picked
        },
    );
    themes.name = typed;
    if !live {
        return None;
    }
    // Enter on a focused button is that button's.
    button.or(picked).or(escape.then_some(Answer::Cancel)).or(enter.then_some(Answer::Ok))
}

/// The themes, and a line under them when the install they come from was not found.
fn panel(ui: &mut Ui, themes: &mut Themes, columns: usize, found: bool) -> Option<Answer> {
    let all = ui.available_rect_before_wrap();
    let foot = if found { 0.0 } else { HINT };
    let (above, below) = all.split_top_bottom_at_y(all.bottom() - foot);
    let mut answer = None;
    ui.scope_builder(UiBuilder::new().max_rect(above), |ui| {
        let Themes { themes, picked, follow, .. } = themes;
        let follow = std::mem::take(follow).then_some(*picked);
        open::grid(ui, themes.len(), columns, follow, |ui, at, place| {
            let theme = &mut themes[at];
            if theme.picture == Picture::NotRead {
                let read = theme.file.as_deref().and_then(|file| {
                    let mut template = Template::open(file).ok()?;
                    let picture = match theme.page {
                        Some(page) => template.page_thumbnail(page).ok()?,
                        None => template.thumbnail().ok()?,
                    };
                    thumbnails::from_bytes(&picture)
                });
                theme.picture = Picture::load(ui.ctx(), &theme.name, read);
            }
            let id = ("theme", at);
            let response =
                open::thumbnail(ui, place, id, &theme.name, &theme.picture, *picked == at);
            if response.clicked() {
                *picked = at;
                // The arrows go from theme to theme now.
                response.request_focus();
            }
            if response.double_clicked() {
                answer = Some(Answer::Ok);
            }
        });
    });
    if !found {
        let inside = UiBuilder::new().max_rect(below.shrink2(vec2(14.0, 6.0)));
        if ui.scope_builder(inside, not_found).inner {
            answer = Some(Answer::Find);
        }
    }
    answer
}

/// Say that the user's install was not found, with a button to find it. Returns whether that was
/// clicked.
pub(super) fn not_found(ui: &mut Ui) -> bool {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let edge = Stroke::new(1.0, Color32::from_gray(160));
        ui.visuals_mut().widgets.inactive.bg_stroke = edge;
        let clicked = ui.add(Button::new("Find It...").min_size(vec2(84.0, 28.0))).clicked();
        ui.add_space(8.0);
        let text = "Scrapbook MAX! 2 was not found on this computer. Its themes, papers and fonts \
                    come from your own copy. If you have one, show openscrap its folder.";
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(Label::new(RichText::new(text).size(13.0).color(Color32::BLACK)).wrap());
        });
        clicked
    })
    .inner
}
