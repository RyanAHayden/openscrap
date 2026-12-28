//! The built-in content and the user's own are found and loaded with no install of the original.

use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::App;
use openscrap::builtin_content::{Bundle, Content, ContentRoot, Places};
use openscrap::features::Extras;
use openscrap::gallery::ContentKind;
use openscrap::gallery::{scan_galleries, scan_gallery};
use openscrap::model::{Placement, TextItem};
use openscrap::page_render::{TextLayouts, text_ink};
use openscrap::template::{Template, themes};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// A fresh folder in the test's scratch space.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("builtin-content-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(file: &Path, bytes: &[u8]) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, bytes).unwrap();
}

/// A content folder with, under this name, a set in each category, a theme and a font.
fn fill(root: &ContentRoot, name: &str) {
    for category in ["Backgrounds", "Embellishments", "Paper Scraps", "Shapes"] {
        let picture = root.gallery().join(category).join(name).join(format!("{name} 1.png"));
        fs::create_dir_all(picture.parent().unwrap()).unwrap();
        image::RgbImage::from_pixel(20, 10, image::Rgb([200, 40, 40])).save(picture).unwrap();
    }
    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("_sbm_template.sbm", SimpleFileOptions::default()).unwrap();
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/template.sbm");
    zip.write_all(&fs::read(page).unwrap()).unwrap();
    let theme = zip.finish().unwrap().into_inner();
    put(&root.templates().join(format!("{name}.sm2t")), &theme);
    put(&root.fonts().join("Ubuntu-Light.ttf"), epaint_default_fonts::UBUNTU_LIGHT);
}

/// Places with nothing in them yet.
fn places(home: &Path) -> Places {
    Places {
        program: Some(home.join("opt/bin")),
        repo: None,
        data: Some(home.join("data")),
        documents: Some(home.join("Documents")),
    }
}

const NOTHING: Bundle = Bundle { fingerprint: "none", files: &[] };

/// Both folders filled: the built-in one with `Ours`, the user's with `Mine`.
fn both(home: &Path) -> Content {
    fill(&ContentRoot::new(home.join("opt/bin/assets")), "Ours");
    fill(&ContentRoot::new(home.join("Documents/openscrap")), "Mine");
    Content::find_in(&places(home), &NOTHING)
}

fn labels(h: &Harness<'_>) -> Vec<String> {
    let options = h.query_all_by_role(Role::ListBoxOption);
    options.map(|one| one.accesskit_node().label().unwrap_or_default().to_string()).collect()
}

#[test]
#[cfg(debug_assertions)] // A release build may unpack into the real home.
fn this_build_finds_the_repos_content_and_the_users_folder() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let content = Content::find();
    let builtin = content.builtin.expect("the built-in content");
    assert_eq!(builtin.path, assets);
    if let Some(user) = content.user {
        assert!(user.path.ends_with("openscrap"), "{user:?}");
    }
    // What is in it so far can be read.
    assert!(!TextLayouts::new().add_fonts_for_root(&builtin.path).is_empty());
    for category in scan_galleries([builtin.gallery()]) {
        for picture in category.sets.iter().flat_map(|set| &set.pictures) {
            picture.load().unwrap();
        }
    }
    for theme in themes(&builtin.templates()) {
        Template::open(&theme.file).unwrap();
    }
}

#[test]
fn both_folders_give_their_categories_themes_and_fonts() {
    let home = scratch("both");
    let content = both(&home);
    let roots: Vec<_> = content.roots().cloned().collect();
    assert_eq!(roots.len(), 2);
    for (root, name) in roots.iter().zip(["Ours", "Mine"]) {
        assert_eq!(scan_gallery(&root.gallery()).unwrap().categories.len(), 4);
        let found = themes(&root.templates());
        assert_eq!(found.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), [name]);
        Template::open(&found[0].file).unwrap();
        // The page renderer adds a content folder's fonts this way.
        let names = TextLayouts::new().add_fonts_for_root(&root.path);
        assert!(names.contains(&"Ubuntu Light".to_string()), "{names:?}");
    }
    let all = scan_galleries(roots.iter().map(ContentRoot::gallery));
    let kinds: Vec<_> = all.iter().map(|one| one.kind).collect();
    use ContentKind::{Backgrounds, Embellishments, PaperScraps, Shapes};
    assert_eq!(kinds, [Backgrounds, Embellishments, PaperScraps, Shapes]);
    for category in &all {
        let sets: Vec<_> = category.sets.iter().map(|set| set.name.as_str()).collect();
        assert_eq!(sets, ["Ours", "Mine"]);
        category.sets[0].pictures[0].load().unwrap();
    }
}

