//! File > Publish To > PDF and HTML, driven in the app's window, and the files they write. What is
//! decided is in research/publishing-pdf-html.md.

use std::cell::RefCell;
use std::collections::BTreeSet;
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
use lopdf::Object;
use openscrap::app::open::Browsing;
use openscrap::app::{App, file};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use openscrap::page_render::{Gpu, Images};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};
use openscrap::publish::Progress;
use openscrap::publish::pdf::{PdfJob, PdfResolution};

const CREAM: Rgba = Rgba { r: 250, g: 230, b: 180, a: 255 };
const BLUE: Rgba = Rgba { r: 30, g: 60, b: 200, a: 255 };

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
        let name = format!("openscrap-publish-pdf-html-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    fn published(&self, name: &str) -> PathBuf {
        self.0.join("openscrap").join("Published Files").join("Trip").join(name)
    }

    /// The app with the scrapbook Trip of these pages open.
    fn app(&self, pages: Vec<LoadedPage>, gpu: Option<&egui_wgpu::RenderState>) -> RefCell<App> {
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        project.pages = pages;
        let folder = self.0.join("openscrap/Projects/Trip");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("Trip.sbm");
        fs::write(&file, project.save_in(&folder).unwrap().to_bytes()).unwrap();
        let mut app = App::new(Editor::open(&file, Extras::none()).unwrap());
        app.save.folder = Some(self.0.join("openscrap/Projects"));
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

/// A page of this many inches at 200 pixels per inch, in one colour.
fn page_of(name: &str, width: f64, height: f64, colour: Rgba) -> LoadedPage {
    let mut page = Page::new(Size::new(width, height));
    page.background = Paper::Solid(colour);
    LoadedPage::new(name, page)
}

fn two_pages() -> Vec<LoadedPage> {
    let odd = "Sea <b> & \"sun\"";
    vec![page_of("Beach", 4.0, 3.0, CREAM), page_of(odd, 5.5, 8.5, BLUE)]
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

/// Whether this round button is the one that is set.
fn set(h: &Harness<'_>, name: &str) -> bool {
    let button = h.get_by_role_and_label(Role::RadioButton, name);
    button.accesskit_node().toggled() == Some(Toggled::True)
}

fn combo<'h>(h: &'h Harness<'_>, name: &str) -> egui_kittest::Node<'h> {
    let is = |one: &egui_kittest::Node<'_>| {
        one.accesskit_node().label().is_some_and(|label| label.starts_with(name))
    };
    h.query_all_by_role(Role::ComboBox).find(is).unwrap()
}

/// What this list shows.
fn list(h: &Harness<'_>, name: &str) -> String {
    let label = combo(h, name).accesskit_node().label().unwrap_or_default();
    label.strip_prefix(name).unwrap().trim().to_string()
}

fn choose(h: &mut Harness<'_>, name: &str, option: &str) {
    combo(h, name).click();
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

/// A page of a PDF: its size in inches, its picture's size in pixels, and the colour of the
/// picture's middle.
type PdfPage = ([f64; 2], (u32, u32), [u8; 3]);

fn pdf_pages(file: &Path) -> Vec<PdfPage> {
    let pdf = lopdf::Document::load(file).unwrap();
    let number = |object: &Object| f64::from(object.as_float().unwrap());
    let one = |id: lopdf::ObjectId| {
        let page = pdf.get_dictionary(id).unwrap();
        let sides = page.get(b"MediaBox").unwrap().as_array().unwrap();
        let sides: Vec<f64> = sides.iter().map(number).collect();
        assert_eq!(sides[..2], [0.0, 0.0]);
        let unit = page.get(b"UserUnit").map_or(1.0, number);
        let inches = [sides[2] * unit / 72.0, sides[3] * unit / 72.0];
        // The picture lies over the whole page.
        let drawn = pdf.get_and_decode_page_content(id).unwrap();
        let laid = drawn.operations.iter().find(|one| one.operator == "cm").unwrap();
        let laid: Vec<f64> = laid.operands.iter().map(number).collect();
        assert_eq!(laid, [sides[2], 0.0, 0.0, sides[3], 0.0, 0.0]);
        let pictures = pdf.get_page_images(id).unwrap();
        assert_eq!(pictures.len(), 1);
        let picture = image::load_from_memory(pictures[0].content).unwrap().into_rgb8();
        let size = picture.dimensions();
        assert_eq!((pictures[0].width, pictures[0].height), (size.0.into(), size.1.into()));
        (inches, size, picture.get_pixel(size.0 / 2, size.1 / 2).0)
    };
    pdf.get_pages().into_values().map(one).collect()
}

fn near([r, g, b]: [u8; 3], colour: Rgba) -> bool {
    [(r, colour.r), (g, colour.g), (b, colour.b)].iter().all(|(a, b)| a.abs_diff(*b) <= 4)
}

/// What the tags of a web page name in this attribute.
fn named(html: &str, attribute: &str) -> Vec<String> {
    let start = format!(" {attribute}=\"");
    html.split(&start).skip(1).map(|rest| rest.split('"').next().unwrap().to_string()).collect()
}

#[test]
fn a_two_page_project_is_published_to_a_pdf() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(two_pages(), Some(&gpu));
    let mut h = harness(&app);
    let file = folder.published("Trip.pdf");
    for screen in [false, true] {
        assert!(file::PDF.run(&mut app.borrow_mut()));
        h.run();
        assert_eq!(value(&h, "Filename:"), file.to_string_lossy());
        assert!(set(&h, "Print resolution") && !set(&h, "Screen resolution"));
        if screen {
            h.get_by_role_and_label(Role::RadioButton, "Screen resolution").click();
            h.run();
            assert!(!set(&h, "Print resolution") && set(&h, "Screen resolution"));
        }
        press(&mut h, "OK");
        if screen {
            assert!(shows(&h, "This file already exists"));
            press(&mut h, "Yes");
        }
        wait(&mut h);
        assert!(shows(&h, "The PDF was saved as"));
        press(&mut h, "OK");

        let pages = pdf_pages(&file);
        assert_eq!(pages.len(), 2);
        assert_eq!([pages[0].0, pages[1].0], [[4.0, 3.0], [5.5, 8.5]], "inches");
        let pixels = if screen { [(384, 288), (528, 816)] } else { [(800, 600), (1100, 1700)] };
        assert_eq!([pages[0].1, pages[1].1], pixels);
        assert!(near(pages[0].2, CREAM) && near(pages[1].2, BLUE), "in the pages' order");
    }
}

#[test]
fn a_two_page_project_is_published_to_html() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(two_pages(), Some(&gpu));
    let mut h = harness(&app);
    let to = folder.published("HTML");
    assert!(file::HTML.run(&mut app.borrow_mut()));
    h.run();
    assert_eq!(value(&h, "Output folder:"), to.to_string_lossy());
    assert_eq!(list(&h, "Preset:"), "Web/Email");
    assert_eq!(list(&h, "JPEG quality:"), "70");
    assert_eq!([value(&h, "Width:"), value(&h, "Height:")], ["650", "650"]);
    let width = |h: &Harness<'_>| {
        !h.get_by_role_and_label(Role::TextInput, "Width:").accesskit_node().is_disabled()
    };
    assert!(!width(&h));
    press(&mut h, "OK");
    wait(&mut h);
    assert!(shows(&h, "The web pages were saved in") && shows(&h, "Open index.html"));
    press(&mut h, "OK");

    // From the first page, all links lead to files that are there, and all files are reached.
    let mut found = BTreeSet::new();
    let mut next = vec!["index.html".to_string()];
    while let Some(name) = next.pop() {
        assert!(to.join(&name).is_file(), "{name}");
        if !found.insert(name.clone()) || !name.ends_with(".html") {
            continue;
        }
        let html = fs::read_to_string(to.join(&name)).unwrap();
        let pictures = named(&html, "src");
        assert_eq!(pictures.len(), 1, "{name} shows its page");
        next.extend(pictures);
        next.extend(named(&html, "href"));
        assert!(html.contains("Sea &lt;b&gt; &amp; &quot;sun&quot;"), "a name is only text");
    }
    let all = ["images/page-1.jpg", "images/page-2.jpg", "index.html", "page-2.html"];
    assert_eq!(found.iter().map(String::as_str).collect::<Vec<_>>(), all);
    let size = |at: u32| image::image_dimensions(to.join(format!("images/page-{at}.jpg"))).unwrap();
    assert_eq!((size(1), size(2)), ((650, 488), (421, 650)));

    // Again, at a size and quality of its own.
    let before = fs::metadata(to.join("images/page-1.jpg")).unwrap().len();
    file::HTML.run(&mut app.borrow_mut());
    h.run();
    choose(&mut h, "Preset:", "Custom");
    assert!(width(&h));
    field(&mut h, "Width:", "300");
    choose(&mut h, "JPEG quality:", "20");
    press(&mut h, "OK");
    assert!(shows(&h, "4 of the files are already in this folder"));
    press(&mut h, "No");
    assert_eq!(size(1), (650, 488), "No leaves them");
    press(&mut h, "OK");
    press(&mut h, "Yes");
    wait(&mut h);
    assert_eq!((size(1), size(2)), ((300, 225), (300, 464)));
    assert!(fs::metadata(to.join("images/page-1.jpg")).unwrap().len() < before);
}

