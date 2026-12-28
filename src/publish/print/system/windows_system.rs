//! Printing on Windows: its printers, their papers and trays, and the sheets drawn on them.
//!
//! What is asked and what is made of the answers is here. Windows itself is behind [`WindowsCalls`],
//! so that a stand-in can take its place. What is decided is in `research/printing.md`.

use std::fmt::Debug;

use image::RgbImage;

use super::{PrintSystem, Printer, Properties, Sides, Ticket};
use crate::model::Size;
use crate::publish::print::{MARGIN, Paper, Sheets};
use crate::publish::{Progress, PublishError};

#[cfg(windows)]
mod calls;
#[cfg(windows)]
pub use calls::Windows;

/// The tenths of a millimetre in an inch: Windows measures paper in them.
const TENTHS: f64 = 254.0;
/// The tray Windows calls "pick one yourself". The app has a choice of its own for that.
const ANY_TRAY: u16 = 7;
/// Windows' number for Letter.
const LETTER: u16 = 1;

/// A paper a printer takes, as Windows tells of it.
#[derive(Debug, Clone, PartialEq)]
pub struct ToldPaper {
    pub id: u16,
    pub name: String,
    /// Its width and height, in tenths of a millimetre.
    pub size: [i32; 2],
}

/// A printer, as Windows tells of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToldPrinter {
    pub driver: String,
    pub place: String,
    pub comment: String,
    /// Windows' bits for what it is doing and what is wrong with it.
    pub status: u32,
    /// Whether it is set to be used offline.
    pub offline: bool,
    pub papers: Vec<ToldPaper>,
    /// The paper it uses when none is asked for.
    pub paper: Option<u16>,
    pub trays: Vec<(u16, String)>,
    pub two_sided: bool,
    /// How many copies it can make by itself.
    pub most_copies: u32,
    /// Whether those can come one whole set after the other.
    pub collates: bool,
}

/// A paper to print on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskedPaper {
    /// One of the printer's own.
    Id(u16),
    /// One of this width and height, in tenths of a millimetre.
    Size([i16; 2]),
}

/// What Windows is asked to set on the printer.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub paper: AskedPaper,
    pub landscape: bool,
    /// Whole sets, one after the other.
    pub copies: u32,
    pub tray: Option<u16>,
    pub properties: Properties,
}

/// How a printer's dots lie on the paper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dots {
    /// Across and down.
    pub per_inch: [f64; 2],
    /// How many are cut off at the left and the top, where the printer cannot reach.
    pub cut: [f64; 2],
}

impl Dots {
    /// Where this place on the sheet (left, top, width, height, in inches) is, in the printer's dots.
    fn place(&self, [left, top, width, height]: [f64; 4]) -> [i32; 4] {
        let dot = |inches: f64, side: usize| {
            (inches * self.per_inch[side] - self.cut[side]).round() as i32
        };
        let (x, y) = (dot(left, 0), dot(top, 1));
        [x, y, dot(left + width, 0) - x, dot(top + height, 1) - y]
    }
}

/// Windows' own part of printing.
pub trait WindowsCalls: Debug + Send + Sync {
    /// The names of the printers.
    fn names(&self) -> Result<Vec<String>, String>;
    /// The name of the default one.
    fn default_name(&self) -> Option<String>;
    /// What there is to know of this one. It can take seconds.
    fn printer(&self, name: &str) -> Result<ToldPrinter, String>;
    /// Start printing something of this title.
    fn start(
        &self,
        printer: &str,
        title: &str,
        settings: &Settings,
    ) -> Result<Box<dyn Printout>, PublishError>;
}

/// Something being printed. Nothing more of it is printed when it is dropped before it is finished.
pub trait Printout {
    fn dots(&self) -> Dots;
    /// Print a side of the paper with this picture at this place in dots (left, top, width, height),
    /// or an empty one.
    fn side(&mut self, picture: Option<(&RgbImage, [i32; 4])>) -> Result<(), String>;
    fn finish(self: Box<Self>) -> Result<(), String>;
}

