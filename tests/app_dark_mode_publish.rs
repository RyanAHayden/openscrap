//! Dark Mode in Print, Print Setup and the Publish windows (images, PDF, HTML), with their lists and
//! the boxes that come after them: every word is easy to read on what is behind it. What was decided
//! is in research/ui-colours.md, "Dark mode".
//!
//! Nothing here reaches a real printer: the app has a stand-in for the printing system.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use eframe::egui_wgpu;
use egui::epaint::TextShape;
use egui::{Color32, Key, Rect, Role, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::Command;
use openscrap::app::open::Browsing;
use openscrap::app::{App, file, page, preferences};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Paper, Rgba, Size};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};
use openscrap::publish::print::system::{PrintSystem, Printer, Ticket};
use openscrap::publish::print::{Paper as Sheet, Sheets};
use openscrap::publish::{Progress, PublishError};

thread_local! {
    /// The way to answer the file window this test opened last.
    static BROWSER: RefCell<Option<Sender<Option<PathBuf>>>> = const { RefCell::new(None) };
}

/// A printing system that prints nothing. It is busy for as long as `hold` is locked.
#[derive(Debug, Clone, Default)]
struct StandIn {
    printers: Vec<Printer>,
    hold: Arc<Mutex<()>>,
    sending: Arc<AtomicBool>,
}

impl PrintSystem for StandIn {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        Ok(self.printers.clone())
    }

    fn send(&self, _: &Ticket, _: &Sheets, _: &Progress) -> Result<(), PublishError> {
        self.sending.store(true, Ordering::Relaxed);
        drop(self.hold.lock().unwrap_or_else(PoisonError::into_inner));
        Ok(())
    }
}

fn office() -> StandIn {
    let papers = ["Letter", "A4", "4x6"].map(|media| Sheet::of(media).unwrap()).to_vec();
    let office = Printer {
        name: "Office".to_string(),
        default: true,
        status: "Ready".to_string(),
        kind: "Jet 9".to_string(),
        place: "Up stairs".to_string(),
        comment: "Ann's".to_string(),
        paper: papers.first().cloned(),
        papers,
        sources: vec!["Tray2".to_string()],
        two_sided: false,
    };
    let attic = Printer { name: "Attic".to_string(), ..Printer::default() };
    StandIn { printers: vec![attic, office], ..StandIn::default() }
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-dark-publish-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    /// The app as it starts with Dark Mode ticked, on a scrapbook of two pages.
    fn app(&self, system: &StandIn) -> RefCell<App> {
        let settings = self.0.join("settings");
        fs::write(&settings, "extras = dark-mode\ndark mode = yes\n").unwrap();
        let extras = Extras::from_file_and_env(Some(&settings), None);
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        let page_of = |name: &str| {
            let mut page = Page::new(Size::new(4.0, 3.0));
            page.background = Paper::Solid(Rgba { r: 250, g: 230, b: 180, a: 255 });
            LoadedPage::new(name, page)
        };
        project.pages = ["Beach", "Sea"].map(page_of).to_vec();
        let folder = self.0.join("openscrap/Projects/Trip");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("Trip.sbm");
        fs::write(&file, project.save_in(&folder).unwrap().to_bytes()).unwrap();
        let mut app = App::new(Editor::open(&file, extras).unwrap());
        app.settings = Some(settings);
        assert_eq!(preferences::load(&mut app), Vec::<String>::new());
        // Nothing is to be kept from here on.
        app.settings = None;
        app.save.folder = Some(self.0.join("openscrap/Projects"));
        app.publishing.pictures = Some(self.0.join("Pictures"));
        app.help.open_file = |_| Ok(());
        app.printing.use_system(system.clone());
        app.publishing.browse = |_, _| {
            let (tell, answer) = channel();
            BROWSER.set(Some(tell));
            Browsing::new(answer)
        };
        RefCell::new(app)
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
    let made = made.ok();
    assert!(made.is_some() || std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no adapter");
    if made.is_none() {
        eprintln!("skipped: no wgpu adapter on this machine");
    }
    made
}

/// All that is drawn, from the back to the front, each with the place it is cut to.
fn drawn(h: &Harness<'_>) -> Vec<(Rect, Shape)> {
    fn add(clip: Rect, shape: &Shape, all: &mut Vec<(Rect, Shape)>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|one| add(clip, one, all)),
            one => all.push((clip, one.clone())),
        }
    }
    let mut all = Vec::new();
    for one in &h.output().shapes {
        add(one.clip_rect, &one.shape, &mut all);
    }
    all
}

