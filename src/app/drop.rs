//! Picture files dropped on the page from the desktop: the original's Drag and Drop Assistant asks
//! what to make of each. What the original does is in `research/adding-pictures.md`.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::{
    Align2, Checkbox, Color32, CornerRadius, Event, FontId, Key, Modifiers, Pos2, RadioButton,
    Rect, RichText, Stroke, StrokeKind, UiBuilder, pos2, vec2,
};

use super::image_effects::WORKING;
use super::open::Picture;
use super::page_settings::words;
use super::picture_properties::preview::Preview;
use super::plain_window::{buttons, window as plain_window};
use super::save::{self, Dialog};
use super::{App, colours, preferences};
use crate::gallery;
use crate::project::PictureKind;

#[cfg(all(unix, not(target_os = "macos")))]
mod wayland;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

/// How long to wait for the pointer to tell where files were dropped, in seconds: X11 tells of the
/// files first.
const POINTER_WAIT: f64 = 0.3;

/// What a dropped picture can become.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddAs {
    Item(PictureKind),
    /// The page's background, stretched over it or repeated.
    Background {
        tiled: bool,
    },
}

/// The choices, as the window lists them.
const CHOICES: [(&str, AddAs); 5] = [
    ("Photo", AddAs::Item(PictureKind::Photo)),
    ("Embellishment", AddAs::Item(PictureKind::Embellishment)),
    ("Paper Scrap", AddAs::Item(PictureKind::PaperScrap)),
    ("Background", AddAs::Background { tiled: false }),
    ("Background (tile)", AddAs::Background { tiled: true }),
];

/// Files dropped, and where on the screen when that is known.
#[derive(Debug, Clone)]
struct Drop {
    files: Vec<PathBuf>,
    at: Option<Pos2>,
}

/// The files dropped on the window.
#[derive(Debug, Clone, Default)]
pub struct Drops {
    /// Files whose place is not known yet, and until when to wait for it.
    waiting: Option<(Vec<PathBuf>, f64)>,
    /// What every dropped picture becomes, once the person asked not to be asked again. It is one of
    /// the preferences, kept in the settings file.
    pub always: Option<AddAs>,
    /// Drops the window system told us of itself.
    told: Arc<Mutex<VecDeque<Drop>>>,
    /// Drops that came while earlier pictures were being added with no question.
    later: VecDeque<Drop>,
    /// That `always` could not be kept for the next start, to be told after the last picture.
    not_kept: Option<String>,
    #[cfg(all(unix, not(target_os = "macos")))]
    listener: Option<Arc<wayland::Listener>>,
    #[cfg(target_os = "macos")]
    pointer: Option<Arc<macos::Pointer>>,
}

impl Drops {
    /// Hear of dropped files, and where they are dropped, where the window library does not tell.
    pub(super) fn listen(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            self.listener = wayland::listen(frame, ctx, self.told.clone()).map(Arc::new);
        }
        #[cfg(windows)]
        windows::listen(frame, ctx, self.told.clone());
        #[cfg(target_os = "macos")]
        {
            let _ = ctx;
            self.pointer = macos::Pointer::of(frame).map(Arc::new);
        }
    }

    /// Files dropped at this place in the window, in points: what a listener of ours hears (for tests).
    pub fn tell(&self, files: Vec<PathBuf>, at: Pos2) {
        if let Ok(mut told) = self.told.lock() {
            told.push_back(Drop { files, at: Some(at) });
        }
    }
}

/// A picture file in the window, and the files to ask about after it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Dropped {
    file: PathBuf,
    rest: Vec<PathBuf>,
    /// Where on the page (inches) they were dropped; `None`: its top-left corner.
    at: Option<(f64, f64)>,
    picked: usize,
    always: bool,
    /// Reads the picture for the page, a large one beside the window; `None` when the file was seen
    /// to be no picture. That is told at OK.
    reader: Option<Preview>,
    /// OK was pressed, and the picture is still being read.
    waiting: bool,
    /// What it becomes, when nothing is asked: it is only being read.
    unasked: Option<AddAs>,
    /// Why one before it could not be added, to be told after the last.
    failed: Option<String>,
}