/// Printing through Windows.
#[derive(Debug, Clone, Default)]
pub struct WindowsPrinting<C> {
    pub calls: C,
}

impl<C: WindowsCalls> PrintSystem for WindowsPrinting<C> {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        let names = self.calls.names()?;
        let default = self.calls.default_name();
        // All at once: one on the network can take seconds to answer.
        Ok(std::thread::scope(|scope| {
            let ask = |name: String| {
                let default = default.as_ref() == Some(&name);
                scope.spawn(move || match self.calls.printer(&name) {
                    Ok(told) => printer_from(name, default, told),
                    // It is there, though it does not answer now.
                    Err(_) => {
                        let status = "Not available".to_string();
                        Printer { name, default, status, ..Printer::default() }
                    }
                })
            };
            let asked: Vec<_> = names.into_iter().map(ask).collect();
            asked.into_iter().filter_map(|one| one.join().ok()).collect()
        }))
    }

    fn send(
        &self,
        ticket: &Ticket,
        sheets: &Sheets,
        progress: &Progress,
    ) -> Result<(), PublishError> {
        let told = self.calls.printer(&ticket.printer)?;
        let mut settings = settings(ticket, sheets, &told)?;
        let mut order = sheets.order.clone();
        if ticket.copies > 1 && !(told.collates && told.most_copies >= ticket.copies) {
            settings.copies = 1;
            let two_sided = match ticket.properties.sides {
                Sides::PrinterDefault => told.two_sided,
                sides => sides != Sides::One,
            };
            order = repeated(&order, ticket.copies, two_sided);
        }
        if progress.stopped() {
            return Err(PublishError::Stopped);
        }
        let mut printout = self.calls.start(&ticket.printer, &ticket.title, &settings)?;
        let dots = printout.dots();
        // The picture unpacked last: the same page can come many times in a row.
        let mut last: Option<(usize, RgbImage)> = None;
        for shown in order {
            if progress.stopped() {
                return Err(PublishError::Stopped);
            }
            let Some((at, sheet)) = shown.and_then(|at| Some((at, sheets.sheets.get(at)?))) else {
                printout.side(None)?;
                continue;
            };
            let picture = match last.take() {
                Some((drawn, picture)) if drawn == at => picture,
                _ => {
                    let read = image::load_from_memory(&sheet.picture.jpeg);
                    read.map_err(|e| format!("A page could not be printed: {e}"))?.into_rgb8()
                }
            };
            printout.side(Some((&picture, dots.place(sheet.place))))?;
            last = Some((at, picture));
        }
        if progress.stopped() {
            return Err(PublishError::Stopped);
        }
        Ok(printout.finish()?)
    }
}

/// These sides as often as there are copies. On both sides of the paper, each copy starts on a new one.
fn repeated(order: &[Option<usize>], copies: u32, two_sided: bool) -> Vec<Option<usize>> {
    let mut all = Vec::new();
    for _ in 0..copies {
        if two_sided && all.len() % 2 == 1 {
            all.push(None);
        }
        all.extend_from_slice(order);
    }
    all
}

/// What Windows is asked for this ticket.
fn settings(ticket: &Ticket, sheets: &Sheets, told: &ToldPrinter) -> Result<Settings, String> {
    let its_own = |id: &u16| told.papers.iter().any(|paper| paper.id == *id);
    let paper = match ticket.media.parse().ok().filter(its_own) {
        Some(id) => AskedPaper::Id(id),
        // The printer did not tell which papers it takes, so the number, if it is one, is another
        // printer's.
        None => {
            let size = sheets.sheets.first().ok_or("There are no pages to print.")?.size;
            let turned = sheets.landscape;
            let (width, height) =
                if turned { (size.height, size.width) } else { (size.width, size.height) };
            AskedPaper::Size([width, height].map(|inches| (inches * TENTHS).round() as i16))
        }
    };
    let tray = match &ticket.source {
        None => None,
        Some(source) => {
            let there = told.trays.iter().find(|(_, name)| name == source);
            Some(there.ok_or(format!("The printer no longer has the paper source {source}."))?.0)
        }
    };
    let (copies, properties) = (ticket.copies, ticket.properties);
    Ok(Settings { paper, landscape: sheets.landscape, copies, tray, properties })
}

