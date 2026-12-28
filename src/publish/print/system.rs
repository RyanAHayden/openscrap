//! The system's printing: which printers there are, and handing them the sheets. It is CUPS, through
//! its own programs `lpstat`, `lpoptions` and `lp`; on Windows it is [`windows_system`].

use std::fmt::Debug;
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::{Paper, Sheets};
use crate::publish::{Progress, PublishError};

pub mod windows_system;

/// Said when there is nothing to print with.
const NO_SYSTEM: &str = "No printing system (CUPS) was found on this computer.";

/// A printer, as the printing system tells of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Printer {
    pub name: String,
    /// Whether it is the one used when none is picked.
    pub default: bool,
    pub status: String,
    /// Its make and model.
    pub kind: String,
    /// Where it stands.
    pub place: String,
    pub comment: String,
    /// The papers it takes that are known here; none when it does not tell.
    pub papers: Vec<Paper>,
    /// The one of them it uses when none is asked for.
    pub paper: Option<Paper>,
    /// Its paper trays.
    pub sources: Vec<String>,
    /// Whether it prints on both sides when nothing is asked.
    pub two_sided: bool,
}

impl Printer {
    /// Whether it prints on both sides with these properties.
    pub fn prints_two_sided(&self, properties: &Properties) -> bool {
        match properties.sides {
            Sides::PrinterDefault => self.two_sided,
            Sides::One => false,
            Sides::LongEdge | Sides::ShortEdge => true,
        }
    }
}

/// On which sides of the paper to print.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sides {
    #[default]
    PrinterDefault,
    One,
    LongEdge,
    ShortEdge,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Colour {
    #[default]
    PrinterDefault,
    Colour,
    Grey,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Quality {
    #[default]
    PrinterDefault,
    Draft,
    Normal,
    Best,
}

/// What is asked of the printer itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Properties {
    pub sides: Sides,
    pub colour: Colour,
    pub quality: Quality,
}

/// What a printer is asked to do with the sheets.
#[derive(Debug, Clone, PartialEq)]
pub struct Ticket {
    pub printer: String,
    pub title: String,
    /// How often to print all the sheets, one after the other.
    pub copies: u32,
    /// The printing system's name for the paper.
    pub media: String,
    /// The paper tray; the printer picks one when there is none.
    pub source: Option<String>,
    pub properties: Properties,
}

/// A way to print.
pub trait PrintSystem: Debug + Send + Sync {
    /// The printers there are; why there are none when that is known.
    fn printers(&self) -> Result<Vec<Printer>, String>;
    /// Print these sheets.
    fn send(
        &self,
        ticket: &Ticket,
        sheets: &Sheets,
        progress: &Progress,
    ) -> Result<(), PublishError>;
}

/// No printers at all.
#[derive(Debug, Clone, Copy)]
pub struct NoPrinting;

impl PrintSystem for NoPrinting {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        Ok(Vec::new())
    }

    fn send(&self, _: &Ticket, _: &Sheets, _: &Progress) -> Result<(), PublishError> {
        Err(PublishError::Failed(NO_SYSTEM.to_string()))
    }
}

/// CUPS.
#[derive(Debug, Clone, Default)]
pub struct Cups {
    /// The folder its programs are in; the system finds them when it is empty.
    pub programs: PathBuf,
}

impl Cups {
    fn program(&self, name: &str) -> Command {
        let mut command = Command::new(self.programs.join(name));
        // What they say is read, so it is to be in English.
        command.env("LC_ALL", "C.UTF-8");
        command
    }

    /// What this program says.
    fn ask(&self, name: &str, args: &[&str]) -> Result<String, String> {
        let said = self.program(name).args(args).stdin(Stdio::null()).output();
        let said = said.map_err(|e| not_run(name, &e))?;
        Ok(String::from_utf8_lossy(&said.stdout).into_owned())
    }

    fn printer(&self, name: &str, default: bool) -> Printer {
        let told = self.ask("lpoptions", &["-p", name]).unwrap_or_default();
        let choices = self.ask("lpoptions", &["-p", name, "-l"]).unwrap_or_default();
        printer_from(name, default, &told, &choices)
    }
}

fn not_run(name: &str, error: &std::io::Error) -> String {
    match error.kind() {
        ErrorKind::NotFound => NO_SYSTEM.to_string(),
        _ => format!("{name}: {error}"),
    }
}

impl PrintSystem for Cups {
    fn printers(&self) -> Result<Vec<Printer>, String> {
        let names = self.ask("lpstat", &["-e"])?;
        let default = self.ask("lpstat", &["-d"])?;
        let default = default.trim().rsplit_once(": ").map_or("", |(_, name)| name);
        // All at once: one on the network can take seconds to answer.
        Ok(std::thread::scope(|scope| {
            let asked: Vec<_> = names
                .lines()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(|name| scope.spawn(move || self.printer(name, name == default)))
                .collect();
            asked.into_iter().filter_map(|one| one.join().ok()).collect()
        }))
    }

