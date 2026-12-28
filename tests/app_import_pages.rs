//! Page > Import driven in the app's window: what it lists, what is picked by mouse and keys, and that
//! the pages added keep their pictures. What the original does is in research/import-pages.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::recent::Recent;
use openscrap::app::{App, page};
use openscrap::editor::{Editor, MAX_PAGES};
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, Placement, Size};
use openscrap::project::{Document, ObjectBody};
use openscrap::project_model::{LoadedPage, ProjectPages};

const RED: [u8; 3] = [200, 30, 30];
const GREEN: [u8; 3] = [20, 160, 60];
const BLUE: [u8; 3] = [30, 60, 200];

/// The folder in `Resources` the original keeps pictures in.
const IMAGES: &str = "Resources/AutoPlay/Images";

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-import-{}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    /// Save a scrapbook of these pages, with these pictures, in the scrapbooks folder.
    fn scrapbook(
        &self,
        name: &str,
        pages: Vec<LoadedPage>,
        pictures: &[(&str, [u8; 3])],
    ) -> PathBuf {
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        project.pages = pages;
        let folder = self.0.join("scrapbooks").join(name);
        fs::create_dir_all(folder.join(IMAGES)).unwrap();
        for (picture, [r, g, b]) in pictures {
            let colour = image::Rgb([*r, *g, *b]);
            let file = folder.join(IMAGES).join(picture);
            image::RgbImage::from_pixel(60, 60, colour).save(file).unwrap();
        }
        let file = folder.join(format!("{name}.sbm"));
        fs::write(&file, project.save_in(&folder).unwrap().to_bytes()).unwrap();
        file
    }

    /// The scrapbook Trip: a red page, an empty one and a green one, each picture in its own way.
    fn trip(&self) {
        let red = page_of("Page 1", |page| {
            page.background = Paper::Image(named("photo.png"));
        });
        let green = page_of("Beach", |page| {
            let place = Placement { x: 0.0, y: 0.0, size: Size::new(5.0, 5.0), rotation: 0.0 };
            page.add(ItemKind::Photo { source: named("leaf.png") }, place);
        });
        let pictures = [("photo.png", RED), ("leaf.png", GREEN), ("shape.png", [255; 3])];
        let file = self.scrapbook("Trip", vec![red, page_of("Page 2", |_| {}), green], &pictures);
        // Cut by a custom shape, which openscrap cannot give a photo yet.
        let mut document = Document::read(&file).unwrap();
        let ObjectBody::Picture(photo) = &mut document.pages[2].objects[0].body else { panic!() };
        photo.image.apply_shape = true;
        photo.image.shape_file = named("shape.png");
        document.write(&file).unwrap();
    }

    /// The app with this scrapbook open.
    fn app(&self, open: &Path) -> RefCell<App> {
        let mut app = App::new(Editor::open(open, Extras::none()).unwrap());
        app.save.folder = Some(self.0.join("scrapbooks"));
        app.recent = Recent::kept_in(self.0.join("config/recent"));
        RefCell::new(app)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn named(picture: &str) -> String {
    format!("AutoPlay\\Images\\{picture}")
}

fn page_of(name: &str, fill: impl FnOnce(&mut Page)) -> LoadedPage {
    let mut page = Page::new(Size::new(5.0, 5.0));
    fill(&mut page);
    LoadedPage::new(name, page)
}

fn pages(names: impl IntoIterator<Item = String>) -> Vec<LoadedPage> {
    names.into_iter().map(|name| page_of(&name, |_| {})).collect()
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// Page > Import.
fn import(h: &mut Harness<'_>, app: &RefCell<App>) {
    assert!(page::IMPORT.run(&mut app.borrow_mut()));
    h.run();
}

fn key(h: &mut Harness<'_>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.get_by_role_and_label(Role::Button, button).click();
    h.run();
}

/// Click this scrapbook or page.
fn click(h: &mut Harness<'_>, modifiers: Modifiers, name: &str) {
    h.get_by_role_and_label(Role::ListBoxOption, name).click_modifiers(modifiers);
    h.run();
}

/// What the window lists, a star before what is picked.
fn listed(h: &Harness<'_>) -> Vec<String> {
    h.query_all_by_role(Role::ListBoxOption)
        .map(|one| {
            let node = one.accesskit_node();
            let star = if node.toggled() == Some(Toggled::True) { "*" } else { "" };
            format!("{star}{}", node.label().unwrap())
        })
        .collect()
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_by_label_contains(text).is_some()
}

fn names(app: &RefCell<App>) -> Vec<String> {
    let editor = &app.borrow().editor;
    (0..editor.page_count()).map(|at| editor.page_name(at).unwrap()).collect()
}

fn shown(app: &RefCell<App>) -> usize {
    app.borrow().editor.page_index()
}

/// The colour of this picture as the open scrapbook finds it.
fn colour(app: &RefCell<App>, picture: &str) -> [u8; 3] {
    let file = app.borrow().editor.images.resolve(&named(picture)).expect(picture);
    image::open(file).unwrap().into_rgb8().get_pixel(5, 5).0
}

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

/// The colour in the middle of this page of the open scrapbook, drawn anew; `None` with no GPU.
fn drawn(app: &RefCell<App>, page: usize) -> Option<[u8; 3]> {
    let picture = app.borrow_mut().editor.page_picture(page, 100)?.unwrap();
    let [r, g, b, _] = picture.get_pixel(50, 50).0;
    Some([r, g, b])
}

#[test]
fn two_pages_are_added_and_still_draw_after_their_scrapbook_is_gone() {
    let folder = Folder::new();
    folder.trip();
    let book = folder.scrapbook("Album", pages(["Page 1".to_string()]), &[]);
    let app = folder.app(&book);
    let gpu = gpu();
    if let Some(gpu) = &gpu {
        app.borrow_mut().editor.attach_gpu(gpu).unwrap();
    }
    let mut h = harness(&app);
    import(&mut h, &app);
    assert_eq!(listed(&h), ["*Album", "Trip", "*Page 1"]);
    click(&mut h, Modifiers::NONE, "Trip");
    assert_eq!(listed(&h), ["Album", "*Trip", "*Page 1", "Page 2", "Beach"]);
    click(&mut h, Modifiers::NONE, "Beach");
    click(&mut h, Modifiers::COMMAND, "Page 1");
    assert_eq!(listed(&h), ["Album", "*Trip", "*Page 1", "Page 2", "*Beach"]);
    press(&mut h, "OK");
    // In the order they have there, whichever was picked first. The last one is shown.
    assert_eq!(names(&app), ["Page 1", "Trip Page 1", "Trip Beach"]);
    assert_eq!(shown(&app), 2);

    fs::remove_dir_all(folder.0.join("scrapbooks/Trip")).unwrap();
    let check = |app: &RefCell<App>| {
        assert_eq!((colour(app, "photo.png"), colour(app, "leaf.png")), (RED, GREEN));
        assert_eq!(colour(app, "shape.png"), [255; 3]);
        let expected = |colour| gpu.is_some().then_some(colour);
        assert_eq!((drawn(app, 1), drawn(app, 2)), (expected(RED), expected(GREEN)));
    };
    check(&app);
    let images = folder.0.join("scrapbooks/Album").join(IMAGES);
    assert!(!images.join("photo.png").exists(), "nothing is put in the scrapbook before the save");
    key(&mut h, Modifiers::COMMAND, Key::S);
    assert!(!app.borrow().editor.changed());
    drop(h);
    drop(app);

    // Opened again, with only what the save put in its folder.
    let app = folder.app(&book);
    if let Some(gpu) = &gpu {
        app.borrow_mut().editor.attach_gpu(gpu).unwrap();
    }
    assert_eq!(names(&app), ["Page 1", "Trip Page 1", "Trip Beach"]);
    check(&app);
    let mut kept: Vec<_> =
        fs::read_dir(images).unwrap().map(|file| file.unwrap().file_name()).collect();
    kept.sort();
    assert_eq!(kept, ["leaf.png", "photo.png", "shape.png"]);
}

#[test]
fn another_picture_of_the_same_name_is_copied_under_a_new_one() {
    let folder = Folder::new();
    folder.trip();
    let own = page_of("Page 1", |page| page.background = Paper::Image(named("photo.png")));
    let pictures = [("photo.png", BLUE), ("leaf.png", GREEN)];
    let book = folder.scrapbook("Album", vec![own], &pictures);
    let app = folder.app(&book);
    let mut h = harness(&app);
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Trip");
    click(&mut h, Modifiers::SHIFT, "Beach");
    press(&mut h, "OK");
    let background = |at: usize| {
        let pages = app.borrow().editor.project().unwrap().pages;
        pages[at].page.background.clone()
    };
    assert_eq!(background(0), Paper::Image(named("photo.png")));
    assert_eq!(background(1), Paper::Image(named("photo_1.png")));
    assert_eq!((colour(&app, "photo.png"), colour(&app, "photo_1.png")), (BLUE, RED));
    // The same picture is there once.
    assert!(app.borrow().editor.images.resolve(&named("leaf_1.png")).is_none());

    // Again: what waits for the save is used again, and no page gets a name another has.
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Trip");
    press(&mut h, "OK");
    assert_eq!(names(&app).last().unwrap(), "Trip Page 1 (2)");
    assert_eq!(background(4), Paper::Image(named("photo_1.png")));
    key(&mut h, Modifiers::COMMAND, Key::S);
    let images = folder.0.join("scrapbooks/Album").join(IMAGES);
    assert_eq!(fs::read_dir(images).unwrap().count(), 4, "photo, photo_1, leaf and shape");
}

#[test]
fn a_picture_missing_there_does_not_show_another_one_here() {
    let folder = Folder::new();
    folder.trip();
    fs::remove_file(folder.0.join("scrapbooks/Trip").join(IMAGES).join("photo.png")).unwrap();
    let own = pages(["Page 1".to_string()]);
    let app = folder.app(&folder.scrapbook("Album", own, &[("photo.png", BLUE)]));
    // The install has the other one, as another picture than the scrapbook's.
    let install = folder.0.join("install");
    fs::create_dir_all(install.join("AutoPlay/Images")).unwrap();
    let shape = folder.0.join("scrapbooks/Trip").join(IMAGES).join("leaf.png");
    fs::rename(shape, install.join("AutoPlay/Images/leaf.png")).unwrap();
    let blue = folder.0.join("scrapbooks/Album").join(IMAGES);
    fs::copy(blue.join("photo.png"), blue.join("leaf.png")).unwrap();
    app.borrow_mut().editor.images.add_root(install);
    let mut h = harness(&app);
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Trip");
    click(&mut h, Modifiers::SHIFT, "Beach");
    press(&mut h, "OK");
    let added = app.borrow().editor.project().unwrap().pages;
    let Paper::Image(missing) = &added[1].page.background else { panic!() };
    assert!(app.borrow().editor.images.resolve(missing).is_none(), "{missing}");
    assert_eq!((colour(&app, "leaf.png"), colour(&app, "leaf_1.png")), (BLUE, GREEN));
}

#[test]
fn each_page_is_one_undo_that_goes_back_to_the_page_shown_before() {
    let folder = Folder::new();
    folder.trip();
    let own = pages(["Page 1", "Page 2"].map(String::from));
    let app = folder.app(&folder.scrapbook("Album", own, &[]));
    let mut h = harness(&app);
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Trip");
    click(&mut h, Modifiers::SHIFT, "Beach");
    press(&mut h, "OK");
    assert_eq!((names(&app).len(), shown(&app)), (5, 4));
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!((names(&app).len(), shown(&app)), (4, 0));
    key(&mut h, Modifiers::COMMAND, Key::Z);
    key(&mut h, Modifiers::COMMAND, Key::Z);
    assert_eq!((names(&app).len(), shown(&app)), (2, 0));
    assert!(!app.borrow().editor.changed());
    key(&mut h, Modifiers::COMMAND, Key::Y);
    assert_eq!((names(&app).last().unwrap().as_str(), shown(&app)), ("Trip Page 1", 2));
}

#[test]
fn pages_are_picked_with_ctrl_shift_and_the_arrow_keys() {
    let folder = Folder::new();
    folder.trip();
    let app = folder.app(&folder.scrapbook("Album", pages(["Page 1".to_string()]), &[]));
    let mut h = harness(&app);
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Album");
    key(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(listed(&h), ["Album", "*Trip", "*Page 1", "Page 2", "Beach"]);
    click(&mut h, Modifiers::COMMAND, "Page 1");
    assert_eq!(listed(&h)[2..], ["Page 1", "Page 2", "Beach"]);
    press(&mut h, "OK");
    assert!(shows(&h, "Please select one or more pages."));
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(listed(&h)[2..], ["Page 1", "Page 2", "Beach"], "the window is back");
    click(&mut h, Modifiers::NONE, "Page 1");
    key(&mut h, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(listed(&h)[2..], ["Page 1", "*Page 2", "Beach"]);
    key(&mut h, Modifiers::SHIFT, Key::ArrowRight);
    assert_eq!(listed(&h)[2..], ["Page 1", "*Page 2", "*Beach"]);
    // Enter is OK, also with the focus on one of the pages.
    h.get_by_role_and_label(Role::ListBoxOption, "Beach").focus();
    h.run();
    key(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(names(&app), ["Page 1", "Trip Page 2", "Trip Beach"]);

    import(&mut h, &app);
    key(&mut h, Modifiers::NONE, Key::Escape);
    assert!(listed(&h).is_empty());
    import(&mut h, &app);
    press(&mut h, "Cancel");
    assert!(listed(&h).is_empty());
    assert_eq!(names(&app).len(), 3);
}

#[test]
fn a_double_click_imports_a_page_but_only_picks_a_scrapbook() {
    let folder = Folder::new();
    folder.trip();
    let app = folder.app(&folder.scrapbook("Album", pages(["Page 1".to_string()]), &[]));
    // Frames short enough for two clicks to be a double click.
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    import(&mut h, &app);
    let twice = |h: &mut Harness<'_>, name: &str| {
        for _ in 0..2 {
            h.get_by_role_and_label(Role::ListBoxOption, name).click();
        }
        h.run();
    };
    twice(&mut h, "Trip");
    assert_eq!(listed(&h).len(), 5);
    // Later than a click that would count with those two.
    h.run_steps(60);
    twice(&mut h, "Beach");
    assert!(listed(&h).is_empty());
    assert_eq!(names(&app), ["Page 1", "Trip Beach"]);
}

#[test]
fn a_scrapbook_that_cannot_be_read_says_so() {
    let folder = Folder::new();
    let app = folder.app(&folder.scrapbook("Album", pages(["Page 1".to_string()]), &[]));
    let bad = folder.0.join("scrapbooks/Zoo/Zoo.sbm");
    fs::create_dir_all(bad.parent().unwrap()).unwrap();
    fs::write(&bad, "not a scrapbook").unwrap();
    let mut h = harness(&app);
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Zoo");
    assert!(shows(&h, "This scrapbook could not be opened."));
    press(&mut h, "OK");
    assert!(shows(&h, "Please select one or more pages."));
    assert_eq!(names(&app), ["Page 1"]);
}

#[test]
fn pages_are_imported_up_to_the_limit() {
    let folder = Folder::new();
    folder.trip();
    let own = pages((1..MAX_PAGES).map(|n| format!("Page {n}")));
    let app = folder.app(&folder.scrapbook("Album", own, &[]));
    let mut h = harness(&app);
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Trip");
    // The Album's Page 1 is not in the list any more: this is Trip's.
    click(&mut h, Modifiers::SHIFT, "Beach");
    press(&mut h, "OK");
    assert_eq!(names(&app).len(), MAX_PAGES);
    assert_eq!(names(&app).last().unwrap(), "Trip Page 1");
    assert!(shows(&h, "openscrap is limited to 250 pages. 2 pages were not imported."));
    press(&mut h, "OK");
    import(&mut h, &app);
    assert!(listed(&h).is_empty());
    assert!(shows(&h, "openscrap is limited to 250 pages."));
}

/// Pictures of the window, to look at: `target/tmp/import-shots`.
#[test]
fn pictures_of_the_window() {
    let Some(made) = gpu() else { return };
    let folder = Folder::new();
    folder.trip();
    let app = folder.app(&folder.scrapbook("Album", pages(["Page 1".to_string()]), &[]));
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("import-shots");
    fs::create_dir_all(&dir).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .renderer(renderer)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    import(&mut h, &app);
    click(&mut h, Modifiers::NONE, "Trip");
    click(&mut h, Modifiers::NONE, "Page 2");
    // A slow machine draws the pages over several frames.
    for _ in 0..10 {
        h.step();
    }
    let picture = h.render().unwrap();
    picture.save(dir.join("import.png")).unwrap();
    let count = |colour: [u8; 3]| picture.pixels().filter(|p| p.0[..3] == colour).count();
    assert!(count(RED) > 130 * 130, "Page 1 is drawn: {} red pixels", count(RED));
    assert!(count(GREEN) > 130 * 130, "Beach is drawn: {} green pixels", count(GREEN));
}
