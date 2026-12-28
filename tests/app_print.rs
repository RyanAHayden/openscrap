//! File > Print, Print Setup and Print Preview, driven in the app's window, and the PDF that is
//! printed. What is decided is in research/printing.md.
//!
//! Nothing here reaches a real printer: the app has a stand-in for the printing system, and CUPS's
//! programs are the scripts in tests/fixtures/print.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui_wgpu;
use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use lopdf::Object;
use openscrap::app::open::Browsing;
use openscrap::app::{App, file};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};
use openscrap::publish::print::system::{
    Colour, PrintSystem, Printer, Properties, Quality, Sides, Ticket, lp_args,
};
use openscrap::publish::print::{Layout, Paper as Sheet, Scaling, Sheets};
use openscrap::publish::{Progress, PublishError};

const CREAM: Rgba = Rgba { r: 250, g: 230, b: 180, a: 255 };
const BLUE: Rgba = Rgba { r: 30, g: 60, b: 200, a: 255 };
const GREEN: Rgba = Rgba { r: 40, g: 140, b: 60, a: 255 };

thread_local! {
    /// The way to answer the file window this test opened last, and what that one offered.
    static BROWSER: RefCell<Option<(Sender<Option<PathBuf>>, PathBuf)>> =
        const { RefCell::new(None) };
}

/// A printing system that keeps what it is sent.
#[derive(Debug, Clone, Default)]
struct Kept {
    printers: Vec<Printer>,
    sent: Arc<Mutex<Vec<Sent>>>,
}

/// What was asked, and the PDF file.
type Sent = (Ticket, Vec<u8>);

impl PrintSystem for Kept {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        Ok(self.printers.clone())
    }

    fn send(&self, ticket: &Ticket, sheets: &Sheets, _: &Progress) -> Result<(), PublishError> {
        if ticket.printer == "Attic" {
            return Err(PublishError::Failed("It is out of ink.".to_string()));
        }
        self.sent.lock().unwrap().push((ticket.clone(), sheets.pdf()));
        Ok(())
    }
}

/// Two printers: Office, the default one, on Letter unless asked, and Attic.
fn two_printers() -> Kept {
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
    Kept { printers: vec![attic, office], sent: Arc::default() }
}

/// A folder of the test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("openscrap-print-{}-{made}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(name));
        fs::create_dir_all(&folder.0).unwrap();
        folder
    }

    /// The app with the scrapbook Trip of these pages open, printing through `system`.
    fn app(
        &self,
        pages: Vec<LoadedPage>,
        gpu: Option<&egui_wgpu::RenderState>,
        system: &Kept,
    ) -> RefCell<App> {
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        project.pages = pages;
        let folder = self.0.join("openscrap/Projects/Trip");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("Trip.sbm");
        fs::write(&file, project.save_in(&folder).unwrap().to_bytes()).unwrap();
        let mut app = App::new(Editor::open(&file, Extras::none()).unwrap());
        app.save.folder = Some(self.0.join("openscrap/Projects"));
        app.printing.use_system(system.clone());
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

fn page_of(name: &str, width: f64, height: f64, colour: Rgba) -> LoadedPage {
    let mut page = Page::new(Size::new(width, height));
    page.background = Paper::Solid(colour);
    LoadedPage::new(name, page)
}

/// A small page, one larger than Letter, and one of its size.
fn three_pages() -> Vec<LoadedPage> {
    vec![
        page_of("Beach", 4.0, 3.0, CREAM),
        page_of("Sea", 12.0, 12.0, BLUE),
        page_of("Wood", 8.5, 11.0, GREEN),
    ]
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

/// Run this command, and wait for the printers when its window shows them.
fn open(h: &mut Harness<'_>, app: &RefCell<App>, command: &openscrap::app::commands::Command) {
    assert!(command.run(&mut app.borrow_mut()));
    h.run_steps(2);
    let until = Instant::now() + Duration::from_secs(60);
    while shows(h, "Looking for printers") {
        assert!(Instant::now() < until, "no printers");
        std::thread::sleep(Duration::from_millis(10));
        h.run_steps(1);
    }
    h.run_steps(3);
}

/// The last button of that name: the menus and toolbars are under the window.
fn button<'h>(h: &'h Harness<'_>, name: &'h str) -> egui_kittest::Node<'h> {
    h.query_all_by_role_and_label(Role::Button, name).last().expect(name)
}

