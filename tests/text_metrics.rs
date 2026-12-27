//! Text measured as the original measures it: the numbers its own new captions and ribbon text
//! carry (F15 with the default font, F18 with BuilderMarker; see `research/text-metrics.md`).

use std::path::Path;

use openscrap::text_metrics::{self, Extent, HEIGHT_SAMPLE};

const CAPTION: &str = "This is Caption Text";
const RIBBON: &str = "This is ribbon text";

/// The original's fonts, from the Wine prefix it was installed in (git-ignored `context/`).
fn add_the_originals_fonts() -> bool {
    let fonts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("context/wine-full/drive_c/windows/Fonts");
    text_metrics::add_font_folder(&fonts);
    fonts.is_dir()
}

fn sample(words: &str) -> String {
    format!("{words}{HEIGHT_SAMPLE}")
}

#[test]
fn the_default_font_measures_as_the_originals_under_wine_when_installed() {
    // Wine draws the default font (Arial) with Liberation Sans.
    let Some(caption) = text_metrics::measure(&sample(CAPTION), "", 700.0) else {
        eprintln!("neither Arial nor Liberation Sans on this machine: skipped");
        return;
    };
    // The original's caption: Baseheight 96, yFontAdjustment 23.
    assert_eq!((caption.height(), caption.below), (96.0, 23.0), "{caption:?}");
    // Any words: the bar and y set the height ("a" gave 96 and 23 too).
    let a = text_metrics::measure(&sample("a"), "", 700.0).unwrap();
    assert_eq!((a.height(), a.below), (96.0, 23.0), "{a:?}");
    // Ribbon text: 791 long at 100 px (527.33 at its 66.67), 95 high with the bar and y.
    let ribbon = text_metrics::measure(RIBBON, "", 400.0).unwrap();
    assert_eq!(ribbon.advance, 791.0, "{ribbon:?}");
    let high = text_metrics::measure(&sample(RIBBON), "", 400.0).unwrap();
    assert_eq!(high.height(), 95.0, "{high:?}");
}

#[test]
fn builder_marker_measures_as_the_originals_when_present() {
    if !add_the_originals_fonts() {
        eprintln!("context/wine-full not present: skipped");
        return;
    }
    if !text_metrics::has_fallback_font() {
        eprintln!(
            "no Tahoma, DejaVu Sans or Wine on this machine (BuilderMarker has no |): skipped"
        );
        return;
    }
    // No bold face: Wine thickens it, which the original's 104 and 25 include.
    let caption = text_metrics::measure(&sample(CAPTION), "BuilderMarker", 700.0).unwrap();
    assert_eq!((caption.height(), caption.below), (104.0, 25.0), "{caption:?}");
    // Ribbon text: 721 long at 100 px (480.67 at 66.67), 101 high with the bar and y.
    let ribbon = text_metrics::measure(RIBBON, "BuilderMarker", 400.0).unwrap();
    assert_eq!(ribbon.advance, 721.0, "{ribbon:?}");
    let high = text_metrics::measure(&sample(RIBBON), "BuilderMarker", 400.0).unwrap();
    assert_eq!(high.height(), 101.0, "{high:?}");
}

#[test]
fn a_font_not_on_this_machine_measures_nothing() {
    assert_eq!(text_metrics::measure("x", "No Such Font At All 12345", 400.0), None::<Extent>);
}
