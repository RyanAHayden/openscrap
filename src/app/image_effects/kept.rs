//! The settings each effect was last used with, kept in a file of their own beside the settings
//! file: a line `effect: setting = value` for each one that is not at its default.

use std::fs;
use std::path::{Path, PathBuf};

use super::table::{EFFECTS, Kind, colour_of, colour_value};
use crate::app::save::replace_file;

/// What each effect is set to, in the order of the table.
pub(super) type Settings = Vec<Vec<i32>>;

/// What the picture effects keep from one use to the next.
#[derive(Debug, Clone)]
pub struct Effects {
    pub(super) settings: Settings,
    file: Option<PathBuf>,
    /// Where new pictures wait while the scrapbook has no folder.
    pub(in crate::app) waiting: PathBuf,
    /// The chance in the effects that have some.
    pub(super) noise: crate::effects::more::NoiseSource,
}

impl Default for Effects {
    fn default() -> Effects {
        let waiting = format!("{}-effects-{}", crate::NAME, std::process::id());
        Effects {
            settings: defaults(),
            file: None,
            waiting: std::env::temp_dir().join(waiting),
            noise: Default::default(),
        }
    }
}

fn defaults() -> Settings {
    EFFECTS.iter().map(|effect| effect.defaults()).collect()
}

impl Effects {
    /// With the settings in this file, which later ones are kept in. One that is not there, or a
    /// line that says nothing of use, leaves the defaults.
    pub fn kept_in(file: PathBuf) -> Effects {
        let settings = fs::read_to_string(&file).map_or_else(|_| defaults(), |t| from_text(&t));
        Effects { settings, file: Some(file), ..Effects::default() }
    }

    /// An effect was used with these settings: they are there the next time.
    pub(super) fn used(&mut self, effect: usize, values: &[i32]) {
        let fields = &EFFECTS[effect].fields;
        let kept = fields.iter().zip(values);
        let kept = kept.map(|(field, value)| if field.remembered { *value } else { field.default });
        let kept: Vec<i32> = kept.collect();
        if self.settings[effect] == kept {
            return;
        }
        self.settings[effect] = kept;
        // They are only a convenience: a file that cannot be written is no reason to stop.
        if let Some(Err(why)) = self.file.as_ref().map(|file| write(file, &self.settings)) {
            eprintln!("the effects' settings could not be kept: {why}");
        }
    }
}

fn write(file: &Path, settings: &Settings) -> std::io::Result<()> {
    fs::create_dir_all(file.parent().unwrap_or(Path::new("")))?;
    replace_file(file, to_text(settings).as_bytes())
}

fn to_text(settings: &Settings) -> String {
    let mut text = String::new();
    for (effect, values) in EFFECTS.iter().zip(settings) {
        for (field, &value) in effect.fields.iter().zip(values) {
            if value != field.default {
                let word = match &field.kind {
                    Kind::Number(..) | Kind::Between(..) => value.to_string(),
                    Kind::Tick => if value == 1 { "yes" } else { "no" }.to_string(),
                    Kind::List(names) => names[value as usize].to_string(),
                    Kind::Colour => colour_of(value).map(|part| part.to_string()).join(", "),
                };
                text.push_str(&format!("{}: {} = {word}\n", effect.name, field.name));
            }
        }
    }
    text
}

fn from_text(text: &str) -> Settings {
    let mut settings = defaults();
    for line in text.lines() {
        let Some((name, word)) = line.split_once('=') else { continue };
        let Some((name, setting)) = name.split_once(':') else { continue };
        let effect = EFFECTS.iter().position(|effect| effect.name == name.trim());
        let Some(effect) = effect else { continue };
        let fields = &EFFECTS[effect].fields;
        let Some(at) = fields.iter().position(|field| field.name == setting.trim()) else {
            continue;
        };
        if let Some(value) = value(&fields[at].kind, word.trim()) {
            settings[effect][at] = value;
        }
    }
    settings
}

/// The value this word is for. `None` when the setting cannot have it.
fn value(kind: &Kind, word: &str) -> Option<i32> {
    let value = match kind {
        Kind::Number(..) | Kind::Between(..) => word.parse().ok()?,
        Kind::Tick => ["no", "yes"].iter().position(|one| *one == word)? as i32,
        Kind::List(names) => names.iter().position(|one| *one == word)? as i32,
        Kind::Colour => {
            let parts: Vec<u8> = word.split(',').flat_map(|part| part.trim().parse()).collect();
            colour_value(parts.try_into().ok()?)
        }
    };
    kind.takes(value).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_is_kept() {
        let mut settings = defaults();
        for (effect, values) in EFFECTS.iter().zip(&mut settings) {
            for (field, value) in effect.fields.iter().zip(values) {
                let other = [*value + 1, *value - 1].into_iter().find(|one| field.kind.takes(*one));
                *value = other.unwrap();
            }
        }
        assert_eq!(from_text(&to_text(&settings)), settings);
        assert_eq!(to_text(&defaults()), "");
    }

    #[test]
    fn what_cannot_be_used_leaves_the_default() {
        let text = "Blur: Filter size = 900\nBlur: Intensity = 20\nGauze: Mode = Blue\nNo: a = 1\n\
                    Sepia: Tint color = 1, 2\nHalftone: Smooth dots = maybe\nnothing\n";
        let mut expected = defaults();
        expected[0][1] = 20;
        assert_eq!(from_text(text), expected);
    }

    #[test]
    fn the_defaults_can_be_set() {
        for effect in EFFECTS.iter() {
            for field in &effect.fields {
                assert!(field.kind.takes(field.default), "{}: {}", effect.name, field.name);
            }
        }
    }
}