fn press(h: &mut Harness<'_>, name: &str) {
    button(h, name).click();
    h.run_steps(4);
}

fn lit(h: &Harness<'_>, name: &str) -> bool {
    !button(h, name).accesskit_node().is_disabled()
}

fn shows(h: &Harness<'_>, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

fn input<'h>(h: &'h Harness<'_>, name: &'h str) -> egui_kittest::Node<'h> {
    h.get_by_role_and_label(Role::TextInput, name)
}

fn value(h: &Harness<'_>, name: &str) -> String {
    input(h, name).accesskit_node().value().unwrap_or_default()
}

fn field(h: &mut Harness<'_>, name: &str, text: &str) {
    input(h, name).click();
    h.run_steps(3);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    input(h, name).type_text(text);
    h.run_steps(3);
    assert_eq!(value(h, name), text);
}

fn set(h: &Harness<'_>, role: Role, name: &str) -> bool {
    let button = h.get_by_role_and_label(role, name);
    button.accesskit_node().toggled() == Some(Toggled::True)
}

fn radio(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::RadioButton, name).click();
    h.run_steps(3);
    assert!(set(h, Role::RadioButton, name));
}

fn tick(h: &mut Harness<'_>, name: &str) {
    h.get_by_role_and_label(Role::CheckBox, name).click();
    h.run_steps(3);
}

fn combo<'h>(h: &'h Harness<'_>, name: &str) -> egui_kittest::Node<'h> {
    let is = |one: &egui_kittest::Node<'_>| {
        one.accesskit_node().label().is_some_and(|label| label.starts_with(name))
    };
    h.query_all_by_role(Role::ComboBox).rfind(is).expect(name)
}

/// What this list shows.
fn list(h: &Harness<'_>, name: &str) -> String {
    let label = combo(h, name).accesskit_node().label().unwrap_or_default();
    label.strip_prefix(name).unwrap().trim().to_string()
}

fn choose(h: &mut Harness<'_>, name: &str, option: &str) {
    combo(h, name).click();
    h.run_steps(4);
    h.query_all_by_label(option).last().expect(option).click();
    h.run_steps(4);
    assert_eq!(list(h, name), option);
}

/// Wait until the pages are printed.
fn wait(h: &mut Harness<'_>) {
    let until = Instant::now() + Duration::from_secs(120);
    while h.query_by_role(Role::ProgressIndicator).is_some() {
        assert!(Instant::now() < until, "never done");
        std::thread::sleep(Duration::from_millis(20));
        h.run_steps(2);
    }
    // What is said then comes in the next frame.
    h.run_steps(4);
}

fn answer(h: &mut Harness<'_>, file: Option<PathBuf>) -> PathBuf {
    let (tell, offered) = BROWSER.take().expect("a file window is open");
    tell.send(file).unwrap();
    std::thread::sleep(Duration::from_millis(5));
    h.run_steps(3);
    offered
}

/// A sheet of the PDF: its width and height in inches, where the page lies on it (left, top, width,
/// height) and the colour of the page's middle.
type PrintedSheet = ([f64; 2], [f64; 4], [u8; 3]);