/// A printer from what Windows tells of it.
fn printer_from(name: String, default: bool, told: ToldPrinter) -> Printer {
    let status = status_text(told.status, told.offline).to_string();
    let paper = |id| told.papers.iter().find(|paper| Some(paper.id) == id).and_then(paper_from);
    // Its default can be one without a size: Letter then, when it has that.
    let paper = paper(told.paper).or_else(|| paper(Some(LETTER)));
    let mut sources: Vec<String> = Vec::new();
    for (id, tray) in told.trays {
        if id != ANY_TRAY && !tray.is_empty() && !sources.contains(&tray) {
            sources.push(tray);
        }
    }
    Printer {
        name,
        default,
        status,
        paper,
        papers: told.papers.iter().filter_map(paper_from).collect(),
        kind: told.driver,
        place: told.place,
        comment: told.comment,
        sources,
        two_sided: told.two_sided,
    }
}

/// A paper with its name on this printer; `None` when it has no size to print on.
fn paper_from(told: &ToldPaper) -> Option<Paper> {
    let [width, height] = told.size.map(|side| f64::from(side) / TENTHS);
    let fits = |side: f64| (1.0..=200.0).contains(&side);
    let borderless = told.name.to_lowercase().contains("borderless");
    (fits(width) && fits(height) && !told.name.is_empty()).then(|| Paper {
        name: told.name.clone(),
        media: told.id.to_string(),
        size: Size::new(width, height),
        margin: if borderless { 0.0 } else { MARGIN },
    })
}

/// What Windows' status bits say, the most pressing one first.
fn status_text(status: u32, offline: bool) -> &'static str {
    const SAID: [(u32, &str); 9] = [
        (0x0200_1080, "Offline"),
        (0x0000_0001, "Paused"),
        (0x0000_0008, "Paper jam"),
        (0x0000_0010, "Out of paper"),
        (0x0040_0000, "Door open"),
        (0x0004_0000, "Out of toner or ink"),
        (0x0010_0862, "Needs attention"),
        (0x0002_0000, "Low on toner or ink"),
        (0x0000_6700, "Printing"),
    ];
    if offline {
        return "Offline";
    }
    SAID.iter().find(|(bits, _)| status & bits != 0).map_or("Ready", |(_, said)| said)
}

#[cfg(test)]
mod tests {
    use super::{Dots, repeated, status_text};

    #[test]
    fn copies_start_on_a_new_paper() {
        let pages = [Some(0), Some(1), Some(2)];
        assert_eq!(repeated(&pages, 2, false), [pages, pages].concat());
        let two_sided = [&pages[..], &[None], &pages[..]].concat();
        assert_eq!(repeated(&pages, 2, true), two_sided);
        assert_eq!(repeated(&pages[..2], 2, true), [&pages[..2], &pages[..2]].concat());
    }

    #[test]
    fn places_are_counted_from_where_the_printer_can_reach() {
        let dots = Dots { per_inch: [600.0, 300.0], cut: [150.0, 50.0] };
        assert_eq!(dots.place([0.25, 1.0, 8.0, 2.0]), [0, 250, 4800, 600]);
        assert_eq!(dots.place([-1.0, 0.0, 1.0, 1.0]), [-750, -50, 600, 300]);
    }

    #[test]
    fn the_most_pressing_status_is_said() {
        assert_eq!(status_text(0, false), "Ready");
        assert_eq!(status_text(0, true), "Offline");
        assert_eq!(status_text(0x400, false), "Printing");
        assert_eq!(status_text(0x400 | 0x10, false), "Out of paper");
        assert_eq!(status_text(0x2, false), "Needs attention");
    }
}
