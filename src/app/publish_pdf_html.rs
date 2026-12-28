//! File > Publish To > PDF and HTML: their windows, and the start of the work.
//!
//! The fields are in `research/ui-inventory.md`, section 5; what is decided here is in
//! `research/publishing-pdf-html.md`. The parts shared with Publish to Images are in
//! [`publish_images`](super::publish_images).

use std::path::{Path, PathBuf};

use egui::{Id, Key, Modifiers, TextEdit, Ui, UiBuilder, vec2};

use super::page_settings::{group, words};
use super::plain_window::{buttons, window as plain_window};
use super::publish_images::{
    self as shared, Form, PRESETS, Preset, PublishDialog, PublishedAs, Wanted, ask, can_draw, list,
    open, published, published_folder, replace_question, row, scrapbook, size_rows, start_work,
    wait_for_file,
};
use super::save::Dialog;
use super::{App, help};
use crate::page_render::Gpu;
use crate::publish::html::{HtmlJob, HtmlPage};
use crate::publish::images::{full_size, size_within};
use crate::publish::pdf::{PdfJob, PdfResolution};
use crate::publish::{Progress, PublishError};

/// What is set in one of the two windows.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Settings {
    Pdf {
        /// The file, as typed.
        place: String,
        resolution: PdfResolution,
        /// The file the system's file window gave: it asked already whether that may be replaced.
        agreed: Option<PathBuf>,
    },
    Html(Form),
}

/// One of the boxes of the two commands.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Step {
    Window,
    /// The system's file window is open over it.
    Browsing,
    /// Whether the files that are there may be replaced: how many there are.
    Replace(usize),
    /// Files are being made.
    Working,
}

/// The work of one window.
#[derive(Debug, Clone)]
enum Job {
    Pdf(PdfJob),
    Html(HtmlJob),
}

impl Job {
    fn run(
        &self,
        gpu: &mut Gpu,
        images: &crate::page_render::Images,
        progress: &Progress,
    ) -> Result<(), PublishError> {
        match self {
            Job::Pdf(job) => job.run(gpu, images, progress),
            Job::Html(job) => job.run(gpu, images, progress),
        }
    }
}

fn go(app: &mut App, settings: Box<Settings>, step: Step) {
    open(app, PublishDialog::PdfHtml(settings, step));
}

/// File > Publish To > PDF.
pub(super) fn publish_pdf(app: &mut App) {
    if !can_draw(app) {
        return;
    }
    let file = published_folder(app).join(format!("{}.pdf", scrapbook(app)));
    let place = file.to_string_lossy().into_owned();
    let settings = Settings::Pdf { place, resolution: PdfResolution::Print, agreed: None };
    go(app, Box::new(settings), Step::Window);
}

/// File > Publish To > HTML.
pub(super) fn publish_html(app: &mut App) {
    if !can_draw(app) {
        return;
    }
    let pages = app.editor.as_project().pages.iter().map(|one| full_size(&one.page)).collect();
    let mut form = Form::new(true, published_folder(app).join("HTML"), pages);
    form.use_preset(Preset::Web);
    go(app, Box::new(Settings::Html(form)), Step::Window);
}

impl Settings {
    fn title(&self) -> &'static str {
        match self {
            Settings::Pdf { .. } => "Publish to PDF",
            Settings::Html(_) => "Publish to HTML",
        }
    }

    /// The file or folder; `None` when nothing is typed. One with no folder goes in `beside`.
    fn target(&self, beside: &Path) -> Option<PathBuf> {
        let place = match self {
            Settings::Html(form) => return form.target(beside),
            Settings::Pdf { place, .. } => place.trim(),
        };
        let file = beside.join(Some(place).filter(|place| !place.is_empty())?);
        if file.extension().is_some_and(|end| end.eq_ignore_ascii_case("pdf")) {
            return Some(file);
        }
        // Another ending stays in the name: what is made is a PDF.
        let mut name = file.file_name()?.to_os_string();
        name.push(".pdf");
        Some(file.with_file_name(name))
    }

    /// Use what the system's file window gave.
    fn use_place(&mut self, picked: PathBuf) {
        match self {
            Settings::Pdf { place, agreed, .. } => {
                *place = picked.to_string_lossy().into_owned();
                *agreed = Some(picked);
            }
            Settings::Html(form) => form.use_place(&picked),
        }
    }
}