fn sheets(pdf: &[u8]) -> Vec<PrintedSheet> {
    let pdf = lopdf::Document::load_mem(pdf).unwrap();
    let number = |object: &Object| f64::from(object.as_float().unwrap()) / 72.0;
    let one = |id: lopdf::ObjectId| {
        let page = pdf.get_dictionary(id).unwrap();
        let sides = page.get(b"MediaBox").unwrap().as_array().unwrap();
        let sides: Vec<f64> = sides.iter().map(number).collect();
        let drawn = pdf.get_and_decode_page_content(id).unwrap();
        let laid = drawn.operations.iter().find(|one| one.operator == "cm").unwrap();
        let laid: Vec<f64> = laid.operands.iter().map(number).collect();
        let [width, _, _, height, left, bottom] = laid[..] else { panic!("{laid:?}") };
        let pictures = pdf.get_page_images(id).unwrap();
        let picture = image::load_from_memory(pictures[0].content).unwrap().into_rgb8();
        let middle = picture.get_pixel(picture.width() / 2, picture.height() / 2).0;
        let place = [left, sides[3] - bottom - height, width, height];
        ([sides[2], sides[3]], place, middle)
    };
    pdf.get_pages().into_values().map(one).collect()
}

fn close(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3)
}

fn near([r, g, b]: [u8; 3], colour: Rgba) -> bool {
    [(r, colour.r), (g, colour.g), (b, colour.b)].iter().all(|(a, b)| a.abs_diff(*b) <= 4)
}

fn assert_places(pdf: &[u8], sheet: [f64; 2], places: &[[f64; 4]]) {
    let made = sheets(pdf);
    assert_eq!(made.len(), places.len());
    for (made, place) in made.iter().zip(places) {
        assert!(close(&made.0, &sheet), "sheet {:?}, not {sheet:?}", made.0);
        assert!(close(&made.1, place), "place {:?}, not {place:?}", made.1);
    }
}

#[test]
fn a_page_is_laid_in_the_middle_at_each_scaling() {
    let layout =
        |media, landscape, scaling| Layout { paper: Sheet::of(media).unwrap(), landscape, scaling };
    let (small, large) = (Size::new(4.0, 3.0), Size::new(12.0, 12.0));
    let shrink = layout("Letter", false, Scaling::Shrink);
    assert!(close(&shrink.place(small), &[2.25, 4.0, 4.0, 3.0]), "its own size");
    assert!(close(&shrink.place(large), &[0.25, 1.5, 8.0, 8.0]), "inside the margins");
    let fit = layout("Letter", false, Scaling::Fit);
    assert!(close(&fit.place(small), &[0.25, 2.5, 8.0, 6.0]));
    assert!(close(&fit.place(large), &[0.25, 1.5, 8.0, 8.0]));
    let size = layout("Letter", false, Scaling::Size(Size::new(10.0, 6.0)));
    assert!(close(&size.place(small), &[0.25, 2.5, 8.0, 6.0]), "it keeps its shape");
    assert!(close(&size.place(large), &[1.25, 2.5, 6.0, 6.0]));
    let turned = layout("Letter", true, Scaling::Fit);
    assert_eq!(turned.sheet(), Size::new(11.0, 8.5));
    assert!(close(&turned.place(large), &[1.5, 0.25, 8.0, 8.0]));
    let odd = Sheet::of("3.5x5").unwrap();
    assert_eq!((odd.name.as_str(), odd.size), ("3.5 x 5 inches", Size::new(3.5, 5.0)));
    assert!(Sheet::of("Env10").is_none() && Sheet::of("Custom.WIDTHxHEIGHT").is_none());
    let borderless = layout("4x6.Borderless", true, Scaling::Fit);
    assert_eq!(borderless.paper.name, "4 x 6 inches, borderless");
    assert!(close(&borderless.place(Size::new(6.0, 4.0)), &[0.0, 0.0, 6.0, 4.0]));
}

