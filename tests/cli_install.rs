//! `openscrap --find-install`: the binary prints where the original is installed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fresh, empty folder under the system temp dir, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir()
            .join(format!("openscrap-cli-install-{}-{n}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn touch(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"x").unwrap();
}

/// A small fake install: every content folder but Music.
fn fake_install(root: &Path) {
    touch(&root.join("Scrapbook MAX!.exe"));
    let images = root.join("Gallery/Images");
    touch(&images.join("Backgrounds/Crafty Charm/bg1.jpg"));
    touch(&images.join("Backgrounds/Crafty Charm/bg2.jpg"));
    touch(&images.join("Embellishments/Crafty Charm/e1.png"));
    touch(&images.join("Paper Scraps/Wood/w1.png"));
    touch(&images.join("Shapes/Fancy/f1.png"));
    fs::create_dir_all(images.join("Photos")).unwrap();
    touch(&root.join("Templates/Blank Scrapbook.sm2t"));
}

/// Runs the binary with a clean search environment: only what `envs` sets,
/// and a home folder with no Wine prefixes, so the user's real install is never found.
fn run(args: &[&str], envs: &[(&str, &Path)], home: &Path) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_openscrap"));
    cmd.args(args)
        .env_remove("OPENSCRAP_INSTALL")
        .env_remove("WINEPREFIX")
        .env_remove("ProgramFiles(x86)")
        .env_remove("ProgramFiles")
        .env_remove("USERPROFILE")
        .env_remove("XDG_CONFIG_HOME")
        .env("APPDATA", home.join(".config"))
        .env("HOME", home);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("run openscrap")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn find_install_lists_content_folders_of_install_from_env() {
    let tmp = TempDir::new("env");
    let root = tmp.0.join("Scrapbook MAX! 2.0");
    fake_install(&root);
    let home = tmp.0.join("home");
    fs::create_dir_all(&home).unwrap();

    let out = run(&["--find-install"], &[("OPENSCRAP_INSTALL", &root)], &home);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "exit {:?}; stderr: {}", out.status, text(&out.stderr));
    assert!(
        stdout.contains(&format!("found at {}", root.display())),
        "install folder not named: {stdout}"
    );
    assert!(stdout.contains("(configured)"), "{stdout}");
    for line in [
        "Backgrounds: 2 files",
        "Embellishments: 1 file\n",
        "Paper Scraps: 1 file\n",
        "Shapes: 1 file\n",
        "Photos: 0 files",
        "Music: missing",
        "Templates: 1 file\n",
    ] {
        assert!(stdout.contains(line), "missing {line:?} in: {stdout}");
    }
}

#[test]
fn the_folder_in_the_settings_is_used_and_the_search_goes_on_when_it_is_gone() {
    let tmp = TempDir::new("kept");
    let (home, mine) = (tmp.0.join("home"), tmp.0.join("mine"));
    let usual = home.join(".wine/drive_c/Program Files/Scrapbook MAX! 2.0");
    fake_install(&mine);
    fake_install(&usual);
    fs::create_dir_all(home.join(".config/openscrap")).unwrap();
    let line = format!("install = {}\n", mine.display());
    fs::write(home.join(".config/openscrap/settings"), line).unwrap();
    let found = |envs: &[(&str, &Path)]| text(&run(&["--find-install"], envs, &home).stdout);
    let at = |root: &Path| format!("found at {}", root.display());

    assert!(found(&[]).contains(&at(&mine)));
    assert!(found(&[("OPENSCRAP_INSTALL", &usual)]).contains(&at(&usual)));
    let bad = tmp.0.join("bad");
    assert!(found(&[("OPENSCRAP_INSTALL", &bad)]).contains(&at(&mine)));
    fs::remove_dir_all(&mine).unwrap();
    assert!(found(&[]).contains(&at(&usual)));
}

#[test]
fn find_install_reports_a_configured_folder_with_no_install() {
    let tmp = TempDir::new("bad");
    let empty = tmp.0.join("empty");
    fs::create_dir_all(&empty).unwrap();

    let out = run(&["--find-install"], &[("OPENSCRAP_INSTALL", &empty)], &tmp.0);
    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("no Scrapbook MAX! 2 install in"), "{stderr}");
    assert!(stderr.contains(&empty.display().to_string()), "{stderr}");
}

#[test]
fn find_install_lists_the_places_it_looked_when_none_is_found() {
    let tmp = TempDir::new("none");
    let home = tmp.0.join("home");
    fs::create_dir_all(&home).unwrap();
    let pf = tmp.0.join("Program Files");
    fs::create_dir_all(&pf).unwrap();

    let out = run(&["--find-install"], &[("ProgramFiles", &pf)], &home);
    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("not found; set OPENSCRAP_INSTALL"), "{stderr}");
    assert!(stderr.contains("Looked in:"), "{stderr}");
    assert!(
        stderr.contains(&home.join(".wine/drive_c/Program Files").display().to_string()),
        "{stderr}"
    );
    assert!(stderr.contains(&pf.display().to_string()), "{stderr}");
}

#[test]
fn unknown_option_prints_usage_and_fails() {
    let tmp = TempDir::new("unknown");
    let out = run(&["--nope"], &[], &tmp.0);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("--find-install"));
}
