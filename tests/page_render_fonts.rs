//! The page renderer finds fonts in the user's install (a folder of font files, such as the Wine
//! prefix's `windows/Fonts`, where the original's installer puts its fonts), so text items are
//! drawn in their own font, not the default sans-serif.

use std::fs;
use std::path::{Path, PathBuf};

use openscrap::page_render::{TextLayouts, font_folders_for};
use parley::{Alignment, Layout, PositionedLayoutItem};

/// A fresh folder in the test's scratch space.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("page-render-fonts-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The font data of each glyph run in a layout.
fn run_fonts(layout: &Layout<()>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for line in layout.lines() {
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(run) = item {
                out.push(run.run().font().data.data().to_vec());
            }
        }
    }
    out
}

fn lay_out(tl: &mut TextLayouts, font: &str) -> Layout<()> {
    tl.layout("Hello there", font, 24.0, false, None, None, Alignment::Start)
}

#[test]
fn a_font_file_in_a_folder_is_registered_and_text_is_laid_out_in_it() {
    let folder = scratch("folder");
    let font = epaint_default_fonts::UBUNTU_LIGHT;
    fs::write(folder.join("Ubuntu-Light.ttf"), font).unwrap();
    fs::write(folder.join("notes.txt"), "not a font").unwrap();
    fs::write(folder.join("broken.ttf"), "not a font either").unwrap();
    let mut tl = TextLayouts::new();
    let names = tl.add_font_folder(&folder);
    // The family the font calls itself, then its Windows family name, as the original names it.
    assert_eq!(names, vec!["Ubuntu".to_string(), "Ubuntu Light".to_string()]);
    for name in ["Ubuntu Light", "Ubuntu"] {
        let l = lay_out(&mut tl, name);
        let runs = run_fonts(&l);
        assert!(!runs.is_empty());
        assert!(runs.iter().all(|r| r == font), "{name}: every glyph run is in the folder's font");
    }
    // Text items name fonts as the original writes them, in any case.
    let l = lay_out(&mut tl, "ubuntu light");
    assert!(run_fonts(&l).iter().all(|r| r == font), "the name matches in any case");
    // A folder added again adds nothing new.
    assert!(tl.add_font_folder(&folder).is_empty());
}

#[test]
fn windows_family_names_are_read_from_the_font_file() {
    assert_eq!(
        openscrap::page_render::windows_family_names(epaint_default_fonts::UBUNTU_LIGHT),
        vec!["Ubuntu Light".to_string()]
    );
    assert!(openscrap::page_render::windows_family_names(b"not a font").is_empty());
}

#[test]
fn a_font_not_found_falls_back_to_sans_serif() {
    let mut tl = TextLayouts::new();
    let l = lay_out(&mut tl, "No Such Font Anywhere");
    let runs = run_fonts(&l);
    assert!(!runs.is_empty(), "the words are still laid out");
    assert!(runs.iter().all(|r| r != epaint_default_fonts::UBUNTU_LIGHT));
}