fn light(c: Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(c).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(one: Color32, other: Color32) -> f32 {
    let (one, other) = (light(one) + 0.05, light(other) + 0.05);
    one.max(other) / one.min(other)
}

/// Words on screen: what they say, in which colour and on which. `faded`: how much of them shows,
/// less than 1 for what cannot be used now.
#[derive(Debug, Clone)]
struct Words {
    text: String,
    ink: Color32,
    face: Color32,
    faded: f32,
}

/// The colour the letters are drawn in: that of the first one. The colour asked for is not it, as
/// egui fades the letters themselves where words cannot be used now.
fn ink(text: &TextShape) -> Color32 {
    let mut letters = text.galley.rows.iter().flat_map(|row| {
        let looks = &row.visuals;
        looks.mesh.vertices[looks.glyph_vertex_range.clone()].iter().map(|one| one.color)
    });
    let own = letters.next().expect("words have letters");
    if own == Color32::PLACEHOLDER { text.fallback_color } else { own }
}

/// The words in the front window or list, which fills this area.
fn words(h: &Harness<'_>, area: Rect) -> Vec<Words> {
    let all = drawn(h);
    // The window itself: all before it is under it.
    let window = all.iter().rposition(|(_, shape)| match shape {
        Shape::Rect(one) => one.fill.is_opaque() && one.rect.expand(1.0).contains_rect(area),
        _ => false,
    });
    let from = window.expect("the area is a window's");
    let mut found = Vec::new();
    for (index, (clip, shape)) in all.iter().enumerate().skip(from) {
        let Shape::Text(text) = shape else { continue };
        // The part that shows: a long file name goes on past the end of its field.
        let seen = shape.visual_bounding_rect().intersect(*clip).intersect(area);
        if text.galley.text().trim().is_empty() || !seen.is_positive() {
            continue;
        }
        let at = seen.center();
        let face = all[..index].iter().rev().find_map(|(clip, shape)| {
            let there = shape.visual_bounding_rect().contains(at) && clip.contains(at);
            let fill = match shape {
                Shape::Rect(one) => one.fill,
                Shape::Circle(one) => one.fill,
                Shape::Path(path) if path.closed => path.fill,
                _ => return None,
            };
            (there && fill.is_opaque()).then_some(fill)
        });
        let face = face.expect("there is something behind all words");
        let ink = text.override_text_color.unwrap_or_else(|| ink(text));
        let shown = text.galley.text().to_string();
        found.push(Words { text: shown, ink, face, faded: text.opacity_factor });
    }
    found
}

/// The app on its way through the windows.
struct Tour<'a> {
    h: Harness<'a>,
    app: &'a RefCell<App>,
    shots: PathBuf,
}

impl<'a> Tour<'a> {
    /// Pictures to look at: `target/tmp/dark-mode-publish-shots`.
    fn new(app: &'a RefCell<App>, gpu: egui_wgpu::RenderState) -> Tour<'a> {
        app.borrow_mut().editor.attach_gpu(&gpu).unwrap();
        let h = Harness::builder()
            .with_size(vec2(1000.0, 720.0))
            .with_max_steps(200)
            .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(gpu))
            .build_ui(|ui| app.borrow_mut().ui(ui));
        let shots = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dark-mode-publish-shots");
        fs::create_dir_all(&shots).unwrap();
        let mut t = Tour { h, app, shots };
        t.settle();
        t
    }

    fn settle(&mut self) {
        self.h.run_steps(6);
    }

    /// Go on until this is so.
    fn until(&mut self, what: &str, so: impl Fn(&Harness<'_>) -> bool) {
        let end = Instant::now() + Duration::from_secs(60);
        while !so(&self.h) {
            assert!(Instant::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(10));
            self.h.run_steps(1);
        }
        self.settle();
    }

    fn run(&mut self, command: &Command) {
        assert!(command.run(&mut self.app.borrow_mut()), "{} is lit", command.name);
        self.settle();
        self.until("the printers are found", |h| {
            h.query_all_by_label_contains("Looking for printers").next().is_none()
        });
    }

    fn click(&mut self, role: Role, name: &str) {
        let named = self.h.query_all_by_role_and_label(role, name).last();
        named.unwrap_or_else(|| panic!("no {name}")).click();
        self.settle();
        self.h.remove_cursor();
        self.settle();
    }

    fn press(&mut self, name: &str) {
        self.click(Role::Button, name);
    }

    /// Open the list whose name starts like this.
    fn open_list(&mut self, name: &str) {
        let named = |one: &egui_kittest::Node<'_>| {
            one.accesskit_node().label().is_some_and(|label| label.starts_with(name))
        };
        self.h.query_all_by_role(Role::ComboBox).rfind(named).expect(name).click();
        self.settle();
        self.h.remove_cursor();
        self.settle();
    }