/// The work the window asks for; what is wrong with it when it cannot be done.
fn job(app: &App, settings: &Settings) -> Result<Job, String> {
    let target = settings.target(&published_folder(app));
    let title = scrapbook(app);
    let pages = app.editor.as_project().pages;
    match settings {
        Settings::Pdf { resolution, .. } => {
            let file = target.ok_or("You must enter a file name.")?;
            if file.is_dir() {
                return Err(format!("There is a folder with that name:\n{}", file.display()));
            }
            let pages = pages.into_iter().map(|one| one.page).collect();
            Ok(Job::Pdf(PdfJob { title, pages, resolution: *resolution, file }))
        }
        Settings::Html(form) => {
            let room = form.room()?;
            let folder = target.ok_or("You must enter an output folder.")?;
            let pages = pages.into_iter().enumerate().map(|(at, one)| {
                let name = match one.name().trim() {
                    "" => format!("Page {}", at + 1),
                    name => name.to_string(),
                };
                let size = size_within(full_size(&one.page), room);
                HtmlPage { name, page: one.page, size }
            });
            let pages = pages.collect();
            Ok(Job::Html(HtmlJob { title, pages, quality: form.quality, folder }))
        }
    }
}

/// Make the files. `overwrite`: those that are there may be replaced.
fn run(app: &mut App, settings: Box<Settings>, overwrite: bool) {
    let job = match job(app, &settings) {
        Ok(job) => job,
        Err(wrong) => {
            let back = Dialog::Publish(PublishDialog::PdfHtml(settings, Step::Window));
            return app.save.notice(&wrong, Some(back));
        }
    };
    let agreed = match &*settings {
        Settings::Pdf { agreed, .. } => agreed.as_ref(),
        Settings::Html(_) => None,
    };
    let (files, count, place) = match &job {
        Job::Pdf(job) => (vec![job.file.clone()], job.pages.len(), job.file.clone()),
        Job::Html(job) => (job.files(), job.pages.len(), job.folder.clone()),
    };
    let there = files.iter().filter(|file| file.exists() && agreed != Some(*file)).count();
    if there > 0 && !overwrite {
        return go(app, settings, Step::Replace(there));
    }
    let started = start_work(app, count, place, move |gpu, images, progress| {
        let done = job.run(gpu, images, progress);
        (if done.is_ok() { count } else { 0 }, done)
    });
    if started {
        go(app, settings, Step::Working);
    }
}

/// Show the box and do what is answered. Returns whether something was.
pub(super) fn show(
    app: &mut App,
    ctx: &egui::Context,
    mut settings: Box<Settings>,
    step: Step,
    fresh: bool,
) -> bool {
    match step {
        Step::Window => show_window(app, ctx, settings, fresh),
        Step::Browsing => {
            let text = match &*settings {
                Settings::Pdf { .. } => "Pick a place and a name in the file window.",
                Settings::Html(_) => "Pick a folder in the file window.",
            };
            let Some(picked) = wait_for_file(app, ctx, "Browse", text, fresh) else {
                return false;
            };
            if let Some(place) = picked {
                settings.use_place(place);
            }
            go(app, settings, Step::Window);
            true
        }
        Step::Replace(count) => {
            let place = settings.target(&published_folder(app)).unwrap_or_default();
            let text = match &*settings {
                Settings::Pdf { .. } => replace_question(&place),
                Settings::Html(_) => format!(
                    "{count} of the files are already in this folder:\n{}\n\nDo you want to \
                     overwrite them?",
                    place.display()
                ),
            };
            match ask(ctx, &text, fresh) {
                Some(true) => run(app, settings, true),
                Some(false) => go(app, settings, Step::Window),
                None => return false,
            }
            true
        }
        Step::Working => show_working(app, ctx, settings, fresh),
    }
}

/// Show how far the work is, and go on when it is over. Returns whether it is.
fn show_working(app: &mut App, ctx: &egui::Context, settings: Box<Settings>, fresh: bool) -> bool {
    let pdf = matches!(*settings, Settings::Pdf { .. });
    let title = if pdf { "Saving PDF" } else { "Saving HTML" };
    let polled = shared::poll(app, ctx, title, ("Saving", "the page"), fresh);
    let Some((place, _, result)) = polled else { return false };
    match result {
        Ok(()) if pdf => {
            let text = format!("The PDF was saved as\n{}", place.display());
            published(app, PublishedAs::Pdf, &place, text);
        }
        Ok(()) => {
            let text = format!(
                "The web pages were saved in\n{}\n\nOpen index.html there to see them.",
                place.display()
            );
            published(app, PublishedAs::Html, &place, text);
        }
        // Nothing is written, so there is nothing to tell.
        Err(PublishError::Stopped) => {}
        Err(PublishError::Failed(why)) => {
            let what = if pdf { "The PDF" } else { "The web pages" };
            let back = Dialog::Publish(PublishDialog::PdfHtml(settings, Step::Window));
            app.save.notice(&format!("{what} could not be saved.\n{why}"), Some(back));
        }
    }
    true
}

