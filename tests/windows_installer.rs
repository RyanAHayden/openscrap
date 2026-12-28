//! The Windows installer's script installs every file of the Windows package, and its uninstaller
//! removes those files and nothing of the user's. Reads the script; nothing is built or installed.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The packaged files, as the packaging script names them, with `/` between folders.
fn packaged() -> BTreeSet<String> {
    let script = repo().join("tools/package_windows.py");
    let python = if cfg!(windows) { "python" } else { "python3" };
    let told = Command::new(python).arg(script).arg("--list").output().expect("python runs");
    assert!(told.status.success(), "{}", String::from_utf8_lossy(&told.stderr));
    let files: BTreeSet<String> =
        String::from_utf8(told.stdout).unwrap().lines().map(str::to_owned).collect();
    assert!(files.contains("openscrap.exe"), "{files:?}");
    files
}

/// The lines of the script's section with this name.
fn section(name: &str) -> Vec<String> {
    let script = std::fs::read_to_string(repo().join("tools/windows_installer.nsi")).unwrap();
    let start = format!("Section \"{name}\"");
    let lines = script.lines().map(str::trim).skip_while(|line| *line != start).skip(1);
    let lines: Vec<String> = lines.take_while(|l| *l != "SectionEnd").map(str::to_owned).collect();
    assert!(!lines.is_empty(), "no section {name}");
    lines
}

/// What is between the quotes of a line that starts with this command.
fn quoted<'a>(line: &'a str, command: &str) -> Option<&'a str> {
    line.strip_prefix(command)?.strip_prefix(" \"")?.strip_suffix('"')
}

#[test]
fn every_packaged_file_is_installed_in_its_own_folder() {
    let mut folder = String::new();
    let mut installed = BTreeSet::new();
    for line in section("openscrap") {
        if let Some(to) = quoted(&line, "SetOutPath") {
            folder = to.strip_prefix("$INSTDIR").expect(to).replace('\\', "/");
        } else if let Some(from) = quoted(&line, "File") {
            let file = from.strip_prefix("${FILES}/").expect(from);
            let parent = Path::new(file).parent().unwrap().to_str().unwrap();
            assert_eq!(folder.trim_start_matches('/'), parent, "the folder of {file}");
            installed.insert(file.to_owned());
        }
    }
    assert_eq!(installed, packaged());
}

#[test]
fn the_uninstaller_removes_every_packaged_file_and_nothing_of_the_users() {
    let mut removed = BTreeSet::new();
    for line in section("Uninstall") {
        if line.starts_with("RMDir") {
            // Without /r, a folder goes only when it is empty.
            assert!(quoted(&line, "RMDir").is_some_and(|at| at.starts_with("$INSTDIR")), "{line}");
        } else if line.starts_with("Delete ") {
            let file = quoted(&line, "Delete").expect(&line);
            assert!(!file.contains(['*', '?']), "{line}");
            match file.strip_prefix("$INSTDIR\\") {
                Some(file) => _ = removed.insert(file.replace('\\', "/")),
                None => assert_eq!(file, "$SMPROGRAMS\\openscrap.lnk"),
            }
        }
    }
    let left: Vec<_> = packaged().difference(&removed).cloned().collect();
    assert!(left.is_empty(), "left behind: {left:?}");
    assert!(removed.contains("uninstall.exe"));
}

#[test]
fn it_installs_for_the_current_user_only() {
    let script = std::fs::read_to_string(repo().join("tools/windows_installer.nsi")).unwrap();
    assert!(script.contains("RequestExecutionLevel user"));
    assert!(script.contains("InstallDir \"$LOCALAPPDATA\\"));
    for all_users in ["HKLM", "SetShellVarContext all", "$PROGRAMFILES"] {
        assert!(!script.contains(all_users), "{all_users} needs admin rights");
    }
}
