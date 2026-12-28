use openscrap::features::{ACCENT, Extra, Extras, Source};

#[test]
fn all_off_by_default() {
    for extras in [Extras::none(), Extras::default(), Extras::from_sources(None, None)] {
        for &extra in Extra::ALL {
            assert!(!extras.is_on(extra), "{extra} is on by default");
            assert_eq!(extras.highlight(extra), None);
        }
        assert!(extras.on().is_empty());
        assert!(extras.unknown().is_empty());
    }
}

#[test]
fn every_extra_has_a_name_and_a_description() {
    let names: Vec<&str> = Extra::ALL.iter().map(|e| e.name()).collect();
    assert_eq!(names, ["remove-background", "dark-mode"]);
    for &extra in Extra::ALL {
        assert!(!extra.description().is_empty());
        assert_eq!(Extra::from_name(extra.name()), Some(extra));
    }
}

#[test]
fn env_turns_one_on() {
    let extras = Extras::from_sources(None, Some("remove-background"));
    assert!(extras.is_on(Extra::RemoveBackground));
    assert!(extras.unknown().is_empty());
}

#[test]
fn env_takes_a_comma_list_with_spaces_and_case() {
    let extras = Extras::from_sources(None, Some(" Remove-Background , remove-background,"));
    assert_eq!(extras.on(), [Extra::RemoveBackground]);
    assert!(extras.unknown().is_empty());
}

#[test]
fn settings_turn_one_on() {
    let text = "# my settings\nother = 1\nextras = remove-background  # trying it\n";
    let extras = Extras::from_sources(Some(text), None);
    assert_eq!(extras.on(), [Extra::RemoveBackground]);
    assert!(extras.unknown().is_empty());
}

#[test]
fn settings_and_env_add_up() {
    for (settings, env) in
        [("remove-background", "magic-wand"), ("magic-wand", "remove-background")]
    {
        let extras = Extras::from_sources(Some(&format!("extras = {settings}")), Some(env));
        assert_eq!(extras.on(), [Extra::RemoveBackground]);
        assert_eq!(extras.unknown().len(), 1);
    }
}

/// The `clipart-search` extra is gone (Clipart Search is part of the standard app): a settings file
/// that still names it is told so.
#[test]
fn the_removed_clipart_search_extra_is_reported_as_unknown() {
    let extras = Extras::from_sources(Some("extras = clipart-search, remove-background"), None);
    assert_eq!(extras.on(), [Extra::RemoveBackground]);
    assert_eq!(extras.unknown().len(), 1);
    assert_eq!(extras.unknown()[0].name, "clipart-search");
}

#[test]
fn commented_out_line_turns_nothing_on() {
    let extras = Extras::from_sources(Some("# extras = remove-background"), None);
    assert!(extras.on().is_empty());
}

#[test]
fn unknown_names_are_reported_not_ignored() {
    let extras = Extras::from_sources(
        Some("extras = remove-background\nextras = magic-wand"),
        Some("remove-backgroud,remove-background"),
    );
    assert_eq!(extras.on(), [Extra::RemoveBackground]);
    let unknown = extras.unknown();
    assert_eq!(unknown.len(), 2);
    assert_eq!(unknown[0].name, "magic-wand");
    assert_eq!(unknown[0].source, Source::Settings { line: 2 });
    assert_eq!(unknown[1].name, "remove-backgroud");
    assert_eq!(unknown[1].source, Source::Env);
    let message = unknown[1].to_string();
    assert!(message.contains("remove-backgroud"), "{message}");
    assert!(message.contains("OPENSCRAP_FEATURES"), "{message}");
    assert!(message.contains("remove-background"), "lists the known extras: {message}");
}

#[test]
fn highlight_only_when_on() {
    let mut extras = Extras::none();
    assert_eq!(extras.highlight(Extra::RemoveBackground), None);
    extras.turn_on(Extra::RemoveBackground);
    let h = extras.highlight(Extra::RemoveBackground).expect("highlighted when on");
    assert_eq!(h.extra, Extra::RemoveBackground);
    assert_eq!(h.outline, ACCENT);
    assert!(h.outline_width > 0);
    assert!(!h.badge.is_empty());
}