#[test]
fn print_setup_has_its_fields_and_defaults() {
    let folder = Folder::new();
    let app = folder.app(three_pages(), None, &two_printers());
    let mut h = harness(&app);
    open(&mut h, &app, &file::PRINT_SETUP);
    assert_eq!(list(&h, "Name:"), "Office", "the default printer");
    for told in ["Ready", "Jet 9", "Up stairs", "Ann's"] {
        assert!(shows(&h, told), "{told}");
    }
    assert_eq!([list(&h, "Size:"), list(&h, "Source:")], ["Letter", "Automatically Select"]);
    assert!(set(&h, Role::RadioButton, "Portrait"));
    assert!(set(&h, Role::RadioButton, "Shrink large pages"));
    let off = |h: &Harness<'_>, name| input(h, name).accesskit_node().is_disabled();
    assert!(off(&h, "Height:") && off(&h, "Width:"));
    radio(&mut h, "Scale to size:");
    assert!(!off(&h, "Height:") && !off(&h, "Width:"));
    assert_eq!([value(&h, "Height:"), value(&h, "Width:")], ["3", "4"], "the page's size");
    assert_eq!([list(&h, "Height units:"), list(&h, "Width units:")], ["Inches", "Inches"]);
    choose(&mut h, "Height units:", "Centimeters");
    assert_eq!([value(&h, "Height:"), value(&h, "Width:")], ["7.62", "4"]);
    field(&mut h, "Width:", "wide");
    press(&mut h, "OK");
    assert!(shows(&h, "Enter a height and a width"));
    press(&mut h, "OK");
    field(&mut h, "Width:", "5");
    choose(&mut h, "Size:", "A4");
    choose(&mut h, "Source:", "Tray2");
    radio(&mut h, "Landscape");
    press(&mut h, "OK");
    assert!(h.query_by_role(Role::ComboBox).is_none(), "it is closed");

    // It is kept; what is cancelled is not.
    open(&mut h, &app, &file::PRINT_SETUP);
    let kept = |h: &Harness<'_>| {
        assert_eq!([list(h, "Size:"), list(h, "Source:")], ["A4", "Tray2"]);
        assert!(set(h, Role::RadioButton, "Landscape"));
        assert!(set(h, Role::RadioButton, "Scale to size:"));
        assert_eq!([value(h, "Height:"), value(h, "Width:")], ["7.62", "5"]);
    };
    kept(&h);
    radio(&mut h, "Fit to paper");
    radio(&mut h, "Portrait");
    h.key_press(Key::Escape);
    h.run_steps(3);
    open(&mut h, &app, &file::PRINT_SETUP);
    kept(&h);
    press(&mut h, "Help");
    assert!(h.query_all_by_label("Printing").count() > 1, "in the list, and open");
}

#[test]
fn each_scaling_is_printed_as_set() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let printers = two_printers();
    let app = folder.app(three_pages(), Some(&gpu), &printers);
    let mut h = harness(&app);
    let wood = 8.0 / 8.5 * 11.0;
    let shrink =
        [[2.25, 4.0, 4.0, 3.0], [0.25, 1.5, 8.0, 8.0], [0.25, (11.0 - wood) / 2.0, 8.0, wood]];
    let mut fit = shrink;
    fit[0] = [0.25, 2.5, 8.0, 6.0];
    let tall = 6.0 / 11.0 * 8.5;
    let six = [[1.25, 3.25, 6.0, 4.5], [1.25, 2.5, 6.0, 6.0], [(8.5 - tall) / 2.0, 2.5, tall, 6.0]];
    let scalings = [("Shrink large pages", shrink), ("Fit to paper", fit), ("Scale to size:", six)];
    for (at, (scaling, places)) in scalings.into_iter().enumerate() {
        open(&mut h, &app, &file::PRINT_SETUP);
        radio(&mut h, scaling);
        if scaling == "Scale to size:" {
            field(&mut h, "Height:", "6");
            field(&mut h, "Width:", "6");
        }
        press(&mut h, "OK");
        open(&mut h, &app, &file::PRINT);
        press(&mut h, "OK");
        wait(&mut h);
        assert!(shows(&h, "The pages were sent to the printer"));
        press(&mut h, "OK");
        let sent = printers.sent.lock().unwrap();
        assert_eq!(sent.len(), at + 1);
        assert_places(&sent[at].1, [8.5, 11.0], &places);
        let colours = sheets(&sent[at].1);
        assert!(near(colours[0].2, CREAM) && near(colours[1].2, BLUE) && near(colours[2].2, GREEN));
    }
    let sent = printers.sent.lock().unwrap();
    let plain = Ticket {
        printer: "Office".to_string(),
        title: "Trip".to_string(),
        copies: 1,
        media: "Letter".to_string(),
        source: None,
        properties: Properties::default(),
    };
    assert_eq!(sent[0].0, plain);
}

