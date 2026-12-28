//! Page > Save As Image, File > Publish To > Images and an object's Save As PNG, driven in the app's
//! window, and the picture files they write. What is decided is in research/publishing-images.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui_wgpu;
use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use image::{DynamicImage, ImageFormat};
use openscrap::app::open::Browsing;
use openscrap::app::publish_images::picture_kinds;
use openscrap::app::{App, file, object, page};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use openscrap::page_render::{self, Gpu, Images};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};
use openscrap::publish::images::{ImageType, Job, PageFile, full_size, page_image, size_within};
use openscrap::publish::{Progress, PublishError};

const CREAM: Rgba = Rgba { r: 250, g: 230, b: 180, a: 255 };
const RED: Rgba = Rgba { r: 200, g: 30, b: 30, a: 255 };

thread_local! {
    /// The way to answer the file window this test opened last, and what that one offered.
    static BROWSER: RefCell<Option<(Sender<Option<PathBuf>>, PathBuf)>> =
        const { RefCell::new(None) };
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-export-images-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    fn pictures(&self, name: &str) -> PathBuf {
        self.0.join("Pictures").join(name)
    }

    fn published(&self) -> PathBuf {
        self.0.join("openscrap/Published Files/Trip/Images")
    }

    /// The app with the scrapbook Trip of these pages open.
    fn app(&self, pages: Vec<LoadedPage>, gpu: Option<&egui_wgpu::RenderState>) -> RefCell<App> {
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        project.pages = pages;
        let folder = self.0.join("openscrap/Projects/Trip");
        let images = folder.join("Resources/AutoPlay/Images");
        fs::create_dir_all(&images).unwrap();
        // A saved scrap is of a picture, never of a plain colour.
        for page in project.pages.iter_mut().map(|one| &mut one.page) {
            for id in page.ids() {
                let Some(ItemKind::Paper { paper }) = page.kind_mut(id) else { continue };
                let Paper::Solid(Rgba { r, g, b, .. }) = *paper else { continue };
                let name = format!("{r}-{g}-{b}.png");
                let picture = image::RgbImage::from_pixel(64, 64, image::Rgb([r, g, b]));
                picture.save(images.join(&name)).unwrap();
                *paper = Paper::Image(format!("AutoPlay\\Images\\{name}"));
            }
        }
        let file = folder.join("Trip.sbm");
        fs::write(&file, project.save_in(&folder).unwrap().to_bytes()).unwrap();
        let mut app = App::new(Editor::open(&file, Extras::none()).unwrap());
        app.save.folder = Some(self.0.join("openscrap/Projects"));
        app.publishing.pictures = Some(self.0.join("Pictures"));
        app.help.open_file = |_| Ok(());
        app.publishing.browse = |_, wanted| {
            let (tell, answer) = channel();
            BROWSER.set(Some((tell, wanted.offered().to_path_buf())));
            Browsing::new(answer)
        };
        if let Some(gpu) = gpu {
            app.editor.attach_gpu(gpu).unwrap();
        }
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A cream page of this many inches at 200 pixels per inch, with a red paper scrap of 1 by 1 inch
/// an inch from its corner.
fn page_of(name: &str, width: f64, height: f64) -> LoadedPage {
    let mut page = Page::new(Size::new(width, height));
    page.background = Paper::Solid(CREAM);
    page.add(ItemKind::Paper { paper: Paper::Solid(RED) }, Placement::new(1.0, 1.0, 1.0, 1.0));
    LoadedPage::new(name, page)
}

/// Runs only where there is a GPU. Set `OPENSCRAP_REQUIRE_GPU=1` to make that a failure.
fn gpu() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    match made {
        Ok(made) => Some(made),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => {
            eprintln!("skipped: no wgpu adapter on this machine");
            None
        }
    }
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

/// Close the message that is over the window: both have an OK.
fn close_message(h: &mut Harness<'_>) {
    let buttons = |h: &Harness<'_>| h.query_all_by_role_and_label(Role::Button, "OK").count();
    assert_eq!(buttons(h), 2);
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(buttons(h), 1);
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn value(h: &Harness<'_>, name: &str) -> String {
    let field = h.get_by_role_and_label(Role::TextInput, name);
    field.accesskit_node().value().unwrap_or_default()
}

fn field(h: &mut Harness<'_>, name: &str, text: &str) {
    h.get_by_role_and_label(Role::TextInput, name).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.get_by_role_and_label(Role::TextInput, name).type_text(text);
    h.run();
}

/// What this list shows, and whether it can be opened.
fn list(h: &Harness<'_>, name: &str) -> (String, bool) {
    let found = h.query_all_by_role(Role::ComboBox).find_map(|one| {
        let node = one.accesskit_node();
        let shown = node.label()?.strip_prefix(name)?.trim().to_string();
        Some((shown, !node.is_disabled()))
    });
    found.unwrap_or_else(|| panic!("no list {name}"))
}

fn choose(h: &mut Harness<'_>, name: &str, option: &str) {
    let is = |one: &egui_kittest::Node<'_>| {
        one.accesskit_node().label().is_some_and(|label| label.starts_with(name))
    };
    h.query_all_by_role(Role::ComboBox).find(is).unwrap().click();
    h.run();
    h.query_all_by_label(option).last().unwrap().click();
    h.run();
}

/// Wait until the files are made.
fn wait(h: &mut Harness<'_>) {
    let until = Instant::now() + Duration::from_secs(120);
    while h.query_by_role(Role::ProgressIndicator).is_some() {
        assert!(Instant::now() < until, "never done");
        std::thread::sleep(Duration::from_millis(20));
        h.run();
    }
}

fn answer(h: &mut Harness<'_>, file: Option<PathBuf>) -> PathBuf {
    let (tell, offered) = BROWSER.take().expect("a file window is open");
    tell.send(file).unwrap();
    std::thread::sleep(Duration::from_millis(5));
    h.run();
    offered
}

fn read(file: &Path) -> DynamicImage {
    let format = match ImageType::of(file).unwrap() {
        ImageType::Jpg => ImageFormat::Jpeg,
        ImageType::Png => ImageFormat::Png,
        ImageType::Tif => ImageFormat::Tiff,
    };
    // As the kind its name says it is.
    image::load_from_memory_with_format(&fs::read(file).unwrap(), format).unwrap()
}

/// The colour is this one, or as near as a JPG keeps it.
fn is(picture: &DynamicImage, (x, y): (u32, u32), colour: Rgba) {
    let [r, g, b, a] = picture.to_rgba8().get_pixel(x, y).0;
    let far = [(r, colour.r), (g, colour.g), (b, colour.b), (a, colour.a)];
    assert!(far.iter().all(|(a, b)| a.abs_diff(*b) <= 4), "{r} {g} {b} {a} at {x}, {y}");
}

#[test]
fn a_page_is_saved_as_each_kind_at_full_size_and_custom() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(vec![page_of("Beach", 4.0, 3.0)], Some(&gpu));
    let mut h = harness(&app);
    for kind in ["JPG", "PNG", "TIF"] {
        let end = kind.to_lowercase();
        for custom in [false, true] {
            assert!(page::SAVE_AS_IMAGE.run(&mut app.borrow_mut()));
            h.run();
            let first = folder.pictures("Trip - Beach.jpg");
            assert_eq!(value(&h, "Output filename:"), first.to_string_lossy());
            assert_eq!(list(&h, "Preset:"), ("Full Size".to_string(), true));
            assert_eq!(list(&h, "Image type:"), ("JPG".to_string(), true));
            assert_eq!(list(&h, "JPEG quality:"), ("90".to_string(), true));
            assert_eq!([value(&h, "Width:"), value(&h, "Height:")], ["0", "0"]);
            assert!(
                h.get_by_role_and_label(Role::TextInput, "Width:").accesskit_node().is_disabled()
            );
            if kind != "JPG" {
                choose(&mut h, "Image type:", kind);
                assert!(!list(&h, "JPEG quality:").1, "only a JPG has a quality");
            }
            assert_eq!(shows(&h, "Make background transparent"), kind == "PNG");
            let file = folder.pictures(&format!("Trip - Beach.{end}"));
            assert_eq!(value(&h, "Output filename:"), file.to_string_lossy());
            let size = if custom {
                choose(&mut h, "Preset:", "Custom");
                assert_eq!([value(&h, "Width:"), value(&h, "Height:")], ["800", "600"]);
                field(&mut h, "Width:", "400");
                field(&mut h, "Height:", "900");
                // The page keeps its shape.
                (400, 300)
            } else {
                (800, 600)
            };
            assert!(shows(&h, &format!("Picture size: {} x {} pixels", size.0, size.1)));
            press(&mut h, "OK");
            if custom {
                // The one of before is there.
                assert!(shows(&h, "This file already exists"));
                press(&mut h, "Yes");
            }
            wait(&mut h);
            assert!(shows(&h, "The picture was saved as"));
            press(&mut h, "OK");
            let picture = read(&file);
            assert_eq!((picture.width(), picture.height()), size, "{kind}");
            assert!(!picture.color().has_alpha());
            is(&picture, (2, 2), CREAM);
            is(&picture, (size.0 * 3 / 8, size.1 / 2), RED);
        }
    }
}

#[test]
fn a_png_can_be_without_the_background() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(vec![page_of("Beach", 4.0, 3.0)], Some(&gpu));
    let mut h = harness(&app);
    for preset in ["Full Size", "Web/Email", "Standard"] {
        page::SAVE_AS_IMAGE.run(&mut app.borrow_mut());
        h.run();
        choose(&mut h, "Image type:", "PNG");
        choose(&mut h, "Preset:", preset);
        h.get_by_label_contains("Make background transparent").click();
        h.run();
        let ticked = h.get_by_label_contains("Make background transparent");
        assert_eq!(ticked.accesskit_node().toggled(), Some(Toggled::True));
        let file = folder.pictures(&format!("{}.png", &preset[..3]));
        // Its folder is where the pictures go.
        field(&mut h, "Output filename:", &preset[..3]);
        press(&mut h, "OK");
        wait(&mut h);
        press(&mut h, "OK");
        let picture = read(&file);
        let side = [("Full Size", 800), ("Web/Email", 650), ("Standard", 1024)];
        let side = side.iter().find(|(name, _)| *name == preset).unwrap().1;
        assert_eq!(picture.width(), side);
        assert_eq!(picture.height(), (f64::from(side) * 0.75).round() as u32);
        assert_eq!(picture.to_rgba8().get_pixel(0, 0).0, [0; 4], "the corner is see-through");
        is(&picture, (side * 3 / 8, side * 3 / 8), RED);
        // No dark rim where the scrap ends.
        let rim = picture.to_rgba8();
        assert!(rim.pixels().all(|p| p.0[3] < 20 || p.0[0] > 180), "the scrap's edge is red");
    }
}

