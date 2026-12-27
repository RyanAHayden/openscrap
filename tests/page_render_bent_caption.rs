//! F68: a bendable caption's letters are stretched between its top and bottom lines, bent or not
//! (`research/text-look.md`), and the lines go through the project file. The last test compares
//! the two bent captions of F46's project with the original's own export.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use openscrap::model::{
    CaptionLines, ItemId, ItemKind, Page, Placement, Rgba, Size, TextFill, TextItem, TextStyle,
};
use openscrap::page_render::{Gpu, Images, render_page, text_ink};
use openscrap::project::{Document, ObjectBody};
use openscrap::project_model::{LoadedPage, ProjectPages};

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

/// An install with one font of ours, the same on every machine.
fn images() -> Images {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    let root = ROOT.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bent-caption");
        std::fs::create_dir_all(root.join("Fonts")).unwrap();
        let mine = root.join(format!("{}.part", std::process::id()));
        std::fs::write(&mine, epaint_default_fonts::UBUNTU_LIGHT).unwrap();
        std::fs::rename(&mine, root.join("Fonts/Ubuntu.ttf")).unwrap();
        root
    });
    let mut images = Images::new();
    images.add_root(root.clone());
    images
}

const BOX: Placement =
    Placement { x: 1.0, y: 2.0, size: Size { width: 4.0, height: 1.0 }, rotation: 0.0 };

fn caption(words: &str, top: &[(f64, f64)], bottom: &[(f64, f64)]) -> TextItem {
    TextItem {
        font: "Ubuntu".into(),
        bendable: true,
        lines: CaptionLines { top: top.to_vec(), bottom: bottom.to_vec(), bottom_smoothness: None },
        ..TextItem::caption(words)
    }
}

const ARCH: &[(f64, f64)] = &[(0.0, 0.0), (0.5, -1.0), (1.0, 0.0)];
const DIP: &[(f64, f64)] = &[(0.0, 1.0), (0.5, 1.5), (1.0, 1.0)];

fn ink(text: &TextItem) -> [(f64, f64); 2] {
    text_ink(&BOX, text, &images()).unwrap()
}

#[test]
fn letters_reach_from_the_bent_top_line_to_the_bent_bottom_line() {
    let straight = ink(&TextItem { bendable: false, ..caption("|||", &[], &[]) });
    let unbent = ink(&caption("|||", &[], &[]));
    for (a, b) in straight.iter().zip(unbent) {
        assert!((a.0 - b.0).abs() < 0.001 && (a.1 - b.1).abs() < 0.001, "{straight:?} {unbent:?}");
    }
    // The middle letter goes up to the arch's top, an inch over the box, and stays on its bottom.
    let arched = ink(&caption("|||", ARCH, &[]));
    assert!((arched[0].1 - (straight[0].1 - 1.0)).abs() < 0.06, "{arched:?} {straight:?}");
    assert!((arched[1].1 - straight[1].1).abs() < 0.1, "{arched:?} {straight:?}");
    let dipped = ink(&caption("|||", &[], DIP));
    assert!((dipped[1].1 - (straight[1].1 + 0.5)).abs() < 0.06, "{dipped:?} {straight:?}");
    // With no smoothness the arch is two straight slopes.
    let mut sharp = caption("|||", ARCH, &[]);
    sharp.style.smoothness = 0.0;
    assert!((ink(&sharp)[0].1 - (straight[0].1 - 1.0)).abs() < 0.12);
}

#[test]
fn a_blend_runs_from_the_top_line_to_the_bottom_line() {
    let Some(mut gpu) = gpu() else { return };
    let red = Rgba { r: 255, g: 0, b: 0, a: 255 };
    let blue = Rgba { r: 0, g: 0, b: 255, a: 255 };
    let down: Vec<(f64, f64)> = ARCH.iter().map(|(x, y)| (*x, y + 1.0)).collect();
    let mut text = caption("|||||||||", ARCH, &down);
    text.colour = red;
    text.style = TextStyle { fill: TextFill::Blend, colour_two: blue, ..text.style };
    let mut page = Page::new(Size::new(6.0, 4.0));
    page.add(ItemKind::Text(text), BOX);
    let out = render_page(&mut gpu, &page, &mut images(), 100.0).unwrap();
    // In every column of letters the same colours, though the middle stands an inch higher.
    let mut columns = 0;
    for x in 105..495 {
        let inked: Vec<[u8; 4]> =
            (0..400).map(|y| out.get_pixel(x, y).0).filter(|p| p[1] < 8).collect();
        let (Some(first), Some(last)) = (inked.first(), inked.last()) else { continue };
        if inked.len() < 60 {
            continue;
        }
        columns += 1;
        assert!(first[0] > 220 && first[2] < 40, "{x}: {first:?}");
        assert!(last[2] > 200 && last[0] < 60, "{x}: {last:?}");
    }
    assert!(columns > 20, "{columns}");
}

/// A one-page project with this caption in it, saved and read again.
fn saved(text: TextItem) -> (ProjectPages, ItemId) {
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.add(ItemKind::Text(text), BOX);
    let mut pages = ProjectPages::load(&Document::new_blank(""));
    pages.pages = vec![LoadedPage::new("Page 1", page)];
    reload(&pages)
}

