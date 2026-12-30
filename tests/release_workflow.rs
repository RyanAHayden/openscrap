//! The release workflow starts on a version tag, checks it against Cargo.toml, makes the Windows and Linux
//! downloads, and publishes only for a tag. Reads the workflow; nothing is built or published.

use std::collections::BTreeSet;
use std::path::PathBuf;

use openscrap::update::download::{Package, SUMS};

fn read(path: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

/// The workflow's lines without comments, up to its jobs.
fn head() -> String {
    let text = read(".github/workflows/release.yml");
    let lines = text.lines().take_while(|line| *line != "jobs:");
    lines.filter(|line| !line.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n")
}

/// The lines of the job with this name.
fn job(name: &str) -> String {
    let text = read(".github/workflows/release.yml");
    let start = format!("  {name}:");
    let lines = text.lines().skip_while(|line| *line != "jobs:");
    let lines = lines.skip_while(|line| *line != start).skip(1);
    let inside = |line: &&str| line.is_empty() || line.starts_with("    ");
    let job = lines.take_while(inside).collect::<Vec<_>>().join("\n");
    assert!(!job.is_empty(), "no job {name}");
    job
}

#[test]
fn a_version_tag_or_a_person_starts_it() {
    let head = head();
    assert!(head.contains("tags: [\"v[0-9]+.[0-9]+.[0-9]+\"]"), "{head}");
    assert!(head.contains("workflow_dispatch:"), "{head}");
    assert!(!head.contains("branches"), "a push to a branch makes no release: {head}");
}

#[test]
fn nothing_is_built_before_the_tag_is_checked_against_cargo_toml() {
    let version = job("version");
    assert!(version.contains("Cargo.toml") && version.contains("GITHUB_REF_NAME"), "{version}");
    assert!(version.contains("exit 1"), "{version}");
    for package in ["windows", "linux"] {
        assert!(job(package).contains("needs: version"), "{package}");
    }
}

#[test]
fn both_packages_are_made_by_their_scripts() {
    let windows = job("windows");
    assert!(windows.contains("python3 tools/package_windows.py"), "{windows}");
    assert!(windows.contains("-windows-x64-setup.exe") && windows.contains("-windows-x64.zip"));
    let linux = job("linux");
    assert!(linux.contains("python3 tools/package_linux.py"), "{linux}");
    assert!(linux.contains("-linux-x64.tar.gz"));
    assert!(read("tools/package_linux.py").contains("-linux-x64\""));
}

#[test]
fn only_a_tag_publishes_and_only_with_every_download() {
    let publish = job("publish");
    assert!(publish.contains("if: github.event_name == 'push'"), "{publish}");
    assert!(publish.contains("needs: [windows, linux]"), "{publish}");
    assert!(publish.contains("sha256sum") && publish.contains("gh release create"), "{publish}");
    // Only this job may write to the repository, with the workflow's own token.
    assert!(publish.contains("contents: write") && publish.contains("github.token"), "{publish}");
    assert!(head().contains("contents: read"));
}

/// openscrap finds its update by the file's name, so an older openscrap finds none once a name changes.
#[test]
fn the_updater_knows_every_download_by_its_name() {
    let packages = [Package::WindowsInstaller, Package::WindowsZip, Package::LinuxArchive];
    let known: BTreeSet<String> = packages.iter().map(|it| it.file_name("*")).collect();
    let jobs = job("windows") + "\n" + &job("linux");
    let made = jobs.lines().filter_map(|line| Some(line.split_once("target/package/")?.1));
    let made: BTreeSet<String> = made.map(|name| name.trim().to_owned()).collect();
    assert_eq!(made, known, "see docs/RELEASING.md before you change a name");
    let publish = job("publish");
    let sums = format!("sha256sum -- openscrap-* > {SUMS}\n");
    assert!(publish.contains(&sums), "{publish}");
}

/// Without the mark a download takes itself for a build from source, and never updates.
#[test]
fn the_downloads_are_marked_as_such() {
    for script in ["tools/package_windows.py", "tools/package_linux.py"] {
        let script = read(script);
        assert!(script.contains("\"OPENSCRAP_PACKAGED\": \"1\"") && script.contains("env=marked"));
    }
    assert!(read("src/update/download.rs").contains("option_env!(\"OPENSCRAP_PACKAGED\")"));
}