#[test]
fn all_pages_are_published_to_a_folder() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    // Two names that are one as a file.
    let pages = vec![page_of("Day 1/2", 4.0, 3.0), page_of("Day 1:2", 2.0, 4.0)];
    let app = folder.app(pages, Some(&gpu));
    let mut h = harness(&app);
    assert!(file::IMAGES.run(&mut app.borrow_mut()));
    h.run();
    assert_eq!(value(&h, "Output folder:"), folder.published().to_string_lossy());
    assert_eq!(list(&h, "Preset:").0, "Full Size");
    choose(&mut h, "Preset:", "Standard");
    assert_eq!(list(&h, "JPEG quality:").0, "80");
    assert_eq!([value(&h, "Width:"), value(&h, "Height:")], ["1024", "1024"]);
    choose(&mut h, "Preset:", "Web/Email");
    assert_eq!(list(&h, "JPEG quality:").0, "70");
    press(&mut h, "OK");
    wait(&mut h);
    assert!(shows(&h, "2 pictures were saved in"));
    press(&mut h, "OK");
    let size = |name: &str| {
        let picture = read(&folder.published().join(name));
        (picture.width(), picture.height())
    };
    assert_eq!(size("Trip - Day 1_2.jpg"), (650, 488));
    assert_eq!(size("Trip - Day 1_2 (2).jpg"), (325, 650));
    assert_eq!(fs::read_dir(folder.published()).unwrap().count(), 2);

    // Again: it asks, and No leaves them and goes back to the window.
    file::IMAGES.run(&mut app.borrow_mut());
    h.run();
    press(&mut h, "OK");
    assert!(shows(&h, "2 of the pictures are already in this folder"));
    press(&mut h, "No");
    assert_eq!(size("Trip - Day 1_2.jpg"), (650, 488));
    // Another folder.
    press(&mut h, "Browse...");
    let other = folder.0.join("other");
    assert_eq!(answer(&mut h, Some(other.clone())), folder.published());
    assert_eq!(value(&h, "Output folder:"), other.to_string_lossy());
    press(&mut h, "OK");
    wait(&mut h);
    let picture = read(&other.join("Trip - Day 1_2.jpg"));
    assert_eq!((picture.width(), picture.height()), (800, 600));
}