    fn choose(&mut self, list: &str, option: &str) {
        self.open_list(list);
        self.h.query_all_by_label(option).last().expect(option).click();
        self.settle();
        self.h.remove_cursor();
        self.settle();
    }

    fn escape(&mut self) {
        self.h.key_press(Key::Escape);
        self.settle();
    }

    /// Answer the system's file window.
    fn answer(&mut self, file: Option<PathBuf>) {
        BROWSER.take().expect("a file window is open").send(file).unwrap();
        self.settle();
    }

    /// The front window or list with this in it: one of this size at least.
    fn area(&self, known: &str, least: egui::Vec2) -> Rect {
        let named = self.h.query_all_by_label_contains(known).last();
        let at = named.unwrap_or_else(|| panic!("no {known}")).rect().center();
        let all = drawn(&self.h);
        let found = all.iter().rev().find_map(|(_, shape)| match shape {
            Shape::Rect(one) if one.fill.is_opaque() && one.rect.contains(at) => {
                Some(one.rect).filter(|r| r.width() > least.x && r.height() > least.y)
            }
            _ => None,
        });
        found.unwrap_or_else(|| panic!("{known} is in no window"))
    }

    /// Take a picture. Then all words in this area are light on dark and easy to read. Only these
    /// are faded, as they cannot be used now: `wanted` and `greyed` are all there.
    fn check(&mut self, name: &str, area: Rect, wanted: &[&str], greyed: &[&str]) {
        let picture = self.h.render().unwrap();
        picture.save(self.shots.join(format!("{name}.png"))).unwrap();
        let words = words(&self.h, area);
        let off = |one: &Words| one.faded < 1.0 || !one.ink.is_opaque();
        for text in wanted {
            let there = words.iter().any(|one| one.text.contains(text));
            assert!(there, "{name}: {text} is not in {words:?}");
        }
        for text in greyed {
            let there = words.iter().any(|one| one.text == *text && off(one));
            assert!(there, "{name}: {text} is not greyed in {words:?}");
        }
        for one in &words {
            let ink = one.face.lerp_to_gamma(one.face.blend(one.ink), one.faded);
            let off = off(one);
            assert!(!off || greyed.contains(&one.text.as_str()), "{name}: greyed: {one:?}");
            // What cannot be used now is fainter on purpose.
            let least = if off { 3.0 } else { 4.5 };
            assert!(light(one.face) < 0.18, "{name}: a light face: {one:?}");
            assert!(light(ink) > light(one.face), "{name}: dark words: {one:?}");
            let found = contrast(ink, one.face);
            assert!(found >= least, "{name}: hard to read, {found:.2}: {one:?}");
        }
    }

    /// Check the front window or box, which has the first of these words in it.
    fn see(&mut self, name: &str, wanted: &[&str], greyed: &[&str]) {
        let area = self.area(wanted[0], vec2(200.0, 60.0));
        self.check(name, area, wanted, greyed);
    }

    /// Check a list, open, with these to pick from.
    fn see_list(&mut self, name: &str, list: &str, options: &[&str]) {
        self.open_list(list);
        let area = self.area(options[options.len() - 1], vec2(60.0, 40.0));
        self.check(name, area, options, &[]);
        self.escape();
    }
}

#[test]
fn print_setup_is_easy_to_read_in_dark() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&office());
    let mut t = Tour::new(&app, gpu);
    t.run(&file::PRINT_SETUP);
    let title = "Print Setup";
    let wanted = ["Orientation", title, "Office", "Up stairs", "Landscape", "Fit to paper", "Help"];
    let sizes = ["Height:", "Width:", "3", "4", "Inches"];
    t.see("print-setup", &wanted, &sizes);
    t.see_list("print-setup-printers", "Name:", &["Office", "Attic"]);
    t.see_list("print-setup-papers", "Size:", &["Letter", "A4"]);
    t.see_list("print-setup-sources", "Source:", &["Automatically Select", "Tray2"]);
    t.click(Role::RadioButton, "Scale to size:");
    t.see("print-setup-size", &["Orientation", "Height:", "Width:", "Inches"], &[]);
    t.see_list("print-setup-units", "Height units:", &["Inches", "Millimeters"]);
    // What is wrong with a size.
    let field = t.h.get_by_role_and_label(Role::TextInput, "Height:");
    field.click();
    t.settle();
    t.h.get_by_role_and_label(Role::TextInput, "Height:").type_text("x");
    t.settle();
    t.press("OK");
    t.see("print-setup-wrong", &["Enter a height and a width", "OK"], &[]);
}

