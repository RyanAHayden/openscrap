//! How a text's letters look: fill, transparency, outline, shadow, font style, alignment, spacing,
//! and a ribbon's smoothness, connected ends and overlap modes: drawn, saved and read back as the
//! original does (`research/text-look.md`). The last test compares whole pages with the original's
//! own exports, where they are on this machine.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use image::{Rgba as Px, RgbaImage};
use openscrap::model::{
    ItemId, ItemKind, OverlapMode, Page, Placement, Rgba, Shadow, ShadowStyle, Size, TextAlign,
    TextFill, TextItem, TextKind, TextOutline, TextStyle,
};
use openscrap::page_render::{Gpu, Images, render_page, smooth_ribbon_path, sources, text_ink};
use openscrap::project::{Document, ObjectBody};
use openscrap::project_model::{LoadedPage, ProjectPages};

/// A GPU for vello, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make
/// that a failure instead of a skip.
fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(g) => Some(g),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

/// The tests' pages are at 100 pixels per inch.
const PPI: f64 = 100.0;
const RED: Rgba = Rgba { r: 255, g: 0, b: 0, a: 255 };
const BLUE: Rgba = Rgba { r: 0, g: 0, b: 255, a: 255 };

/// An install with one font of ours, the same on every machine.
///
/// The font is put there once, before any test looks, and left alone when it is there already:
/// a folder listed while a file in it is being replaced can come out empty, and the text would
/// then be measured in another font of this machine.
fn fonts() -> PathBuf {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    let make = || {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("text-look");
        let file = root.join("Fonts").join("Ubuntu.ttf");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let font = epaint_default_fonts::UBUNTU_LIGHT;
        if std::fs::read(&file).is_ok_and(|there| there == font) {
            return root;
        }
        // Written aside first: another run of these tests never sees half a font.
        let mine = root.join(format!("{}.part", std::process::id()));
        std::fs::write(&mine, font).unwrap();
        std::fs::rename(&mine, &file).unwrap();
        root
    };
    ROOT.get_or_init(make).clone()
}

fn images() -> Images {
    let mut images = Images::new();
    images.add_root(fonts());
    images
}

fn text(kind: TextKind, words: &str, points: f64, style: TextStyle) -> TextItem {
    TextItem { kind, style, colour: RED, ..TextItem::new(words, "Ubuntu", points) }
}

/// The text in a box 4 x 1 inches at (1, 1) of a white 6 x 3 inch page.
fn page(text: TextItem) -> (Page, ItemId) {
    let mut page = Page::new(Size::new(6.0, 3.0));
    let id = page.add(ItemKind::Text(text), Placement::new(1.0, 1.0, 4.0, 1.0));
    (page, id)
}

fn draw(gpu: &mut Gpu, text: TextItem) -> RgbaImage {
    render_page(gpu, &page(text).0, &mut images(), PPI).unwrap()
}

/// The box round the letters, in the page's pixels: left, top, right, bottom.
fn ink(text: TextItem) -> [f64; 4] {
    let (page, id) = page(text);
    let item = page.get(id).unwrap();
    let ItemKind::Text(text) = &item.kind else { unreachable!() };
    let [from, to] = text_ink(&item.placement, text, &images()).unwrap();
    [from.0, from.1, to.0, to.1].map(|v| v * PPI)
}

/// The box round the drawn pixels `is` picks.
fn seen(image: &RgbaImage, is: impl Fn([u8; 4]) -> bool) -> Option<[u32; 4]> {
    image.enumerate_pixels().filter(|(_, _, p)| is(p.0)).fold(None, |all, (x, y, _)| {
        let [a, b, c, d] = all.unwrap_or([x, y, x, y]);
        Some([a.min(x), b.min(y), c.max(x), d.max(y)])
    })
}

fn near(a: [u8; 4], b: [u8; 3]) -> bool {
    (0..3).all(|i| a[i].abs_diff(b[i]) <= 6)
}

/// A solid block of a letter to look at colours in: `|` stretched over the whole box.
fn bar(style: TextStyle) -> TextItem {
    text(TextKind::Caption, "|", 36.0, style)
}

