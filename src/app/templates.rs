//! File > Export Template and Import Template: a scrapbook kept as a theme for others, and themes and
//! gallery packs from others put in the user's own folders.
//!
//! What the original does, and where this differs, is in `research/templates.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use egui::{
    Align2, Checkbox, CornerRadius, FontId, Id, Key, Modifiers, RichText, ScrollArea, Sense,
    Stroke, StrokeKind, TextEdit, Ui, pos2, vec2,
};

use super::colours::{first_screens, text};
use super::open::Browsing;
use super::save::{self, Dialog, Sign};
use super::{App, help, thumbnails};
use crate::builtin_content::ContentRoot;
use crate::editor::Editor;
use crate::features::Extras;
use crate::project::Document;
use crate::template::export::{self, Choices};
use crate::template::pack::{Pack, PackFile, Place};
use crate::template::{self, Template, TemplateError};

/// What Import Template works with, and what Export Template was told last.
#[derive(Debug, Clone)]
pub struct Templates {
    /// Asks for a template or a gallery pack, with this file window, starting in this folder.
    pub browse: fn(rfd::AsyncFileDialog, Option<&Path>) -> Browsing,
    /// The file window's answer, while it is open.
    browsing: Option<Browsing>,
    /// Who made the last template exported: the next one is likely theirs too.
    author: template::AuthorInfo,
    /// Whether the folder is shown once a template is exported.
    open_folder: bool,
}

impl Default for Templates {
    fn default() -> Templates {
        Templates {
            browse: ask_system,
            browsing: None,
            author: template::AuthorInfo::default(),
            open_folder: true,
        }
    }
}

fn ask_system(dialog: rfd::AsyncFileDialog, folder: Option<&Path>) -> Browsing {
    let mut dialog = dialog
        .set_title("Import")
        .add_filter("Template Files (*.sm2t, *.smt)", &["sm2t", "smt", "SM2T", "SMT"])
        .add_filter("Gallery Packs (*.smb)", &["smb", "SMB"])
        .add_filter("All files (*.*)", &["*"]);
    if let Some(folder) = folder.filter(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    Browsing::wait_for(dialog.pick_file())
}

/// One of the boxes of the two commands.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum TemplateDialog {
    /// What to export.
    Export(Choices),
    /// Whether the export may replace the template that has its name.
    Replace(Choices),
    /// The template is made.
    Exported,
    /// The system's file window is open.
    Importing,
    /// Whether this template may replace the one that has its name.
    ReplaceBy(PathBuf),
    /// Whether this pack may replace this many pictures of the gallery.
    ReplacePictures(PathBuf, usize),
    /// What was imported. `details`: where each file went, and whether that is shown.
    Imported { text: String, details: Vec<String>, shown: bool },
}

/// One of the user's own folders, beside the one their scrapbooks are in.
fn own_folder(app: &App, name: &str) -> Option<PathBuf> {
    Some(app.save.folder.as_ref()?.parent()?.join(name))
}

/// The folders with themes: the built-in one and the user's own.
pub(super) fn theme_folders(app: &App) -> Vec<PathBuf> {
    let builtin = app.content.builtin.as_ref().map(ContentRoot::templates);
    builtin.into_iter().chain(own_folder(app, "Templates")).collect()
}

fn open(app: &mut App, dialog: TemplateDialog) {
    app.save.show(Dialog::Template(dialog));
}

/// File > Export Template.
pub(super) fn export(app: &mut App) {
    app.editor.end_drag();
    let name = save::name(&app.editor).unwrap_or(save::FIRST_NAME.to_string());
    let tags = app.editor.as_project().save().map(|document| document.project_info.tags);
    let author = app.templates.author.clone();
    let choices = Choices { name, author, tags: tags.unwrap_or_default(), ..Default::default() };
    open(app, TemplateDialog::Export(choices));
}

/// File > Import Template.
pub(super) fn import(app: &mut App) {
    app.editor.end_drag();
    let folder = save::user_documents();
    app.templates.browsing =
        Some((app.templates.browse)(app.file_window.clone(), folder.as_deref()));
    open(app, TemplateDialog::Importing);
}

