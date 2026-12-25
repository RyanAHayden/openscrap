use std::process::ExitCode;

use openscrap::install;

const USAGE: &str = "Usage: openscrap [--find-install [PATH]]

  --find-install [PATH]  Show where Scrapbook MAX! 2 is installed and what content it has.
                         PATH (optional) names the install folder, a Wine prefix or a drive
                         root; without it, OPENSCRAP_INSTALL is read, then the usual places.
  --help                 Show this help.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            println!("{}", openscrap::version_line());
            ExitCode::SUCCESS
        }
        Some("--find-install") if args.len() <= 2 => find_install(args.get(1).map(String::as_str)),
        Some("--help" | "-h") => {
            println!("{}\n\n{USAGE}", openscrap::version_line());
            ExitCode::SUCCESS
        }
        Some(_) => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Prints the install's report, or why none was found and where the search looked.
fn find_install(path: Option<&str>) -> ExitCode {
    match install::find_user_install(path.map(std::path::Path::new)) {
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