impl Dropped {
    /// The question about this file.
    fn new(
        ctx: &egui::Context,
        file: PathBuf,
        rest: Vec<PathBuf>,
        at: Option<(f64, f64)>,
    ) -> Dropped {
        let reader = Preview::of_file(ctx, &file).ok().map(|(reader, _)| reader);
        Dropped {
            file,
            rest,
            at,
            picked: 0,
            always: false,
            reader,
            waiting: false,
            unasked: None,
            failed: None,
        }
    }

    pub(super) fn is_unasked(&self) -> bool {
        self.unasked.is_some()
    }

    /// Add the picture as this, once it is read; `None` until then.
    fn add(
        &mut self,
        app: &mut App,
        ctx: &egui::Context,
        choice: AddAs,
    ) -> Option<Result<(), String>> {
        let not_added = |why| format!("The picture could not be added.\n{why}");
        let reader = match self.reader.clone() {
            Some(reader) => reader,
            None => match Preview::of_file(ctx, &self.file) {
                Ok((reader, _)) => self.reader.insert(reader).clone(),
                Err(why) => return Some(Err(not_added(why))),
            },
        };
        let read = reader.whole(ctx, &self.file, self.waiting, &mut app.editor);
        self.waiting = read.is_none();
        let (editor, file) = (&mut app.editor, &self.file);
        let added = read?.and_then(|picture| match choice {
            AddAs::Item(kind) => editor.add_picture_at(kind, file, picture, self.at).map(|_| ()),
            AddAs::Background { tiled } => editor.set_background_picture_with(file, picture, tiled),
        });
        Some(added.map_err(not_added))
    }
}

/// Take the files that were dropped on the window since the last frame.
pub(super) fn take(app: &mut App, ctx: &egui::Context) {
    if !app.save.is_open()
        && let Some(Drop { files, at }) = app.drops.later.pop_front()
    {
        begin(app, ctx, files, at);
    }
    let told = app.drops.told.lock().map(|mut told| told.pop_front()).unwrap_or_default();
    if let Some(Drop { files, at }) = told {
        return begin(app, ctx, files, at);
    }
    let (files, moved, latest, now) = ctx.input(|input| {
        let files = input.raw.dropped_files.iter().map(|file| file.path().to_path_buf());
        let moved = input.events.iter().rev().find_map(|event| match event {
            Event::PointerMoved(at) => Some(*at),
            _ => None,
        });
        (files.collect::<Vec<_>>(), moved, input.pointer.latest_pos(), input.time)
    });
    #[cfg(target_os = "macos")]
    if !files.is_empty()
        && let Some(at) = app.drops.pointer.as_ref().and_then(|pointer| pointer.now(ctx))
    {
        return begin(app, ctx, files, Some(at));
    }
    if !files.is_empty() {
        app.drops.waiting = Some((files, now + POINTER_WAIT));
    }
    let Some((files, until)) = app.drops.waiting.take() else { return };
    if moved.is_some() || now >= until {
        return begin(app, ctx, files, moved.or(latest));
    }
    app.drops.waiting = Some((files, until));
    ctx.request_repaint();
}

fn begin(app: &mut App, ctx: &egui::Context, files: Vec<PathBuf>, at: Option<Pos2>) {
    // What was dropped before is added first, and nobody was asked to wait for that.
    if app.save.is_adding_dropped() {
        return app.drops.later.push_back(Drop { files, at });
    }
    // A window that is open is answered first.
    if app.save.is_open() {
        return;
    }
    app.editor.end_drag();
    let at = at.filter(|at| app.editor.on_stage(*at)).map(|at| app.editor.to_page(at));
    let (pictures, others): (Vec<_>, Vec<_>) =
        files.into_iter().partition(|file| gallery::picture_size(file).is_ok());
    if let (true, Some(other)) = (pictures.is_empty(), others.first()) {
        let name = other.file_name().unwrap_or_default().display();
        let text = format!("\"{name}\" is not a picture that can be put on the page.");
        return app.save.notice(&text, None);
    }
    next(app, ctx, pictures, at, None);
}