#[test]
fn a_range_and_copies_go_to_the_printer() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let printers = two_printers();
    let app = folder.app(three_pages(), Some(&gpu), &printers);
    let mut h = harness(&app);
    open(&mut h, &app, &file::PRINT_SETUP);
    choose(&mut h, "Size:", "4 x 6 inches");
    radio(&mut h, "Landscape");
    press(&mut h, "OK");

    open(&mut h, &app, &file::PRINT);
    assert!(set(&h, Role::RadioButton, "All") && !set(&h, Role::CheckBox, "Print to file"));
    assert_eq!([value(&h, "from:"), value(&h, "to:")], ["1", "3"]);
    assert_eq!(value(&h, "Number of copies:"), "1");
    assert!(set(&h, Role::CheckBox, "Collate"));
    field(&mut h, "from:", "3");
    assert!(set(&h, Role::RadioButton, "Pages"), "typing a page picks them");
    field(&mut h, "to:", "2");
    press(&mut h, "OK");
    assert!(shows(&h, "Enter pages from 1 to 3"));
    press(&mut h, "OK");
    field(&mut h, "from:", "2");
    field(&mut h, "to:", "3");
    field(&mut h, "Number of copies:", "0");
    press(&mut h, "OK");
    assert!(shows(&h, "Enter a number of copies"));
    press(&mut h, "OK");
    field(&mut h, "Number of copies:", "4");
    tick(&mut h, "Collate");
    press(&mut h, "Properties...");
    choose(&mut h, "Sides:", "Both, long edge");
    choose(&mut h, "Color:", "Grayscale");
    press(&mut h, "OK");
    press(&mut h, "OK");
    wait(&mut h);
    press(&mut h, "OK");
    {
        let sent = printers.sent.lock().unwrap();
        let (ticket, pdf) = &sent[0];
        assert_eq!((ticket.copies, ticket.media.as_str()), (1, "4x6"));
        assert_eq!(
            (ticket.properties.sides, ticket.properties.colour),
            (Sides::LongEdge, Colour::Grey)
        );
        let made = sheets(pdf);
        // Not collated is for papers, and both pages are on one.
        assert_eq!(made.len(), 8, "four copies of two pages");
        for (at, sheet) in made.iter().enumerate() {
            assert!(close(&sheet.0, &[6.0, 4.0]));
            assert!(near(sheet.2, if at % 2 == 0 { BLUE } else { GREEN }), "page {at}");
        }
    }
    // On one side, each page comes as often as asked before the next one.
    open(&mut h, &app, &file::PRINT);
    field(&mut h, "Number of copies:", "2");
    press(&mut h, "Properties...");
    choose(&mut h, "Sides:", "One side");
    press(&mut h, "OK");
    for collate in [false, true] {
        if set(&h, Role::CheckBox, "Collate") != collate {
            tick(&mut h, "Collate");
        }
        press(&mut h, "OK");
        wait(&mut h);
        press(&mut h, "OK");
        let sent = printers.sent.lock().unwrap();
        let (ticket, pdf) = sent.last().unwrap();
        let made = sheets(pdf);
        let colours = [CREAM, BLUE, GREEN];
        if collate {
            assert_eq!((ticket.copies, made.len()), (2, 3), "the printer makes the copies");
        } else {
            assert_eq!((ticket.copies, made.len()), (1, 6));
        }
        let each = if collate { 1 } else { 2 };
        for (at, sheet) in made.iter().enumerate() {
            assert!(near(sheet.2, colours[at / each]), "page {at}");
        }
        drop(sent);
        if !collate {
            open(&mut h, &app, &file::PRINT);
            field(&mut h, "Number of copies:", "2");
        }
    }

    // The page shown alone, on the other printer: what went wrong is said, and the window is back.
    app.borrow_mut().editor.show_page(2);
    open(&mut h, &app, &file::PRINT);
    radio(&mut h, "Current Page");
    choose(&mut h, "Name:", "Attic");
    press(&mut h, "OK");
    wait(&mut h);
    assert!(shows(&h, "could not be printed") && shows(&h, "It is out of ink."));
    press(&mut h, "OK");
    assert!(set(&h, Role::RadioButton, "Current Page"));
    choose(&mut h, "Name:", "Office");
    press(&mut h, "OK");
    wait(&mut h);
    let sent = printers.sent.lock().unwrap();
    let made = sheets(&sent.last().unwrap().1);
    assert_eq!(made.len(), 1);
    assert!(near(made[0].2, GREEN));
}