/// Show the box and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, dialog: TemplateDialog, fresh: bool) {
    let sign = Sign::Question;
    let answered = match dialog {
        TemplateDialog::Export(mut choices) => {
            let answer = form(ctx, &mut choices, fresh);
            match answer {
                Some(0) => run_export(app, choices, false),
                Some(1) => app.save.close(),
                _ => app.save.keep(Dialog::Template(TemplateDialog::Export(choices))),
            }
            if answer == Some(2) {
                help::open_topic(app, "Templates");
            }
            answer.is_some()
        }
        TemplateDialog::Replace(choices) => {
            let text = replace_question(&choices.name);
            let picked = save::message(ctx, "Confirm", sign, &text, &["Yes", "No"], fresh);
            match picked {
                Some(0) => run_export(app, choices, true),
                Some(_) => open(app, TemplateDialog::Export(choices)),
                None => {}
            }
            picked.is_some()
        }
        TemplateDialog::Exported => {
            let done = exported(ctx, &mut app.templates.open_folder, fresh);
            if done {
                app.save.close();
                if app.templates.open_folder {
                    show_folder(app);
                }
            }
            done
        }
        TemplateDialog::Importing => wait_for_file(app, ctx, fresh),
        TemplateDialog::ReplaceBy(file) => {
            let text = replace_question(&stem(&file));
            let picked = save::message(ctx, "Confirm", sign, &text, &["Yes", "No"], fresh);
            if let Some(picked) = picked {
                app.save.close();
                if picked == 0 {
                    import_file(app, &file, true);
                }
            }
            picked.is_some()
        }
        TemplateDialog::ReplacePictures(file, count) => {
            let text = format!(
                "{count} of the files in \"{}\" are already there, and are not the same. \
                 Do you want to overwrite them?",
                stem(&file)
            );
            let picked = save::message(ctx, "Confirm", sign, &text, &["Yes", "No"], fresh);
            if let Some(picked) = picked {
                app.save.close();
                if picked == 0 {
                    import_file(app, &file, true);
                }
            }
            picked.is_some()
        }
        TemplateDialog::Imported { text, details, shown } => {
            let picked = if shown {
                imported_details(ctx, &details, fresh).then_some(1)
            } else {
                told(ctx, crate::NAME, &text, &["OK", "Details..."], fresh)
            };
            match picked {
                Some(0) => app.save.close(),
                Some(_) => {
                    open(app, TemplateDialog::Imported { text, details, shown: !shown });
                }
                None => {}
            }
            picked.is_some()
        }
    };
    if answered {
        // What it leads to is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
}

fn replace_question(name: &str) -> String {
    format!("The template \"{}\" already exists. Do you want to overwrite it?", name.trim())
}

