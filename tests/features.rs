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
fn seeded_with_remove_background_and_clipart_search() {
    let names: Vec<&str> = Extra::ALL.iter().map(|e| e.name()).collect();
    assert_eq!(names, ["remove-background", "clipart-search"]);
    for &extra in Extra::ALL {
        assert!(!extra.description().is_empty());
        assert_eq!(Extra::from_name(extra.name()), Some(extra));
    }
}

#[test]
fn env_turns_one_on() {
    let extras = Extras::from_sources(None, Some("clipart-search"));
    assert!(extras.is_on(Extra::ClipartSearch));
    assert!(!extras.is_on(Extra::RemoveBackground));
    assert!(extras.unknown().is_empty());
}

#[test]
fn env_takes_a_comma_list_with_spaces_and_case() {
    let extras = Extras::from_sources(None, Some(" Remove-Background , clipart-search,"));
    assert_eq!(extras.on(), [Extra::RemoveBackground, Extra::ClipartSearch]);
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
    let extras = Extras::from_sources(Some("extras = remove-background"), Some("clipart-search"));
    assert_eq!(extras.on(), [Extra::RemoveBackground, Extra::ClipartSearch]);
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
        Some("clipart-serch,clipart-search"),
    );
    assert_eq!(extras.on(), [Extra::RemoveBackground, Extra::ClipartSearch]);
    let unknown = extras.unknown();
    assert_eq!(unknown.len(), 2);
    assert_eq!(unknown[0].name, "magic-wand");
    assert_eq!(unknown[0].source, Source::Settings { line: 2 });
    assert_eq!(unknown[1].name, "clipart-serch");
    assert_eq!(unknown[1].source, Source::Env);
    let message = unknown[1].to_string();
    assert!(message.contains("clipart-serch"), "{message}");
    assert!(message.contains("OPENSCRAP_FEATURES"), "{message}");
    assert!(message.contains("clipart-search"), "lists the known extras: {message}");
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
    assert_eq!(extras.highlight(Extra::ClipartSearch), None);
}