#[test]
fn a_blend_runs_from_the_first_colour_down_to_the_second() {
    let Some(mut gpu) = gpu() else { return };
    let style = TextStyle { fill: TextFill::Blend, colour_two: BLUE, ..TextStyle::default() };
    let out = draw(&mut gpu, bar(style.clone()));
    let at = |y| out.get_pixel(300, y).0;
    let [_, top, _, bottom] = seen(&out, |p| p[1] < 60).unwrap();
    assert!(at(top + 2)[0] > 235 && at(bottom - 2)[2] > 180, "{:?} {:?}", at(top), at(bottom));
    assert!(at(120)[0] > at(150)[0] && at(120)[2] < at(150)[2]);
    // Each line of journal text blends anew.
    let lines = text(TextKind::Journal, "HHHH\nHHHH", 20.0, style);
    let out = draw(&mut gpu, lines);
    let reds: Vec<u8> = (100..200)
        .filter_map(|y| (100..200).map(|x| out.get_pixel(x, y).0).find(|p| p[1] < 20))
        .map(|p| p[0])
        .collect();
    let rises = reds.windows(2).filter(|r| r[1] > r[0].saturating_add(60)).count();
    assert_eq!(rises, 1, "red again at the second line: {reds:?}");
}

#[test]
fn a_picture_fills_the_letters_at_its_own_size_from_the_boxs_corner() {
    let Some(mut gpu) = gpu() else { return };
    // Its pixels are 200ths of an inch: 40 across is 20 of the page's here.
    let file = fonts().join("halves.png");
    let halves = |x, _| if x < 20 { Px([0, 160, 0, 255]) } else { Px([0, 0, 200, 255]) };
    RgbaImage::from_fn(40, 40, halves).save(&file).unwrap();
    let fill_image = file.to_string_lossy().into_owned();
    let style = TextStyle { fill: TextFill::Image, fill_image, ..TextStyle::default() };
    let out = draw(&mut gpu, bar(style.clone()));
    for (x, want) in [(305, [0, 160, 0]), (315, [0, 0, 200]), (325, [0, 160, 0])] {
        assert!(near(out.get_pixel(x, 150).0, want), "{x}: {:?}", out.get_pixel(x, 150));
    }
    // Twice as large, and moved on by 20 of its pixels.
    let moved = TextStyle { fill_place: [2.0, 0.0, 0.0, 2.0, 40.0, 0.0], ..style.clone() };
    let out = draw(&mut gpu, bar(moved));
    for (x, want) in [(305, [0, 0, 200]), (322, [0, 160, 0])] {
        assert!(near(out.get_pixel(x, 150).0, want), "{x}: {:?}", out.get_pixel(x, 150));
    }
    // The first colour's alpha makes it see-through; with no picture the letters are plain.
    let faint = TextItem { colour: Rgba { a: 128, ..RED }, ..bar(style.clone()) };
    let out = draw(&mut gpu, faint);
    assert!(near(out.get_pixel(305, 150).0, [127, 207, 127]), "{:?}", out.get_pixel(305, 150));
    let none = TextStyle { fill_image: "gone.png".into(), ..style };
    assert!(near(draw(&mut gpu, bar(none)).get_pixel(305, 150).0, [255, 0, 0]));
}

#[test]
fn an_outline_shows_outside_the_letters_and_not_through_them() {
    let Some(mut gpu) = gpu() else { return };
    let outline = TextOutline { visible: true, colour: BLUE, thickness: 0.2 };
    let style = TextStyle { outline, ..TextStyle::default() };
    let blue = |p: [u8; 4]| near(p, [0, 0, 255]);
    let plain = seen(&draw(&mut gpu, bar(TextStyle::default())), |p| p[1] < 128).unwrap();
    let solid = TextItem { colour: RED, ..bar(style.clone()) };
    let faint = TextItem { colour: Rgba { a: 128, ..RED }, ..bar(style) };
    for (item, inside) in [(solid, [255, 0, 0]), (faint, [255, 127, 127])] {
        let out = draw(&mut gpu, item);
        let around = seen(&out, blue).unwrap();
        // Half of 0.2 inches on every side.
        for i in 0..4 {
            assert!(around[i].abs_diff(plain[i]).abs_diff(10) <= 1, "{plain:?} {around:?}");
        }
        assert!(near(out.get_pixel(300, 150).0, inside), "{:?}", out.get_pixel(300, 150));
        assert!(near(out.get_pixel(plain[0] + 3, 150).0, inside), "just inside");
    }
}

