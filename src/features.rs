//! Extras: features openscrap adds beyond the original (things Scrapbook MAX! 2 never had).
//!
//! Every extra is named in [`Extra::ALL`], with a short description. All are off by default. The user
//! turns one on in the settings file (a line `extras = remove-background, clipart-search`), or, for
//! testing, with the environment variable `OPENSCRAP_FEATURES=remove-background,clipart-search`. Both
//! sources add up. A name that is not a known extra is reported, never silently dropped.
//!
//! Every UI element an extra adds is drawn highlighted while the extra is on, so the user can tell new
//! behaviour from parity with the original. The UI asks [`Extras::highlight`] for that look; it is the
//! one place the look is decided.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The environment variable that turns extras on for testing: a comma-separated list of names.
pub const FEATURES_ENV: &str = "OPENSCRAP_FEATURES";

/// The settings-file key that lists the extras turned on.
pub const SETTINGS_KEY: &str = "extras";

/// One extra: a feature beyond the original. Add new ones here and to [`Extra::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Extra {
    /// Remove the background of an image (photo or embellishment).
    RemoveBackground,
    /// Search the built-in clipart (papers, embellishments, shapes) by word.
    ClipartSearch,
}

impl Extra {
    /// Every extra, in the order the settings screen lists them.
    pub const ALL: &'static [Extra] = &[Extra::RemoveBackground, Extra::ClipartSearch];

    /// The name used in the settings file and in `OPENSCRAP_FEATURES`.
    pub fn name(self) -> &'static str {
        match self {
            Extra::RemoveBackground => "remove-background",
            Extra::ClipartSearch => "clipart-search",
        }
    }

    /// A short description for the user.
    pub fn description(self) -> &'static str {
        match self {
            Extra::RemoveBackground => "Remove the background of an image, leaving the subject.",
            Extra::ClipartSearch => {
                "Search the built-in papers, embellishments and shapes by word."
            }
        }
    }

    /// The extra with this name (ignoring case and surrounding spaces), if there is one.
    pub fn from_name(name: &str) -> Option<Extra> {
        let name = name.trim();
        Extra::ALL.iter().copied().find(|e| e.name().eq_ignore_ascii_case(name))
    }
}

impl fmt::Display for Extra {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Where a name came from, so a report can point the user at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The settings file, at this line (1-based).
    Settings { line: usize },
    /// The `OPENSCRAP_FEATURES` environment variable.
    Env,
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Source::Settings { line } => write!(f, "settings file, line {line}"),
            Source::Env => f.write_str(FEATURES_ENV),
        }
    }
}

/// A name that is not a known extra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownExtra {
    /// The name as written.
    pub name: String,
    /// Where it was written.
    pub source: Source,
}

impl fmt::Display for UnknownExtra {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let known: Vec<&str> = Extra::ALL.iter().map(|e| e.name()).collect();
        write!(
            f,
            "unknown extra \"{}\" ({}); known extras: {}",
            self.name,
            self.source,
            known.join(", ")
        )
    }
}

/// How an element an extra adds is drawn while the extra is on: an accent outline and a badge.
/// Toolkit-neutral, so whichever UI draws it turns this into its own stroke and label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Highlight {
    /// The extra this element belongs to.
    pub extra: Extra,
    /// Outline colour, RGBA.
    pub outline: [u8; 4],
    /// Outline width in logical pixels.
    pub outline_width: u8,
    /// Badge text shown at the element's corner.
    pub badge: &'static str,
    /// Badge background colour, RGBA (the badge text is white).
    pub badge_fill: [u8; 4],
}

/// The accent colour of extras: a magenta, picked to stand apart from the original's UI. Checked
/// against the colours on the original's screens (see `research/ui-colours.md`): its hue is far from
/// the selected, grouped and pinned object outlines and the Windows highlight blue, an outline in it
/// stands out on the white page and the grey stage, and the badge's white text on it is readable
/// (contrast 4.5:1 or more).
pub const ACCENT: [u8; 4] = [0xb8, 0x24, 0xb0, 0xff];

/// The extras turned on for this user. Empty (all off) by default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extras {
    on: BTreeSet<Extra>,
    unknown: Vec<UnknownExtra>,
    problems: Vec<String>,
}