fn scratch_dir(name: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("features").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn settings_file_on_disk_turns_one_on() {
    let file = scratch_dir("on_disk").join("settings");
    std::fs::write(&file, "extras = remove-background\n").unwrap();
    let extras = Extras::from_file_and_env(Some(&file), None);
    assert_eq!(extras.on(), [Extra::RemoveBackground]);
    assert!(extras.problems().is_empty());
}

#[test]
fn env_value_turns_one_on_with_file() {
    let missing = scratch_dir("missing").join("no-such-settings");
    let extras = Extras::from_file_and_env(Some(&missing), Some("remove-background".into()));
    assert_eq!(extras.on(), [Extra::RemoveBackground]);
    assert!(extras.problems().is_empty(), "a missing file is not a problem");
}

#[test]
fn unreadable_settings_file_is_reported() {
    // A folder where the file should be: it exists but cannot be read as text.
    let dir = scratch_dir("unreadable");
    let extras = Extras::from_file_and_env(Some(&dir), None);
    assert!(extras.on().is_empty());
    assert_eq!(extras.problems().len(), 1, "{:?}", extras.problems());
}

#[cfg(unix)]
#[test]
fn non_utf8_env_is_reported() {
    use std::os::unix::ffi::OsStringExt;
    let raw = std::ffi::OsString::from_vec(vec![b'c', 0xff, b'x']);
    let extras = Extras::from_file_and_env(None, Some(raw));
    assert!(extras.on().is_empty());
    assert_eq!(extras.problems().len(), 1);
    assert!(extras.problems()[0].contains("OPENSCRAP_FEATURES"));
}

// T6: the accent colour against the colours of the original's editor screens (sampled from its
// Preferences > Environment defaults and its dialogs; see research/ui-colours.md).

const ORIGINAL_SELECTED: [u8; 3] = [152, 176, 192];
const ORIGINAL_GROUPED: [u8; 3] = [76, 137, 22];
const ORIGINAL_PINNED: [u8; 3] = [130, 57, 71];
const ORIGINAL_STAGE: [u8; 3] = [220, 220, 220];
const WINDOWS_HIGHLIGHT: [u8; 3] = [48, 150, 250];
const PAGE_WHITE: [u8; 3] = [255, 255, 255];

fn hue(c: [u8; 3]) -> f64 {
    let [r, g, b] = c.map(|v| v as f64 / 255.0);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if max == r {
        (g - b) / d
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0).rem_euclid(360.0)
}

fn hue_gap(a: [u8; 3], b: [u8; 3]) -> f64 {
    let d = (hue(a) - hue(b)).abs();
    d.min(360.0 - d)
}

fn luminance(c: [u8; 3]) -> f64 {
    let lin = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn accent_rgb() -> [u8; 3] {
    [ACCENT[0], ACCENT[1], ACCENT[2]]
}

#[test]
fn accent_hue_differs_from_the_originals_outline_colours() {
    for (name, c) in [
        ("selected", ORIGINAL_SELECTED),
        ("grouped", ORIGINAL_GROUPED),
        ("pinned", ORIGINAL_PINNED),
        ("windows highlight", WINDOWS_HIGHLIGHT),
    ] {
        let gap = hue_gap(accent_rgb(), c);
        assert!(
            gap >= 40.0,
            "accent hue is only {gap:.1} degrees from the original's {name} colour"
        );
    }
}

#[test]
fn accent_outline_stands_out_on_page_and_stage() {
    for (name, c) in [("white page", PAGE_WHITE), ("grey stage", ORIGINAL_STAGE)] {
        let k = contrast(accent_rgb(), c);
        assert!(k >= 3.0, "accent outline contrast on the {name} is {k:.2}, under 3:1");
    }
}

#[test]
fn badge_text_is_readable_on_the_accent() {
    let k = contrast(accent_rgb(), PAGE_WHITE);
    assert!(k >= 4.5, "white badge text on the accent has contrast {k:.2}, under 4.5:1");
}
