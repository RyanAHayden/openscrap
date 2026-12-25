use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use openscrap::install::*;

/// A fresh, empty folder under the system temp dir, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> TempDir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir()
            .join(format!("openscrap-install-{}-{n}-{name}", std::process::id()));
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

/// A fake install like the one in research/install-layout.md, smaller.
fn fake_install(root: &Path) {
    touch(&root.join("Scrapbook MAX!.exe"));
    let images = root.join("Gallery/Images");
    touch(&images.join("Backgrounds/Crafty Charm/bg1.jpg"));
    touch(&images.join("Backgrounds/Hints of Autumn/bg2.jpg"));
    touch(&images.join("Embellishments/Crafty Charm/e1.png"));
    touch(&images.join("Paper Scraps/Wood/w1.png"));
    touch(&images.join("Paper Scraps/Stone/s1.png"));
    touch(&images.join("Paper Scraps/Stone/s2.png"));
    touch(&images.join("Shapes/Fancy/f1.png"));
    fs::create_dir_all(images.join("Photos")).unwrap();
    touch(&root.join("Gallery/Audio/Music/song.ogg"));
    touch(&root.join("Templates/Blank Scrapbook.sm2t"));
    touch(&root.join("Templates/Crafty Charm.sm2t"));
}

fn env_with_home(home: &Path) -> SearchEnv {
    SearchEnv { home: Some(home.to_path_buf()), ..SearchEnv::default() }
}

fn files(install: &Install, kind: ContentKind) -> Option<usize> {
    install.folder(kind).map(|c| c.files)
}