#[test]
fn an_object_is_saved_as_a_png_with_nothing_behind_it() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let mut page = page_of("Beach", 4.0, 3.0);
    let place = Placement::new(3.0, 1.0, 1.0, 1.0).rotated(45.0);
    let blue = Paper::Solid(Rgba { r: 0, g: 0, b: 255, a: 255 });
    // Turned, and part of it is off the page.
    let turned = page.page.add(ItemKind::Paper { paper: blue }, place);
    let straight = page.page.ids()[0];
    let app = folder.app(vec![page], Some(&gpu));
    let mut h = harness(&app);
    assert!(!object::SAVE_AS_PNG.enabled(&app.borrow()), "nothing is selected");

    app.borrow_mut().editor.select(vec![straight]);
    assert!(object::SAVE_AS_PNG.run(&mut app.borrow_mut()));
    h.run();
    let file = folder.pictures("scrap.png");
    let offered = answer(&mut h, Some(file.clone()));
    assert_eq!(offered, folder.pictures("Trip - Paper Scrap.png"));
    wait(&mut h);
    assert!(shows(&h, "The picture was saved as"));
    press(&mut h, "OK");
    let picture = read(&file).to_rgba8();
    assert_eq!(picture.dimensions(), (200, 200));
    assert!(picture.pixels().all(|p| p.0 == [RED.r, RED.g, RED.b, 255]));

    app.borrow_mut().editor.select(vec![turned]);
    object::SAVE_AS_PNG.run(&mut app.borrow_mut());
    h.run();
    // A name with no ending gets it.
    answer(&mut h, Some(folder.pictures("turned")));
    wait(&mut h);
    press(&mut h, "OK");
    let picture = read(&folder.pictures("turned.png")).to_rgba8();
    let (width, height) = picture.dimensions();
    assert!((283..=285).contains(&width) && (283..=285).contains(&height), "{width} x {height}");
    assert_eq!(picture.get_pixel(0, 0).0, [0; 4]);
    assert_eq!(picture.get_pixel(width / 2, height / 2).0, [0, 0, 255, 255]);
    let edge = picture.get_pixel(width - 3, height / 2).0;
    assert!(edge[2] == 255, "the part off the page is there: {edge:?}");

    // Nothing picked, nothing saved.
    object::SAVE_AS_PNG.run(&mut app.borrow_mut());
    h.run();
    answer(&mut h, None);
    assert!(!shows(&h, "Pick a place") && h.query_by_role(Role::ProgressIndicator).is_none());
}

