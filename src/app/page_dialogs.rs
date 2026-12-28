//! The Page menu's boxes: Add Page with the pages of the user's themes, Rename Page, Organize Pages,
//! the question before a page is removed, and what cannot be done.
//!
//! What the original does, and where this differs, is in `research/page-tabs.md`.

use egui::text::LayoutJob;
use egui::{
    Align, Button, Color32, CornerRadius, FontId, Frame, Key, Modifiers, Response, RichText,
    ScrollArea, Sense, Shape, Stroke, TextFormat, Ui, pos2, vec2,
};

use super::new_scrapbook::{self, Answer, Themes};
use super::page_settings::{self, Settings};
use super::save::{self, Dialog, Sign};
use super::{App, help, import_pages};
use crate::editor::MAX_PAGES;

mod theme_page;
pub(super) use theme_page::ThemePictures;

/// How high the list of Organize Pages is.
const LIST: f32 = 190.0;

/// One of the Page menu's boxes.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum PageDialog {
    /// The themes' pages, to add one.
    Add(Themes),
    /// Whether to remove the page shown.
    Remove,
    /// The page's new name.
    Rename(String),
    /// The pages, to put them in another order.
    Organize(Organize),
    /// The saved scrapbooks and their pages, to import some.
    Import(Box<import_pages::Import>),
    /// The page's background and size.
    Settings(Box<Settings>),
    /// Whether what is on the page is to fit the new size it was given there.
    Fit(Box<Settings>),
    /// What cannot be done. Then the box it came from is back.
    Tell(&'static str, Sign, String, Option<Box<PageDialog>>),
}

/// The list of Organize Pages.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Organize {
    /// The pages' names, in the new order, with the place each has now.
    pages: Vec<(usize, String)>,
    /// The selected one's place in the list.
    picked: usize,
    /// Whether to scroll to it.
    follow: bool,
}

impl Organize {
    /// Move the selected page by one place.
    fn shift(&mut self, up: bool) {
        let to = if up { self.picked.checked_sub(1) } else { Some(self.picked + 1) };
        if let Some(to) = to.filter(|to| *to < self.pages.len()) {
            self.pages.swap(self.picked, to);
            self.picked = to;
            self.follow = true;
        }
    }

    /// Select the page above or below.
    fn step(&mut self, up: bool) {
        let to = if up { self.picked.saturating_sub(1) } else { self.picked + 1 };
        self.picked = to.min(self.pages.len() - 1);
        self.follow = true;
    }
}

pub(super) fn open(app: &mut App, dialog: PageDialog) {
    app.save.show(Dialog::Page(dialog));
}

/// Say this, then show `back` again.
pub(super) fn tell(
    app: &mut App,
    title: &'static str,
    sign: Sign,
    text: &str,
    back: Option<PageDialog>,
) {
    open(app, PageDialog::Tell(title, sign, text.to_string(), back.map(Box::new)));
}

/// Page > Add.
pub(super) fn add(app: &mut App) {
    app.editor.end_drag();
    if app.editor.is_full() {
        return full(app, "Cannot Add Page");
    }
    app.new.stop_finding();
    let name = app.editor.new_page_name();
    let themes = Themes::of_pages(&super::templates::theme_folders(app), name);
    open(app, PageDialog::Add(themes));
}

/// Page > Duplicate.
pub(super) fn duplicate(app: &mut App) {
    if !app.editor.duplicate_page() {
        full(app, "Cannot Duplicate Page");
    }
}

fn full(app: &mut App, title: &'static str) {
    let text = format!("{} is limited to {MAX_PAGES} pages.", crate::NAME);
    tell(app, title, Sign::Information, &text, None);
}

/// Page > Remove.
pub(super) fn remove(app: &mut App) {
    app.editor.end_drag();
    if app.editor.page_count() < 2 {
        let text = "The current page cannot be removed from your project because it is the only \
                    page. All projects must have at least one page in them.";
        return tell(app, "Could Not Delete Page", Sign::Warning, text, None);
    }
    open(app, PageDialog::Remove);
}

/// Page > Rename.
pub(super) fn rename(app: &mut App) {
    app.editor.end_drag();
    let name = app.editor.page_name(app.editor.page_index()).unwrap_or_default();
    open(app, PageDialog::Rename(name));
}

/// Page > Organize.
pub(super) fn organize(app: &mut App) {
    app.editor.end_drag();
    let names = (0..app.editor.page_count())
        .map(|at| (at, app.editor.page_name(at).unwrap_or_default()))
        .collect();
    let picked = app.editor.page_index();
    open(app, PageDialog::Organize(Organize { pages: names, picked, follow: true }));
}

