use std::process::ExitCode;

use openscrap::install;

const USAGE: &str = "Usage: openscrap [--find-install]

  --find-install  Show where Scrapbook MAX! 2 is installed and what content it has
                  (OPENSCRAP_INSTALL names it, else the usual places are searched).";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => {
            println!("{}", openscrap::version_line());
            ExitCode::SUCCESS
        }
        ["--find-install"] => find_install(),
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