#[test]
fn a_shadow_outside_the_frame_is_saved_with_its_object() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let mut page = page_of("Beach", 4.0, 3.0);
    let id = page.page.ids()[0];
    let mut shadow = page.page.get(id).unwrap().look.shadow;
    shadow.enabled = true;
    shadow.style.distance = 0.2;
    page.page.set_shadow(id, shadow).unwrap();
    let app = folder.app(vec![page], Some(&gpu));
    let mut h = harness(&app);
    app.borrow_mut().editor.select(vec![id]);
    object::SAVE_AS_PNG.run(&mut app.borrow_mut());
    h.run();
    answer(&mut h, Some(folder.pictures("a.png")));
    wait(&mut h);
    let picture = read(&folder.pictures("a.png")).to_rgba8();
    // To the bottom right: 0.2 inches at 45 degrees, and the blur.
    let (width, height) = picture.dimensions();
    assert!((228..=240).contains(&width) && (228..=240).contains(&height), "{width} x {height}");
    assert_eq!(picture.get_pixel(0, 0).0, [RED.r, RED.g, RED.b, 255]);
    let [r, g, b, a] = picture.get_pixel(212, 212).0;
    assert!(r < 5 && g < 5 && b < 5 && (150..255).contains(&a), "a shadow: {r} {g} {b} {a}");
    assert_eq!(picture.get_pixel(width - 1, 0).0[3], 0);
}

