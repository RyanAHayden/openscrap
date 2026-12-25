use std::process::ExitCode;

use openscrap::{editor, features, install};

const USAGE: &str = "Usage: openscrap [--find-install | --editor [FILE.sbm]]

  --find-install  Show where Scrapbook MAX! 2 is installed and what content it has
                  (OPENSCRAP_INSTALL names it, else the usual places are searched).
  --editor        Open the page editor on a sample page.
  --editor FILE   Open the page editor on a project file's first page.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => {
            println!("{}", openscrap::version_line());
            ExitCode::SUCCESS
        }
        ["--find-install"] => find_install(),
        ["--editor"] => open_editor(None),
        ["--editor", file] => open_editor(Some(std::path::Path::new(file))),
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

/// Opens the editor on a project file, or on the sample page, with the user's extras.
fn open_editor(file: Option<&std::path::Path>) -> ExitCode {
    let extras = features::Extras::for_user();
    for problem in extras.problems() {
        eprintln!("{problem}");
    }
    for unknown in extras.unknown() {
        eprintln!("{unknown}");
    }
    let editor = match file {
        None => editor::Editor::sample(extras),
        Some(path) => match editor::Editor::open(path, extras) {
            Ok(editor) => editor,
            Err(err) => {
                eprintln!("cannot open the project: {err}");
                return ExitCode::FAILURE;
            }
        },
    };
    match editor::run(editor) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("cannot open the editor: {err}");
            ExitCode::FAILURE
        }
    }
}