#[test]
fn browse_picks_the_place() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(two_pages(), Some(&gpu));
    let mut h = harness(&app);
    file::PDF.run(&mut app.borrow_mut());
    h.run();
    press(&mut h, "Browse...");
    let picked = folder.0.join("mine.pdf");
    fs::write(&picked, "old").unwrap();
    assert_eq!(answer(&mut h, Some(picked.clone())), folder.published("Trip.pdf"));
    assert_eq!(value(&h, "Filename:"), picked.to_string_lossy());
    press(&mut h, "OK");
    // The file window asked already whether it may be replaced.
    assert!(!shows(&h, "already exists"));
    wait(&mut h);
    press(&mut h, "OK");
    assert_eq!(pdf_pages(&picked).len(), 2);

    file::HTML.run(&mut app.borrow_mut());
    h.run();
    press(&mut h, "Browse...");
    let site = folder.0.join("site");
    assert_eq!(answer(&mut h, None), folder.published("HTML"));
    press(&mut h, "Browse...");
    answer(&mut h, Some(site.clone()));
    press(&mut h, "OK");
    wait(&mut h);
    assert!(site.join("index.html").is_file());
}

#[test]
fn what_is_wrong_is_said() {
    let folder = Folder::new();
    let app = folder.app(two_pages(), None);
    let mut h = harness(&app);
    for command in [&file::PDF, &file::HTML] {
        command.run(&mut app.borrow_mut());
        h.run();
        assert!(shows(&h, "graphics cannot draw"));
        press(&mut h, "OK");
    }
    drop(h);
    let Some(gpu) = gpu() else { return };
    app.borrow_mut().editor.attach_gpu(&gpu).unwrap();
    let mut h = harness(&app);
    file::PDF.run(&mut app.borrow_mut());
    h.run();
    field(&mut h, "Filename:", " ");
    press(&mut h, "OK");
    assert!(shows(&h, "You must enter a file name."));
    h.key_press(Key::Enter);
    h.run();
    // A name with no ending gets it, and with no folder it goes where the PDF files go.
    field(&mut h, "Filename:", "My trip v1.2");
    press(&mut h, "OK");
    wait(&mut h);
    press(&mut h, "OK");
    assert!(folder.published("My trip v1.2.pdf").is_file());

    // A file where a folder has to be: it is said, and the window is back as it was.
    fs::write(folder.published("HTML"), "").unwrap();
    file::HTML.run(&mut app.borrow_mut());
    h.run();
    press(&mut h, "OK");
    wait(&mut h);
    assert!(shows(&h, "The web pages could not be saved."));
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(value(&h, "Output folder:"), folder.published("HTML").to_string_lossy());
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_role_and_label(Role::Button, "Browse...").is_none(), "it is closed");
}

