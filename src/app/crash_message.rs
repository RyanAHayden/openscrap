//! What openscrap does when it crashes: it writes the error to a file, and says so in a window of
//! its own, with where the auto-saved copy is.
//!
//! What this does, and why, is in `research/crash-message.md`.

use std::backtrace::Backtrace;
use std::cell::RefCell;
use std::fs;
use std::panic::{AssertUnwindSafe, PanicHookInfo, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

use egui::{Button, CentralPanel, Color32, Context, Frame, Key, ScrollArea, Ui, vec2};

use super::autosave::AutoSave;

/// The option that starts openscrap as the window with the message, followed by the error's file
/// if there is one. openscrap starts itself with it; it is not for people, so the usage omits it.
pub const OPTION: &str = "--crash-message";

const SIZE: [f32; 2] = [520.0, 300.0];

thread_local! {
    /// The last panic of this thread: what it said, where it was and how it got there.
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What is known of a crash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crash {
    /// The error, for the file: what it said, where it was and how it got there.
    pub error: String,
}

/// Run the app. An error that would end it comes back as a [`Crash`].
///
/// Only this thread's: one on another thread does not take the window away.
pub fn watch<T>(app: impl FnOnce() -> T) -> Result<T, Crash> {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            // First the terminal, as always.
            before(info);
            LAST.set(Some(details(info)));
        }));
    });
    // Nothing the app held is used after a crash.
    catch_unwind(AssertUnwindSafe(app)).map_err(|_| Crash {
        error: LAST.take().unwrap_or_else(|| "The error is not known.".to_string()),
    })
}

fn details(info: &PanicHookInfo<'_>) -> String {
    format!("{info}\n\n{}", Backtrace::force_capture())
}

/// The file the error is written to: beside the settings file. `None` when there is no home.
pub fn error_file() -> Option<PathBuf> {
    crate::features::settings_path().map(|settings| settings.with_file_name("crash.txt"))
}

impl Crash {
    /// Write the error to this file, over the one of the crash before.
    pub fn write(&self, file: &Path) -> Result<(), String> {
        let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
        let text = format!("{} on {os} {arch}\n\n{}\n", crate::version_line(), self.error);
        let folder = file.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(folder)
            .and_then(|()| fs::write(file, text))
            .map_err(|e| format!("{}: {e}", file.display()))
    }

    /// Write the error to the user's file and tell the person, in a window and in the terminal.
    pub fn tell(&self) {
        let file = error_file().ok_or("there is no home folder".to_string());
        let file = file.and_then(|file| self.write(&file).map(|()| file));
        // A program of its own: the system lets one program open its window only once, and what
        // is left of this one is not to be trusted.
        let window = std::env::current_exe()
            .and_then(|program| Command::new(program).arg(OPTION).args(file.as_ref().ok()).spawn());
        // The window first: printing to a terminal that is gone fails.
        eprintln!("{}", text(file.as_deref().ok(), &AutoSave::default()));
        if let Err(why) = file {
            eprintln!("the error could not be written to a file: {why}");
        }
        if let Err(why) = window {
            eprintln!("the crash message cannot be shown in a window: {why}");
        }
    }
}

/// What the person is told, with the error in `file` if it could be written.
pub fn text(file: Option<&Path>, autosave: &AutoSave) -> String {
    let copy = match autosave.copies().first() {
        Some((_, copy)) => format!(
            "The newest auto-saved copy is in this folder:\n{}\n\n\
             To get it back, start openscrap, press File > Open..., then Browse, and pick the \
             project file in that folder. Check that it is the scrapbook you were working on.",
            copy.display()
        ),
        None => "There is no auto-saved copy.".to_string(),
    };
    let error = match file {
        Some(file) => format!("The error was written to this file:\n{}", file.display()),
        None => "The error could not be written to a file.".to_string(),
    };
    format!(
        "openscrap has crashed and had to close. Changes you had not saved are not in your \
         scrapbook's own file.\n\n{copy}\n\n{error}"
    )
}

/// Draw the message. Returns whether the person is done with it.
pub fn ui(ui: &mut Ui, text: &str) -> bool {
    ui.ctx().set_theme(egui::Theme::Light);
    let mut done = ui.input(|input| input.key_pressed(Key::Escape));
    let frame = Frame::new().fill(Color32::from_gray(245)).inner_margin(16.0);
    CentralPanel::default().frame(frame).show(ui, |ui| {
        let room = ui.available_height() - 38.0;
        ScrollArea::vertical().max_height(room).auto_shrink(false).show(ui, |ui| {
            // Selectable, so a path can be copied.
            ui.label(text);
        });
        ui.add_space(12.0);
        ui.vertical_centered(|ui| {
            let ok = ui.add(Button::new("OK").min_size(vec2(76.0, 26.0)));
            if ui.memory(|memory| memory.focused().is_none()) {
                ok.request_focus();
            }
            done |= ok.clicked();
        });
    });
    done
}

/// Open the window with the message. Returns when it closes.
pub fn show(file: Option<&Path>) -> Result<(), String> {
    let text = text(file, &AutoSave::default());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(crate::NAME).with_inner_size(SIZE),
        centered: true,
        ..Default::default()
    };
    eframe::run_ui_native(crate::NAME, options, move |ui, _| {
        if self::ui(ui, &text) {
            close(ui.ctx());
        }
    })
    .map_err(|e| e.to_string())
}

fn close(ctx: &Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
}
