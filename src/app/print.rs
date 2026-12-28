//! File > Print, Print Setup and Print Preview: what is set in them, and the start of the work.
//!
//! The fields are in `research/ui-inventory.md`, section 5; what is decided here is in
//! `research/printing.md`. [`windows`] draws Print and Print Setup, [`preview`](mod@preview) the
//! preview.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use super::page_settings::number;
use super::publish_images::{
    PublishDialog, Wanted, ask, browse, can_draw, open, poll, published_folder, replace_question,
    scrapbook, start_work, wait_for_file,
};
use super::save::Dialog;
use super::{App, help};
use crate::model::{CM_PER_INCH, Size};
use crate::publish::PublishError;
use crate::publish::images::write_file;
use crate::publish::print::system::{NoPrinting, PrintSystem, Printer, Properties, Ticket};
use crate::publish::print::{Layout, Paper, PrintJob, Scaling};

mod preview;
mod windows;

/// The most copies that can be asked for.
const MOST_COPIES: u32 = 999;
/// The longest side a page can be scaled to, in inches.
const LONGEST: f64 = 200.0;
/// The units of a size, and how many are an inch.
const UNITS: [(&str, f64); 3] =
    [("Inches", 1.0), ("Centimeters", CM_PER_INCH), ("Millimeters", CM_PER_INCH * 10.0)];

/// What printing works with.
#[derive(Debug, Clone)]
pub struct Printing {
    system: Arc<dyn PrintSystem>,
    /// What Print Setup was left with. It is kept until the app closes.
    setup: Setup,
    /// The printers found last; `None` before the first answer.
    found: Option<Found>,
    looking: Option<Arc<Mutex<Receiver<Found>>>>,
    pictures: preview::Pictures,
}

type Found = Result<Vec<Printer>, String>;

impl Default for Printing {
    fn default() -> Printing {
        Printing {
            system: Arc::new(NoPrinting),
            setup: Setup::default(),
            found: None,
            looking: None,
            pictures: preview::Pictures::default(),
        }
    }
}

impl Printing {
    /// Print through this one.
    pub fn use_system(&mut self, system: impl PrintSystem + 'static) {
        self.system = Arc::new(system);
        (self.found, self.looking) = (None, None);
    }

    fn printers(&self) -> &[Printer] {
        self.found.as_ref().and_then(|found| found.as_deref().ok()).unwrap_or_default()
    }

    fn printer(&self, setup: &Setup) -> Option<&Printer> {
        self.printers().iter().find(|one| Some(&one.name) == setup.printer.as_ref())
    }

    /// Ask for the printers, on a thread of its own: it can take seconds.
    fn look(&mut self) {
        if self.looking.is_some() {
            return;
        }
        let (tell, answer) = channel();
        let system = self.system.clone();
        std::thread::spawn(move || tell.send(system.printers()));
        self.looking = Some(Arc::new(Mutex::new(answer)));
    }

    /// Take the answer when it is there. Returns whether it came now.
    fn take_found(&mut self, ctx: &egui::Context) -> bool {
        let Some(looking) = &self.looking else { return false };
        let answer = looking.lock().unwrap_or_else(PoisonError::into_inner).try_recv();
        let found = match answer {
            Ok(found) => found,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(50));
                return false;
            }
            Err(TryRecvError::Disconnected) => Err("The printers could not be read.".to_string()),
        };
        self.looking = None;
        self.found = Some(found);
        true
    }
}

/// A length, as typed.
#[derive(Debug, Clone, Default, PartialEq)]
struct Length {
    text: String,
    /// Its place in [`UNITS`].
    unit: usize,
}

impl Length {
    fn inches(&self) -> Option<f64> {
        let inches = number(&self.text)? / UNITS[self.unit].1;
        (inches <= LONGEST).then_some(inches)
    }

    /// The same length in this unit.
    fn use_unit(&mut self, unit: usize) {
        let inches = number(&self.text).map(|length| length / UNITS[self.unit].1);
        self.unit = unit;
        if let Some(inches) = inches {
            self.text = rounded(inches * UNITS[unit].1);
        }
    }
}

fn rounded(length: f64) -> String {
    ((length * 100.0).round() / 100.0).to_string()
}

/// Which of the page scalings is picked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ScalingKind {
    #[default]
    Shrink,
    Fit,
    Size,
}