#[test]
fn cancel_leaves_no_file() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    // Big enough to take a while.
    let pages = vec![page_of("Beach", 40.0, 40.0, CREAM), page_of("Sea", 40.0, 40.0, BLUE)];
    let app = folder.app(pages, Some(&gpu));
    let mut h = harness(&app);
    for command in [&file::PDF, &file::HTML] {
        command.run(&mut app.borrow_mut());
        h.run();
        press(&mut h, "OK");
        assert!(shows(&h, "Saving page 1 of 2"));
        press(&mut h, "Cancel");
        wait(&mut h);
        assert!(h.query_by_role_and_label(Role::Button, "OK").is_none(), "nothing more is said");
        assert!(!folder.published("").exists());
    }
}

#[test]
fn a_page_longer_than_a_pdf_page_can_be_keeps_its_size() {
    let Some(state) = gpu() else { return };
    let mut gpu = Gpu::new(state.device.clone(), state.queue.clone()).unwrap();
    let folder = Folder::new();
    // 300 inches: a PDF page is 200 at most in its usual units.
    let mut page = page_of("Banner", 300.0, 20.0, CREAM).page;
    page.resolution.pixels = 10.0;
    let file = folder.0.join("banner.pdf");
    let (title, resolution) = ("Banner".to_string(), PdfResolution::Screen);
    let job = PdfJob { title, pages: vec![page], resolution, file: file.clone() };
    job.run(&mut gpu, &Images::new(), &Progress::default()).unwrap();
    let pages = pdf_pages(&file);
    assert_eq!(pages[0].0, [300.0, 20.0]);
    assert_eq!(pages[0].1, (3000, 200), "never more pixels than the page has");
}

/// Pictures of the windows, and a PDF and web pages to look at: `target/tmp/publish-pdf-html`.
#[test]
fn pictures_of_the_windows() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let mut pages = two_pages();
    let words = ItemKind::Text(TextItem::caption("Summer"));
    pages[0].page.add(words, Placement::new(0.5, 0.5, 3.0, 1.0));
    let app = folder.app(pages, Some(&gpu));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("publish-pdf-html");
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
    for (command, name) in [(&file::PDF, "pdf"), (&file::HTML, "html")] {
        command.run(&mut app.borrow_mut());
        h.run();
        shot(&mut h, name);
        // The menu and a toolbar button have that name too.
        h.query_all_by_role_and_label(Role::Button, "Help").last().unwrap().click();
        h.run();
        let topic = "A PDF or web pages of your scrapbook";
        assert!(h.query_all_by_label(topic).count() > 1, "in the list, and open");
        shot(&mut h, &format!("{name}-help"));
        app.borrow_mut().help = Default::default();
        h.run();
        press(&mut h, "OK");
        wait(&mut h);
        shot(&mut h, &format!("{name}-done"));
        press(&mut h, "OK");
    }
    fs::copy(folder.published("Trip.pdf"), dir.join("Trip.pdf")).unwrap();
    let web = dir.join("web");
    fs::create_dir_all(web.join("images")).unwrap();
    for file in ["index.html", "page-2.html", "images/page-1.jpg", "images/page-2.jpg"] {
        fs::copy(folder.published("HTML").join(file), web.join(file)).unwrap();
    }
}
