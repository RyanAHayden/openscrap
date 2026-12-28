//! Effects > Remove Background, an extra: the subject of the picture is found and the rest is
//! erased. The picture file stays as it is: the result is an eraser's mask, as the Eraser window
//! makes, so that window can touch it up and the original opens it.
//!
//! What was decided is in `research/effects.md`, section 11.

use std::sync::Arc;

use egui::{Key, Modifiers};

use super::image_effects::job::Job;
use super::image_effects::{self, NOT_FOUND, WORKING, not_kept};
use super::page_settings::words;
use super::save::{self, Dialog};
use super::{App, eraser, extra_mark};
use crate::cutout::cut_out_subject;
use crate::editor::EffectFile;
use crate::features::Extra;
use crate::model::ItemId;

const TITLE: &str = "Remove Background";
const NO_SUBJECT: &str = "No clear subject was found in this picture. Nothing was changed.";
const NOTHING_LEFT: &str =
    "Everything but the background is erased from this picture already. Nothing was changed.";
const REMOVED_ALREADY: &str =
    "The background of this picture is removed already. Nothing was changed.";

/// The least of a mask that leaves something to see: a soft brush can leave faint traces.
const SEEN: u8 = 26;

/// What came of the work.
pub(super) enum Found {
    /// The new mask, written to its file.
    Mask(EffectFile),
    /// Nothing is to be changed, and why.
    Nothing(&'static str),
}

/// The box that is open while the background is being removed, or that says why it was not.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Removing {
    Start(ItemId),
    /// The work goes on while the last part is held somewhere.
    Working(ItemId, Job<Found>, Arc<()>),
    Told(&'static str),
}

pub(super) fn can_use(app: &App) -> bool {
    app.editor.extras.is_on(Extra::RemoveBackground) && app.editor.can_use_effects()
}

/// Effects > Remove Background.
pub(super) fn run(app: &mut App) {
    app.editor.end_drag();
    if let Some(item) = app.editor.effect_target() {
        app.save.show(Dialog::RemoveBackground(Removing::Start(item)));
    }
}

/// Show the box until the work is done, then put what it gave on the page.
pub(super) fn show(app: &mut App, ctx: &egui::Context, removing: Removing, fresh: bool) {
    let removing = match removing {
        Removing::Start(item) => match start(app, ctx, item) {
            Ok(working) => working,
            Err(why) => {
                ctx.request_repaint();
                return app.save.notice(&why, None);
            }
        },
        other => other,
    };
    if let Removing::Working(item, job, _) = &removing
        && let Some(done) = job.take()
    {
        ctx.request_repaint();
        return match done {
            Ok(Found::Mask(file)) => {
                app.editor.use_eraser(*item, Some(file));
                app.editor.mark_uses(*item, Extra::RemoveBackground);
                app.save.close();
            }
            Ok(Found::Nothing(why)) => {
                app.save.show(Dialog::RemoveBackground(Removing::Told(why)));
            }
            Err(why) => app.save.notice(&why, None),
        };
    }
    let Some(highlight) = app.editor.extras.highlight(Extra::RemoveBackground) else {
        return app.save.close();
    };
    let (text, button) = match &removing {
        Removing::Told(why) => (*why, "OK"),
        _ => (WORKING, "Cancel"),
    };
    let told = matches!(removing, Removing::Told(_));
    let clicked = save::boxed(ctx, crate::NAME, |ui| {
        extra_mark::framed(ui, TITLE, highlight, |ui| {
            ui.label(words(text));
            // Enter is for the OK, not for the Cancel.
            save::button_row(ui, &[button], told && fresh).is_some()
        })
    });
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    if clicked || escape {
        app.save.close();
        ctx.request_repaint();
    } else {
        app.save.keep(Dialog::RemoveBackground(removing));
    }
}

fn start(app: &App, ctx: &egui::Context, item: ItemId) -> Result<Removing, String> {
    let from = app.editor.picture_file(item).ok_or(NOT_FOUND)?;
    let mut file = app.editor.eraser_file(&app.effects.waiting).map_err(|why| not_kept(&why))?;
    let old = eraser::mask_file(app, item);
    let held = Arc::new(());
    let wanted = Arc::downgrade(&held);
    let job = Job::start(ctx, move || {
        let picture = image_effects::read(&from)
            .map_err(|why| format!("The picture could not be opened.\n{why}"))?;
        let Ok(subject) = cut_out_subject(&picture, &|| wanted.strong_count() == 0) else {
            return Err("It was cancelled.".to_string());
        };
        let Some(mut mask) = subject else { return Ok(Found::Nothing(NO_SUBJECT)) };
        // As the Eraser window has it, a mask that cannot be read erases nothing.
        let old = old
            .and_then(|(file, invert)| eraser::read_mask(&file, invert, picture.dimensions()).ok());
        if let Some(old) = old {
            // What was erased stays so. Both soft edges are not taken together: doing this twice
            // gives the same mask.
            for (keep, before) in mask.iter_mut().zip(old.iter()) {
                *keep = (*keep).min(*before);
            }
            if mask.iter().all(|keep| *keep < SEEN) {
                return Ok(Found::Nothing(NOTHING_LEFT));
            }
            if mask == old {
                return Ok(Found::Nothing(REMOVED_ALREADY));
            }
        }
        file.write_mask(&mask).map_err(|why| not_kept(&why))?;
        Ok(Found::Mask(file))
    });
    Ok(Removing::Working(item, job, held))
}
