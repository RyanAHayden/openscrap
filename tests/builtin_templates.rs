//! The themes openscrap comes with (`assets/Templates`): each opens, makes a scrapbook that is drawn,
//! saved and read again, uses nothing but openscrap's own pictures and open fonts, and is what
//! `src/builtin_content/templates.rs` lays out.
//!
//! To write the files again after a change there (it needs a GPU, for the thumbnails):
//! `cargo test --test builtin_templates -- --ignored write_the_templates`

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::new_scrapbook;
use openscrap::app::preferences::BlankPage;
use openscrap::app::thumbnails::{self, SIDE};
use openscrap::builtin_content::{Content, ContentRoot};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, TextKind};
use openscrap::page_render::{Gpu, Images, TextLayouts, render_page};
use openscrap::project::Document;
use openscrap::project_model::ProjectPages;
use openscrap::template::{self, ImageKind, Template, Theme, image_kind};

/// The builder is a tool for this repo, so it is built here and not into the app.
#[path = "../src/builtin_content/templates.rs"]
mod templates;

use templates::{PAGE_SIDE, THEMES};

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

/// The themes in the folder, by name.
fn bundled() -> Vec<Theme> {
    let found = template::themes(&assets().join("Templates"));
    let names: Vec<_> = found.iter().map(|theme| theme.name.as_str()).collect();
    assert_eq!(names, ["Botanical Journal", "Everyday Bright", "Warm Craft"]);
    found
}

fn open(theme: &Theme) -> Template<File> {
    Template::open(&theme.file).unwrap_or_else(|e| panic!("{}: {e}", theme.name))
}

/// A fresh folder in the test's scratch space.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("builtin-templates-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A GPU for vello, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make
/// that a failure instead of a skip.
fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(gpu) => Some(gpu),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

/// The pages of a project file, as the editor has them.
fn pages(document: &Document) -> Vec<Page> {
    ProjectPages::load(document).pages.into_iter().map(|page| page.page).collect()
}

/// Every picture a page names: its background, its items' and their shapes.
fn pictures(page: &Page) -> Vec<String> {
    let mut named = Vec::new();
    if let Paper::Image(source) = &page.background {
        named.push(source.clone());
    }
    for item in page.items() {
        match &item.kind {
            ItemKind::Photo { source } | ItemKind::Embellishment { source } => {
                named.push(source.clone());
            }
            ItemKind::Paper { paper: Paper::Image(source) } => named.push(source.clone()),
            _ => {}
        }
        named.extend(item.look.shape.iter().map(|shape| shape.source.clone()));
    }
    named.retain(|source| !source.is_empty());
    named
}

/// Every file under a folder.
fn files(folder: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { files(&path, into) } else { into.push(path) }
    }
}

/// How far apart two pictures are: the mean difference of a colour channel, 0 to 255.
fn apart(a: &image::RgbaImage, b: &image::RgbaImage) -> f64 {
    assert_eq!(a.dimensions(), b.dimensions());
    let sum: u64 = a.as_raw().iter().zip(b.as_raw()).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
    sum as f64 / a.as_raw().len() as f64
}

#[test]
fn every_theme_has_a_thumbnail_and_one_for_each_page() {
    for theme in bundled() {
        let mut template = open(&theme);
        template.check().unwrap();
        let count = template.new_project("").unwrap().pages.len();
        assert!((3..=4).contains(&count), "{} has {count} pages", theme.name);
        let names: Vec<_> =
            template.page_map().unwrap().into_iter().map(|page| page.template_name).collect();
        let wanted: Vec<_> = (1..=count).map(|n| format!("{} Page {n}", theme.name)).collect();
        assert_eq!(names, wanted);
        let mut all = vec![template.thumbnail().unwrap()];
        all.extend((0..count).map(|page| template.page_thumbnail(page).unwrap()));
        assert_eq!(all[0], all[1], "{}: its own thumbnail is its first page's", theme.name);
        for bytes in &all {
            assert_eq!(image_kind(bytes), ImageKind::Jpeg);
            let picture = image::load_from_memory(bytes).unwrap().into_rgb8();
            assert_eq!(picture.dimensions(), (SIDE, SIDE), "{}", theme.name);
            let colours: BTreeSet<_> = picture.pixels().map(|p| p.0).collect();
            assert!(colours.len() > 500, "a thumbnail of {} is nearly empty", theme.name);
        }
    }
}

#[test]
fn every_page_has_empty_frames_a_caption_and_embellishments_on_the_page() {
    for theme in bundled() {
        let document = open(&theme).new_project("").unwrap();
        for (at, page) in pages(&document).iter().enumerate() {
            let place = format!("{} page {}", theme.name, at + 1);
            assert_eq!((page.size.width, page.size.height), (PAGE_SIDE, PAGE_SIDE), "{place}");
            let (mut frames, mut captions, mut embellishments) = (0, 0, 0);
            for item in page.items() {
                match &item.kind {
                    ItemKind::Photo { source } => {
                        assert_eq!(source, "", "{place}: a photo frame is not empty");
                        frames += 1;
                    }
                    ItemKind::Text(text) if text.kind == TextKind::Caption => captions += 1,
                    ItemKind::Embellishment { .. } => embellishments += 1,
                    _ => {}
                }
                let (x, y) = item.placement.centre();
                let on_page = 0.0..=PAGE_SIDE;
                assert!(on_page.contains(&x) && on_page.contains(&y), "{place}: {:?}", item.kind);
            }
            assert!(frames > 0 && captions > 0 && embellishments > 0, "{place}");
        }
    }
}

