// A program with windows of its own: otherwise Windows opens a console window beside them.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::Path;
use std::process::ExitCode;

use openscrap::app::{self, App, crash_message};
use openscrap::{editor::Editor, features, terminal};

const USAGE: &str = "Usage: openscrap [--version | --editor [FILE.sbm]]

  (no arguments)  Open the app window on the welcome screen.
  --version       Show the version.
  --editor        Open the app window on a sample page.
  --editor FILE   Open the app window on a project file's first page.";

fn main() -> ExitCode {
    terminal::connect();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => open_app(|extras| {
            let mut app = App::blank(extras);
            app::welcome::start(&mut app);
            Ok(app)
        }),
        ["--version"] => {
            println!("{}", openscrap::version_line());
            ExitCode::SUCCESS
        }
        ["--editor"] => open_app(|extras| Ok(App::new(Editor::sample(extras)))),
        ["--editor", file] => {
            open_app(|extras| Editor::open(Path::new(file), extras).map(App::new))
        }
        [crash_message::OPTION] => show_crash(None),
        [crash_message::OPTION, file] => show_crash(Some(Path::new(file))),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Shows the message about a crash of an openscrap before this one.
fn show_crash(file: Option<&Path>) -> ExitCode {
    match crash_message::show(file) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("cannot open the window: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Opens the app window on what `start` makes with the user's extras, and says so if it crashes.
fn open_app(start: impl FnOnce(features::Extras) -> Result<App, String>) -> ExitCode {
    crash_message::watch(|| run_app(start)).unwrap_or_else(|crash| {
        crash.tell();
        ExitCode::FAILURE
    })
}

fn run_app(start: impl FnOnce(features::Extras) -> Result<App, String>) -> ExitCode {
    let extras = features::Extras::for_user();
    for problem in extras.problems() {
        eprintln!("{problem}");
    }
    for unknown in extras.unknown() {
        eprintln!("{unknown}");
    }
    let app = match start(extras) {
        Ok(app) => app,
        Err(err) => {
            eprintln!("cannot open the project: {err}");
            return ExitCode::FAILURE;
        }
    };
    match app::run(app) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("cannot open the window: {err}");
            ExitCode::FAILURE
        }
    }
}