#[test]
fn print_is_easy_to_read_in_dark() {
    let Some(gpu) = gpu() else { return };
    let (folder, system) = (Folder::new(), office());
    let app = folder.app(&system);
    let mut t = Tour::new(&app, gpu);
    t.run(&file::PRINT);
    let wanted = ["Print range", "Print", "Office", "Properties...", "Current Page", "Copies"];
    t.see("print", &wanted, &["Collate"]);
    t.press("Properties...");
    let wanted = ["Sides:", "Printer Properties", "Printer's own setting", "Quality:", "Cancel"];
    t.see("printer-properties", &wanted, &[]);
    t.see_list("printer-properties-sides", "Sides:", &["One side", "Both, short edge"]);
    t.press("Cancel");

    // While it prints, and then.
    let hold = system.hold.lock().unwrap();
    t.press("OK");
    let sending = system.sending.clone();
    t.until("it prints", |_| sending.load(Ordering::Relaxed));
    t.see("printing", &["Printing page", "%", "Cancel"], &[]);
    drop(hold);
    t.until("it is printed", |h| h.query_by_role(Role::ProgressIndicator).is_none());
    t.see("printed", &["The pages were sent to the printer", "OK"], &[]);
    t.press("OK");

    // To a file, which has the pages once.
    t.run(&file::PRINT);
    t.click(Role::CheckBox, "Print to file");
    t.see("print-to-file", &["Print range", "Number of copies:"], &["1", "Collate"]);
    t.press("OK");
    t.see("print-pick-file", &["Pick a place and a name", "Print to File", "Cancel"], &[]);
    t.answer(None);
    t.press("Cancel");
}

#[test]
fn print_with_no_printer_is_easy_to_read_in_dark() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&StandIn::default());
    let mut t = Tour::new(&app, gpu);
    t.run(&file::PRINT);
    t.see("print-no-printer", &["Print range", "No printer"], &["Properties...", "Collate"]);
    t.press("OK");
    t.see("print-no-printer-ok", &["There is no printer.", "OK"], &[]);
}

#[test]
fn publish_to_images_is_easy_to_read_in_dark() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&StandIn::default());
    let mut t = Tour::new(&app, gpu);
    // The same window for one page.
    t.run(&page::SAVE_AS_IMAGE);
    let size = ["Width:", "0", "x", "Height:"];
    t.see("save-as-image", &["Output filename:", "Save As Image", "Browse..."], &size);
    t.press("Cancel");

    t.run(&file::IMAGES);
    let wanted = ["Output folder:", "Publish to Images", "Full Size", "Picture size:", "Help"];
    t.see("publish-images", &wanted, &size);
    t.see_list("publish-images-presets", "Preset:", &["Full Size", "Custom"]);
    t.see_list("publish-images-qualities", "JPEG quality:", &["100", "80"]);
    t.choose("Preset:", "Custom");
    t.choose("Image type:", "PNG");
    let wanted = ["Output folder:", "800", "600", "Make background transparent"];
    t.see("publish-images-png", &wanted, &["JPEG quality:", "90"]);
    t.press("Browse...");
    t.see("publish-images-browse", &["Pick a folder in the file window.", "Browse"], &[]);
    t.answer(None);
    t.press("OK");
    t.until("they are made", |h| h.query_by_role(Role::ProgressIndicator).is_none());
    let wanted = ["2 pictures were saved in", "Publish Complete", "Open output folder"];
    t.see("publish-images-done", &wanted, &[]);
    t.press("OK");

    // Again, over those.
    t.run(&file::IMAGES);
    t.choose("Image type:", "PNG");
    t.press("OK");
    t.see("publish-images-replace", &["Do you want to overwrite them?", "Yes", "No"], &[]);
}

#[test]
fn publish_to_pdf_and_html_are_easy_to_read_in_dark() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let app = folder.app(&StandIn::default());
    let mut t = Tour::new(&app, gpu);
    t.run(&file::PDF);
    let wanted = ["Filename:", "Publish to PDF", "Browse...", "Print resolution", "Help"];
    t.see("publish-pdf", &wanted, &[]);
    t.press("OK");
    t.until("it is made", |h| h.query_by_role(Role::ProgressIndicator).is_none());
    let wanted = ["The PDF was saved as", "Publish Complete", "Open PDF file"];
    t.see("publish-pdf-done", &wanted, &[]);
    t.press("OK");

    t.run(&file::HTML);
    let wanted = ["Output folder:", "Publish to HTML", "Web/Email", "JPEG quality:", "Help"];
    t.see("publish-html", &wanted, &["Width:", "650", "x", "Height:"]);
    t.see_list("publish-html-presets", "Preset:", &["Full Size", "Web/Email", "Custom"]);
    t.press("OK");
    t.until("they are made", |h| h.query_by_role(Role::ProgressIndicator).is_none());
    let wanted = ["The web pages were saved in", "Publish Complete", "Open output folder"];
    t.see("publish-html-done", &wanted, &[]);
}