#[test]
fn pages_are_printed_to_a_file() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    // With no printer at all.
    let app = folder.app(three_pages(), Some(&gpu), &Kept::default());
    let mut h = harness(&app);
    open(&mut h, &app, &file::PRINT);
    assert_eq!(list(&h, "Name:"), "No printer");
    press(&mut h, "OK");
    assert!(shows(&h, "There is no printer."));
    press(&mut h, "OK");
    tick(&mut h, "Print to file");
    press(&mut h, "OK");
    let offered = folder.0.join("openscrap/Published Files/Trip/Trip - Print.pdf");
    assert_eq!(answer(&mut h, None), offered);
    assert!(set(&h, Role::CheckBox, "Print to file"), "the window is back");
    press(&mut h, "OK");
    // A name with no ending gets it, and that file is there.
    let file = folder.0.join("mine.pdf");
    fs::write(&file, "old").unwrap();
    answer(&mut h, Some(folder.0.join("mine")));
    assert!(shows(&h, "This file already exists"));
    press(&mut h, "Yes");
    wait(&mut h);
    assert!(shows(&h, "The pages were printed to the file"));
    assert_eq!(sheets(&fs::read(&file).unwrap()).len(), 3);
}

#[test]
fn cancel_prints_nothing() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let printers = two_printers();
    // Big enough to take a while.
    let pages = vec![page_of("Beach", 40.0, 40.0, CREAM), page_of("Sea", 40.0, 40.0, BLUE)];
    let app = folder.app(pages, Some(&gpu), &printers);
    let mut h = harness(&app);
    open(&mut h, &app, &file::PRINT);
    press(&mut h, "OK");
    assert!(shows(&h, "Printing page 1 of 2"));
    press(&mut h, "Cancel");
    wait(&mut h);
    assert!(h.query_all_by_role_and_label(Role::Button, "OK").next().is_none());
    assert!(printers.sent.lock().unwrap().is_empty());
}

/// Where the preview shows this page.
fn page_at(h: &Harness<'_>, page: usize) -> Option<Rect> {
    let name = format!("Sheet {page}");
    h.query_by_role_and_label(Role::Image, &name).map(|page| page.rect())
}