#[test]
fn a_texts_shadow_falls_behind_it_and_fades_with_it() {
    let Some(mut gpu) = gpu() else { return };
    let colour = Rgba { r: 0, g: 0, b: 0, a: 255 };
    let style = ShadowStyle { angle: 315.0, distance: 0.4, blur: 0.0, colour };
    for (alpha, shade) in [(255, 0), (128, 127), (0, 255)] {
        let item = TextItem { colour: Rgba { a: alpha, ..RED }, ..bar(TextStyle::default()) };
        let (mut page, id) = page(item);
        let shadow = Shadow { enabled: true, global: false, style };
        page.set_shadow(id, shadow).unwrap();
        let out = render_page(&mut gpu, &page, &mut images(), PPI).unwrap();
        // 40 pixels down and to the right: below the letters' box.
        let below = out.get_pixel(320, 215).0;
        assert!(near(below, [shade; 3]), "{alpha}: {below:?}");
        assert!(near(out.get_pixel(300, 250).0, [255; 3]), "no further than that");
    }
}

#[test]
fn bold_is_wider_italic_leans_and_the_lines_lie_where_the_font_says() {
    let plain = TextStyle::default();
    let of = |style: TextStyle| ink(text(TextKind::Journal, "Hill", 40.0, style));
    let usual = of(plain.clone());
    let bold = of(TextStyle { bold: true, ..plain.clone() });
    let italic = of(TextStyle { italic: true, ..plain.clone() });
    let under = of(TextStyle { underline: true, ..plain.clone() });
    let through = of(TextStyle { strikethrough: true, ..plain });
    assert!(bold[2] - bold[0] > usual[2] - usual[0] + 1.0, "{usual:?} {bold:?}");
    assert!(italic[2] > usual[2] + 5.0, "the l leans right: {usual:?} {italic:?}");
    assert!(under[3] > usual[3] + 2.0 && under[1] == usual[1], "{usual:?} {under:?}");
    assert!(through[3] == usual[3] && through[1] == usual[1], "{usual:?} {through:?}");
    assert!(through[0] < usual[0], "from the line's start, before the H's own room");
}

#[test]
fn journal_text_aligns_and_spaces_its_letters_and_lines() {
    let of = |words: &str, style: TextStyle| ink(text(TextKind::Journal, words, 20.0, style));
    let to = |align| of("Hill", TextStyle { align, ..TextStyle::default() });
    let [left, centre, right] = [TextAlign::Left, TextAlign::Centre, TextAlign::Right].map(to);
    let width = left[2] - left[0];
    assert!(left[0] < 105.0 && right[2] > 495.0, "{left:?} {right:?}");
    assert!((centre[0] + centre[2] - left[0] - right[2]).abs() < 1.0, "{centre:?}");
    assert!((right[2] - right[0] - width).abs() < 0.01);

    // Spacing 2 is a space's width more after each letter but the last: as wide again as `H H`
    // less `HH`, once per gap.
    let wide = |words, character_spacing| {
        let i = of(words, TextStyle { character_spacing, ..TextStyle::default() });
        i[2] - i[0]
    };
    let space = wide("H H", 1.0) - wide("HH", 1.0);
    assert!((wide("HHHH", 2.0) - wide("HHHH", 1.0) - 3.0 * space).abs() < 0.01);
    assert!((wide("HHHH", 0.5) - wide("HHHH", 1.0) + 1.5 * space).abs() < 0.01);

    let bottom = |line_spacing| of("H\nH", TextStyle { line_spacing, ..TextStyle::default() })[3];
    let (one, two) = (bottom(1.0), bottom(2.0));
    let (quarter, half) = (bottom(1.25) - one, bottom(1.5) - one);
    assert!((half - 2.0 * quarter).abs() < 0.01 && (two - one - 2.0 * half).abs() < 0.01);
}

/// The original's curve: each point is passed level with the line between its neighbours' middles.
#[test]
fn a_ribbons_smoothness_bends_its_curve_and_connected_ends_close_it() {
    let points = [(0.0, 0.5), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0)];
    let length = |p: &[(f64, f64)]| {
        p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum::<f64>()
    };
    let of = |smoothness, closed| smooth_ribbon_path(&points, 2.0, 2.0, smoothness, closed);
    let side = 2f64.sqrt();
    assert!((length(&of(0.0, false)) - 3.0 * side).abs() < 1e-6, "straight between its points");
    assert!((length(&of(0.0, true)) - 4.0 * side).abs() < 1e-6, "and back to the first");
    let lengths: Vec<f64> = [0.0, 0.5, 1.0, 2.0].iter().map(|s| length(&of(*s, true))).collect();
    assert!(lengths.windows(2).all(|l| l[1] > l[0] + 0.05), "{lengths:?}");
    // At 1 a square's corners make nearly a circle.
    let round = of(1.0, true);
    assert_eq!(round.first(), round.last());
    for (x, y) in round {
        assert!(((x - 1.0).hypot(y - 1.0) - 1.0).abs() < 0.03, "({x}, {y})");
    }
}