/// What is set in Print Setup.
#[derive(Debug, Clone, Default, PartialEq)]
struct Setup {
    /// The printer's name; `None` until there is one.
    printer: Option<String>,
    properties: Properties,
    paper: Paper,
    /// Whether the person picked the paper: if not, it is the printer's own.
    picked_paper: bool,
    source: Option<String>,
    landscape: bool,
    scaling: ScalingKind,
    height: Length,
    width: Length,
}

impl Setup {
    /// Make it fit the printers there are.
    fn settle(&mut self, printing: &Printing) {
        let printers = printing.printers();
        if printing.printer(self).is_none() {
            let first = printers.iter().find(|one| one.default).or(printers.first());
            self.printer = first.map(|one| one.name.clone());
        }
        let Some(printer) = printing.printer(self) else { return };
        let there = printer.papers.is_empty() || printer.papers.contains(&self.paper);
        if !self.picked_paper || !there {
            self.picked_paper = false;
            // Its own default can be one that is not known here: Letter then, when it has that.
            let letter = printer.papers.contains(&Paper::default()).then(Paper::default);
            let paper = printer.paper.clone().or(letter).or(printer.papers.first().cloned());
            self.paper = paper.unwrap_or_default();
        }
        if self.source.as_ref().is_some_and(|source| !printer.sources.contains(source)) {
            self.source = None;
        }
    }

    fn use_printer(&mut self, name: String, printing: &Printing) {
        if self.printer.as_ref() != Some(&name) {
            self.printer = Some(name);
            // They were that printer's.
            self.properties = Properties::default();
            self.settle(printing);
        }
    }

    fn layout(&self) -> Result<Layout, String> {
        let scaling = match self.scaling {
            ScalingKind::Shrink => Scaling::Shrink,
            ScalingKind::Fit => Scaling::Fit,
            ScalingKind::Size => {
                let size = self.width.inches().zip(self.height.inches());
                let (width, height) = size.ok_or(format!(
                    "Enter a height and a width above 0, and of {LONGEST} inches at most."
                ))?;
                Scaling::Size(Size::new(width, height))
            }
        };
        Ok(Layout { paper: self.paper.clone(), landscape: self.landscape, scaling })
    }
}

/// Which pages to print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Range {
    All,
    Pages,
    Current,
}

/// What is set in the Print window or the Print Setup window.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Form {
    /// It is the Print window.
    print: bool,
    setup: Setup,
    to_file: bool,
    range: Range,
    from: String,
    to: String,
    copies: String,
    collate: bool,
    /// How many pages there are.
    count: usize,
    /// The place of the current page, from 0.
    current: usize,
}

impl Form {
    fn new(app: &mut App, print: bool) -> Form {
        app.printing.look();
        let mut setup = app.printing.setup.clone();
        // Something to start from, until it is typed.
        let size = app.editor.page.size;
        for (length, side) in [(&mut setup.height, size.height), (&mut setup.width, size.width)] {
            if setup.scaling != ScalingKind::Size {
                length.text = rounded(side * UNITS[length.unit].1);
            }
        }
        let count = app.editor.page_count();
        Form {
            print,
            setup,
            to_file: false,
            range: Range::All,
            from: "1".to_string(),
            to: count.to_string(),
            copies: "1".to_string(),
            collate: true,
            count,
            current: app.editor.page_index(),
        }
    }

    /// The places of the pages to print, from 0.
    fn pages(&self) -> Result<std::ops::Range<usize>, String> {
        match self.range {
            Range::All => Ok(0..self.count),
            Range::Current => Ok(self.current..self.current + 1),
            Range::Pages => {
                let page = |text: &str| text.trim().parse().ok().filter(|page| *page >= 1);
                match page(&self.from).zip(page(&self.to)) {
                    Some((from, to)) if from <= to && to <= self.count => Ok(from - 1..to),
                    _ => Err(format!("Enter pages from 1 to {}, the first one first.", self.count)),
                }
            }
        }
    }

    fn copies(&self) -> Result<u32, String> {
        if self.to_file {
            // A file has the pages once.
            return Ok(1);
        }
        let copies = self.copies.trim().parse().ok();
        copies
            .filter(|copies| (1..=MOST_COPIES).contains(copies))
            .ok_or(format!("Enter a number of copies from 1 to {MOST_COPIES}."))
    }
}