#[test]
fn an_install_in_a_wine_prefix_finds_the_prefixs_fonts_folder() {
    let prefix = scratch("prefix");
    let install = prefix.join("drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    let fonts = prefix.join("drive_c/windows/Fonts");
    fs::create_dir_all(&install).unwrap();
    fs::create_dir_all(&fonts).unwrap();
    fs::write(fonts.join("Ubuntu-Light.ttf"), epaint_default_fonts::UBUNTU_LIGHT).unwrap();
    assert_eq!(font_folders_for(&install), vec![fonts.clone()]);
    let mut tl = TextLayouts::new();
    assert_eq!(tl.add_fonts_for_root(&install), vec!["Ubuntu".to_string(), "Ubuntu Light".into()]);
    // Looked for once per folder.
    assert!(tl.add_fonts_for_root(&install).is_empty());
    // A folder with no fonts near it finds none.
    let plain = scratch("plain");
    assert!(font_folders_for(&plain).is_empty());
}

/// The user's install under Wine (in the git-ignored `context/`, skipped where it is missing):
/// the crafty template's ribbon font, kawoszeh, is found in it.
#[test]
fn the_installs_kawoszeh_font_is_found() {
    let fonts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("context/wine-full/drive_c/windows/Fonts");
    let file = fonts.join("kawoszeh.ttf");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let mut tl = TextLayouts::new();
    let names = tl.add_font_folder(&fonts);
    assert!(names.iter().any(|n| n.eq_ignore_ascii_case("kawoszeh")), "{names:?}");
    let data = fs::read(&file).unwrap();
    let l = lay_out(&mut tl, "kawoszeh");
    assert!(run_fonts(&l).iter().all(|r| *r == data), "the words are in kawoszeh");
}

/// The crafty template drawn with the user's install as a picture folder (both in the git-ignored
/// `context/`, skipped where missing): its ribbon text is drawn in kawoszeh, not the default
/// sans-serif, and starts where the original's page image (`_pgImage_0.jpg`) starts it.
#[test]
fn the_crafty_templates_ribbon_is_drawn_in_its_own_font() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = root.join("context/dumps/r3/crafty");
    let install = root.join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    let file = base.join("_sbm_template.sbm");
    if !file.exists() || !install.is_dir() {
        eprintln!("skipped: the crafty template or the install is not on this machine");
        return;
    }
    let mut gpu = match openscrap::page_render::Gpu::headless() {
        Ok(g) => g,
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            return;
        }
        Err(e) => panic!("{e}"),
    };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let page = &pages.pages[0].page;
    let original = image::open(base.join("_pgImage_0.jpg")).unwrap().to_rgb8();
    let ppi = f64::from(original.width()) / page.size.width;
    let mut images = openscrap::page_render::Images::new();
    images.add_project(&base);
    let mut render = |images: &mut openscrap::page_render::Images| {
        let out = openscrap::page_render::render_page(&mut gpu, page, images, ppi).unwrap();
        image::DynamicImage::ImageRgba8(out).to_rgb8()
    };
    // Without the install, in the default sans-serif; then with it, in kawoszeh.
    let sans = render(&mut images);
    images.add_root(install);
    let ours = render(&mut images);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    fs::create_dir_all(&dir).unwrap();
    ours.save(dir.join("crafty-fonts.png")).unwrap();
    // The purple ribbon ink on the wooden tag, at the page image's 136 pixels.
    let ends = |img: &image::RgbImage| {
        let mut cols = Vec::new();
        for x in 76..132 {
            for y in 100..125 {
                let [r, g, b] = img.get_pixel(x, y).0;
                if g < 50 && r > g + 40 && b >= g {
                    cols.push(x);
                }
            }
        }
        (*cols.iter().min().unwrap(), *cols.iter().max().unwrap())
    };
    let changed = (76..132)
        .flat_map(|x| (100..125).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            let (a, b) = (sans.get_pixel(x, y).0, ours.get_pixel(x, y).0);
            (0..3).any(|i| a[i].abs_diff(b[i]) > 40)
        })
        .count();
    let (theirs, ours) = (ends(&original), ends(&ours));
    eprintln!("ribbon ink columns: theirs {theirs:?}, ours {ours:?}; {changed} pixels changed");
    assert!(changed > 30, "the install's font changed only {changed} pixels of the ribbon");
    assert!(theirs.0.abs_diff(ours.0) <= 2, "start: theirs {theirs:?}, ours {ours:?}");
}

#[test]
fn a_font_folder_not_there_yet_is_tried_again() {
    let base = scratch("later");
    let folder = base.join("Fonts");
    let mut tl = TextLayouts::new();
    assert!(tl.add_font_folder(&folder).is_empty());
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("Ubuntu-Light.ttf"), epaint_default_fonts::UBUNTU_LIGHT).unwrap();
    assert!(tl.add_font_folder(&folder).contains(&"Ubuntu Light".to_string()));
}