/// How far along the page ribbon text's letters reach on a deep V, where they crowd.
#[test]
fn overlap_modes_move_a_ribbons_letters_apart() {
    let reach = |prevent_overlapping, overlap_mode| {
        let style = TextStyle {
            prevent_overlapping,
            overlap_mode,
            smoothness: 0.0,
            ..TextStyle::default()
        };
        // Down, and up again close by: letters of the way down are in the way of those going up.
        let curve = vec![(0.0, 0.0), (0.1, 1.5), (0.2, 0.0), (1.0, 0.0)];
        let words = "minimum mini minimum";
        let i = ink(TextItem { curve, ..text(TextKind::Ribbon, words, 14.0, style) });
        i[2]
    };
    let free = reach(false, OverlapMode::WholeText);
    let modes = [
        OverlapMode::AdjacentCharacters,
        OverlapMode::WithinWords,
        OverlapMode::AdjacentWords,
        OverlapMode::WholeText,
    ]
    .map(|mode| reach(true, mode));
    assert!(modes[0] >= free, "{free} {modes:?}");
    assert!(modes.windows(2).all(|m| m[1] >= m[0] - 0.5), "{modes:?}");
    assert!(modes[3] > free + 5.0, "{free} {modes:?}");
}

#[test]
fn a_word_too_long_for_its_line_is_split_after_a_space_too() {
    let of = |words: &str| ink(text(TextKind::Journal, words, 24.0, TextStyle::default()));
    let (plain, spaced) = (of(&"long".repeat(9)), of(&format!(" {}", "long".repeat(9))));
    assert!(plain[3] - plain[1] > 45.0 && spaced[3] - spaced[1] > 45.0, "{plain:?} {spaced:?}");
}

/// A PostScript font's outlines run the other way round: a line through its letters must still
/// fill with them. Drawn in a font of the user's install (skipped where there is none).
#[test]
fn a_line_through_a_postscript_fonts_letters_cuts_no_holes() {
    let install = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("context/wine-full/drive_c/windows/Fonts/Miama.otf");
    if !install.is_file() {
        return eprintln!("skipped: no install of the original here");
    }
    let Some(mut gpu) = gpu() else { return };
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("text-look-otf");
    std::fs::create_dir_all(root.join("Fonts")).unwrap();
    std::fs::copy(&install, root.join("Fonts/Miama.otf")).unwrap();
    let mut images = images();
    images.add_root(root);
    let mut dark = |strikethrough| {
        let style = TextStyle { strikethrough, ..TextStyle::default() };
        let item = TextItem { font: "Miama".into(), ..text(TextKind::Caption, "HHH", 36.0, style) };
        let out = render_page(&mut gpu, &page(item).0, &mut images, PPI).unwrap();
        out.pixels().map(|p| p.0[1] < 128).collect::<Vec<bool>>()
    };
    let (plain, through) = (dark(false), dark(true));
    assert!(through.iter().filter(|d| **d).count() > plain.iter().filter(|d| **d).count());
    let holes = plain.iter().zip(&through).filter(|(p, t)| **p && !**t).count();
    assert!(holes < 20, "{holes} pixels of the letters are gone");
}

#[test]
fn a_fill_picture_is_one_of_the_pages_pictures() {
    let style =
        TextStyle { fill: TextFill::Image, fill_image: "a.png".into(), ..TextStyle::default() };
    let (page, _) = page(text(TextKind::Journal, "x", 20.0, style.clone()));
    assert_eq!(sources(&page), ["a.png"]);
    let plain = TextStyle { fill: TextFill::Solid, ..style };
    assert!(sources(&self::page(text(TextKind::Journal, "x", 20.0, plain)).0).is_empty());
}

/// A look with nothing left at what a new text has.
fn everything(kind: TextKind) -> TextStyle {
    let ribbon = kind == TextKind::Ribbon;
    let journal = kind == TextKind::Journal;
    TextStyle {
        fill: TextFill::Image,
        colour_two: Rgba { r: 1, g: 2, b: 3, a: 40 },
        fill_image: "AutoPlay\\Images\\paper.png".into(),
        fill_place: [0.5, 0.0, 0.0, 0.5, 10.0, 20.0],
        outline: TextOutline { visible: true, colour: BLUE, thickness: 0.06 },
        bold: kind != TextKind::Caption,
        italic: true,
        underline: true,
        strikethrough: true,
        align: if journal { TextAlign::Centre } else { TextAlign::Left },
        character_spacing: 1.5,
        line_spacing: if journal { 2.0 } else { 1.2 },
        smoothness: if ribbon { 0.5 } else { 1.0 },
        closed: ribbon,
        prevent_overlapping: ribbon,
        overlap_mode: if ribbon { OverlapMode::WithinWords } else { OverlapMode::default() },
        below_curve: if ribbon { 0.05 } else { -0.015 },
    }
}