#[test]
fn a_page_with_words_and_a_photo_is_saved_as_the_editor_draws_it() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let mut page = page_of("Beach", 6.0, 4.0);
    let photo = ItemKind::Photo { source: r"AutoPlay\Images\photo.png".to_string() };
    let photo = page.page.add(photo, Placement::new(2.5, 0.5, 3.0, 2.0).rotated(12.0));
    let mut shadow = page.page.get(photo).unwrap().look.shadow;
    shadow.enabled = true;
    page.page.set_shadow(photo, shadow).unwrap();
    let words = ItemKind::Text(TextItem::caption("Summer"));
    let words = page.page.add(words, Placement::new(1.0, 2.8, 4.0, 1.0));
    let app = folder.app(vec![page], Some(&gpu));
    let picture = image::RgbImage::from_fn(300, 200, |x, y| {
        image::Rgb([(x * 255 / 300) as u8, (y * 255 / 200) as u8, 90])
    });
    let images = folder.0.join("openscrap/Projects/Trip/Resources/AutoPlay/Images");
    picture.save(images.join("photo.png")).unwrap();

    let mut h = harness(&app);
    page::SAVE_AS_IMAGE.run(&mut app.borrow_mut());
    h.run();
    choose(&mut h, "Image type:", "PNG");
    press(&mut h, "OK");
    wait(&mut h);
    press(&mut h, "OK");
    let saved = read(&folder.pictures("Trip - Beach.png")).to_rgba8();
    let drawn = app.borrow_mut().editor.page_picture(0, 1200).unwrap().unwrap();
    assert_eq!(saved.dimensions(), drawn.dimensions());
    let apart = |(a, b): (&image::Rgba<u8>, &image::Rgba<u8>)| {
        a.0.iter().zip(b.0).map(|(a, b)| a.abs_diff(b)).max().unwrap()
    };
    let most = saved.pixels().zip(drawn.pixels()).map(apart).max().unwrap();
    assert!(most <= 2, "{most}");

    // The words alone: letters, and nothing between them.
    app.borrow_mut().editor.select(vec![words]);
    object::SAVE_AS_PNG.run(&mut app.borrow_mut());
    h.run();
    answer(&mut h, Some(folder.pictures("words.png")));
    wait(&mut h);
    let letters = read(&folder.pictures("words.png")).to_rgba8();
    assert!(letters.width() >= 800 && letters.height() >= 200, "{:?}", letters.dimensions());
    let solid = letters.pixels().filter(|p| p.0[3] == 255).count();
    let clear = letters.pixels().filter(|p| p.0[3] == 0).count();
    assert!(solid > 10_000 && clear > 10_000, "{solid} solid, {clear} see-through");
}

#[test]
fn cancel_leaves_no_file() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    // Big enough to take a while.
    let app = folder.app(vec![page_of("Beach", 50.0, 50.0)], Some(&gpu));
    let mut h = harness(&app);
    page::SAVE_AS_IMAGE.run(&mut app.borrow_mut());
    h.run();
    choose(&mut h, "Image type:", "PNG");
    press(&mut h, "OK");
    assert!(shows(&h, "Saving the picture"));
    // The window is asked to close, with something unsaved: the box stays.
    app.borrow_mut().editor.add_caption();
    let viewport = h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default();
    viewport.events.push(egui::ViewportEvent::Close);
    h.step();
    let sent = &h.output().viewport_output[&egui::ViewportId::ROOT].commands;
    assert!(sent.contains(&egui::ViewportCommand::CancelClose), "{sent:?}");
    assert!(!shows(&h, "Save changes"));
    press(&mut h, "Cancel");
    wait(&mut h);
    assert!(h.query_by_role_and_label(Role::Button, "OK").is_none(), "nothing more is said");
    let left = fs::read_dir(folder.0.join("Pictures")).map_or(0, |files| files.count());
    assert_eq!(left, 0);
}