/// A file's name without its ending.
fn stem(file: &Path) -> String {
    file.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

/// What is wrong with this as a template's name, if anything.
fn wrong_name(name: &str) -> Option<String> {
    let fit = template::file_name(name);
    if fit.is_empty() {
        Some("You must enter a template name.".to_string())
    } else if fit != name.trim() {
        let barred = "\\ / : * ? \" < > |";
        Some(format!(
            "Template names cannot contain the following characters: {barred}\n\nNor can they \
             start or end with a dot."
        ))
    } else {
        kept_name(&fit)
    }
}

/// The empty theme's name is not for others: it is always listed, and first.
fn kept_name(name: &str) -> Option<String> {
    name.eq_ignore_ascii_case(template::BLANK).then(|| {
        format!("{} is the theme with one empty page. Give yours another name.", template::BLANK)
    })
}

/// Export as chosen. `overwrite`: a template that has the name may be replaced.
fn run_export(app: &mut App, choices: Choices, overwrite: bool) {
    let back = |choices| Some(Dialog::Template(TemplateDialog::Export(choices)));
    if let Some(wrong) = wrong_name(&choices.name) {
        return app.save.notice(&wrong, back(choices));
    }
    let Some(folder) = own_folder(app, "Templates") else {
        return app.save.notice("There is no documents folder to make it in.", back(choices));
    };
    let name = choices.name.trim().to_string();
    let file = folder.join(format!("{name}.sm2t"));
    if file.exists() && !overwrite {
        return open(app, TemplateDialog::Replace(choices));
    }
    let choices = Choices { name, ..choices };
    match write_template(app, &choices, &file) {
        Ok(()) => {
            app.templates.author = choices.author;
            open(app, TemplateDialog::Exported);
        }
        Err(why) => {
            app.save.notice(&format!("The template could not be made.\n{why}"), back(choices));
        }
    }
}

/// The folder a template is put together in. It is gone when the work is done, or fails.
struct Workshop(PathBuf);

impl Drop for Workshop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Write the open scrapbook, as it is now, to this template.
fn write_template(app: &App, choices: &Choices, file: &Path) -> Result<(), String> {
    let place = Workshop(file.with_file_name(format!(".{}.exporting", choices.name)));
    if place.0.exists() {
        fs::remove_dir_all(&place.0).map_err(|e| format!("{}: {e}", place.0.display()))?;
    }
    fs::create_dir_all(&place.0).map_err(|e| format!("{}: {e}", place.0.display()))?;
    // A copy of the scrapbook has all its pictures in one place, saved or not.
    let copy = save::save_copy(&app.editor, &place.0.join("Scrapbook"), app.open.trash)?;
    let read = Document::read(&copy).map_err(|e| format!("{}: {e}", copy.display()))?;
    let document = export::prepare(&read, choices);
    document.write(&copy).map_err(|e| format!("{}: {e}", copy.display()))?;

    // The pictures of the pages show what is left on them.
    let mut pages = Editor::open(&copy, Extras::none())?;
    pages.draw_as(&app.editor);
    let pictures: Result<Vec<_>, _> =
        (0..pages.page_count()).map(|at| thumbnails::of_page(&mut pages, at)).collect();
    let find = |source: &str| pages.images.resolve(source);
    let bytes = export::write(&document, choices, &find, &pictures?)?;
    save::replace_file(file, &bytes).map_err(|e| format!("{}: {e}", file.display()))
}

/// Show the user's templates in the system's file manager, without waiting for it.
fn show_folder(app: &App) {
    if let Some(folder) = own_folder(app, "Templates") {
        open_outside(app, folder);
    }
}

/// Open a file or folder in the system's program for it, without waiting for that.
pub(super) fn open_outside(app: &App, place: PathBuf) {
    let open_file = app.help.open_file;
    std::thread::spawn(move || {
        if let Err(why) = open_file(&place) {
            eprintln!("cannot open {}: {why}", place.display());
        }
    });
}

/// Wait for the system's file window. Returns whether something was answered.
fn wait_for_file(app: &mut App, ctx: &egui::Context, fresh: bool) -> bool {
    let answer = app.templates.browsing.as_ref().map_or(Some(None), Browsing::answer);
    if let Some(file) = answer {
        app.templates.browsing = None;
        app.save.close();
        if let Some(file) = file {
            import_file(app, &file, false);
        }
        return true;
    }
    ctx.request_repaint_after(Duration::from_millis(100));
    let text = "Pick a template or a gallery pack in the file window.";
    let given_up = told(ctx, "Import Template", text, &["Cancel"], fresh).is_some();
    if given_up {
        app.templates.browsing = None;
        app.save.close();
    }
    given_up
}

/// Import this template or gallery pack. `overwrite`: what is there with its name may be replaced.
fn import_file(app: &mut App, file: &Path, overwrite: bool) {
    let pack = file.extension().is_some_and(|end| end.eq_ignore_ascii_case("smb"));
    let done = if pack {
        import_pack(app, file, overwrite)
    } else {
        import_template(app, file, overwrite)
    };
    match done {
        Ok(dialog) => open(app, dialog),
        Err(why) => app.save.notice(&why, None),
    }
}

/// Why this file was not imported.
fn not_valid(file: &Path, why: &TemplateError) -> String {
    let file = file.display();
    match why {
        TemplateError::Io(e) => format!("The file cannot be read:\n{file}\n\n{e}"),
        _ => format!("This is not a valid template or gallery pack:\n{file}\n\n{why}"),
    }
}

const NO_FOLDER: &str = "There is no documents folder to put it in.";

fn import_template(app: &App, file: &Path, overwrite: bool) -> Result<TemplateDialog, String> {
    let bytes = fs::read(file).map_err(|e| not_valid(file, &e.into()))?;
    check(file, &stem(file), &bytes)?;
    let folder = own_folder(app, "Templates").ok_or(NO_FOLDER)?;
    let name = stem(file);
    // A template under any other ending is still one: it is listed by the ending.
    let end = if template::is_template(file) { file.extension() } else { None };
    let end = end.map_or("sm2t".to_string(), |end| end.to_string_lossy().into_owned());
    let to = folder.join(format!("{name}.{end}"));
    let real = |path: &Path| path.canonicalize().ok();
    if real(&to).is_some_and(|to| Some(to) == real(file)) {
        return Err("That template is already installed to the correct location.".to_string());
    }
    if to.exists() && !overwrite {
        return Ok(TemplateDialog::ReplaceBy(file.to_path_buf()));
    }
    put(&to, &bytes)?;
    Ok(TemplateDialog::Imported {
        text:
            "The template is ready for use. To use it, choose File > New to make a scrapbook from \
               it, or Page > Add to add pages from it."
                .to_string(),
        details: vec![format!("Template: \"{name}.{end}\" is in \"{}\"", folder.display())],
        shown: false,
    })
}

/// Whether a template of this name can be taken from this file, which is it or has it in it.
fn check(file: &Path, name: &str, template: &[u8]) -> Result<(), String> {
    let good = Template::from_bytes(template).and_then(|mut template| template.check());
    good.map_err(|e| not_valid(file, &e))?;
    kept_name(name).map_or(Ok(()), Err)
}

fn put(to: &Path, bytes: &[u8]) -> Result<(), String> {
    let folder = to.parent().unwrap_or(Path::new(""));
    let done = fs::create_dir_all(folder).and_then(|()| save::replace_file(to, bytes));
    done.map_err(|e| format!("The file could not be put in place.\n{}: {e}", to.display()))
}

fn import_pack(app: &App, file: &Path, overwrite: bool) -> Result<TemplateDialog, String> {
    let mut pack = Pack::open(file).map_err(|e| not_valid(file, &e))?;
    let gallery = own_folder(app, "Gallery").ok_or(NO_FOLDER)?;
    let templates = own_folder(app, "Templates").ok_or(NO_FOLDER)?;
    let place = |one: &PackFile| match one.place {
        Place::Gallery => gallery.join(&one.path),
        Place::Templates => templates.join(&one.path),
    };
    let files = pack.files().to_vec();
    if files.is_empty() {
        return Err(format!(
            "There is nothing to import in this gallery pack:\n{}",
            file.display()
        ));
    }
    // All is read before any is written: a broken pack leaves nothing behind.
    let (mut new, mut others) = (Vec::new(), 0);
    for one in &files {
        let bytes = pack.read(one).map_err(|e| not_valid(file, &e))?;
        let to = place(one);
        if one.place == Place::Templates && template::is_template(&to) {
            check(file, &stem(&to), &bytes)?;
        }
        if to.exists() {
            if fs::read(&to).is_ok_and(|there| there == bytes) {
                continue;
            }
            others += 1;
        }
        new.push((to, bytes));
    }
    if others > 0 && !overwrite {
        return Ok(TemplateDialog::ReplacePictures(file.to_path_buf(), others));
    }
    for (to, bytes) in &new {
        put(to, bytes)?;
    }
    let mut details: Vec<String> = files
        .iter()
        .map(|one| format!("File: \"{}\" is in \"{}\"", one.entry, place(one).display()))
        .collect();
    let left = pack.fonts().iter();
    details.extend(left.map(|font| format!("Font: \"{font}\" was not installed")));
    let count = files.len();
    let mut text = format!("{count} file(s) were added. Details shows where each is.");
    if !pack.fonts().is_empty() {
        text += " Its fonts were not installed.";
    }
    Ok(TemplateDialog::Imported { text, details, shown: false })
}

/// Black, and light in Dark Mode: egui's strong colour is that in each look.
fn label(text: &str) -> RichText {
    RichText::new(text).size(13.0).strong()
}

/// What Export Template asks. Returns the place of the button picked: OK, Cancel or Help.
fn form(ctx: &egui::Context, choices: &mut Choices, fresh: bool) -> Option<usize> {
    // Before a field sees it: Escape would only leave the field.
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let enter = !fresh && ctx.input(|input| input.key_pressed(Key::Enter));
    let mut on_box = false;
    let picked = save::boxed(ctx, "Export Template", |ui| {
        let caption = ui.label(label("Template name:"));
        ui.add_space(4.0);
        let field = TextEdit::singleline(&mut choices.name).desired_width(f32::INFINITY);
        let mut shown = field.show(ui);
        if fresh {
            let all = egui::text::CCursorRange::select_all(&shown.galley);
            shown.state.cursor.set_char_range(Some(all));
            shown.state.store(ui.ctx(), shown.response.id);
            shown.response.request_focus();
        }
        let _ = shown.response.response.clone().labelled_by(caption.id);
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        for (ticked, text) in [
            (&mut choices.remove_photos, "Remove photos"),
            (&mut choices.optimize, "Optimize embellishment sizes"),
            (&mut choices.ungroup, "Ungroup/unpin/unlock objects"),
        ] {
            on_box |= ui.add(Checkbox::new(ticked, label(text))).has_focus();
        }
        details(ui, choices);
        save::button_row(ui, &["OK", "Cancel", "Help"], false)
    });
    // Enter on a focused button is that button's, and on a checkbox it ticks: it must not also
    // export what it just changed.
    picked.or(escape.then_some(1)).or((enter && !on_box).then_some(0))
}

/// The group of the form that says who made the template.
fn details(ui: &mut Ui, choices: &mut Choices) {
    ui.add_space(12.0);
    let top = ui.cursor().min;
    let colours = first_screens::of(ui.ctx());
    let edge = Stroke::new(1.0, text::of(ui.ctx()).details_edge);
    let frame = egui::Frame::new().inner_margin(egui::Margin { top: 14, ..10.into() });
    let shown = frame.show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        let author = &mut choices.author;
        for (name, text) in [
            ("Designer:", &mut author.designer),
            ("Tags:", &mut choices.tags),
            ("Website:", &mut author.website),
            ("Email:", &mut author.email),
            ("Copyright:", &mut author.copyright),
        ] {
            ui.horizontal(|ui| {
                let size = vec2(68.0, 20.0);
                let (place, _) = ui.allocate_exact_size(size, Sense::hover());
                let builder = egui::UiBuilder::new().max_rect(place);
                // A child of its own: the fields start in line, however long the words are.
                let caption = ui.new_child(builder).label(label(name)).id;
                let field = TextEdit::singleline(text).desired_width(f32::INFINITY);
                let _ = ui.add(field).labelled_by(caption);
            });
        }
    });
    let around = shown.response.rect;
    let painter = ui.painter();
    painter.rect_stroke(around, CornerRadius::ZERO, edge, StrokeKind::Inside);
    let title = painter.layout_no_wrap(
        "Optional Details".to_string(),
        FontId::proportional(13.0),
        colours.words,
    );
    let at = Align2::LEFT_CENTER.anchor_size(pos2(top.x + 10.0, around.top()), title.size());
    painter.rect_filled(at.expand2(vec2(3.0, 0.0)), CornerRadius::ZERO, colours.face);
    painter.galley(at.min, title, colours.words);
}