/// A project with one new text of each kind, as the original's dialogs first give it.
fn project() -> ProjectPages {
    let mut page = Page::new(Size::new(8.0, 8.0));
    for (i, kind) in [TextKind::Caption, TextKind::Journal, TextKind::Ribbon].iter().enumerate() {
        let mut item = match kind {
            TextKind::Caption => TextItem::caption("Words"),
            _ => TextItem::new("Words", "Ubuntu", 20.0),
        };
        item.kind = *kind;
        page.add(ItemKind::Text(item), Placement::new(1.0, 1.0 + 2.0 * i as f64, 4.0, 1.0));
    }
    let mut pages = ProjectPages::load(&Document::new_blank(""));
    pages.pages = vec![LoadedPage::new("One", page)];
    pages
}

fn styles(pages: &ProjectPages) -> Vec<(TextKind, TextStyle)> {
    let items = pages.pages[0].page.items();
    let text = items.iter().filter_map(|i| match &i.kind {
        ItemKind::Text(t) => Some((t.kind, t.style.clone())),
        _ => None,
    });
    text.collect()
}

#[test]
fn a_look_is_saved_in_the_originals_numbers_and_read_back() {
    let first = project().save().unwrap();
    // Saved again untouched, nothing changes.
    let mut pages = ProjectPages::load(&first);
    assert_eq!(pages.save().unwrap(), first);
    let shadow = Shadow {
        enabled: true,
        global: false,
        style: ShadowStyle { angle: 90.0, distance: 0.1, blur: 0.02, colour: BLUE },
    };
    for id in pages.pages[0].page.ids() {
        let page = &mut pages.pages[0].page;
        let Some(ItemKind::Text(t)) = page.kind_mut(id) else { unreachable!() };
        t.style = everything(t.kind);
        page.set_shadow(id, shadow).unwrap();
    }
    let saved = pages.save().unwrap();
    // Through the file's own text.
    let saved = Document::parse(saved.to_xml().as_bytes()).unwrap();
    for object in &saved.pages[0].objects {
        let (fill, outline, font, shadow) = match &object.body {
            ObjectBody::Caption(c) => (&c.fill, &c.outline, &c.font, &c.shadow),
            ObjectBody::JournalText(j) => (&j.fill, &j.outline, &j.font, &j.shadow),
            ObjectBody::RibbonText(r) => (&r.fill, &r.outline, &r.font, &r.shadow),
            other => panic!("{other:?}"),
        };
        assert_eq!((fill.fill_style, fill.color_two.0.as_str()), (2, "01020328"));
        assert_eq!(fill.pattern_image, "AutoPlay\\Images\\paper.png");
        let m = &fill.transforms.preadjust_matrix;
        assert_eq!((m.sx, m.sy, m.tx, m.ty), (0.5, 0.5, 10.0, 20.0));
        assert!(outline.visible && font.italic && font.underline && font.strikeout);
        assert_eq!((shadow.enabled, shadow.distance, shadow.blur_radius), (true, 20.0, 4.0));
        // 0.06 inches are 12 pixels.
        let pipeline = object.extra.iter().find(|e| e.name == "OutlinePipeline").unwrap();
        let width = pipeline.attributes.iter().find(|(n, _)| n == "ContourWidth").unwrap();
        assert_eq!(width.1, "12");
        match &object.body {
            ObjectBody::Caption(c) => {
                assert_eq!((c.outline.thickness, c.font.weight, c.spacing), (0.12, 400, 1.5));
            }
            ObjectBody::JournalText(j) => {
                assert_eq!((j.align, j.character_spacing, j.line_spacing), (0.5, 1.5, 2.0));
                assert_eq!(j.font.weight, 700);
            }
            ObjectBody::RibbonText(r) => {
                assert_eq!((r.curve.smoothness, r.curve.closed), (0.5, true));
                assert_eq!((r.prevent_overlapping, r.overlap_mode), (true, 1));
                assert_eq!((r.dist_below_path, r.spacing), (10.0, 1.5));
            }
            _ => unreachable!(),
        }
    }
    let again = ProjectPages::load(&saved);
    let read = styles(&again);
    assert_eq!(read.len(), 3);
    for (kind, style) in read {
        assert_eq!(style, everything(kind), "{kind:?}");
    }
    assert!(again.pages[0].page.items().iter().all(|i| i.look.shadow == shadow));
    assert_eq!(again.save().unwrap(), saved, "saved untouched, nothing changes");
}