#[test]
fn what_is_wrong_is_said() {
    let folder = Folder::new();
    let app = folder.app(vec![page_of("Beach", 4.0, 3.0)], None);
    let mut h = harness(&app);
    for command in [&page::SAVE_AS_IMAGE, &file::IMAGES] {
        command.run(&mut app.borrow_mut());
        h.run();
        assert!(shows(&h, "graphics cannot draw"));
        press(&mut h, "OK");
    }
    drop(h);
    let Some(gpu) = gpu() else { return };
    app.borrow_mut().editor.attach_gpu(&gpu).unwrap();
    let mut h = harness(&app);
    page::SAVE_AS_IMAGE.run(&mut app.borrow_mut());
    h.run();
    field(&mut h, "Output filename:", " ");
    press(&mut h, "OK");
    assert!(shows(&h, "You must enter a file name."));
    // Back in the window as it was left.
    close_message(&mut h);
    // A file where a folder has to be.
    fs::write(folder.0.join("Pictures"), "").unwrap();
    field(&mut h, "Output filename:", "a.tif");
    assert_eq!(list(&h, "Image type:").0, "TIF", "the kind follows the ending");
    choose(&mut h, "Preset:", "Custom");
    for wrong in ["30001", "-3", "wide"] {
        field(&mut h, "Width:", wrong);
        press(&mut h, "OK");
        assert!(shows(&h, "Enter a width and a height of 1 to 30000 pixels."), "{wrong}");
        close_message(&mut h);
    }
    field(&mut h, "Width:", "20");
    press(&mut h, "OK");
    wait(&mut h);
    assert!(shows(&h, "The picture could not be saved."));
    close_message(&mut h);
    assert_eq!(value(&h, "Output filename:"), "a.tif");
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_all_by_role(Role::ComboBox).next().is_none(), "the window is closed");
}

#[test]
fn a_page_drawn_in_parts_is_the_page_drawn_whole() {
    let Some(state) = gpu() else { return };
    let mut gpu = Gpu::new(state.device.clone(), state.queue.clone()).unwrap();
    // 2400 pixels: four parts. A turned scrap lies over where they meet.
    let mut page = page_of("Beach", 12.0, 12.0).page;
    let across = Placement::new(9.0, 9.0, 2.5, 2.5).rotated(30.0);
    page.add(ItemKind::Paper { paper: Paper::Solid(RED) }, across);
    let mut images = Images::new();
    let whole = page_render::render_page(&mut gpu, &page, &mut images, 200.0).unwrap();
    let progress = Progress::default();
    let size = full_size(&page);
    assert_eq!(size, (2400, 2400));
    let part = progress.part(0, 1);
    let parts = page_image(&mut gpu, &page, &mut images, size, false, part).unwrap().into_rgb8();
    let apart = |(a, b): (&image::Rgba<u8>, &image::Rgb<u8>)| {
        (0..3).map(|at| a.0[at].abs_diff(b.0[at])).max().unwrap()
    };
    let most = whole.pixels().zip(parts.pixels()).map(apart).max().unwrap();
    assert!(most <= 2, "{most}");
}

#[test]
fn an_empty_photo_frame_is_left_out() {
    let Some(state) = gpu() else { return };
    let mut gpu = Gpu::new(state.device.clone(), state.queue.clone()).unwrap();
    let mut page = page_of("Beach", 4.0, 3.0).page;
    page.add(ItemKind::Photo { source: String::new() }, Placement::new(2.0, 1.0, 2.0, 2.0));
    let progress = Progress::default();
    let part = progress.part(0, 1);
    let size = full_size(&page);
    let drawn = page_image(&mut gpu, &page, &mut Images::new(), size, false, part).unwrap();
    is(&drawn, (600, 400), CREAM);
    is(&drawn, (300, 300), RED);
}