/// Show the box and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, dialog: PageDialog, fresh: bool) {
    let answered = match dialog {
        PageDialog::Add(themes) => show_add(app, ctx, themes, fresh),
        PageDialog::Remove => {
            let text = "Are you sure you want to delete this page?";
            let buttons = ["Yes", "No"];
            let picked =
                save::message(ctx, "Confirm Delete", Sign::Question, text, &buttons, fresh);
            if picked.is_some() {
                app.save.close();
            }
            if picked == Some(0) {
                app.editor.remove_page();
            }
            picked.is_some()
        }
        PageDialog::Rename(mut name) => {
            let asks = "Please enter your new page name:";
            let picked = save::line(ctx, "Rename Page", asks, &mut name, fresh);
            match picked {
                Some(0) => renamed(app, name),
                Some(_) => app.save.close(),
                None => app.save.keep(Dialog::Page(PageDialog::Rename(name))),
            }
            picked.is_some()
        }
        PageDialog::Organize(list) => show_organize(app, ctx, list, fresh),
        PageDialog::Import(import) => import_pages::show(app, ctx, *import, fresh),
        PageDialog::Settings(settings) => page_settings::show(app, ctx, settings, fresh),
        PageDialog::Fit(settings) => page_settings::show_fit(app, ctx, settings, fresh),
        PageDialog::Tell(title, sign, text, back) => {
            if let Some(back) = &back {
                behind(app, ctx, back);
            }
            let picked = save::message(ctx, title, sign, &text, &["OK"], fresh);
            if picked.is_some() {
                app.save.close();
                if let Some(back) = back {
                    open(app, *back);
                }
            }
            picked.is_some()
        }
    };
    if answered {
        // What it leads to is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
}

/// The box as it stands, under another one that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, dialog: &PageDialog) {
    match dialog {
        PageDialog::Add(themes) => {
            new_scrapbook::window(&app.new, ctx, &mut themes.clone(), false, false);
        }
        PageDialog::Import(import) => import_pages::behind(app, ctx, import),
        PageDialog::Settings(settings) => page_settings::behind(app, ctx, settings),
        _ => {}
    }
}

/// Add Page. Returns whether something was answered.
fn show_add(app: &mut App, ctx: &egui::Context, mut themes: Themes, fresh: bool) -> bool {
    let kept = |themes: &Themes| Dialog::Page(PageDialog::Add(themes.clone()));
    if new_scrapbook::find_answered(app, ctx, &kept(&themes)) {
        return true;
    }
    let answer = new_scrapbook::window(&app.new, ctx, &mut themes, true, fresh);
    match answer {
        Some(Answer::Ok) => add_picked(app, themes),
        Some(Answer::Cancel) => {
            app.new.stop_finding();
            app.save.close();
            return true;
        }
        Some(Answer::Find) => {
            app.new.find();
            app.save.keep(kept(&themes));
        }
        // Only a theme can be changed, not a page of one.
        Some(Answer::Theme(_)) | None => {
            app.save.keep(kept(&themes));
            return false;
        }
    }
    true
}

/// Add the page picked in the window, under the name typed.
fn add_picked(app: &mut App, themes: Themes) {
    let name = themes.name.trim().to_string();
    let back = Some(PageDialog::Add(themes.clone()));
    if name.is_empty() {
        return tell(app, "Notice", Sign::Warning, "Enter a page name.", back);
    }
    if app.editor.page_named(&name).is_some() {
        let text = format!(
            "A page with the name \"{name}\" already exists in your scrapbook. Please choose a \
             new name for this page."
        );
        return tell(app, "Duplicate Page Name", Sign::Warning, &text, back);
    }
    if let Some((template, page)) = themes.picked_page() {
        match theme_page::read(template, page, &name, &app.editor, &mut app.theme_pictures) {
            Ok((page, pictures)) => {
                app.editor.images.add_root(pictures);
                app.editor.add_page(page);
            }
            Err(why) => {
                let text = format!("The page could not be added.\n{why}");
                return tell(app, "Notice", Sign::Warning, &text, back);
            }
        }
    } else {
        app.editor.add_blank_page(&name);
    }
    app.save.close();
}