/// Ask about the first of these files, or add them all when nothing is to be asked. `failed`: why
/// one before them could not be added.
fn next(
    app: &mut App,
    ctx: &egui::Context,
    files: Vec<PathBuf>,
    at: Option<(f64, f64)>,
    mut failed: Option<String>,
) {
    let mut files = files.into_iter();
    while let Some(file) = files.next() {
        let mut dropped = Dropped::new(ctx, file, Vec::new(), at);
        let Some(choice) = app.drops.always else {
            dropped.rest = files.collect();
            return app.save.show(Dialog::Dropped(dropped));
        };
        match dropped.add(app, ctx, choice) {
            Some(Ok(())) => {}
            // One that cannot be added does not keep the others out.
            Some(Err(why)) => {
                failed.get_or_insert(why);
            }
            None => {
                let rest = files.collect();
                let dropped = Dropped { rest, unasked: Some(choice), failed, ..dropped };
                return app.save.show(Dialog::Dropped(dropped));
            }
        }
    }
    match (failed, app.drops.not_kept.take()) {
        (Some(why), not_kept) => {
            // Only one of them can be told, and a picture that is not there matters more.
            if let Some(text) = not_kept {
                eprintln!("{text}");
            }
            app.save.notice(&why, None);
        }
        (None, Some(text)) => app.save.notice(&text, None),
        (None, None) => app.save.close(),
    }
}

/// Say that a picture is being read, and add it with no question once it is.
fn show_unasked(
    app: &mut App,
    ctx: &egui::Context,
    mut dropped: Dropped,
    choice: AddAs,
    fresh: bool,
) {
    let mut failed = dropped.failed.take();
    match dropped.add(app, ctx, choice) {
        Some(Ok(())) => {}
        Some(Err(why)) => {
            failed.get_or_insert(why);
        }
        None => {
            let cancelled = save::boxed(ctx, crate::NAME, |ui| {
                ui.label(words(WORKING));
                save::button_row(ui, &["Cancel"], false).is_some()
            });
            let escape =
                !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
            if !cancelled && !escape {
                dropped.failed = failed;
                return app.save.keep(Dialog::Dropped(dropped));
            }
        }
    }
    ctx.request_repaint();
    next(app, ctx, dropped.rest, dropped.at, failed);
}

/// Show the question and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context, mut dropped: Dropped, fresh: bool) {
    if let Some(choice) = dropped.unasked {
        return show_unasked(app, ctx, dropped, choice, fresh);
    }
    let picture = app.pictures.loader.get(ctx, &dropped.file, 280);
    let answer = if dropped.waiting {
        // As it was at OK. It can still be cancelled.
        ctx.set_cursor_icon(egui::CursorIcon::Progress);
        let answer = window(ctx, &mut dropped.clone(), &picture, fresh);
        Some(answer.unwrap_or(true))
    } else {
        window(ctx, &mut dropped, &picture, fresh)
    };
    if answer.is_some_and(|ok| !ok || !dropped.waiting) {
        ctx.request_repaint();
    }
    match answer {
        None => app.save.keep(Dialog::Dropped(dropped)),
        // Only this one is passed over.
        Some(false) => next(app, ctx, dropped.rest, dropped.at, None),
        Some(true) => {
            let choice = CHOICES[dropped.picked].1;
            let Some(added) = dropped.add(app, ctx, choice) else {
                return app.save.keep(Dialog::Dropped(dropped));
            };
            ctx.request_repaint();
            if let Err(why) = added {
                // Then the next one is asked about.
                let mut rest = dropped.rest.into_iter();
                let back = rest.next().map(|file| {
                    Dialog::Dropped(Dropped::new(ctx, file, rest.collect(), dropped.at))
                });
                return app.save.notice(&why, back);
            }
            if dropped.always
                && let Err(why) = preferences::always_add(app, choice)
            {
                // The files are added all the same.
                app.drops.not_kept = Some(preferences::not_kept(&why));
            }
            next(app, ctx, dropped.rest, dropped.at, None);
        }
    }
}

