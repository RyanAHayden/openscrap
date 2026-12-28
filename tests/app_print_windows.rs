//! Printing on Windows: what is read of its printers, and what they are sent. What is decided is in
//! research/printing.md.
//!
//! Nothing here reaches a real printer: Windows has a stand-in, which runs on every system. Only
//! `windows_prints_on_the_printer_named_for_it` asks Windows itself, when it is given a printer.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use image::codecs::jpeg::JpegEncoder;
use image::{Rgb, RgbImage};
use openscrap::model::Size;
use openscrap::publish::pdf::{Picture, Sheet};
use openscrap::publish::print::Sheets;
use openscrap::publish::print::system::windows_system::{
    AskedPaper, Dots, Printout, Settings, ToldPaper, ToldPrinter, WindowsCalls, WindowsPrinting,
};
use openscrap::publish::print::system::{Colour, PrintSystem, Properties, Quality, Sides, Ticket};
use openscrap::publish::{Progress, PublishError};

const RED: [u8; 3] = [200, 30, 30];
const BLUE: [u8; 3] = [30, 60, 200];

/// A side of the paper: the colour in the picture's middle and its place in dots, or nothing.
type Side = Option<([u8; 3], [i32; 4])>;

/// What was printed: on which printer, its title, what was set, and the sides.
#[derive(Debug, Clone, PartialEq)]
struct Printed {
    printer: String,
    title: String,
    settings: Settings,
    sides: Vec<Side>,
}

/// Windows, with the printers Office (the default one), Old, Away and Odd. Away does not answer.
#[derive(Debug, Clone, Default)]
struct StandIn {
    printed: Arc<Mutex<Vec<Printed>>>,
    /// How many sides were taken, also of what was not finished.
    sides: Arc<AtomicU32>,
    /// Told to stop when the first side is taken.
    stop: Option<Progress>,
}

fn office() -> ToldPrinter {
    let paper = |id, name: &str, size| ToldPaper { id, name: name.to_string(), size };
    ToldPrinter {
        driver: "Office Jet 9".to_string(),
        place: "Up stairs".to_string(),
        comment: "Ann's printer".to_string(),
        papers: vec![
            paper(1, "Letter", [2159, 2794]),
            paper(9, "A4", [2100, 2970]),
            paper(300, "4x6in. Borderless", [1016, 1524]),
            paper(256, "Custom", [0, 0]),
        ],
        paper: Some(9),
        trays: vec![(7, "Automatically Select".to_string()), (260, "Tray 2".to_string())],
        two_sided: true,
        most_copies: 99,
        collates: true,
        ..ToldPrinter::default()
    }
}

impl WindowsCalls for StandIn {
    fn names(&self) -> Result<Vec<String>, String> {
        Ok(["Old", "Office", "Away", "Odd"].map(str::to_string).to_vec())
    }

    fn default_name(&self) -> Option<String> {
        Some("Office".to_string())
    }

    fn printer(&self, name: &str) -> Result<ToldPrinter, String> {
        match name {
            "Office" => Ok(office()),
            "Odd" => Ok(ToldPrinter { paper: Some(256), ..office() }),
            "Old" => Ok(ToldPrinter { status: 0x10, most_copies: 1, ..ToldPrinter::default() }),
            _ => Err(format!("{name} does not answer.")),
        }
    }

    fn start(
        &self,
        printer: &str,
        title: &str,
        settings: &Settings,
    ) -> Result<Box<dyn Printout>, PublishError> {
        let printed = Printed {
            printer: printer.to_string(),
            title: title.to_string(),
            settings: settings.clone(),
            sides: Vec::new(),
        };
        Ok(Box::new(Printing { windows: self.clone(), printed }))
    }
}

struct Printing {
    windows: StandIn,
    printed: Printed,
}

impl Printout for Printing {
    fn dots(&self) -> Dots {
        Dots { per_inch: [600.0, 600.0], cut: [100.0, 50.0] }
    }

    fn side(&mut self, picture: Option<(&RgbImage, [i32; 4])>) -> Result<(), String> {
        let middle =
            |picture: &RgbImage| picture.get_pixel(picture.width() / 2, picture.height() / 2).0;
        self.printed.sides.push(picture.map(|(picture, place)| (middle(picture), place)));
        self.windows.sides.fetch_add(1, Ordering::Relaxed);
        if let Some(progress) = &self.windows.stop {
            progress.stop();
        }
        Ok(())
    }

    fn finish(self: Box<Self>) -> Result<(), String> {
        self.windows.printed.lock().unwrap().push(self.printed);
        Ok(())
    }
}

