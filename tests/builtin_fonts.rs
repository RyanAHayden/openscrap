//! The fonts openscrap comes with (`assets/Fonts`): each file loads, is named as a text item names
//! it, has its licence beside it, and is what text in that font is drawn with.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use openscrap::page_render::{TextLayouts, windows_family_names};
use parley::{Alignment, PositionedLayoutItem};
use skrifa::{FontRef, MetadataProvider};

/// Every bundled family, the start of its files' names, and whether it has a bold face.
const FAMILIES: [(&str, &str, bool); 15] = [
    ("Abril Fatface", "AbrilFatface", false),
    ("Amatic SC", "AmaticSC", true),
    ("Bubblegum Sans", "BubblegumSans", false),
    ("Cabin Sketch", "CabinSketch", true),
    ("Chewy", "Chewy", false),
    ("Courier Prime", "CourierPrime", true),
    ("Crimson Text", "CrimsonText", true),
    ("Great Vibes", "GreatVibes", false),
    ("Lato", "Lato", true),
    ("Pacifico", "Pacifico", false),
    ("Patrick Hand", "PatrickHand", false),
    ("Permanent Marker", "PermanentMarker", false),
    ("Sacramento", "Sacramento", false),
    ("Satisfy", "Satisfy", false),
    ("Special Elite", "SpecialElite", false),
];

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

fn font_files() -> Vec<PathBuf> {
    let entries = fs::read_dir(assets().join("Fonts")).unwrap();
    let mut files: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    files.retain(|f| f.extension().is_some_and(|e| e == "ttf" || e == "otf"));
    files.sort();
    files
}

fn file_name(path: &Path) -> &str {
    path.file_name().unwrap().to_str().unwrap()
}

/// `Lato` of `Lato-Bold.ttf`.
fn start_of(path: &Path) -> &str {
    file_name(path).split('-').next().unwrap()
}

#[test]
fn the_font_folder_gives_every_family() {
    let names = TextLayouts::new().add_font_folder(&assets().join("Fonts"));
    assert_eq!(names, FAMILIES.map(|(family, ..)| family.to_string()));
    // The way the fonts of a content folder are added.
    assert_eq!(TextLayouts::new().add_fonts_for_root(&assets()), names);
}

#[test]
fn every_file_loads_under_its_familys_name() {
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("builtin-fonts-{}", std::process::id()));
    let mut starts = BTreeSet::new();
    for file in font_files() {
        let name = file_name(&file);
        let start = start_of(&file);
        let (family, ..) = FAMILIES
            .into_iter()
            .find(|(_, s, _)| *s == start)
            .unwrap_or_else(|| panic!("{name} is of no family listed here"));
        starts.insert(start.to_string());
        // In a folder of its own, as a folder passes over a file it cannot read.
        let alone = scratch.join(name);
        fs::create_dir_all(&alone).unwrap();
        fs::copy(&file, alone.join(name)).unwrap();
        let names = TextLayouts::new().add_font_folder(&alone);
        assert_eq!(names, [family], "{name}");
        // The original names fonts by their Windows family name.
        let data = fs::read(&file).unwrap();
        assert_eq!(windows_family_names(&data), [family], "{name}");
        let font = FontRef::new(&data).unwrap();
        // Text is measured and drawn at a font's default weight only.
        assert!(font.axes().is_empty(), "{name} is a variable font");
        let missing: String = (' '..='~')
            .chain("éñü‘’“”".chars())
            .filter(|c| font.charmap().map(*c).is_none())
            .collect();
        assert!(missing.is_empty(), "{name} lacks {missing:?}");
    }
    let _ = fs::remove_dir_all(&scratch);
    assert_eq!(starts.len(), FAMILIES.len(), "a family has no file: {starts:?}");
}

#[test]
fn every_family_has_its_licence() {
    let folder = assets().join("Fonts");
    for (family, start, _) in FAMILIES {
        let ofl = fs::read_to_string(folder.join(format!("{start}-OFL.txt")));
        let apache = fs::read_to_string(folder.join(format!("{start}-LICENSE.txt")));
        match (ofl, apache) {
            (Ok(text), Err(_)) => {
                assert!(text.contains("SIL OPEN FONT LICENSE Version 1.1"), "{family}");
                assert!(text.starts_with("Copyright"), "{family}: whose font it is");
            }
            (Err(_), Ok(text)) => {
                assert!(
                    text.contains("Apache License") && text.contains("Version 2.0"),
                    "{family}"
                );
            }
            _ => panic!("{family} needs one licence, {start}-OFL.txt or {start}-LICENSE.txt"),
        }
    }
}

#[test]
fn text_is_laid_out_in_the_bundled_files() {
    let mut layouts = TextLayouts::new();
    layouts.add_font_folder(&assets().join("Fonts"));
    let mut check = |family: &str, bold: bool, file: String| {
        let data = fs::read(assets().join("Fonts").join(&file)).unwrap();
        let layout =
            layouts.layout("Summer 2026", family, 24.0, bold, None, None, Alignment::Start);
        let mut runs = 0;
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(run) = item {
                    runs += 1;
                    assert!(run.run().font().data.data() == data, "{family} is not from {file}");
                }
            }
        }
        assert!(runs > 0, "{family}");
    };
    for (family, start, has_bold) in FAMILIES {
        check(family, false, format!("{start}-Regular.ttf"));
        if has_bold {
            check(family, true, format!("{start}-Bold.ttf"));
        }
    }
}
