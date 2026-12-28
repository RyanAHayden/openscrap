//! What follows once File > Publish To has made its files, driven in the app's window: what the
//! finished box opens, and the places the scrapbook's project file keeps. What is decided is in
//! research/publishing-images.md.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use eframe::egui_wgpu;
use egui::accesskit::Toggled;
use egui::{Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::Command;
use openscrap::app::{App, file, page};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Paper, Rgba, Size};
use openscrap::project::{Document, PublishLocations};
use openscrap::project_model::{LoadedPage, ProjectPages};

const FOLDER_BOX: &str = "Open output folder";
const PDF_BOX: &str = "Open PDF file";

/// What the tests had the system open; each test has a folder of its own.
static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-publish-done-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    fn project(&self) -> PathBuf {
        self.0.join("openscrap/Projects/Tom & Ann/Tom & Ann.sbm")
    }

    fn published(&self) -> PathBuf {
        self.0.join("openscrap").join("Published Files").join("Tom & Ann")
    }

    /// The app with a scrapbook of two small pages open.
    fn app(&self, gpu: &egui_wgpu::RenderState) -> RefCell<App> {
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        let mut page = Page::new(Size::new(2.0, 1.5));
        page.background = Paper::Solid(Rgba { r: 250, g: 230, b: 180, a: 255 });
        project.pages = vec![LoadedPage::new("Beach", page.clone()), LoadedPage::new("Sea", page)];
        let file = self.project();
        let folder = file.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        fs::write(&file, project.save_in(folder).unwrap().to_bytes()).unwrap();
        self.with(Editor::open(&file, Extras::none()).unwrap(), gpu)
    }

    fn with(&self, editor: Editor, gpu: &egui_wgpu::RenderState) -> RefCell<App> {
        let mut app = App::new(editor);
        app.save.folder = Some(self.0.join("openscrap/Projects"));
        app.publishing.pictures = Some(self.0.join("Pictures"));
        app.help.open_file = |place| {
            OPENED.lock().unwrap().push(place.to_path_buf());
            Ok(())
        };
        app.editor.attach_gpu(gpu).unwrap();
        RefCell::new(app)
    }

    /// What was opened in this folder since the last call, once there are this many or a while has
    /// passed: they are opened on threads of their own.
    fn opened(&self, count: usize) -> Vec<PathBuf> {
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            let mut opened = OPENED.lock().unwrap();
            let own = opened.iter().filter(|place| place.starts_with(&self.0)).count();
            if own >= count || Instant::now() > until {
                let mut own: Vec<_> =
                    opened.extract_if(.., |place| place.starts_with(&self.0)).collect();
                own.sort();
                return own;
            }
            drop(opened);
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The places the project file keeps.
    fn places(&self) -> PublishLocations {
        Document::read(&self.project()).unwrap().publish_locations.unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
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

/// Publish with what the window offers, up to the finished box.
fn publish(h: &mut Harness<'_>, app: &RefCell<App>, command: &Command) {
    assert!(command.run(&mut app.borrow_mut()));
    h.run();
    press(h, "OK");
    if h.query_by_role_and_label(Role::Button, "Yes").is_some() {
        press(h, "Yes");
    }
    let until = Instant::now() + Duration::from_secs(120);
    while h.query_by_role(Role::ProgressIndicator).is_some() {
        assert!(Instant::now() < until, "never done");
        std::thread::sleep(Duration::from_millis(20));
        h.run();
    }
}

/// Whether this box is ticked; `None` when it is not there.
fn ticked(h: &Harness<'_>, name: &str) -> Option<bool> {
    let found = h.query_by_role_and_label(Role::CheckBox, name)?;
    Some(found.accesskit_node().toggled() == Some(Toggled::True))
}

fn tick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::CheckBox, name).click();
    h.run();
}

fn save(h: &mut Harness<'_>, app: &RefCell<App>) {
    assert!(file::SAVE.run(&mut app.borrow_mut()));
    h.run();
    assert!(!app.borrow().editor.changed());
}

fn text(place: &Path) -> String {
    place.to_string_lossy().into_owned()
}

