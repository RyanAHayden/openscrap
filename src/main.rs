use std::process::ExitCode;

use openscrap::{editor, features, install};

const USAGE: &str = "Usage: openscrap [--find-install | --editor]

  --find-install  Show where Scrapbook MAX! 2 is installed and what content it has
                  (OPENSCRAP_INSTALL names it, else the usual places are searched).
  --editor        Open the page editor on a sample page.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => {
            println!("{}", openscrap::version_line());
            ExitCode::SUCCESS
        }
        ["--find-install"] => find_install(),
        ["--editor"] => open_editor(),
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

/// Opens the editor on the sample page, with the user's extras.
fn open_editor() -> ExitCode {
    let extras = features::Extras::for_user();
    for problem in extras.problems() {
        eprintln!("{problem}");
    }
    for unknown in extras.unknown() {
        eprintln!("{unknown}");
    }
    match editor::run(editor::Editor::sample(extras)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("cannot open the editor: {err}");
            ExitCode::FAILURE
        }
    }
}
