use std::path::Path;
use std::process::ExitCode;

use openscrap::app::{self, App};
use openscrap::{editor::Editor, features, install};

const USAGE: &str = "Usage: openscrap [--version | --find-install | --editor [FILE.sbm]]

  (no arguments)  Open the app window on the welcome screen.
  --version       Show the version.
  --find-install  Show where Scrapbook MAX! 2 is installed and what content it has
                  (OPENSCRAP_INSTALL or the settings file names it, else the usual places
                  are searched).
  --editor        Open the app window on a sample page.
  --editor FILE   Open the app window on a project file's first page.";

fn main() -> ExitCode {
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
        ["--find-install"] => find_install(),
        ["--editor"] => open_app(|extras| Ok(App::new(Editor::sample(extras)))),
        ["--editor", file] => {
            open_app(|extras| Editor::open(Path::new(file), extras).map(App::new))
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Prints the install's report, or why none was found and where the search looked.
fn find_install() -> ExitCode {
    match install::find_user_install(None) {
        Ok(found) => {
            print!("{}", found.report());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

/// Opens the app window on what `start` makes with the user's extras.
fn open_app(start: impl FnOnce(features::Extras) -> Result<App, String>) -> ExitCode {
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