#[test]
fn the_preview_goes_through_the_pages() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let printers = two_printers();
    let app = folder.app(three_pages(), Some(&gpu), &printers);
    let mut h = harness(&app);
    let shown =
        |h: &Harness<'_>| (1..=3).filter(|at| page_at(h, *at).is_some()).collect::<Vec<_>>();
    open(&mut h, &app, &file::PRINT_PREVIEW);
    let buttons =
        ["Print...", "Next Page", "Prev Page", "Two Page", "Zoom In", "Zoom Out", "Close"];
    let across: Vec<f32> = buttons.map(|name| button(&h, name).rect().left()).to_vec();
    assert!(across.is_sorted(), "in their order");
    assert!(shows(&h, "Page 1") && !lit(&h, "Prev Page") && !lit(&h, "Zoom Out"));
    assert_eq!(shown(&h), [1]);
    press(&mut h, "Next Page");
    press(&mut h, "Next Page");
    assert!(shows(&h, "Page 3") && !lit(&h, "Next Page") && lit(&h, "Prev Page"));
    assert_eq!(shown(&h), [3]);
    press(&mut h, "Prev Page");
    assert_eq!(shown(&h), [2]);
    h.key_press(Key::PageDown);
    h.run_steps(3);
    assert_eq!(shown(&h), [3]);

    press(&mut h, "Two Page");
    assert!(shows(&h, "Pages 2-3") && !lit(&h, "Next Page"));
    assert_eq!(shown(&h), [2, 3]);
    assert!(page_at(&h, 2).unwrap().right() < page_at(&h, 3).unwrap().left(), "side by side");
    press(&mut h, "Prev Page");
    assert_eq!(shown(&h), [1, 2]);
    press(&mut h, "One Page");
    assert_eq!(shown(&h), [1]);

    let before = page_at(&h, 1).unwrap().width();
    press(&mut h, "Zoom In");
    let larger = page_at(&h, 1).unwrap().width();
    assert!(larger > before * 1.5, "{before} to {larger}");
    press(&mut h, "Zoom Out");
    assert_eq!(page_at(&h, 1).unwrap().width(), before);
    press(&mut h, "Close");
    assert!(shown(&h).is_empty());

    // It follows Print Setup, and its Print button opens Print.
    open(&mut h, &app, &file::PRINT_SETUP);
    radio(&mut h, "Fit to paper");
    press(&mut h, "OK");
    open(&mut h, &app, &file::PRINT_PREVIEW);
    let fitted = page_at(&h, 1).unwrap().width();
    assert!((fitted / before - 2.0).abs() < 0.02, "4 inches, then 8: {before} and {fitted}");
    press(&mut h, "Next Page");
    press(&mut h, "Print...");
    assert!(shown(&h).is_empty() && set(&h, Role::RadioButton, "All"));
    // The current page is the one that was previewed, not the editor's.
    radio(&mut h, "Current Page");
    press(&mut h, "OK");
    wait(&mut h);
    let made = sheets(&printers.sent.lock().unwrap()[0].1);
    assert!(made.len() == 1 && near(made[0].2, BLUE));
}

#[test]
fn without_graphics_only_the_setup_opens() {
    let folder = Folder::new();
    let app = folder.app(three_pages(), None, &two_printers());
    let mut h = harness(&app);
    for command in [&file::PRINT, &file::PRINT_PREVIEW] {
        open(&mut h, &app, command);
        assert!(shows(&h, "graphics cannot draw"));
        press(&mut h, "OK");
    }
}

#[test]
fn lp_is_told_what_was_picked() {
    let mut ticket = Ticket {
        printer: "Office".to_string(),
        title: "Trip".to_string(),
        copies: 1,
        media: "A4".to_string(),
        source: None,
        properties: Properties::default(),
    };
    let plain = "-d Office -t Trip -n 1 -o media=A4 -o print-scaling=none";
    assert_eq!(lp_args(&ticket).join(" "), plain);
    ticket.copies = 3;
    ticket.source = Some("Tray2".to_string());
    ticket.properties =
        Properties { sides: Sides::ShortEdge, colour: Colour::Colour, quality: Quality::Best };
    let args = lp_args(&ticket);
    for option in [
        "collate=true",
        "multiple-document-handling=separate-documents-collated-copies",
        "InputSlot=Tray2",
        "sides=two-sided-short-edge",
        "print-color-mode=color",
        "print-quality=5",
    ] {
        assert!(args.contains(&option.to_string()), "{option}");
    }
}