#[test]
fn each_kind_offers_what_to_open_and_is_kept_in_the_project_file() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&gpu);
    let mut h = harness(&app);
    let to = folder.published();
    let mut kept = PublishLocations::default();
    assert!(!app.borrow().editor.changed());

    publish(&mut h, &app, &file::IMAGES);
    assert_eq!((ticked(&h, FOLDER_BOX), ticked(&h, PDF_BOX)), (Some(true), None));
    assert!(app.borrow().editor.changed(), "there is a place to save");
    assert_eq!(folder.opened(0), [] as [PathBuf; 0], "nothing opens before OK");
    press(&mut h, "OK");
    assert_eq!(folder.opened(1), [to.join("Images")]);
    assert_eq!(folder.places(), kept, "it is written by Save");
    save(&mut h, &app);
    kept.images_folder = text(&to.join("Images"));
    assert_eq!(folder.places(), kept);

    // The place of the other kinds stays.
    publish(&mut h, &app, &file::PDF);
    assert_eq!((ticked(&h, FOLDER_BOX), ticked(&h, PDF_BOX)), (Some(true), Some(false)));
    tick(&mut h, PDF_BOX);
    press(&mut h, "OK");
    let pdf = to.join("Tom & Ann.pdf");
    assert_eq!(folder.opened(2), [to.clone(), pdf.clone()]);
    save(&mut h, &app);
    kept.pdf_filename = text(&pdf);
    assert_eq!(folder.places(), kept);

    publish(&mut h, &app, &file::HTML);
    assert_eq!((ticked(&h, FOLDER_BOX), ticked(&h, PDF_BOX)), (Some(true), None));
    press(&mut h, "OK");
    assert_eq!(folder.opened(1), [to.join("HTML")]);
    save(&mut h, &app);
    kept.html_output_folder = text(&to.join("HTML"));
    assert_eq!(folder.places(), kept);

    // Read back, and saved again after another change, the places are still there.
    drop(h);
    let app = folder.with(Editor::open(&folder.project(), Extras::none()).unwrap(), &gpu);
    let mut h = harness(&app);
    assert!(!app.borrow().editor.changed());
    app.borrow_mut().editor.page.background = Paper::Solid(Rgba { r: 1, g: 2, b: 3, a: 255 });
    save(&mut h, &app);
    assert_eq!(folder.places(), kept);
}

#[test]
fn a_box_that_is_not_ticked_opens_nothing_and_stays_so() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&gpu);
    let mut h = harness(&app);
    publish(&mut h, &app, &file::PDF);
    tick(&mut h, FOLDER_BOX);
    tick(&mut h, PDF_BOX);
    press(&mut h, "OK");
    let pdf = folder.published().join("Tom & Ann.pdf");
    assert_eq!(folder.opened(1), [pdf], "only the PDF file");
    save(&mut h, &app);

    // To the same place again: there is nothing new to save.
    publish(&mut h, &app, &file::PDF);
    assert_eq!((ticked(&h, FOLDER_BOX), ticked(&h, PDF_BOX)), (Some(false), Some(true)));
    tick(&mut h, PDF_BOX);
    press(&mut h, "OK");
    assert!(!app.borrow().editor.changed());
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(folder.opened(0), [] as [PathBuf; 0]);
}

/// Save As Image is no publishing of the scrapbook.
#[test]
fn one_page_saved_as_a_picture_is_not_kept() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&gpu);
    let mut h = harness(&app);
    publish(&mut h, &app, &page::SAVE_AS_IMAGE);
    assert_eq!(ticked(&h, FOLDER_BOX), None);
    press(&mut h, "OK");
    assert!(folder.0.join("Pictures/Tom & Ann - Beach.jpg").is_file());
    assert!(!app.borrow().editor.changed());
}

/// A scrapbook that is in no file yet keeps the place until its first save.
#[test]
fn a_scrapbook_never_saved_keeps_the_place() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let page = Page::new(Size::new(2.0, 1.5));
    let app = folder.with(Editor::new(page, Extras::none()), &gpu);
    let mut h = harness(&app);
    publish(&mut h, &app, &file::IMAGES);
    press(&mut h, "OK");
    assert_eq!(folder.opened(1).len(), 1);
    let editor = &app.borrow().editor;
    assert!(editor.changed() && editor.file().is_none());
    let kept = editor.as_project().save().unwrap().publish_locations.unwrap().images_folder;
    assert!(Path::new(&kept).ends_with("Images") && Path::new(&kept).is_dir(), "{kept}");
}

/// Look at `target/tmp/publish-done`.
#[test]
fn pictures_of_the_boxes() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&gpu);
    let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join("publish-done");
    fs::create_dir_all(&to).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(gpu.clone());
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .renderer(renderer)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    for (name, command) in [("images", &file::IMAGES), ("pdf", &file::PDF), ("html", &file::HTML)] {
        publish(&mut h, &app, command);
        h.render().unwrap().save(to.join(format!("{name}.png"))).unwrap();
        press(&mut h, "OK");
    }
}