/// A caption's outline is a part of its font's height in the file: with a font half as high it is
/// saved as twice that part, and is as thick as before.
#[test]
fn a_captions_outline_keeps_its_thickness_when_its_font_size_changes() {
    let mut pages = ProjectPages::load(&project().save().unwrap());
    let page = &mut pages.pages[0].page;
    let id = page.ids()[0];
    let Some(ItemKind::Text(t)) = page.kind_mut(id) else { unreachable!() };
    t.style.outline = TextOutline { visible: true, colour: BLUE, thickness: 0.05 };
    let pages = ProjectPages::load(&pages.save().unwrap());
    let thickness = |pages: &ProjectPages| {
        let saved = pages.save().unwrap();
        let ObjectBody::Caption(c) = &saved.pages[0].objects[0].body else { panic!("a caption") };
        assert_eq!(styles(&ProjectPages::load(&saved))[0].1.outline.thickness, 0.05);
        c.outline.thickness
    };
    assert_eq!(thickness(&pages), 0.1);
    let mut smaller = pages;
    let page = &mut smaller.pages[0].page;
    let id = page.ids()[0];
    let Some(ItemKind::Text(t)) = page.kind_mut(id) else { unreachable!() };
    t.point_size /= 2.0;
    assert_eq!(thickness(&smaller), 0.2);
}

/// F46's projects, exported by the original with Save As Image (Full Size, PNG) under Wine
/// (`context/dumps/f46`; skipped where they are missing). Every page is drawn at the export's size
/// and compared pixel by pixel.
#[test]
fn pages_match_the_originals_own_export() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("context");
    let install = root.join("wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    // The project, its page, the share of pixels that may differ by more than 16 of 255, and rows
    // left out: two captions with bent lines, which the page model does not keep.
    let cases = [
        ("t1", 0, 0.010, 0..0),
        ("t1", 1, 0.011, 0..0),
        ("t1", 2, 0.012, 0..0),
        ("t2", 0, 0.013, 0..0),
        ("t2", 1, 0.010, 1130..1450),
        ("t2", 2, 0.008, 0..0),
        ("t3", 0, 0.021, 0..0),
        ("t3", 1, 0.013, 0..0),
        // Written by openscrap, then opened by the original. It has "gypsy" in every text, whose p
        // and s the original sets closer (`research/text-look.md`), and a caption is stretched.
        ("t4", 0, 0.025, 0..0),
    ];
    if !root.join("dumps/f46/t1/out").is_dir() {
        return eprintln!("skipped: no exports of the original here");
    }
    let Some(mut gpu) = gpu() else { return };
    for (name, index, allowed, left_out) in cases {
        let folder = root.join("dumps/f46").join(name);
        let doc = Document::read(&folder.join(format!("{name}.sbm"))).unwrap();
        let pages = ProjectPages::load(&doc);
        let mut images = Images::new();
        images.add_project(&folder);
        images.add_root(install.clone());
        let export = folder.join(format!("out/{name}-{index:03}-Page-{}.png", index + 1));
        let theirs = image::open(export).unwrap().to_rgba8();
        let ours = render_page(&mut gpu, &pages.pages[index].page, &mut images, 200.0).unwrap();
        assert_eq!(ours.dimensions(), theirs.dimensions());
        if let Some(dir) = std::env::var_os("OPENSCRAP_SAVE_RENDERS") {
            ours.save(Path::new(&dir).join(format!("{name}-{index}.png"))).unwrap();
        }
        let differ = ours
            .enumerate_pixels()
            .zip(theirs.pixels())
            .filter(|((_, y, a), b)| {
                !left_out.contains(y) && (0..3).any(|i| a.0[i].abs_diff(b.0[i]) > 16)
            })
            .count();
        let share = differ as f64 / f64::from(ours.width() * ours.height());
        println!("{name} page {}: {:.2}% of pixels differ", index + 1, share * 100.0);
        assert!(share <= allowed, "{name} page {}: {share}", index + 1);
    }
}