/// CUPS's programs, played by the scripts in tests/fixtures/print.
#[cfg(unix)]
#[test]
fn cups_is_read_and_given_the_file() {
    use openscrap::publish::pdf::{Picture, Sheet as PrintedPage};
    use openscrap::publish::print::system::Cups;
    let folder = Folder::new();
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/print");
    for name in ["lp", "lpstat", "lpoptions"] {
        std::os::unix::fs::symlink(scripts.join(name), folder.0.join(name)).unwrap();
    }
    let cups = Cups { programs: folder.0.clone() };
    let printers = cups.printers().unwrap();
    assert_eq!(printers.len(), 2);
    assert_eq!((printers[0].name.as_str(), printers[0].default), ("Attic", false));
    assert!(printers[0].papers.is_empty());
    let office = &printers[1];
    assert!(office.default && office.two_sided);
    let told = [&office.name, &office.status, &office.kind, &office.place, &office.comment];
    assert_eq!(told, ["Office_Jet", "Ready", "Office Jet 9", "Up stairs", "Ann's printer"]);
    let papers: Vec<&str> = office.papers.iter().map(|one| one.media.as_str()).collect();
    assert_eq!(papers, ["4x6", "4x6.Borderless", "A4", "Letter"], "those known here");
    assert_eq!(office.paper.as_ref().unwrap().media, "A4");
    assert_eq!(office.sources, ["Auto", "Tray2"]);

    let mut ticket = Ticket {
        printer: "Office_Jet".to_string(),
        title: "Ann's trip; $HOME".to_string(),
        copies: 2,
        media: "A4".to_string(),
        source: None,
        properties: Properties::default(),
    };
    // More than a pipe holds.
    let picture = Picture { jpeg: vec![b'x'; 300_000], size: (1, 1) };
    let page = PrintedPage { size: Size::new(8.0, 11.0), place: [0.0, 0.0, 8.0, 11.0], picture };
    let title = ticket.title.clone();
    let sheets = Sheets { title, landscape: false, sheets: vec![page], order: vec![Some(0)] };
    cups.send(&ticket, &sheets, &Progress::default()).unwrap();
    assert_eq!(fs::read(folder.0.join("printed.pdf")).unwrap(), sheets.pdf());
    let told = fs::read_to_string(folder.0.join("told.txt")).unwrap();
    assert_eq!(told.lines().collect::<Vec<_>>(), lp_args(&ticket), "word for word");
    ticket.printer = "Broken".to_string();
    let failed = cups.send(&ticket, &sheets, &Progress::default());
    let why = "lp: The printer or class does not exist.".to_string();
    assert_eq!(failed, Err(PublishError::Failed(why)));

    let nowhere = Cups { programs: folder.0.join("nowhere") };
    assert!(nowhere.printers().unwrap_err().contains("No printing system"));
}

/// Pictures of the windows, and a PDF to look at: `target/tmp/print`.
#[test]
fn pictures_of_the_windows() {
    let Some(gpu) = gpu() else { return };
    let folder = Folder::new();
    let mut pages = three_pages();
    let words = ItemKind::Text(TextItem::caption("Summer"));
    pages[0].page.add(words, Placement::new(0.5, 0.5, 3.0, 1.0));
    let printers = two_printers();
    let app = folder.app(pages, Some(&gpu), &printers);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("print");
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
    open(&mut h, &app, &file::PRINT_SETUP);
    shot(&mut h, "setup");
    press(&mut h, "Properties...");
    shot(&mut h, "properties");
    press(&mut h, "Cancel");
    press(&mut h, "Cancel");
    open(&mut h, &app, &file::PRINT_PREVIEW);
    shot(&mut h, "preview");
    press(&mut h, "Two Page");
    shot(&mut h, "preview-two");
    press(&mut h, "Zoom In");
    shot(&mut h, "preview-zoomed");
    press(&mut h, "Print...");
    shot(&mut h, "print");
    press(&mut h, "OK");
    wait(&mut h);
    shot(&mut h, "print-done");
    fs::write(dir.join("printed.pdf"), &printers.sent.lock().unwrap()[0].1).unwrap();
}