#[test]
fn finds_install_in_home_wine_prefix_and_counts_content() {
    let home = TempDir::new("home");
    let root = home.0.join(".wine/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    fake_install(&root);

    let install = find_install(None, &env_with_home(&home.0)).unwrap();
    assert_eq!(install.root, root);
    assert_eq!(install.found, Found::WinePrefix(home.0.join(".wine")));
    assert_eq!(files(&install, ContentKind::Backgrounds), Some(2));
    assert_eq!(files(&install, ContentKind::Embellishments), Some(1));
    assert_eq!(files(&install, ContentKind::PaperScraps), Some(3));
    assert_eq!(files(&install, ContentKind::Shapes), Some(1));
    assert_eq!(files(&install, ContentKind::Photos), Some(0));
    assert_eq!(files(&install, ContentKind::Music), Some(1));
    assert_eq!(files(&install, ContentKind::Templates), Some(2));
    assert_eq!(
        install.folder(ContentKind::PaperScraps).unwrap().path,
        root.join("Gallery/Images/Paper Scraps")
    );
}

#[test]
fn report_lists_content_folders_and_missing_ones() {
    let home = TempDir::new("report");
    let root = home.0.join(".wine/drive_c/Program Files/Scrapbook MAX! 2.0");
    touch(&root.join("Scrapbook MAX!.exe"));
    touch(&root.join("Templates/Blank Scrapbook.sm2t"));

    let install = find_install(None, &env_with_home(&home.0)).unwrap();
    let report = install.report();
    assert!(report.contains(&root.display().to_string()), "{report}");
    assert!(report.contains("Templates: 1 file\n"), "{report}");
    assert!(report.contains("Paper Scraps: missing"), "{report}");
    assert_eq!(install.content.len(), 1);
}

#[test]
fn configured_path_wins_over_wine_prefix() {
    let home = TempDir::new("configured");
    fake_install(&home.0.join(".wine/drive_c/Program Files (x86)/Scrapbook MAX! 2.0"));
    let mine = home.0.join("elsewhere/SBM");
    fake_install(&mine);

    let install = find_install(Some(&mine), &env_with_home(&home.0)).unwrap();
    assert_eq!(install.root, mine);
    assert_eq!(install.found, Found::Configured);
}

#[test]
fn configured_path_from_environment_variable() {
    let home = TempDir::new("envvar");
    let mine = home.0.join("SBM");
    fake_install(&mine);
    let mut env = env_with_home(&home.0);
    env.vars.insert(INSTALL_ENV.into(), mine.display().to_string());

    let install = find_install(None, &env).unwrap();
    assert_eq!(install.root, mine);
    assert_eq!(install.found, Found::Configured);
}

#[test]
fn configured_path_may_be_a_wine_prefix() {
    let home = TempDir::new("prefix");
    let prefix = home.0.join("games/scrap");
    let root = prefix.join("drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    fake_install(&root);

    let install = find_install(Some(&prefix), &SearchEnv::default()).unwrap();
    assert_eq!(install.root, root);
}

#[test]
fn configured_path_with_no_install_is_an_error_not_a_fallback() {
    let home = TempDir::new("badconf");
    fake_install(&home.0.join(".wine/drive_c/Program Files (x86)/Scrapbook MAX! 2.0"));
    let empty = home.0.join("empty");
    fs::create_dir_all(&empty).unwrap();

    let err = find_install(Some(&empty), &env_with_home(&home.0)).unwrap_err();
    assert_eq!(err, InstallError::NotAnInstall(empty));
}

#[test]
fn wineprefix_variable_is_searched_first() {
    let home = TempDir::new("wineprefix");
    fake_install(&home.0.join(".wine/drive_c/Program Files (x86)/Scrapbook MAX! 2.0"));
    let other = home.0.join("other-prefix");
    let root = other.join("drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    fake_install(&root);
    let mut env = env_with_home(&home.0);
    env.vars.insert("WINEPREFIX".into(), other.display().to_string());

    let install = find_install(None, &env).unwrap();
    assert_eq!(install.root, root);
    assert_eq!(install.found, Found::WinePrefix(other));
}

#[test]
fn finds_winetricks_and_bottles_prefixes() {
    let home = TempDir::new("winetricks");
    let root =
        home.0.join(".local/share/wineprefixes/scrap/drive_c/Program Files/Scrapbook MAX! 2.0");
    fake_install(&root);
    assert_eq!(find_install(None, &env_with_home(&home.0)).unwrap().root, root);

    let home = TempDir::new("bottles");
    let root = home
        .0
        .join(".local/share/bottles/bottles/Scrap/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    fake_install(&root);
    assert_eq!(find_install(None, &env_with_home(&home.0)).unwrap().root, root);
}

#[test]
fn install_folder_name_is_matched_ignoring_case() {
    let home = TempDir::new("case");
    let root = home.0.join(".wine/drive_c/Program Files/Scrapbook Max! 2.0");
    fake_install(&root);
    let install = find_install(None, &env_with_home(&home.0)).unwrap();
    assert_eq!(
        install.root.file_name().unwrap().to_string_lossy().to_lowercase(),
        "scrapbook max! 2.0"
    );
}

#[test]
fn windows_program_files_variables_are_searched() {
    let drive = TempDir::new("windows");
    let pf86 = drive.0.join("Program Files (x86)");
    let root = pf86.join("Scrapbook MAX! 2.0");
    fake_install(&root);
    let env = SearchEnv {
        home: None,
        vars: HashMap::from([
            ("ProgramFiles".to_string(), drive.0.join("Program Files").display().to_string()),
            ("ProgramFiles(x86)".to_string(), pf86.display().to_string()),
        ]),
        windows_defaults: false,
    };
    let install = find_install(None, &env).unwrap();
    assert_eq!(install.root, root);
    assert_eq!(install.found, Found::ProgramFiles);
}

#[test]
fn folder_without_the_program_or_gallery_is_not_an_install() {
    let home = TempDir::new("notinstall");
    let root = home.0.join(".wine/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    touch(&root.join("Gallery/Images/Shapes/f.png"));

    let err = find_install(None, &env_with_home(&home.0)).unwrap_err();
    match err {
        InstallError::NotFound { searched } => {
            assert!(
                searched.contains(&home.0.join(".wine/drive_c/Program Files (x86)")),
                "{searched:?}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn gallery_and_templates_without_the_program_still_count() {
    let dir = TempDir::new("noexe");
    touch(&dir.0.join("Gallery/Images/Shapes/f.png"));
    touch(&dir.0.join("Templates/t.sm2t"));
    assert!(is_install(&dir.0));
}

/// Runs against a real install when `OPENSCRAP_REAL_INSTALL` names one
/// (e.g. the Wine prefix in context/wine-full); does nothing otherwise.
#[test]
fn real_install_when_given() {
    let Some(path) = std::env::var_os("OPENSCRAP_REAL_INSTALL") else { return };
    let install = find_install(Some(Path::new(&path)), &SearchEnv::default()).unwrap();
    println!("{}", install.report());
    assert!(install.folder(ContentKind::Templates).is_some_and(|c| c.files > 0));
}

#[cfg(unix)]
#[test]
fn symlink_loop_in_a_content_folder_is_not_followed() {
    let dir = TempDir::new("symlink");
    fake_install(&dir.0);
    let shapes = dir.0.join("Gallery/Images/Shapes");
    std::os::unix::fs::symlink(&shapes, shapes.join("loop")).unwrap();
    let install = Install::open(&dir.0, Found::Configured).unwrap();
    assert_eq!(files(&install, ContentKind::Shapes), Some(1));
}