#[test]
fn the_built_in_content_is_beside_the_program_then_in_share_then_in_the_repo() {
    let home = scratch("order");
    let repo = home.join("repo/assets");
    let share = home.join("opt/share/openscrap");
    let beside = home.join("opt/bin/assets");
    let places = Places { repo: Some(repo.clone()), ..places(&home) };
    let found = || Content::find_in(&places, &NOTHING).builtin.map(|root| root.path);
    assert_eq!(found(), None);
    // A folder that only has the name is not it.
    fs::create_dir_all(&beside).unwrap();
    assert_eq!(found(), None);
    for place in [repo, share, beside] {
        fs::create_dir_all(place.join("Fonts")).unwrap();
        assert_eq!(found(), Some(place));
    }
}

#[test]
fn a_program_on_its_own_unpacks_its_content_once_and_again_when_it_changes() {
    let home = scratch("unpack");
    let at = home.join("data/openscrap/content");
    let old = Bundle {
        fingerprint: "one",
        files: &[("Fonts/a.ttf", b"first"), ("Gallery/Images/Paper Scraps/Kraft/k.png", b"kraft")],
    };
    let content = Content::find_in(&places(&home), &old);
    assert_eq!(content.builtin, Some(ContentRoot::new(&at)));
    assert_eq!(fs::read(at.join("Gallery/Images/Paper Scraps/Kraft/k.png")).unwrap(), b"kraft");
    // The same bundle leaves the files as they are now.
    fs::remove_file(at.join("Fonts/a.ttf")).unwrap();
    Content::find_in(&places(&home), &old);
    assert!(!at.join("Fonts/a.ttf").exists());
    put(&at.join("Fonts/own.ttf"), b"own");
    let new = Bundle { fingerprint: "two", files: &[("Fonts/a.ttf", b"second")] };
    Content::find_in(&places(&home), &new);
    assert_eq!(fs::read(at.join("Fonts/a.ttf")).unwrap(), b"second");
    // What the new one lacks is gone; the user's own file is not.
    assert!(!at.join("Gallery/Images/Paper Scraps/Kraft/k.png").exists());
    assert!(at.join("Fonts/own.ttf").exists());
}

#[test]
fn content_that_cannot_be_unpacked_is_none() {
    let home = scratch("no-room");
    // A file is where the data folder should be.
    put(&home.join("data"), b"");
    let bundle = Bundle { fingerprint: "one", files: &[("Fonts/a.ttf", b"font")] };
    assert_eq!(Content::find_in(&places(&home), &bundle).builtin, None);
}

/// The app with both folders and no install.
fn app(home: &Path) -> RefCell<App> {
    let mut app = App::blank(Extras::none());
    app.save.folder = Some(home.join("Documents/openscrap/Projects"));
    app.use_content(both(home));
    RefCell::new(app)
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

#[test]
fn the_picture_window_lists_the_sets_of_both() {
    let home = scratch("picker");
    let app = app(&home);
    let mut h = harness(&app);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num2);
    h.run();
    let shown = labels(&h);
    for name in ["Ours", "Mine", "Ours 1"] {
        assert!(shown.iter().any(|one| one == name), "{name} in {shown:?}");
    }
}

#[test]
fn the_new_scrapbook_window_lists_the_themes_of_both() {
    let home = scratch("themes");
    let app = app(&home);
    let mut h = harness(&app);
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    let shown = labels(&h);
    for name in ["Ours", "Mine"] {
        assert_eq!(shown.iter().filter(|one| *one == name).count(), 1, "{name} in {shown:?}");
    }
}

#[test]
fn pages_are_drawn_with_the_fonts_of_both() {
    let home = scratch("fonts");
    let app = app(&home);
    let app = app.borrow();
    let roots = app.editor.images.roots();
    for root in [home.join("opt/bin/assets"), home.join("Documents/openscrap")] {
        assert!(roots.contains(&root), "{root:?} in {roots:?}");
    }
    // A caption in the content's font is not drawn in the font for unknown ones.
    let ink = |font: &str| {
        let caption = TextItem { font: font.to_string(), ..TextItem::ribbon("Hello there") };
        text_ink(&Placement::new(0.0, 0.0, 6.0, 1.0), &caption, &app.editor.images).unwrap()
    };
    assert_ne!(ink("Ubuntu Light"), ink("No Such Font"));
}

#[test]
fn a_built_in_theme_is_not_renamed_or_deleted_and_the_users_own_is() {
    let home = scratch("change");
    let app = app(&home);
    let mut h = harness(&app);
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    for (theme, change, said) in [
        ("Ours", "Rename", "Ours cannot be renamed or deleted: it comes with openscrap."),
        ("Ours", "Delete", "Ours cannot be renamed or deleted: it comes with openscrap."),
        ("Mine", "Delete", "Send template \"Mine\" to the"),
    ] {
        h.get_by_role_and_label(Role::ListBoxOption, theme).click_secondary();
        h.run();
        h.get_by_label(change).click();
        h.run();
        assert!(h.query_by_label_contains(said).is_some(), "{theme}: {change}");
        h.key_press(Key::Escape);
        h.run();
    }
    assert!(home.join("opt/bin/assets/Templates/Ours.sm2t").is_file());
}