/// One of the boxes of the three commands.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Step {
    /// Print or Print Setup.
    Window(Box<Form>),
    /// The printer's properties, over it.
    Properties(Box<Form>, Properties),
    /// The system's file window is open, to print to a file.
    PickFile(Box<Form>),
    /// Whether that file may be replaced.
    Replace(Box<Form>, PathBuf),
    /// The pages are being printed, to this printer or to a file.
    Working(Box<Form>, Option<String>),
    Preview(preview::Preview),
}

fn go(app: &mut App, step: Step) {
    open(app, PublishDialog::Print(step));
}

/// File > Print.
pub(super) fn print(app: &mut App) {
    let current = app.editor.page_index();
    print_from(app, current);
}

/// Open the Print window with this page, counted from 0, as the current one.
fn print_from(app: &mut App, current: usize) {
    if can_draw(app) {
        let form = Form { current, ..Form::new(app, true) };
        go(app, Step::Window(Box::new(form)));
    }
}

/// File > Print Setup.
pub(super) fn set_up(app: &mut App) {
    app.editor.end_drag();
    let form = Form::new(app, false);
    go(app, Step::Window(Box::new(form)));
}

/// File > Print Preview.
pub(super) fn preview(app: &mut App) {
    if can_draw(app) {
        app.printing.look();
        app.printing.pictures = preview::Pictures::default();
        let pages = app.editor.as_project().pages.iter().map(|one| one.page.size).collect();
        go(app, Step::Preview(preview::Preview::new(pages)));
    }
}

/// Say what is wrong, over the window it is wrong in.
fn refuse(app: &mut App, form: Box<Form>, wrong: &str) {
    let back = Dialog::Publish(PublishDialog::Print(Step::Window(form)));
    app.save.notice(wrong, Some(back));
}

/// OK in the window.
fn accept(app: &mut App, form: Box<Form>) {
    let checked = form.setup.layout().and_then(|_| {
        if form.print {
            form.pages()?;
            form.copies()?;
            if !form.to_file && form.setup.printer.is_none() {
                if app.printing.found.is_none() {
                    let text = "openscrap is still looking for printers. Try again in a moment.";
                    return Err(text.to_string());
                }
                return Err(
                    "There is no printer. Tick Print to file to make a PDF file.".to_string()
                );
            }
        }
        Ok(())
    });
    if let Err(wrong) = checked {
        return refuse(app, form, &wrong);
    }
    app.printing.setup = form.setup.clone();
    if !form.print {
        app.save.close();
    } else if form.to_file {
        let file = published_folder(app).join(format!("{} - Print.pdf", scrapbook(app)));
        browse(app, Wanted::PrintFile(&file));
        go(app, Step::PickFile(form));
    } else {
        start(app, form, None);
    }
}

/// Start printing, to this file or else to the printer.
fn start(app: &mut App, form: Box<Form>, file: Option<PathBuf>) {
    let asked = form.setup.layout().and_then(|layout| Ok((layout, form.pages()?, form.copies()?)));
    let (layout, range, copies) = match asked {
        Ok(asked) => asked,
        Err(wrong) => return refuse(app, form, &wrong),
    };
    let title = scrapbook(app);
    let printer = form.setup.printer.clone().filter(|_| file.is_none());
    let ticket = Ticket {
        printer: printer.clone().unwrap_or_default(),
        title: title.clone(),
        copies: if form.collate { copies } else { 1 },
        media: layout.paper.media.clone(),
        source: form.setup.source.clone(),
        properties: form.setup.properties,
    };
    let count = range.len();
    let pages = app.editor.as_project().pages.into_iter().map(|one| one.page);
    let pages = pages.skip(range.start).take(count).collect();
    let each = if form.collate { 1 } else { copies };
    let two_sided = app.printing.printer(&form.setup);
    let two_sided = two_sided.is_some_and(|one| one.prints_two_sided(&form.setup.properties));
    let job = PrintJob { title, pages, layout, each, two_sided };
    let system = app.printing.system.clone();
    let place = file.clone().unwrap_or_default();
    let started = start_work(app, count, place, move |gpu, images, progress| {
        let done = job.sheets(gpu, images, progress).and_then(|sheets| match &file {
            Some(file) => Ok(write_file(file, &sheets.pdf())?),
            None => system.send(&ticket, &sheets, progress),
        });
        (if done.is_ok() { count } else { 0 }, done)
    });
    if started {
        go(app, Step::Working(form, printer));
    }
}