/// Letter sheets with a picture of 8 by 8 inches, one for each colour.
fn sheets(colours: &[[u8; 3]]) -> Sheets {
    let sheet = |colour: &[u8; 3]| {
        let mut jpeg = Vec::new();
        let picture = RgbImage::from_pixel(41, 41, Rgb(*colour));
        JpegEncoder::new_with_quality(&mut jpeg, 95).encode_image(&picture).unwrap();
        let picture = Picture { jpeg, size: (41, 41) };
        Sheet { size: Size::new(8.5, 11.0), place: [0.25, 1.5, 8.0, 8.0], picture }
    };
    Sheets {
        title: "Trip".to_string(),
        landscape: false,
        sheets: colours.iter().map(sheet).collect(),
        order: (0..colours.len()).map(Some).collect(),
    }
}

fn ticket(printer: &str, media: &str) -> Ticket {
    Ticket {
        printer: printer.to_string(),
        title: "Trip".to_string(),
        copies: 1,
        media: media.to_string(),
        source: None,
        properties: Properties::default(),
    }
}

/// What the stand-in printed for this ticket.
fn printed(ticket: &Ticket, sheets: &Sheets) -> Printed {
    let system = WindowsPrinting { calls: StandIn::default() };
    system.send(ticket, sheets, &Progress::default()).unwrap();
    let mut printed = system.calls.printed.lock().unwrap();
    assert_eq!(printed.len(), 1);
    printed.remove(0)
}

/// The colours of the sides: R, B, or - for an empty one.
fn colours(printed: &Printed) -> String {
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 4);
    let one = |side: &Side| match side {
        None => '-',
        Some((colour, _)) if near(*colour, RED) => 'R',
        Some((colour, _)) if near(*colour, BLUE) => 'B',
        Some(_) => '?',
    };
    printed.sides.iter().map(one).collect()
}

#[test]
fn printers_are_read_with_their_papers_and_trays() {
    let system = WindowsPrinting { calls: StandIn::default() };
    let printers = system.printers().unwrap();
    let names: Vec<_> = printers.iter().map(|one| (one.name.as_str(), one.default)).collect();
    assert_eq!(names, [("Old", false), ("Office", true), ("Away", false), ("Odd", false)]);
    let statuses: Vec<_> = printers.iter().map(|one| one.status.as_str()).collect();
    assert_eq!(statuses, ["Out of paper", "Ready", "Not available", "Ready"]);

    let office = &printers[1];
    let told = [&office.kind, &office.place, &office.comment];
    assert_eq!(told, ["Office Jet 9", "Up stairs", "Ann's printer"]);
    let papers: Vec<_> =
        office.papers.iter().map(|one| (one.name.as_str(), one.media.as_str())).collect();
    let known = [("Letter", "1"), ("A4", "9"), ("4x6in. Borderless", "300")];
    assert_eq!(papers, known, "those with a size");
    assert_eq!(office.papers[0].size, Size::new(8.5, 11.0));
    assert_eq!(office.papers[2].size, Size::new(4.0, 6.0));
    assert_eq!((office.papers[0].margin, office.papers[2].margin), (0.25, 0.0));
    assert_eq!(office.paper.as_ref().unwrap().name, "A4");
    assert_eq!(office.sources, ["Tray 2"], "the app has its own Automatically Select");
    assert!(office.two_sided);
    assert_eq!(printers[3].paper.as_ref().unwrap().name, "Letter", "its default has no size");
}

#[test]
fn sheets_are_sent_with_what_was_asked() {
    let properties =
        Properties { sides: Sides::ShortEdge, colour: Colour::Grey, quality: Quality::Best };
    let source = Some("Tray 2".to_string());
    let asked = Ticket { copies: 3, source, properties, ..ticket("Office", "1") };
    let sheets = Sheets { landscape: true, ..sheets(&[RED, BLUE]) };
    let printed = printed(&asked, &sheets);
    assert_eq!((printed.printer.as_str(), printed.title.as_str()), ("Office", "Trip"));
    let settings = Settings {
        paper: AskedPaper::Id(1),
        landscape: true,
        copies: 3,
        tray: Some(260),
        properties,
    };
    assert_eq!(printed.settings, settings);
    assert_eq!(colours(&printed), "RB", "the printer makes the copies");
    // At 600 dots an inch, from where the printer can reach.
    assert_eq!(printed.sides[0].unwrap().1, [50, 850, 4800, 4800]);
}