    fn send(
        &self,
        ticket: &Ticket,
        sheets: &Sheets,
        progress: &Progress,
    ) -> Result<(), PublishError> {
        let pdf = sheets.pdf();
        let mut command = self.program("lp");
        command.args(lp_args(ticket));
        command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
        let mut lp = command.spawn().map_err(|e| not_run("lp", &e))?;
        let (input, errors) = (lp.stdin.take(), lp.stderr.take());
        // Not on this thread: it may not take the file while something is wrong.
        let given = std::thread::spawn(move || input.map_or(Ok(()), |mut to| to.write_all(&pdf)));
        let said = std::thread::spawn(move || {
            let mut said = String::new();
            let _ = errors.map(|mut from| from.read_to_string(&mut said));
            said
        });
        let ended = loop {
            match lp.try_wait().map_err(|e| format!("lp: {e}"))? {
                Some(ended) => break ended,
                None if progress.stopped() => {
                    let _ = lp.kill();
                    let _ = lp.wait();
                    return Err(PublishError::Stopped);
                }
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        };
        let given = given.join().is_ok_and(|given| given.is_ok());
        if ended.success() && given {
            return Ok(());
        }
        let said = said.join().unwrap_or_default();
        let said = said.trim();
        let why =
            if said.is_empty() { "The printing system did not take the pages." } else { said };
        Err(PublishError::Failed(why.to_string()))
    }
}

/// What `lp` is told. The file itself comes after, on its input.
pub fn lp_args(ticket: &Ticket) -> Vec<String> {
    let mut args = Vec::new();
    let mut add = |name: &str, value: &str| args.extend([name.to_string(), value.to_string()]);
    add("-d", &ticket.printer);
    add("-t", &ticket.title);
    add("-n", &ticket.copies.to_string());
    let mut option = |name: &str, value: &str| add("-o", &format!("{name}={value}"));
    option("media", &ticket.media);
    // The sheets are laid out already.
    option("print-scaling", "none");
    if ticket.copies > 1 {
        // The first is an older name, which some printers' filters still go by.
        option("collate", "true");
        option("multiple-document-handling", "separate-documents-collated-copies");
    }
    if let Some(source) = &ticket.source {
        option("InputSlot", source);
    }
    let Properties { sides, colour, quality } = ticket.properties;
    match sides {
        Sides::PrinterDefault => {}
        Sides::One => option("sides", "one-sided"),
        Sides::LongEdge => option("sides", "two-sided-long-edge"),
        Sides::ShortEdge => option("sides", "two-sided-short-edge"),
    }
    match colour {
        Colour::PrinterDefault => {}
        Colour::Colour => option("print-color-mode", "color"),
        Colour::Grey => option("print-color-mode", "monochrome"),
    }
    match quality {
        Quality::PrinterDefault => {}
        Quality::Draft => option("print-quality", "3"),
        Quality::Normal => option("print-quality", "4"),
        Quality::Best => option("print-quality", "5"),
    }
    args
}

/// A printer from what `lpoptions` tells of it, and what `lpoptions -l` lists.
pub fn printer_from(name: &str, default: bool, told: &str, choices: &str) -> Printer {
    let told = options(told);
    let value = |key: &str| {
        told.iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    };
    let status = match value("printer-state").as_str() {
        "3" => "Ready",
        "4" => "Printing",
        "5" => "Stopped",
        // One on the network that was not used yet.
        _ => "Available",
    };
    let (sizes, size) = choices_of(choices, "PageSize");
    let (sources, _) = choices_of(choices, "InputSlot");
    let (_, duplex) = choices_of(choices, "Duplex");
    let two_sided = match value("sides").as_str() {
        "" => duplex.is_some_and(|set| set != "None"),
        sides => sides.starts_with("two-sided"),
    };
    Printer {
        two_sided,
        name: name.to_string(),
        default,
        status: status.to_string(),
        kind: value("printer-make-and-model"),
        place: value("printer-location"),
        comment: value("printer-info"),
        papers: sizes.iter().filter_map(|size| Paper::of(size)).collect(),
        paper: size.and_then(|size| Paper::of(&size)),
        sources,
    }
}

/// The choices of one option in `PageSize/Media Size: A4 *Letter`, and the one that is set.
fn choices_of(text: &str, option: &str) -> (Vec<String>, Option<String>) {
    let line = text.lines().find_map(|line| {
        let (name, choices) = line.split_once(':')?;
        (name.split('/').next() == Some(option)).then_some(choices)
    });
    let (mut all, mut set) = (Vec::new(), None);
    for choice in line.unwrap_or_default().split_whitespace() {
        let plain = choice.trim_start_matches('*').to_string();
        if choice.starts_with('*') {
            set = Some(plain.clone());
        }
        all.push(plain);
    }
    (all, set)
}

/// The names and values in `a=1 b='two words' c`.
fn options(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut letters = text.trim().chars().peekable();
    while letters.peek().is_some() {
        let (mut one, mut quote) = (String::new(), None);
        while let Some(letter) = letters.next() {
            match letter {
                '\\' => one.extend(letters.next()),
                '\'' | '"' if quote.is_none() => quote = Some(letter),
                _ if quote == Some(letter) => quote = None,
                _ if letter.is_whitespace() && quote.is_none() => break,
                _ => one.push(letter),
            }
        }
        let (name, value) = one.split_once('=').unwrap_or((&one, ""));
        if !name.is_empty() {
            found.push((name.to_string(), value.to_string()));
        }
    }
    found
}