/// What was done in the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ok,
    Cancel,
    Help,
    Browse,
}

/// Show the window and do what is answered. Returns whether something was.
fn show_window(
    app: &mut App,
    ctx: &egui::Context,
    mut settings: Box<Settings>,
    fresh: bool,
) -> bool {
    let answer = window(ctx, &mut settings, true, fresh);
    match answer {
        Some(Answer::Ok) => run(app, settings, false),
        Some(Answer::Cancel) => app.save.close(),
        Some(Answer::Browse) => {
            let beside = published_folder(app);
            let place = settings.target(&beside);
            let first = beside.join(format!("{}.pdf", scrapbook(app)));
            let wanted = match (&*settings, &place) {
                (Settings::Pdf { .. }, place) => Wanted::Pdf(place.as_ref().unwrap_or(&first)),
                (Settings::Html(_), place) => Wanted::HtmlFolder(place.as_ref().unwrap_or(&beside)),
            };
            shared::browse(app, wanted);
            go(app, settings, Step::Browsing);
        }
        Some(Answer::Help) | None => {
            let kept = PublishDialog::PdfHtml(settings, Step::Window);
            app.save.keep(Dialog::Publish(kept));
            if answer.is_some() {
                help::open_topic(app, "A PDF or web pages of your scrapbook");
            }
        }
    }
    answer.is_some()
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(ctx: &egui::Context, settings: &Settings, step: &Step) {
    if *step == Step::Window {
        window(ctx, &mut settings.clone(), false, false);
    }
}

fn place_id() -> Id {
    Id::unique(("publish pdf html", "place"))
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(ctx: &egui::Context, settings: &mut Settings, live: bool, fresh: bool) -> Option<Answer> {
    // An open list has its keys to itself.
    let keys = live && !fresh && !egui::Popup::is_any_open(ctx);
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    // Enter on a focused button or list is that one's.
    let typing = |at: Id| at == place_id() || shared::field_ids().contains(&at);
    let free = ctx.memory(|memory| memory.focused()).is_none_or(typing);
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    let height = if matches!(settings, Settings::Pdf { .. }) { 148.0 } else { 284.0 };
    let answer = plain_window(ctx, settings.title(), vec2(470.0, height), |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 26.0);
        let fields = UiBuilder::new().max_rect(above);
        let browse = ui.scope_builder(fields, |ui| match settings {
            Settings::Pdf { place, resolution, .. } => {
                group(ui, "PDF", |ui| pdf_group(ui, place, resolution))
            }
            Settings::Html(form) => html_groups(ui, form),
        });
        let button = buttons(ui, foot, &["OK", "Cancel", "Help"]);
        let button = button.map(|at| [Answer::Ok, Answer::Cancel, Answer::Help][at]);
        button.or(browse.inner.then_some(Answer::Browse))
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    answer.or(key).filter(|_| live)
}

/// The row of the file or folder. Returns whether Browse was clicked.
fn place_row(ui: &mut Ui, name: &str, place: &mut String) -> bool {
    row(ui, name, true, |ui, label| {
        let width = ui.available_width() - 84.0;
        ui.add(TextEdit::singleline(place).id(place_id()).desired_width(width)).labelled_by(label);
        ui.button("Browse...").clicked()
    })
}

fn pdf_group(ui: &mut Ui, place: &mut String, resolution: &mut PdfResolution) -> bool {
    let browse = place_row(ui, "Filename:", place);
    ui.add_space(4.0);
    ui.radio_value(resolution, PdfResolution::Print, words("Print resolution"));
    ui.radio_value(resolution, PdfResolution::Screen, words("Screen resolution"));
    browse
}

fn html_groups(ui: &mut Ui, form: &mut Form) -> bool {
    let browse = group(ui, "HTML", |ui| {
        let browse = place_row(ui, "Output folder:", &mut form.place);
        if let Some(preset) = list(ui, "Preset:", true, form.preset, &PRESETS) {
            form.use_preset(preset);
        }
        browse
    });
    ui.add_space(6.0);
    group(ui, "Advanced", |ui| size_rows(ui, form));
    browse
}