/// Rename Page was given this name.
fn renamed(app: &mut App, text: String) {
    let name = text.trim();
    let taken = app.editor.page_named(name);
    // Its own name is no other page's: nothing changes, or only the capitals.
    let wrong = if name.is_empty() {
        "Please enter a page name."
    } else if taken.is_some_and(|at| at != app.editor.page_index()) {
        "The specified page name already exists. Please choose a different name."
    } else {
        app.editor.rename_page(name);
        return app.save.close();
    };
    tell(app, crate::NAME, Sign::Warning, wrong, Some(PageDialog::Rename(text)));
}

/// Organize Pages. Returns whether something was answered.
fn show_organize(app: &mut App, ctx: &egui::Context, mut list: Organize, fresh: bool) -> bool {
    let pressed = |key| !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let escape = pressed(Key::Escape);
    let enter = !fresh && ctx.input(|input| input.key_pressed(Key::Enter));
    for (key, up) in [(Key::ArrowUp, true), (Key::ArrowDown, false)] {
        if pressed(key) {
            list.step(up);
        }
    }
    let picked = save::boxed(ctx, "Organize Pages", |ui| {
        page_list(ui, &mut list);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let last = list.pages.len() - 1;
            for (name, up, can) in
                [("Move Up", true, list.picked > 0), ("Move Down", false, list.picked < last)]
            {
                if move_button(ui, name, up, can).clicked() {
                    list.shift(up);
                }
            }
        });
        ui.add_space(10.0);
        ui.separator();
        save::button_row(ui, &["OK", "Cancel", "Help"], fresh)
    });
    // Enter on a focused button is that button's.
    match picked.or(escape.then_some(1)).or(enter.then_some(0)) {
        Some(0) => {
            app.save.close();
            app.editor.order_pages(list.pages.iter().map(|(at, _)| *at).collect());
        }
        Some(1) => app.save.close(),
        answer => {
            app.save.keep(Dialog::Page(PageDialog::Organize(list)));
            if answer.is_some() {
                help::open_topic(app, "Pages");
            }
            return answer.is_some();
        }
    }
    true
}

/// The names of the pages, one selected.
fn page_list(ui: &mut Ui, list: &mut Organize) {
    let edge = Stroke::new(1.0, Color32::from_gray(160));
    Frame::new().fill(Color32::WHITE).stroke(edge).inner_margin(2.0).show(ui, |ui| {
        ScrollArea::vertical().max_height(LIST).min_scrolled_height(LIST).auto_shrink(false).show(
            ui,
            |ui| {
                let follow = std::mem::take(&mut list.follow);
                for (at, (_, name)) in list.pages.iter().enumerate() {
                    let picked = at == list.picked;
                    let ink = if picked { Color32::WHITE } else { Color32::BLACK };
                    let text = RichText::new(name).size(13.0).color(ink);
                    let row = ui.add_sized(
                        vec2(ui.available_width(), 18.0),
                        Button::selectable(picked, text)
                            .fill(if picked {
                                Color32::from_rgb(48, 150, 250)
                            } else {
                                Color32::WHITE
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::ZERO)
                            .truncate()
                            .right_text(""),
                    );
                    if row.clicked() {
                        list.picked = at;
                    }
                    if picked && follow {
                        row.scroll_to_me(None);
                    }
                }
            },
        );
    });
}

/// A button with an arrow up or down before its name, blue while it can be pressed.
fn move_button(ui: &mut Ui, name: &str, up: bool, can: bool) -> Response {
    let ink = if can { Color32::BLACK } else { Color32::from_gray(150) };
    let mut words = LayoutJob::default();
    let format = TextFormat {
        font_id: FontId::proportional(13.0),
        color: ink,
        valign: Align::Center,
        ..Default::default()
    };
    words.append(name, 18.0, format);
    let button = Button::new(words).min_size(vec2(104.0, 26.0)).sense(Sense::click());
    let response = ui.add_enabled(can, button);
    let blue = if can { Color32::from_rgb(40, 120, 215) } else { Color32::from_gray(165) };
    let middle = response.rect.left_center() + vec2(13.0, 0.0);
    let y = |from: f32| middle.y + if up { from } else { -from };
    let head =
        [pos2(middle.x, y(-6.0)), pos2(middle.x + 6.0, y(0.5)), pos2(middle.x - 6.0, y(0.5))];
    ui.painter().add(Shape::convex_polygon(head.to_vec(), blue, Stroke::NONE));
    let stem = egui::Rect::from_two_pos(pos2(middle.x - 2.5, y(0.0)), pos2(middle.x + 2.5, y(6.0)));
    ui.painter().rect_filled(stem, CornerRadius::ZERO, blue);
    response
}
