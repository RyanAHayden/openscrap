//! The project file reader and writer: hand-written samples shaped like the
//! original's saved files (`tests/fixtures/project/`) are read, written back
//! and read again. The five project samples follow the ones saved from the
//! original (blank, paper scrap, photo, caption, embellishment); `template.sbm`
//! uses a template's older spellings and holds journal text, ribbon text and an
//! object type this reader does not know.

use std::path::{Path, PathBuf};

use openscrap::model::Rgba;
use openscrap::project::*;

const SAMPLES: [&str; 6] = ["blank", "paper", "photo", "text", "embel", "template"];

fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project").join(format!("{name}.sbm"))
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixture_path(name)).unwrap()
}

fn doc(name: &str) -> Document {
    Document::parse(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn picture(o: &Object) -> &Picture {
    match &o.body {
        ObjectBody::Picture(p) => p,
        other => panic!("not a picture: {other:?}"),
    }
}

#[test]
fn each_sample_reads_back_to_the_same_model() {
    for name in SAMPLES {
        let first = doc(name);
        let again =
            Document::parse(&first.to_bytes()).unwrap_or_else(|e| panic!("{name} again: {e}"));
        assert_eq!(first, again, "{name}");
    }
}

#[test]
fn each_sample_writes_back_byte_for_byte() {
    for name in SAMPLES {
        let bytes = doc(name).to_bytes();
        assert_eq!(
            String::from_utf8_lossy(&bytes),
            String::from_utf8_lossy(&fixture(name)),
            "{name}"
        );
    }
}

#[test]
fn a_new_blank_project_is_the_blank_sample() {
    let blank = Document::new_blank(r"C:\Scrapbooks\Templates\Blank.sm2t");
    assert_eq!(
        String::from_utf8(blank.to_bytes()).unwrap(),
        String::from_utf8(fixture("blank")).unwrap()
    );
}

#[test]
fn reads_and_writes_files() {
    let dir = std::env::temp_dir().join(format!("openscrap-project-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("copy.sbm");
    let d = Document::read(&fixture_path("embel")).unwrap();
    d.write(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), fixture("embel"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_blank_sample_has_one_empty_page() {
    let d = doc("blank");
    assert!(d.declaration);
    assert_eq!(d.product_version, "2.0.7.0");
    assert_eq!(d.product_id, PRODUCT_ID);
    assert_eq!(d.project_info.template_name, r"C:\Scrapbooks\Templates\Blank.sm2t");
    assert!(d.publish_locations.is_some());
    assert_eq!(d.master_pipeline_settings, Some(MasterPipelineSettings::default()));
    let [page] = d.pages.as_slice() else { panic!("one page") };
    assert_eq!((page.width, page.height), (1600.0, 1600.0));
    assert_eq!((page.size.width, page.size.height, page.size.resolution), (8.0, 8.0, 200.0));
    assert_eq!(page.background.color.rgba(), Some(Rgba::WHITE));
    assert!(page.shadow.enabled);
    assert_eq!(page.shadow.color.rgba(), Some(Rgba { r: 0, g: 0, b: 0, a: 0xbf }));
    assert!(!page.shadow_spelled_short);
    assert!(page.objects.is_empty());
}

#[test]
fn the_embellishment_sample_has_four_objects_back_to_front() {
    let d = doc("embel");
    let objects = &d.pages[0].objects;
    let names: Vec<&str> = objects.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(names, ["Paper Scrap1", "Photo1", "Caption1", "Embellishment1"]);
    let codes: Vec<i32> = objects.iter().map(|o| o.body.type_code()).collect();
    assert_eq!(codes, [3, 3, 1, 3]);

    let paper = picture(&objects[0]);
    assert_eq!(paper.image.kind, PictureKind::PaperScrap);
    assert_eq!(paper.image.file, r"AutoPlay\Images\red-check.jpg");
    assert_eq!(
        (paper.image.transforms.source_width, paper.image.transforms.source_height),
        (Some(64.0), Some(64.0))
    );
    assert!(!paper.image.transforms_spelled_short);
    assert_eq!(
        paper.image.eraser,
        Some(Eraser { apply: false, invert: false, file: String::new() })
    );
    assert_eq!(paper.image.eraser_transforms.as_ref().unwrap().bg_color, HexColour("0000".into()));
    assert_eq!(paper.image.eraser_transforms.as_ref().unwrap().bg_color.rgba(), None);
    assert_eq!(paper.adjust_color, AdjustColor::default());
    assert_eq!(paper.rectangle.points[3], Point { x: 2.143131898507868e-14, y: 800.0 });
    assert_eq!(paper.rectangle.settings.maintain_aspect_ratio, Some(true));
    assert_eq!(paper.rectangle.segments.closed, Some(true));

    assert_eq!(picture(&objects[1]).image.kind, PictureKind::Photo);
    assert_eq!(picture(&objects[3]).image.kind, PictureKind::Embellishment);
    assert_eq!(picture(&objects[3]).image.file, r"AutoPlay\Images\gold star.png");

    let ObjectBody::Caption(c) = &objects[2].body else { panic!("caption") };
    assert_eq!(c.text, "Summer 2026");
    assert_eq!(
        c.font,
        Font {
            typeface: String::new(),
            height: 100.0,
            width: 0.0,
            weight: 700,
            italic: false,
            underline: false,
            strikeout: false,
            charset: Some(1)
        }
    );
    assert_eq!(c.top.points, [Point { x: 0.0, y: 0.0 }, Point { x: 512.0, y: 0.0 }]);
    assert_eq!(c.bottom.points[1], Point { x: 512.0, y: 96.0 });
    assert_eq!(c.top.segments.closed, None);
    assert_eq!(c.settings.maintain_aspect_ratio, None);
    assert_eq!(c.fill.color_one.rgba(), Some(Rgba::BLACK));
    assert!(!c.outline.visible);
}

#[test]
fn the_template_spelling_is_read_and_kept() {
    let d = doc("template");
    assert!(!d.declaration);
    assert!(d.project_info.lowercase_tags);
    assert!(d.project_info.shuffle_music);
    assert_eq!(d.project_info.tags, "Garden, Spring");
    assert!(d.publish_locations.is_none());
    assert!(d.master_pipeline_settings.is_none());
    let page = &d.pages[0];
    assert!(page.shadow_spelled_short);
    assert_eq!(page.shadow.distance, 12.0);
    assert_eq!(page.background.image_file, r"AutoPlay\Images\garden bg.jpg");
    assert!(page.background.show_image);

    let frame = picture(&page.objects[0]);
    assert!(frame.image.transforms_spelled_short);
    assert_eq!(frame.image.eraser, None);
    assert_eq!(frame.image.eraser_transforms, None);
    assert_eq!(frame.image.file, "");
    assert!(frame.image.apply_shape);
    assert!(frame.image.transforms.flip_y);
    assert_eq!(frame.image.transforms.zoom, 1.25);
    assert_eq!(frame.image.transforms.offset_x, -12.5);

    let ribbon = &page.objects[1];
    assert!(ribbon.locked && ribbon.pinned && !ribbon.global_shadow_enabled);
    let ObjectBody::RibbonText(r) = &ribbon.body else { panic!("ribbon text") };
    assert_eq!(r.text, "In the garden");
    assert_eq!(r.dist_below_path, -3.0);
    assert_eq!(r.font.charset, None);
    assert_eq!(r.curve.points.len(), 3);
    assert!(r.shadow.enabled);

    let ObjectBody::JournalText(j) = &page.objects[2].body else { panic!("journal text") };
    assert_eq!(j.text, "We planted tomatoes & beans. The rain came <late> this year.");
    assert_eq!(j.align, 0.5);
    assert_eq!(j.line_spacing, 1.2);
    assert_eq!(j.rectangle.points.len(), 4);
    assert_eq!(j.font.height, 69.44444444444444);
    let extra: Vec<&str> = page.objects[2].extra.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(extra, ["OutlinePipeline"], "unknown children of a known kind are kept");
    assert!(page.objects[1].extra.is_empty());
    assert_eq!(
        frame.image.transforms.source_width, None,
        "the oldest templates have no SourceWidth"
    );

    let group = &page.objects[3];
    assert_eq!(group.body.type_code(), 30);
    let ObjectBody::Group(g) = &group.body else { panic!("group") };
    assert_eq!(g.rectangle.points[2], Point { x: 140.0, y: 230.0 });
    let names: Vec<&str> = g.objects.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(names, ["Embellishment1", "Group2"], "objects in a group, back to front");
    let leaf = picture(&g.objects[0]);
    assert_eq!(leaf.image.transforms.crop_matrix.sx, -1.0);
    assert!(leaf.image.transforms.crop_matrix.shy.is_sign_negative(), "-0 is kept");
    let ObjectBody::Group(inner) = &g.objects[1].body else { panic!("group in a group") };
    assert!(inner.objects.is_empty());

    let ObjectBody::Other { type_code, children } = &page.objects[4].body else { panic!("other") };
    assert_eq!(*type_code, 99);
    let names: Vec<&str> = children.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Members", "Note"]);
    assert_eq!(children[0].attributes, [("Count".to_string(), "2".to_string())]);
    assert_eq!(children[1].text, "made-up kind, to test that unknown objects are kept");
}

#[test]
fn numbers_are_written_like_the_original() {
    assert_eq!(number(1600.0), "1600");
    assert_eq!(number(0.0), "0");
    assert_eq!(number(-3.0), "-3");
    assert_eq!(number(0.05), "0.05");
    assert_eq!(number(1.01), "1.01");
    assert_eq!(number(7.06858347057703), "7.06858347057703");
    assert_eq!(number(4.286263797015737e-14), "4.286263797015737e-014");
    assert_eq!(number(-1.066433084276739e-14), "-1.066433084276739e-014");
    assert_eq!(number(399.9999999999999), "399.9999999999999");
    assert_eq!(number(2.572916666666667), "2.572916666666667");
    assert_eq!(number(1e20), "1e+020");
    assert_eq!(number(0.0001), "0.0001");
    assert_eq!(number(0.00001), "1e-005");
    assert_eq!(number(123456.0), "123456");
    assert_eq!(number(-0.5), "-0.5");
    // The original's C library rounds twice (to 17 digits, then 16): ...3368|46 prints as ...3369.
    assert_eq!(number(562.6184538653368), "562.6184538653369");
    // 16 digits do not hold this one; 17 are written so it reads back the same.
    let v = 0.1 + 0.2;
    assert_eq!(number(v).parse::<f64>().unwrap(), v);
}

#[test]
fn text_with_markup_and_non_latin1_characters_survives() {
    let mut d = doc("text");
    let ObjectBody::Caption(c) = &mut d.pages[0].objects[2].body else { panic!("caption") };
    c.text = "Tom & \"Jo\" <3\nline two\tcafé Ω".into();
    let bytes = d.to_bytes();
    let line = String::from_utf8_lossy(&bytes)
        .lines()
        .find(|l| l.starts_with("<InteractiveStretchableText"))
        .unwrap()
        .to_string();
    assert!(
        line.contains("Text=\"Tom &amp; &quot;Jo&quot; &lt;3&#10;line two&#9;caf\u{FFFD} &#937;\""),
        "{line}"
    );
    assert!(bytes.contains(&0xE9), "é is one ISO-8859-1 byte");
    assert_eq!(Document::parse(&bytes).unwrap(), d);
}

#[test]
fn journal_text_lines_end_with_crlf() {
    let mut d = doc("template");
    let ObjectBody::JournalText(j) = &mut d.pages[0].objects[2].body else {
        panic!("journal text")
    };
    j.text = "first\nsecond".into();
    let bytes = d.to_bytes();
    assert!(String::from_utf8_lossy(&bytes).contains("<Text>first\r\nsecond</Text>\r\n"));
    assert_eq!(Document::parse(&bytes).unwrap(), d);
}

#[test]
fn errors_name_what_is_wrong() {
    let e = Document::parse(b"<Something/>").unwrap_err();
    assert!(matches!(e, ProjectError::NotAProject { .. }), "{e}");
    assert!(e.to_string().starts_with("not a scrapbook project (.sbm)"), "{e}");
    assert!(Document::parse(b"<DocumentData>").is_err());
    let e = Document::parse(b"<DocumentData><Page/></DocumentData>").unwrap_err();
    assert!(e.to_string().contains("ProjectInfo"), "{e}");

    let bytes = fixture("photo");
    let text: String = bytes.iter().map(|&b| b as char).collect();
    let e = Document::parse_str(&text.replace("Locked=\"0\"", "Locked=\"maybe\"")).unwrap_err();
    assert!(matches!(&e, ProjectError::BadValue { attribute, .. } if attribute == "Locked"), "{e}");
    let e = Document::parse_str(&text.replace("<AdjustColor ", "<AdjustColour ")).unwrap_err();
    assert!(e.to_string().contains("AdjustColor"), "{e}");
}

#[test]
fn hex_colours_convert() {
    let c = Rgba { r: 0x12, g: 0xab, b: 0x00, a: 0xff };
    assert_eq!(HexColour::from_rgba(c).0, "12ab00ff");
    assert_eq!(HexColour::from_rgba(c).rgba(), Some(c));
    assert_eq!(HexColour("zz000000".into()).rgba(), None);
}

/// The original's own saved samples, when this machine has them (git-ignored
/// `context/dumps/r2/`, made in R2): each reads, writes back byte for byte, and
/// a new blank project equals `s-blank` apart from its TemplateName.
#[test]
fn the_originals_saved_samples_when_present() {
    let dumps = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r2");
    if !dumps.is_dir() {
        eprintln!("skipped: {} is not on this machine", dumps.display());
        return;
    }
    for name in ["s-blank", "s-paper", "s-photo", "s-text", "s-embel"] {
        let path = dumps.join(name).join(format!("{name}.sbm"));
        let Ok(bytes) = std::fs::read(&path) else {
            eprintln!("skipped: {}", path.display());
            continue;
        };
        let d = Document::parse(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            String::from_utf8_lossy(&d.to_bytes()),
            String::from_utf8_lossy(&bytes),
            "{name}"
        );
        if name == "s-blank" {
            let fresh = Document::new_blank(&d.project_info.template_name);
            assert_eq!(fresh.to_bytes(), bytes);
        }
    }
}

/// Projects saved by the original in R12 (caption, journal text and ribbon text
/// with markup characters; a group with a shaped, flipped and cropped photo;
/// several pages), copied to git-ignored `context/dumps/f8/` when present:
/// each reads and writes back byte for byte.
#[test]
fn the_originals_text_group_and_pages_samples_when_present() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f8");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("skipped: {} is not on this machine", dir.display());
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("sbm") {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        let d = Document::parse(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let latin1 = |b: &[u8]| b.iter().map(|&c| c as char).collect::<String>();
        assert_same_lines(&latin1(&d.to_bytes()), &latin1(&bytes), &path.display().to_string());
    }
}

/// The page data of the original's shipped templates, when the install is on
/// this machine (git-ignored `context/wine-full`): each reads and writes back
/// byte for byte, older spellings and all.
#[test]
fn the_originals_templates_when_present() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0/Templates");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("skipped: {} is not on this machine", dir.display());
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("sm2t") {
            continue;
        }
        let xml = openscrap::template::Template::open(&path).unwrap().pages_xml().unwrap();
        let d = Document::parse_str(&xml).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_same_lines(&d.to_xml(), &xml, &path.display().to_string());
    }
}

/// Fails with the first line that differs (the files are too long to print whole).
fn assert_same_lines(written: &str, original: &str, what: &str) {
    let w: Vec<&str> = written.split("\r\n").collect();
    let o: Vec<&str> = original.split("\r\n").collect();
    for (i, (a, b)) in w.iter().zip(&o).enumerate() {
        assert_eq!(a, b, "{what}: line {}", i + 1);
    }
    assert_eq!(w.len(), o.len(), "{what}: line count");
}