/// Say this. Returns the place of the button picked; Enter and Escape are the first.
fn told(
    ctx: &egui::Context,
    title: &str,
    text: &str,
    buttons: &[&str],
    fresh: bool,
) -> Option<usize> {
    save::boxed(ctx, title, |ui| {
        ui.label(label(text));
        answer(ui, buttons, fresh, false)
    })
}

/// The buttons under what was said. Enter and Escape are the first; not Enter while a checkbox has
/// the focus (`on_box`), which it ticks.
fn answer(ui: &mut Ui, buttons: &[&str], fresh: bool, on_box: bool) -> Option<usize> {
    let picked = save::button_row(ui, buttons, fresh);
    if fresh {
        return picked;
    }
    let pressed = ui.input_mut(|input| {
        input.consume_key(Modifiers::NONE, Key::Escape)
            || (!on_box && input.key_pressed(Key::Enter))
    });
    picked.or(pressed.then_some(0))
}

/// Say that the template is made. Returns whether OK was picked.
fn exported(ctx: &egui::Context, open_folder: &mut bool, fresh: bool) -> bool {
    let text = "Your template has been exported. To use it, choose File > New to make a scrapbook \
                from it, or Page > Add to add pages from it.";
    complete(ctx, "Export Complete", text, &mut [("Open templates folder", open_folder)], fresh)
}

/// Say that something is made, over boxes to tick for what to open then. Returns whether OK was
/// picked.
pub(super) fn complete(
    ctx: &egui::Context,
    title: &str,
    text: &str,
    ticks: &mut [(&str, &mut bool)],
    fresh: bool,
) -> bool {
    let picked = save::boxed(ctx, title, |ui| {
        ui.label(label(text));
        ui.add_space(10.0);
        let mut on_box = false;
        for (name, ticked) in ticks {
            on_box |= ui.add(Checkbox::new(ticked, label(name))).has_focus();
        }
        answer(ui, &["OK"], fresh, on_box)
    });
    picked.is_some()
}

/// Where each imported file went. Returns whether OK was picked.
fn imported_details(ctx: &egui::Context, details: &[String], fresh: bool) -> bool {
    let picked = save::boxed(ctx, "Import Details", |ui| {
        let list = ScrollArea::vertical().id_salt(Id::unique("import details"));
        list.max_height(200.0).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for line in details {
                ui.label(label(line));
            }
        });
        answer(ui, &["OK"], fresh, false)
    });
    picked.is_some()
}
