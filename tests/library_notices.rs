//! The licence notices of the libraries built into openscrap: in both packages, made by
//! tools/library_notices.py, which fails when a library has no licence text. Nothing is built.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NOTICES: &str = "LIBRARY-LICENSES.txt";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn python(script: &str, argument: &str) -> Output {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let script = repo().join("tools").join(script);
    Command::new(python).arg(script).arg(argument).output().expect("python runs")
}

/// A new, empty folder of this test's own.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn both_packages_hold_the_notices() {
    for script in ["package_windows.py", "package_linux.py"] {
        let told = python(script, "--list");
        assert!(told.status.success(), "{script}: {}", String::from_utf8_lossy(&told.stderr));
        let list = String::from_utf8(told.stdout).unwrap();
        assert!(list.lines().any(|file| file == NOTICES), "{script}: {list}");
    }
}

#[test]
fn the_notices_name_the_libraries_of_both_builds_and_give_the_mpl_sources() {
    let file = folder("library_notices").join(NOTICES);
    let told = python("library_notices.py", file.to_str().unwrap());
    assert!(told.status.success(), "{}", String::from_utf8_lossy(&told.stderr));
    let text = std::fs::read_to_string(file).unwrap().replace("\r\n", "\n");
    // One library of each kind: both builds, Windows only, Linux only.
    for library in ["egui ", "windows ", "wayland-client "] {
        assert!(text.lines().any(|line| line.starts_with(library)), "{library}");
    }
    for mpl in ["spellbook", "option-ext"] {
        let source = format!("https://crates.io/api/v1/crates/{mpl}/");
        assert!(text.contains(&source), "where the source of {mpl} is");
    }
    assert!(text.contains("adapted from PhotoCraft"));
    // What only builds or tests openscrap is not in it.
    assert!(!text.lines().any(|line| line.starts_with("egui_kittest ")));
}

#[test]
fn the_notices_hold_what_the_compiler_builds_in() {
    let file = folder("library_notices_toolchain").join(NOTICES);
    let told = python("library_notices.py", file.to_str().unwrap());
    assert!(told.status.success(), "{}", String::from_utf8_lossy(&told.stderr));
    let text = std::fs::read_to_string(file).unwrap().replace("\r\n", "\n");
    let listed = |start: &str| text.lines().any(|line| line.starts_with(start));
    assert!(listed("The Rust standard library"));
    // Crates inside it, and not those only test programs have.
    // Rust's own notice page leaves some of these out in some versions.
    for inside in ["hashbrown", "miniz_oxide", "gimli", "addr2line", "object", "adler2"] {
        let named = |line: &str| {
            line.split([' ', ',']).next() == Some(inside)
                && line.ends_with(", in the Rust standard library")
        };
        assert!(text.lines().any(named), "{inside}");
    }
    assert!(!listed("getopts "));
    // Their licence texts too, not only their names.
    assert!(
        text.contains("Copyright: The Rust Project Developers (see https://thanks.rust-lang.org)")
    );
    for of in ["hashbrown ", "compiler_builtins (LICENSE.txt)"] {
        assert!(
            text.lines().any(|line| line.starts_with("For: ") && line.contains(of)),
            "the text of {of}"
        );
    }
    assert!(listed("The MinGW-w64 runtime"));
    assert!(text.contains("Copyright (c) 2009, 2010, 2011, 2012, 2013 by the mingw-w64 project"));
    assert!(text.contains("Lockless"), "winpthreads' notice");
}

#[test]
fn it_fails_when_a_library_has_no_licence_text() {
    let folder = folder("library_without_licence");
    let write = |path: &str, text: &str| {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let package = "version = \"1.0.0\"\nedition = \"2024\"\n";
    write(
        "Cargo.toml",
        &format!(
            "[package]\nname = \"program\"\n{package}[dependencies]\n\
             bare = {{ path = \"bare\" }}\n[workspace]\n"
        ),
    );
    write("src/lib.rs", "");
    write("bare/Cargo.toml", &format!("[package]\nname = \"bare\"\n{package}license = \"MIT\"\n"));
    write("bare/src/lib.rs", "");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let lock = Command::new(cargo)
        .args(["generate-lockfile", "--offline"])
        .current_dir(&folder)
        .status()
        .unwrap();
    assert!(lock.success());

    let script = "import sys, library_notices; library_notices.notices(sys.argv[1])";
    let python = if cfg!(windows) { "python" } else { "python3" };
    let run = || {
        let mut command = Command::new(python);
        command.args(["-B", "-c", script]).arg(folder.join("Cargo.toml"));
        command.env("PYTHONPATH", repo().join("tools")).output().expect("python runs")
    };
    let told = run();
    let error = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(!told.status.success() && error.contains("bare 1.0.0"), "{error}");

    write("bare/LICENSE", "The licence.");
    let told = run();
    assert!(told.status.success(), "{}", String::from_utf8_lossy(&told.stderr));
}