impl Extras {
    /// All extras off.
    pub fn none() -> Extras {
        Extras::default()
    }

    /// Read the settings file's text and the `OPENSCRAP_FEATURES` value (either may be absent).
    /// Names from both are turned on, and several `extras =` lines add up; unknown names are kept in
    /// [`Extras::unknown`].
    pub fn from_sources(settings: Option<&str>, env: Option<&str>) -> Extras {
        let mut out = Extras::none();
        if let Some(text) = settings {
            for (i, line) in text.lines().enumerate() {
                let line = line.split('#').next().unwrap_or("").trim();
                let Some((key, value)) = line.split_once('=') else { continue };
                if key.trim().eq_ignore_ascii_case(SETTINGS_KEY) {
                    out.add_list(value, Source::Settings { line: i + 1 });
                }
            }
        }
        if let Some(value) = env {
            out.add_list(value, Source::Env);
        }
        out
    }

    /// The extras for the running process: the user's settings file (see [`settings_path`]) and
    /// `OPENSCRAP_FEATURES`. See [`Extras::from_file_and_env`].
    pub fn for_user() -> Extras {
        Extras::from_file_and_env(settings_path().as_deref(), std::env::var_os(FEATURES_ENV))
    }

    /// Read a settings file and an `OPENSCRAP_FEATURES` value. A missing file means no extras from
    /// it; a file that exists but cannot be read, or a value that is not UTF-8, is reported in
    /// [`Extras::problems`], never ignored.
    pub fn from_file_and_env(settings: Option<&Path>, env: Option<OsString>) -> Extras {
        let mut problems = Vec::new();
        let text = match settings.map(|p| (p, std::fs::read_to_string(p))) {
            Some((_, Ok(text))) => Some(text),
            Some((_, Err(e))) if e.kind() == ErrorKind::NotFound => None,
            Some((p, Err(e))) => {
                problems.push(format!("cannot read settings file {}: {e}", p.display()));
                None
            }
            None => None,
        };
        let env = match env.map(OsString::into_string) {
            Some(Ok(v)) => Some(v),
            Some(Err(raw)) => {
                problems
                    .push(format!("{FEATURES_ENV} is not valid UTF-8: {}", raw.to_string_lossy()));
                None
            }
            None => None,
        };
        let mut out = Extras::from_sources(text.as_deref(), env.as_deref());
        out.problems = problems;
        out
    }

    /// Settings that could not be read (an unreadable file, a garbled environment variable). The
    /// app shows these to the user, beside [`Extras::unknown`].
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    fn add_list(&mut self, list: &str, source: Source) {
        for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            match Extra::from_name(name) {
                Some(extra) => {
                    self.on.insert(extra);
                }
                None => self.unknown.push(UnknownExtra { name: name.to_string(), source }),
            }
        }
    }

    /// Turn an extra on.
    pub fn turn_on(&mut self, extra: Extra) {
        self.on.insert(extra);
    }

    /// Whether this extra is on.
    pub fn is_on(&self, extra: Extra) -> bool {
        self.on.contains(&extra)
    }

    /// The extras turned on, in [`Extra::ALL`] order.
    pub fn on(&self) -> Vec<Extra> {
        Extra::ALL.iter().copied().filter(|e| self.is_on(*e)).collect()
    }

    /// Names that were asked for but are not known extras. The app shows these to the user.
    pub fn unknown(&self) -> &[UnknownExtra] {
        &self.unknown
    }

    /// The one helper every UI element an extra adds calls: how to draw it. `Some` while the extra is
    /// on (draw the outline and badge); `None` while it is off (the element is not shown at all).
    pub fn highlight(&self, extra: Extra) -> Option<Highlight> {
        self.is_on(extra).then_some(Highlight {
            extra,
            outline: ACCENT,
            outline_width: 2,
            badge: "Extra",
            badge_fill: ACCENT,
        })
    }
}

/// The user's settings file: `$XDG_CONFIG_HOME/openscrap/settings` or `~/.config/openscrap/settings`,
/// and on Windows `%APPDATA%\openscrap\settings`. `None` when no home folder is known.
pub fn settings_path() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).or_else(
            || {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|h| PathBuf::from(h).join(".config"))
            },
        )
    };
    base.map(|b| b.join("openscrap").join("settings"))
}