/// Show the box and do what is answered. Returns whether something was.
pub(super) fn show(app: &mut App, ctx: &egui::Context, step: Step, fresh: bool) -> bool {
    if app.printing.take_found(ctx) {
        let mut setup = app.printing.setup.clone();
        setup.settle(&app.printing);
        app.printing.setup = setup;
    }
    match step {
        Step::Window(form) => show_window(app, ctx, form, fresh),
        Step::Properties(mut form, mut properties) => {
            windows::window(&app.printing, ctx, &mut form.clone(), false, false);
            let answer = windows::properties(ctx, &mut properties, fresh);
            match answer {
                Some(ok) => {
                    if ok {
                        form.setup.properties = properties;
                    }
                    go(app, Step::Window(form));
                }
                None => keep(app, Step::Properties(form, properties)),
            }
            answer.is_some()
        }
        Step::PickFile(form) => {
            let text = "Pick a place and a name in the file window.";
            let Some(picked) = wait_for_file(app, ctx, "Print to File", text, fresh) else {
                return false;
            };
            let is_pdf = |file: &PathBuf| {
                file.extension().is_some_and(|end| end.eq_ignore_ascii_case("pdf"))
            };
            match picked {
                None => go(app, Step::Window(form)),
                Some(file) if is_pdf(&file) => start(app, form, Some(file)),
                Some(mut file) => {
                    // Another ending stays in the name: what is made is a PDF. The file window did
                    // not ask about this name.
                    file.as_mut_os_string().push(".pdf");
                    if file.exists() {
                        go(app, Step::Replace(form, file));
                    } else {
                        start(app, form, Some(file));
                    }
                }
            }
            true
        }
        Step::Replace(form, file) => {
            match ask(ctx, &replace_question(&file), fresh) {
                Some(true) => start(app, form, Some(file)),
                Some(false) => go(app, Step::Window(form)),
                None => return false,
            }
            true
        }
        Step::Working(form, printer) => show_working(app, ctx, form, printer, fresh),
        Step::Preview(seen) => preview::show(app, ctx, seen, fresh),
    }
}

/// Keep the box that is open, as it is now.
fn keep(app: &mut App, step: Step) {
    app.save.keep(Dialog::Publish(PublishDialog::Print(step)));
}

fn show_window(app: &mut App, ctx: &egui::Context, mut form: Box<Form>, fresh: bool) -> bool {
    form.setup.settle(&app.printing);
    let answer = windows::window(&app.printing, ctx, &mut form, true, fresh);
    match answer {
        Some(windows::Answer::Ok) => accept(app, form),
        Some(windows::Answer::Cancel) => app.save.close(),
        Some(windows::Answer::Properties) => {
            let properties = form.setup.properties;
            go(app, Step::Properties(form, properties));
        }
        Some(windows::Answer::Help) | None => {
            keep(app, Step::Window(form));
            if answer.is_some() {
                help::open_topic(app, "Printing");
            }
        }
    }
    answer.is_some()
}

/// Show how far the printing is, and go on when it is over. Returns whether it is.
fn show_working(
    app: &mut App,
    ctx: &egui::Context,
    form: Box<Form>,
    printer: Option<String>,
    fresh: bool,
) -> bool {
    let polled = poll(app, ctx, "Printing", ("Printing", "the page"), fresh);
    let Some((place, _, result)) = polled else { return false };
    match result {
        Ok(()) => {
            let text = match printer {
                Some(printer) => format!("The pages were sent to the printer\n{printer}"),
                None => format!("The pages were printed to the file\n{}", place.display()),
            };
            open(app, PublishDialog::Printed(text));
        }
        // Nothing is printed, so there is nothing to tell.
        Err(PublishError::Stopped) => {}
        Err(PublishError::Failed(why)) => {
            refuse(app, form, &format!("The pages could not be printed.\n{why}"));
        }
    }
    true
}

/// The window as it stands, under one that is open over it.
pub(super) fn behind(app: &App, ctx: &egui::Context, step: &Step) {
    if let Step::Window(form) = step {
        windows::window(&app.printing, ctx, &mut form.clone(), false, false);
    }
}