#[test]
fn a_printer_that_makes_no_copies_is_sent_each() {
    let two_sided = Properties { sides: Sides::LongEdge, ..Properties::default() };
    let once = Ticket { copies: 2, ..ticket("Old", "Letter") };
    let printed_once = printed(&once, &sheets(&[RED, BLUE]));
    assert_eq!(printed_once.settings.copies, 1);
    assert_eq!(colours(&printed_once), "RBRB");
    let twice = Ticket { properties: two_sided, ..once };
    assert_eq!(colours(&printed(&twice, &sheets(&[RED]))), "R-R", "each on its own paper");
}

#[test]
fn copies_not_collated_and_empty_sides_keep_their_order() {
    let order = vec![Some(0), Some(0), None, Some(1)];
    let sheets = Sheets { order, ..sheets(&[RED, BLUE]) };
    assert_eq!(colours(&printed(&ticket("Office", "1"), &sheets)), "RR-B");
}

#[test]
fn a_paper_the_printer_does_not_list_is_asked_by_its_size() {
    let letter = AskedPaper::Size([2159, 2794]);
    let upright = sheets(&[RED]);
    assert_eq!(printed(&ticket("Old", "Letter"), &upright).settings.paper, letter);
    // Another printer's number, picked before this printer was.
    assert_eq!(printed(&ticket("Old", "300"), &upright).settings.paper, letter);
    let mut turned = Sheets { landscape: true, ..upright };
    turned.sheets[0].size = Size::new(11.0, 8.5);
    assert_eq!(printed(&ticket("Old", "300"), &turned).settings.paper, letter, "upright");
}

#[test]
fn what_cannot_be_printed_is_said_and_nothing_starts() {
    let system = WindowsPrinting { calls: StandIn::default() };
    let gone = Ticket { source: Some("Tray 9".to_string()), ..ticket("Office", "1") };
    for (ticket, said) in [
        (gone, "The printer no longer has the paper source Tray 9."),
        (ticket("Away", "1"), "Away does not answer."),
    ] {
        let failed = system.send(&ticket, &sheets(&[RED]), &Progress::default());
        assert_eq!(failed, Err(PublishError::Failed(said.to_string())));
    }
    assert_eq!(system.calls.sides.load(Ordering::Relaxed), 0);
}

#[test]
fn cancel_leaves_the_printout_unfinished() {
    let progress = Progress::default();
    let calls = StandIn { stop: Some(progress.clone()), ..StandIn::default() };
    let system = WindowsPrinting { calls };
    let stopped = system.send(&ticket("Office", "1"), &sheets(&[RED, BLUE]), &progress);
    assert_eq!(stopped, Err(PublishError::Stopped));
    assert_eq!(system.calls.sides.load(Ordering::Relaxed), 1, "no more after the first");
    assert!(system.calls.printed.lock().unwrap().is_empty());
}

/// Windows' own printing, on the printer `OPENSCRAP_TEST_PRINTER` names. Name only one that makes a
/// file, never a real one. See research/printing.md.
#[cfg(windows)]
#[test]
fn windows_prints_on_the_printer_named_for_it() {
    use openscrap::publish::print::system::windows_system::Windows;
    let Ok(name) = std::env::var("OPENSCRAP_TEST_PRINTER") else { return };
    let system = WindowsPrinting { calls: Windows };
    let printers = system.printers().unwrap();
    println!("{printers:#?}");
    let printer = printers.iter().find(|one| one.name == name).expect("it is listed");
    assert_eq!(printer.kind, "Microsoft Print To PDF", "never a real printer");
    let letter = printer.papers.iter().find(|one| one.size == Size::new(8.5, 11.0));
    let media = &letter.expect("it takes Letter").media;
    let landscape = std::env::var_os("OPENSCRAP_TEST_LANDSCAPE").is_some();
    let mut sheets = Sheets { landscape, ..sheets(&[RED, BLUE]) };
    // Blue at the left of the top, so that a picture turned over is seen.
    let marked =
        RgbImage::from_fn(400, 400, |x, y| Rgb(if x < 200 && y < 100 { BLUE } else { RED }));
    let jpeg = &mut sheets.sheets[0].picture.jpeg;
    jpeg.clear();
    JpegEncoder::new_with_quality(jpeg, 95).encode_image(&marked).unwrap();
    if landscape {
        for sheet in &mut sheets.sheets {
            (sheet.size, sheet.place) = (Size::new(11.0, 8.5), [1.0, 0.5, 9.0, 4.0]);
        }
    }
    let ticket = Ticket { copies: 2, ..ticket(&name, media) };
    system.send(&ticket, &sheets, &Progress::default()).unwrap();
}