/// Draw the window. Returns whether OK or Cancel was picked.
fn window(
    ctx: &egui::Context,
    dropped: &mut Dropped,
    picture: &Picture,
    fresh: bool,
) -> Option<bool> {
    let pressed = |key| !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let escape = pressed(Key::Escape);
    if pressed(Key::ArrowDown) && dropped.picked + 1 < CHOICES.len() {
        dropped.picked += 1;
    }
    if pressed(Key::ArrowUp) {
        dropped.picked = dropped.picked.saturating_sub(1);
    }
    let enter = !fresh && ctx.input(|input| input.key_pressed(Key::Enter));
    let button = plain_window(ctx, "Drag and Drop Assistant", vec2(304.0, 396.0), |ui| {
        let all = ui.max_rect();
        let preview = Rect::from_min_size(all.min, vec2(all.width(), 158.0));
        checkers(ui.painter(), preview);
        if let Picture::Shown(texture) = picture {
            let size = texture.resolution_vec2();
            let scale = (preview.width() / size.x).min(preview.height() / size.y);
            let shown = Rect::from_center_size(preview.center(), size * scale);
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(texture.id(), shown, whole, Color32::WHITE);
        }
        let colours = colours::windows::of(ui.ctx());
        let edge = Stroke::new(1.0, colours.preview_edge);
        ui.painter().rect_stroke(preview, CornerRadius::ZERO, edge, StrokeKind::Inside);

        let group =
            Rect::from_min_size(preview.left_bottom() + vec2(0.0, 14.0), vec2(all.width(), 112.0));
        let edge = Stroke::new(1.0, colours.edge);
        ui.painter().rect_stroke(group, CornerRadius::ZERO, edge, StrokeKind::Inside);
        let font = FontId::proportional(12.0);
        let title = "Add Image to Scrapbook As".to_string();
        let words = ui.painter().layout_no_wrap(title, font, colours.words);
        let at = Align2::LEFT_CENTER
            .anchor_size(group.left_top() + vec2(8.0, 0.0), words.size() + vec2(4.0, 0.0));
        ui.painter().rect_filled(at, CornerRadius::ZERO, colours.face);
        ui.painter().galley(at.min + vec2(2.0, 0.0), words, colours.words);
        let inside = group.shrink2(vec2(13.0, 11.0));
        ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.spacing_mut().interact_size.y = 18.0;
            for (index, (name, _)) in CHOICES.iter().enumerate() {
                let text = RichText::new(*name).size(12.0).color(colours.words);
                if ui.add(RadioButton::new(dropped.picked == index, text)).clicked() {
                    dropped.picked = index;
                }
            }
        });
        let below =
            Rect::from_min_size(group.left_bottom() + vec2(0.0, 6.0), vec2(all.width(), 20.0));
        ui.scope_builder(UiBuilder::new().max_rect(below), |ui| {
            let text = RichText::new("Don't ask me this anymore").size(12.0).color(colours.words);
            ui.add(Checkbox::new(&mut dropped.always, text));
        });
        buttons(ui, all.with_min_y(all.bottom() - 26.0), &["OK", "Cancel"])
    });
    let button = button.map(|button| button == 0);
    button.or(escape.then_some(false)).or(enter.then_some(true))
}

/// The grey and white squares behind a picture that is see-through, the same in Dark Mode: a preview
/// keeps its true colours.
pub(super) fn checkers(painter: &egui::Painter, at: Rect) {
    const SQUARE: f32 = 20.0;
    painter.rect_filled(at, CornerRadius::ZERO, Color32::WHITE);
    let (across, down) =
        ((at.width() / SQUARE).ceil() as i32, (at.height() / SQUARE).ceil() as i32);
    for (x, y) in (0..down).flat_map(|y| (0..across).map(move |x| (x, y))) {
        if (x + y) % 2 == 0 {
            let corner = at.min + vec2(x as f32, y as f32) * SQUARE;
            let square = Rect::from_min_size(corner, vec2(SQUARE, SQUARE)).intersect(at);
            painter.rect_filled(square, CornerRadius::ZERO, Color32::from_gray(218));
        }
    }
}
