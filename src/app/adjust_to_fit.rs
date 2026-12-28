//! Adjust to Fit: after a photo is picked for an empty photo frame, the window that asks which part
//! of it the frame shows. What the original does, and where this differs, is in
//! `research/adding-pictures.md`.

use std::path::{Path, PathBuf};

use egui::{
    Color32, CornerRadius, Key, Modifiers, Role, Sense, Stroke, StrokeKind, UiBuilder, WidgetInfo,
    vec2,
};

use super::App;
use super::page_settings::words;
use super::picture_picker::{self, Picker};
use super::picture_properties::crop;
use super::picture_properties::preview::{Preview, Shown};
use super::plain_window::{buttons, window as plain_window};
use super::save::Dialog;
use crate::editor::fitting_crop;
use crate::model::{Crop, ItemId, PictureLook, Size};
use crate::project::PictureKind;

const TITLE: &str = "Adjust to Fit";
const TEXT: &str = "In order to make this image look perfect, it must be \"cropped\" to fit the \
                    selected object. Please select the area that you'd like to use.";
const WINDOW: egui::Vec2 = vec2(500.0, 480.0);

/// The window: the photo, and the part of it that is picked.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct AdjustToFit {
    frame: ItemId,
    file: PathBuf,
    /// The photo's own size in pixels.
    pixels: (u32, u32),
    /// The frame's flips and colours, which the photo gets.
    look: PictureLook,
    crop: Crop,
    drag: Option<crop::Drag>,
    preview: Preview,
    /// OK was pressed, and the photo is still being read.
    waiting: bool,
    /// The window the photo was picked in, until the photo is read: it is back when that fails.
    picked_in: Option<Box<Picker>>,
}

impl AdjustToFit {
    /// The window for this photo in that empty photo frame, with the photo's middle picked. An error
    /// when the file is no picture. The photo was picked in that window.
    pub(super) fn new(
        app: &App,
        ctx: &egui::Context,
        frame: ItemId,
        file: &Path,
        picked_in: Box<Picker>,
    ) -> Result<AdjustToFit, String> {
        let Some(item) = app.editor.page.get(frame) else {
            return Err("the frame is no longer on the page".to_string());
        };
        let (preview, pixels) = Preview::of_file(ctx, file)?;
        let (width, height) = pixels;
        Ok(AdjustToFit {
            frame,
            file: file.to_path_buf(),
            pixels,
            look: PictureLook {
                adjust: item.look.adjust,
                flip_x: item.look.flip_x,
                flip_y: item.look.flip_y,
                ..PictureLook::default()
            },
            crop: fitting_crop((f64::from(width), f64::from(height)), item.placement.size),
            drag: None,
            preview,
            waiting: false,
            picked_in: Some(picked_in),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Ok,
    Cancel,
}

/// Show the window and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut fit: Box<AdjustToFit>, fresh: bool) {
    if let Some((picker, why)) = picture_picker::unreadable(&fit.preview, &mut fit.picked_in) {
        window(app, ctx, &mut fit, false, false);
        return picture_picker::not_added(app, ctx, picker, &why);
    }
    let answer = if fit.waiting {
        // As it was at OK. It can still be cancelled.
        ctx.set_cursor_icon(egui::CursorIcon::Progress);
        let answer = window(app, ctx, &mut fit.clone(), true, fresh);
        Some(answer.filter(|answer| *answer == Answer::Cancel).unwrap_or(Answer::Ok))
    } else {
        window(app, ctx, &mut fit, true, fresh)
    };
    if answer.is_some_and(|answer| answer == Answer::Cancel || !fit.waiting) {
        // What it leads to is drawn next, without waiting for the pointer.
        ctx.request_repaint();
    }
    match answer {
        None => app.save.keep(Dialog::AdjustToFit(fit)),
        Some(Answer::Cancel) => app.save.close(),
        Some(Answer::Ok) => apply(app, ctx, fit),
    }
}

/// Put the photo in the frame, once it is read.
fn apply(app: &mut App, ctx: &egui::Context, mut fit: Box<AdjustToFit>) {
    // While `picked_in` is there, the next frame is the one to tell how the reading went.
    let first = fit.picked_in.is_some();
    let read = if first {
        None
    } else {
        fit.preview.whole(ctx, &fit.file, fit.waiting, &mut app.editor.images)
    };
    let Some(read) = read else {
        fit.waiting = true;
        return app.save.keep(Dialog::AdjustToFit(fit));
    };
    fit.waiting = false;
    let (frame, crop) = (fit.frame, fit.crop);
    match read.and_then(|photo| app.editor.fill_frame_with(frame, &fit.file, photo, crop)) {
        Ok(()) => app.save.close(),
        Err(why) => {
            let text = format!("The picture could not be added.\n{why}");
            app.save.notice(&text, Some(Dialog::AdjustToFit(fit)));
        }
    }
    ctx.request_repaint();
}

/// The window as it stands, under a box that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, fit: &AdjustToFit) {
    window(app, ctx, &mut fit.clone(), false, false);
}

/// Draw the window. `live`: it takes keys and clicks.
fn window(
    app: &App,
    ctx: &egui::Context,
    fit: &mut AdjustToFit,
    live: bool,
    fresh: bool,
) -> Option<Answer> {
    let keys = live && !fresh;
    // Enter on a focused button is that one's.
    let free = ctx.memory(|memory| memory.focused()).is_none();
    let escape = keys && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let enter = keys && free && ctx.input(|input| input.key_pressed(Key::Enter));
    let button = plain_window(ctx, TITLE, WINDOW, |ui| {
        let all = ui.max_rect();
        let (above, foot) = all.split_top_bottom_at_y(all.bottom() - 37.0);
        ui.scope_builder(UiBuilder::new().max_rect(above), |ui| {
            ui.label(words(TEXT));
            ui.add_space(4.0);
            let (at, area) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
            area.widget_info(|| WidgetInfo::labeled(Role::Image, true, "The area to use"));
            let dpi = app.editor.page.dpi();
            let (width, height) = fit.pixels;
            let shown = Shown {
                kind: PictureKind::Photo,
                empty: false,
                look: fit.look.clone(),
                size: Size::new(f64::from(width) / dpi, f64::from(height) / dpi),
                resolution: app.editor.page.resolution,
                editor: &app.editor,
                loader: &app.pictures.loader,
            };
            let picture = fit.preview.draw(ui, at, shown);
            // The box keeps the frame's shape.
            crop::show(ui, at, picture, &mut fit.crop, true, &mut fit.drag);
            let edge = Stroke::new(1.0, Color32::from_gray(120));
            ui.painter().rect_stroke(at, CornerRadius::ZERO, edge, StrokeKind::Inside);
        });
        let foot = foot.with_min_y(foot.bottom() - 26.0);
        buttons(ui, foot, &["OK", "Cancel"]).map(|at| [Answer::Ok, Answer::Cancel][at])
    });
    let key = escape.then_some(Answer::Cancel).or(enter.then_some(Answer::Ok));
    button.or(key).filter(|_| live)
}