fn reload(pages: &ProjectPages) -> (ProjectPages, ItemId) {
    let xml = pages.save().unwrap().to_xml();
    let pages = ProjectPages::load(&Document::parse_str(&xml).unwrap());
    let id = pages.pages[0].page.items()[0].id;
    (pages, id)
}

fn text(pages: &ProjectPages) -> &TextItem {
    let ItemKind::Text(text) = &pages.pages[0].page.items()[0].kind else { panic!() };
    text
}

/// The points of the saved caption's top and bottom lines, in page pixels.
fn points(pages: &ProjectPages) -> [Vec<(f64, f64)>; 2] {
    let doc = pages.save().unwrap();
    let ObjectBody::Caption(c) = &doc.pages[0].objects[0].body else { panic!() };
    [&c.top, &c.bottom].map(|line| line.points.iter().map(|p| (p.x, p.y)).collect())
}

fn assert_near(a: &[(f64, f64)], b: &[(f64, f64)]) {
    assert_eq!(a.len(), b.len(), "{a:?} {b:?}");
    let near = |(a, b): (&(f64, f64), &(f64, f64))| (a.0 - b.0).hypot(a.1 - b.1) < 1e-6;
    assert!(a.iter().zip(b).all(near), "{a:?} {b:?}");
}

#[test]
fn the_lines_are_saved_and_read_and_follow_the_box() {
    let mut bent = caption("Bent", ARCH, DIP);
    bent.style.smoothness = 0.5;
    let (mut pages, id) = saved(bent);
    assert!(text(&pages).bendable);
    assert_eq!(text(&pages).style.smoothness, 0.5);
    assert_near(&text(&pages).lines.top, ARCH);
    assert_near(&text(&pages).lines.bottom, DIP);
    let [top, bottom] = points(&pages);
    assert_near(&top, &[(200.0, 400.0), (600.0, 200.0), (1000.0, 400.0)]);
    assert_near(&bottom, &[(200.0, 600.0), (600.0, 700.0), (1000.0, 600.0)]);

    // The bottom line rounder than the top one.
    let Some(ItemKind::Text(t)) = pages.pages[0].page.kind_mut(id) else { panic!() };
    t.lines.bottom_smoothness = Some(1.5);
    let (mut pages, id) = reload(&pages);
    assert_eq!(text(&pages).lines.bottom_smoothness, Some(1.5));
    assert_eq!(text(&pages).style.smoothness, 0.5);

    // Twice as wide and turned: the lines turn and stretch with the box.
    let page = &mut pages.pages[0].page;
    page.resize(id, Size::new(8.0, 1.0)).unwrap();
    page.move_to(id, 0.0, 2.0).unwrap();
    page.rotate_to(id, 90.0).unwrap();
    let (mut pages, id) = reload(&pages);
    assert_near(&text(&pages).lines.top, ARCH);
    assert_near(&points(&pages)[0], &[(900.0, -300.0), (1100.0, 500.0), (900.0, 1300.0)]);

    // Bent another way, then no longer bendable.
    let Some(ItemKind::Text(t)) = pages.pages[0].page.kind_mut(id) else { panic!() };
    t.lines.top = Vec::new();
    let (mut pages, id) = reload(&pages);
    assert_near(&text(&pages).lines.top, &[(0.0, 0.0), (0.5, 0.0), (1.0, 0.0)]);
    assert_near(&text(&pages).lines.bottom, DIP);
    let Some(ItemKind::Text(t)) = pages.pages[0].page.kind_mut(id) else { panic!() };
    t.bendable = false;
    let (pages, _) = reload(&pages);
    assert_eq!(text(&pages).lines, CaptionLines::default());
    assert_eq!(points(&pages).map(|line| line.len()), [2, 2]);
}

/// The two bent captions of `context/dumps/f46/t2` page 2 (skipped where it is missing), one with a
/// blend and an outline, one with a picture fill and lines under and through it.
#[test]
fn bent_captions_match_the_originals_own_export() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("context");
    let folder = root.join("dumps/f46/t2");
    if !folder.join("out").is_dir() {
        return eprintln!("skipped: no exports of the original here");
    }
    let Some(mut gpu) = gpu() else { return };
    let doc = Document::read(&folder.join("t2.sbm")).unwrap();
    let mut images = Images::new();
    images.add_project(&folder);
    images.add_root(root.join("wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0"));
    let page = &ProjectPages::load(&doc).pages[1].page;
    let ours = render_page(&mut gpu, page, &mut images, 200.0).unwrap();
    let theirs = image::open(folder.join("out/t2-001-Page-2.png")).unwrap().to_rgba8();
    for (name, from, allowed) in [("blend", 0, 0.013), ("picture", 800, 0.017)] {
        let mut differ = 0;
        for (x, y) in (1130..1450).flat_map(|y| (from..from + 800).map(move |x| (x, y))) {
            let (a, b) = (ours.get_pixel(x, y).0, theirs.get_pixel(x, y).0);
            differ += usize::from((0..3).any(|i| a[i].abs_diff(b[i]) > 16));
        }
        let share = differ as f64 / (800.0 * 320.0);
        println!("{name}: {:.2}% of pixels differ", share * 100.0);
        assert!(share <= allowed, "{name}: {share}");
    }
}