#[test]
fn stopping_keeps_the_files_that_are_made() {
    let Some(state) = gpu() else { return };
    let mut gpu = Gpu::new(state.device.clone(), state.queue.clone()).unwrap();
    let folder = Folder::new();
    let one = |name: &str| {
        let page = page_of(name, 2.0, 2.0).page;
        PageFile { page, file: folder.0.join(name), size: (400, 400) }
    };
    let pages = vec![one("a.jpg"), one("b.jpg")];
    let job = Job::Pages { pages, kind: ImageType::Jpg, quality: 90, transparent: true };
    let (progress, images) = (Progress::default(), Images::new());
    assert_eq!(job.run(&mut gpu, &images, &progress), (2, Ok(())));
    assert_eq!(progress.done(), 1.0);
    // A JPG has a background, whatever is asked.
    is(&read(&folder.0.join("a.jpg")), (2, 2), CREAM);
    fs::remove_file(folder.0.join("b.jpg")).unwrap();
    progress.stop();
    assert_eq!(job.run(&mut gpu, &images, &progress), (0, Err(PublishError::Stopped)));
    assert!(folder.0.join("a.jpg").exists() && !folder.0.join("b.jpg").exists());
}

#[test]
fn a_page_fits_the_size_asked_for_in_its_own_shape() {
    assert_eq!(size_within((1700, 2200), (0, 0)), (1700, 2200));
    assert_eq!(size_within((1700, 2200), (650, 650)), (502, 650));
    assert_eq!(size_within((1700, 2200), (850, 0)), (850, 1100));
    assert_eq!(size_within((1700, 2200), (0, 550)), (425, 550));
    assert_eq!(size_within((100, 100), (1024, 2000)), (1024, 1024));
    assert_eq!(size_within((3000, 1), (30, 30)), (30, 1));
}

/// Pictures of the windows, to look at: `target/tmp/export-images-shots`.
#[test]
fn pictures_of_the_windows() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(vec![page_of("Beach", 8.0, 8.0), page_of("Sea", 10.0, 8.0)], Some(&gpu));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("export-images-shots");
    fs::create_dir_all(&dir).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(gpu);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .renderer(renderer)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let shot = |h: &mut Harness<'_>, name: &str| {
        h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    };
    page::SAVE_AS_IMAGE.run(&mut app.borrow_mut());
    h.run();
    shot(&mut h, "page-jpg");
    choose(&mut h, "Image type:", "PNG");
    choose(&mut h, "Preset:", "Custom");
    shot(&mut h, "page-png-custom");
    press(&mut h, "Cancel");
    file::IMAGES.run(&mut app.borrow_mut());
    h.run();
    shot(&mut h, "all-pages");
    press(&mut h, "OK");
    shot(&mut h, "working");
    wait(&mut h);
    shot(&mut h, "done");
    assert!(shows(&h, "2 pictures were saved in"));
}

/// Linux does not tell which kind was picked in the file window's list (B35).
#[test]
fn the_file_window_lists_only_kinds_it_can_tell_of() {
    let names = |file: &str, only_png, told| -> Vec<String> {
        picture_kinds(Path::new(file), only_png, told).into_iter().map(|(name, _)| name).collect()
    };
    let one = picture_kinds(Path::new("Trip.png"), false, false);
    assert_eq!(one, [("Pictures (*.jpg, *.png, *.tif)".to_string(), vec!["jpg", "png", "tif"])]);
    assert_eq!(
        names("Trip.png", false, true),
        ["PNG pictures (*.png)", "JPG pictures (*.jpg)", "TIF pictures (*.tif)"]
    );
    for told in [false, true] {
        assert_eq!(names("Trip.png", true, told), ["PNG pictures (*.png)"]);
    }
}

/// A name typed with no ending is of the kind the window shows; an ending sets the kind.
#[test]
fn a_name_from_the_file_window_keeps_or_sets_the_kind() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(vec![page_of("Beach", 4.0, 3.0)], Some(&gpu));
    let mut h = harness(&app);
    assert!(page::SAVE_AS_IMAGE.run(&mut app.borrow_mut()));
    h.run();
    for (typed, kind) in [("a.png", "PNG"), ("other", "PNG"), ("b.tif", "TIF"), ("c.jpg", "JPG")] {
        press(&mut h, "Browse...");
        answer(&mut h, Some(folder.pictures(typed)));
        assert_eq!(list(&h, "Image type:").0, kind, "{typed}");
    }
    press(&mut h, "Browse...");
    answer(&mut h, Some(folder.pictures("last")));
    press(&mut h, "OK");
    wait(&mut h);
    assert!(folder.pictures("last.jpg").is_file());
}
