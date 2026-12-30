//! A project file that is being opened. It is read on a thread of its own: an online-only file, or
//! one on a slow disk or network folder, can take long, and the window must not wait for it.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use egui::{Key, Modifiers};

use super::{Dialog, boxed, button_row};
use crate::app::App;
use crate::app::page_settings::words;
use crate::editor::Editor;

/// How often to look whether the file has been read.
const LOOK: Duration = Duration::from_millis(50);

/// Why a project file could not be opened.
struct Failed {
    why: String,
    /// There is no such file.
    gone: bool,
}

type Answer = Result<Box<Editor>, Failed>;

/// The project file being read. Copies share it. When all are gone, what was read is dropped.
#[derive(Clone)]
pub(in crate::app) struct Opening {
    file: PathBuf,
    answer: Arc<Mutex<Receiver<Answer>>>,
}

impl PartialEq for Opening {
    fn eq(&self, other: &Opening) -> bool {
        Arc::ptr_eq(&self.answer, &other.answer)
    }
}

impl std::fmt::Debug for Opening {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Opening").field("file", &self.file).finish_non_exhaustive()
    }
}

impl Opening {
    /// What came of it, waiting this long for it at most; `None` while the file is being read.
    fn answer(&self, wait: Duration) -> Option<Answer> {
        let answer = self.answer.lock().unwrap_or_else(PoisonError::into_inner);
        match answer.recv_timeout(wait) {
            Ok(answer) => Some(answer),
            Err(RecvTimeoutError::Timeout) => None,
            // The thread broke, or there was none to be had.
            Err(RecvTimeoutError::Disconnected) => {
                let why = format!("{}: it could not be read.", self.file.display());
                Some(Err(Failed { why, gone: false }))
            }
        }
    }
}

/// Open this project file in place of the scrapbook that is open. One that is not there almost at
/// once gets a box that says it is being opened.
pub(super) fn start(app: &mut App, file: PathBuf) {
    let (tell, answer) = channel();
    let (path, extras) = (file.clone(), app.editor.extras.clone());
    // Without a thread nobody tells, and that is said.
    let _ = std::thread::Builder::new().name("opening".into()).spawn(move || {
        let read = Editor::open(&path, extras).map(Box::new);
        // Looked up here: it can take as long as reading does.
        let read = read.map_err(|why| Failed { why, gone: !path.exists() });
        // After Cancel nobody waits for it.
        let _ = tell.send(read);
    });
    let opening = Opening { file, answer: Arc::new(Mutex::new(answer)) };
    match opening.answer(app.open.at_once) {
        Some(answer) => finish(app, &opening.file, answer),
        None => app.save.show(Dialog::Opening(opening)),
    }
}

/// Say that the project file is being opened, until it is.
pub(super) fn show(app: &mut App, ctx: &egui::Context, opening: Opening, fresh: bool) {
    if let Some(answer) = opening.answer(Duration::ZERO) {
        app.save.close();
        finish(app, &opening.file, answer);
        return ctx.request_repaint();
    }
    let name = opening.file.file_stem().unwrap_or_default().display();
    // Not the title of the window with the scrapbooks: the box would come up as large as that.
    let cancelled = boxed(ctx, "Opening Scrapbook", |ui| {
        ui.label(words(&format!("Opening \"{name}\"...")));
        // Enter is no Cancel: it may be the one that picked the scrapbook.
        button_row(ui, &["Cancel"], false).is_some()
    });
    let escape = !fresh && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    if cancelled || escape {
        app.save.leave();
        ctx.request_repaint();
    } else {
        ctx.request_repaint_after(LOOK);
    }
}

fn finish(app: &mut App, file: &Path, answer: Answer) {
    match answer {
        Ok(editor) => {
            app.editor.show_instead(*editor);
            app.recent.add(file);
            app.save.welcomed = false;
        }
        Err(Failed { why, gone }) => {
            if gone {
                app.recent.remove(file);
            }
            let text = format!("The scrapbook could not be opened.\n{why}");
            let back = app.save.welcomed.then_some(Dialog::Welcome);
            app.save.notice(&text, back);
        }
    }
}