#[test]
fn every_theme_makes_a_scrapbook_that_is_drawn_and_saved_and_read_again() {
    let folder = scratch("new");
    for theme in bundled() {
        let name = &theme.name;
        let blank = BlankPage::default();
        let project =
            new_scrapbook::make(Some(&theme.file), &folder.join(name), &blank, |_| Ok(())).unwrap();
        let made = Document::read(&project).unwrap();
        let first = pages(&made);

        // Every picture is in the scrapbook's own folder.
        let mut images = Images::new();
        images.add_project(project.parent().unwrap());
        for source in first.iter().flat_map(pictures) {
            assert!(images.get(&source).is_some(), "{name}: no {source}");
        }

        // The editor reads it without a complaint, and what it saves is the same.
        let editor = Editor::open(&project, Extras::none()).unwrap();
        assert_eq!(editor.page_count(), first.len());
        let again = project.with_file_name("again.sbm");
        editor.as_project().save().unwrap().write(&again).unwrap();
        let read = Document::read(&again).unwrap();
        assert_eq!(read, made, "{name} changes when it is saved");
        assert_eq!(pages(&read), first);

        let Some(mut gpu) = gpu() else { continue };
        images.add_root(assets());
        let mut template = open(&theme);
        for (at, page) in first.iter().enumerate() {
            let per_inch = f64::from(SIDE * 4) / PAGE_SIDE;
            let drawn = render_page(&mut gpu, page, &mut images, per_inch).unwrap();
            drawn.save(folder.join(format!("{name} {}.png", at + 1))).unwrap();
            // It looks as its thumbnail says; the frames' prompt has another font elsewhere.
            let small = image::DynamicImage::ImageRgba8(drawn).thumbnail_exact(SIDE, SIDE);
            let kept = thumbnails::from_bytes(&template.page_thumbnail(at).unwrap()).unwrap();
            let far = apart(&small.into_rgba8(), &kept);
            assert!(far < 6.0, "{name} page {}: {far:.1} from its thumbnail", at + 1);
        }
    }
}

#[test]
fn the_new_scrapbook_window_lists_them_after_the_blank_one() {
    let mut app = App::blank(Extras::none());
    app.save.folder = Some(scratch("window").join("Projects"));
    app.use_content(Content { builtin: Some(ContentRoot::new(assets())), user: None });
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.ui(ui));
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run();
    for name in [template::BLANK].into_iter().chain(THEMES.iter().map(|theme| theme.name)) {
        let found = h.query_all_by_role_and_label(Role::ListBoxOption, name).count();
        assert_eq!(found, 1, "{name}");
    }
    if let Ok(picture) = h.render() {
        picture.save(scratch("window-picture").join("new.png")).unwrap();
    }
}

#[test]
fn only_our_own_pictures_and_open_fonts_are_used() {
    let mut own = Vec::new();
    files(&assets().join("Gallery"), &mut own);
    let own: BTreeSet<Vec<u8>> = own.iter().map(|file| fs::read(file).unwrap()).collect();
    let fonts = assets().join("Fonts");
    let bundled_fonts = TextLayouts::new().add_font_folder(&fonts);
    for theme in bundled() {
        let mut template = open(&theme);
        let document = template.new_project("").unwrap();
        let files = template.resource_files();
        for file in &files {
            let bytes = template.resource(file).unwrap();
            assert!(own.contains(&bytes), "{}: {file} is not in the gallery", theme.name);
        }
        let used: BTreeSet<_> = pages(&document).iter().flat_map(pictures).collect();
        let used: BTreeSet<_> = used.iter().map(|source| source.replace('\\', "/")).collect();
        assert_eq!(used, files.into_iter().collect(), "{}: files kept and used", theme.name);
        for item in pages(&document).iter().flat_map(|page| page.items().to_vec()) {
            let ItemKind::Text(text) = item.kind else { continue };
            assert!(bundled_fonts.contains(&text.font), "{} is not bundled", text.font);
            let licence = format!("{}-OFL.txt", text.font.replace(' ', ""));
            assert!(fonts.join(&licence).is_file(), "{}: no {licence}", text.font);
        }
    }
}

/// Every file in a template by its name, without the thumbnails.
fn contents<R: std::io::Read + std::io::Seek>(
    template: &mut Template<R>,
) -> BTreeMap<String, Vec<u8>> {
    let kept = |name: &String| !name.starts_with("_pgImage_") && name != "thumbnail.dat";
    let names: Vec<_> = template.entries().into_iter().filter(kept).collect();
    names.into_iter().map(|name| (name.clone(), template.read(&name).unwrap())).collect()
}

#[test]
fn the_files_are_what_the_builder_lays_out() {
    if gpu().is_none() {
        return;
    }
    for theme in bundled() {
        let builder = THEMES.iter().find(|one| one.name == theme.name).unwrap();
        let built = builder.build(&assets()).unwrap();
        let (built, there) =
            (contents(&mut Template::from_bytes(&built).unwrap()), contents(&mut open(&theme)));
        let names = |of: &BTreeMap<String, Vec<u8>>| of.keys().cloned().collect::<Vec<_>>();
        assert_eq!(names(&built), names(&there), "{} is out of date", theme.name);
        for (name, bytes) in &built {
            assert!(there[name] == *bytes, "{}: {name} is out of date", theme.name);
        }
    }
}

#[test]
#[ignore = "writes the files in assets/Templates"]
fn write_the_templates() {
    templates::write_all(&assets()).unwrap();
}
