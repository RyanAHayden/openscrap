//! Text drawn by the page renderer (vello glyph runs laid out by parley): in its layer order among
//! pictures, journal text wrapped inside its box, turned with its item, and an empty photo
//! frame's prompt.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{Rgba as Px, RgbaImage};
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem, TextKind};
use openscrap::page_render::{EMPTY_FRAME, Gpu, Images, render_page};

const PPI: f64 = 60.0;
const RED: [u8; 3] = [220, 30, 30];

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

fn save(img: &RgbaImage, name: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    fs::create_dir_all(&dir).unwrap();
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

/// A project folder holding a plain red photo where the original keeps pictures.
fn project_with_red_photo() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("page-render-text-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let images = dir.join("Resources/AutoPlay/Images");
    fs::create_dir_all(&images).unwrap();
    RgbaImage::from_pixel(20, 20, Px([RED[0], RED[1], RED[2], 255]))
        .save(images.join("red.png"))
        .unwrap();
    dir
}

fn white_page(w: f64, h: f64) -> Page {
    let mut page = Page::new(Size::new(w, h));
    page.background = Paper::Solid(Rgba::WHITE);
    page
}

fn black_text(words: &str, points: f64, kind: TextKind) -> ItemKind {
    let mut t = TextItem::new(words, "", points);
    t.kind = kind;
    ItemKind::Text(t)
}

/// Whether a pixel is ink (dark), not white paper nor red photo.
fn ink(p: &Px<u8>) -> bool {
    p[0] < 100 && p[1] < 100 && p[2] < 100
}

/// The pixels inside a box given in inches.
fn pixels_in(img: &RgbaImage, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(u32, u32, Px<u8>)> {
    let (a, b) = ((x0 * PPI) as u32, (y0 * PPI) as u32);
    let (c, d) = (((x1 * PPI) as u32).min(img.width()), ((y1 * PPI) as u32).min(img.height()));
    let mut out = Vec::new();
    for y in b..d {
        for x in a..c {
            out.push((x, y, *img.get_pixel(x, y)));
        }
    }
    out
}

/// The bounding box (pixels) of the ink on the image, if any.
fn ink_box(img: &RgbaImage) -> Option<(u32, u32, u32, u32)> {
    let mut bb: Option<(u32, u32, u32, u32)> = None;
    for (x, y, p) in img.enumerate_pixels() {
        if ink(p) {
            bb = Some(match bb {
                None => (x, y, x, y),
                Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(x), d.max(y)),
            });
        }
    }
    bb
}

#[test]
fn a_photo_above_a_text_item_covers_its_words() {
    let Some(mut gpu) = gpu() else { return };
    let dir = project_with_red_photo();
    let mut images = Images::new();
    images.add_project(&dir);
    let mut page = white_page(6.0, 3.0);
    // Big black journal text across the page, then a photo above it over its left half.
    page.add(black_text("MMMMMMMM", 60.0, TextKind::Journal), Placement::new(0.5, 0.5, 5.0, 2.0));
    page.add(
        ItemKind::Photo { source: r"AutoPlay\Images\red.png".into() },
        Placement::new(0.25, 0.25, 2.75, 2.5),
    );
    let out = render_page(&mut gpu, &page, &mut images, PPI).unwrap();
    save(&out, "text-under-photo");
    // Inside the photo (away from its edges), only the photo's red: no ink shows through.
    let covered = pixels_in(&out, 0.4, 0.4, 2.85, 2.6);
    let not_red: Vec<_> = covered
        .iter()
        .filter(|(_, _, p)| (0..3).any(|i| p[i].abs_diff(RED[i]) > 3))
        .take(5)
        .collect();
    assert!(not_red.is_empty(), "photo pixels not red over the text: {not_red:?}");
    // Beside the photo the words show, in black.
    let beside = pixels_in(&out, 3.1, 0.5, 5.5, 2.5);
    let inked = beside.iter().filter(|(_, _, p)| ink(p)).count();
    assert!(inked > 200, "only {inked} ink pixels beside the photo");

    // The same page with the text above the photo: the words show over the red.
    let mut above = page.clone();
    let text = above.ids()[0];
    above.bring_to_front(text).unwrap();
    let out = render_page(&mut gpu, &above, &mut images, PPI).unwrap();
    save(&out, "text-over-photo");
    let over = pixels_in(&out, 0.5, 0.4, 2.85, 2.6);
    let inked = over.iter().filter(|(_, _, p)| ink(p)).count();
    assert!(inked > 200, "only {inked} ink pixels over the photo");
}

#[test]
fn journal_text_wraps_inside_its_box() {
    let Some(mut gpu) = gpu() else { return };
    let mut page = white_page(6.0, 4.0);
    let words = "the quick brown fox jumps over the lazy dog again and again";
    page.add(black_text(words, 24.0, TextKind::Journal), Placement::new(1.0, 0.5, 2.0, 3.0));
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    save(&out, "journal-wrapped");
    let (x0, y0, x1, y1) = ink_box(&out).expect("the words are drawn");
    eprintln!("journal ink box: ({x0}, {y0}) to ({x1}, {y1})");
    // Within the box's width (a pixel of anti-aliasing either side) ...
    assert!(x0 + 1 >= (1.0 * PPI) as u32, "ink left of the box at x {x0}");
    assert!(x1 <= (3.0 * PPI) as u32 + 1, "ink right of the box at x {x1}");
    // ... on several lines: one 24 pt line is a third of an inch.
    let tall = f64::from(y1 - y0) / PPI;
    assert!(tall > 1.0, "the words take {tall:.2} inch: not wrapped");
    assert!(y0 + 1 >= (0.5 * PPI) as u32, "ink above the box at y {y0}");
}

#[test]
fn journal_text_is_cut_off_at_the_bottom_of_its_box() {
    let Some(mut gpu) = gpu() else { return };
    let mut page = white_page(6.0, 4.0);
    let words = "the quick brown fox jumps over the lazy dog again and again and again";
    page.add(black_text(words, 24.0, TextKind::Journal), Placement::new(1.0, 0.5, 2.0, 1.0));
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    save(&out, "journal-cut-off");
    let (_, _, _, y1) = ink_box(&out).expect("the words are drawn");
    assert!(y1 <= (1.5 * PPI) as u32 + 1, "ink below the box at y {y1}");
}

#[test]
fn text_turns_with_its_item() {
    let Some(mut gpu) = gpu() else { return };
    let mut page = white_page(4.0, 4.0);
    let place = Placement::new(0.5, 1.5, 3.0, 1.0);
    page.add(black_text("Summer 2026", 30.0, TextKind::Journal), place);
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    let (a, b, c, d) = ink_box(&out).expect("level words drawn");
    assert!(c - a > 2 * (d - b), "level words are wide: {:?}", (a, b, c, d));

    let mut turned = page.clone();
    turned.rotate_to(turned.ids()[0], 90.0).unwrap();
    let out = render_page(&mut gpu, &turned, &mut Images::new(), PPI).unwrap();
    save(&out, "text-turned");
    let (a, b, c, d) = ink_box(&out).expect("turned words drawn");
    assert!(d - b > 2 * (c - a), "turned words are tall: {:?}", (a, b, c, d));
}

#[test]
fn a_caption_fills_its_box() {
    let Some(mut gpu) = gpu() else { return };
    let mut page = white_page(6.0, 3.0);
    page.add(black_text("Hello", 36.0, TextKind::Caption), Placement::new(1.0, 1.0, 4.0, 1.0));
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    save(&out, "caption");
    let (a, _, c, _) = ink_box(&out).expect("caption drawn");
    // Stretched across most of the 4 inch box, and not past it.
    let wide = f64::from(c - a) / PPI;
    assert!(wide > 3.0 && wide <= 4.05, "caption is {wide:.2} inch wide in a 4 inch box");
}

#[test]
fn an_empty_photo_frame_shows_its_prompt() {
    let Some(mut gpu) = gpu() else { return };
    let mut page = white_page(4.0, 4.0);
    let frame = Placement::new(0.5, 0.5, 3.0, 3.0).rotated(45.0);
    page.add(ItemKind::Photo { source: String::new() }, frame);
    let out = render_page(&mut gpu, &page, &mut Images::new(), PPI).unwrap();
    save(&out, "empty-frame-prompt");
    // Grey frame around a darker prompt at its centre, level and centred.
    let mid = pixels_in(&out, 1.0, 1.7, 3.0, 2.3);
    let dark = mid.iter().filter(|(_, _, p)| p[0] < 170).count();
    assert!(dark > 50, "only {dark} prompt pixels at the frame's centre");
    let corner = out.get_pixel((2.0 * PPI) as u32, (1.0 * PPI) as u32);
    assert_eq!(&corner.0[..3], &EMPTY_FRAME[..3], "frame grey above the prompt");
}

/// The crafty template's ribbon text at 200 pixels per inch, in the install's kawoszeh: its words
/// start at the path's first point (page x 1439), as the original's do. In the original's 48%
/// screenshot (`context/screenshots/f24/crafty-48.png`, git-ignored) the purple ink runs from page
/// x 1446 to 2194 (R20); centred on the path, ours ran from 1482 (B4).
#[test]
fn the_crafty_ribbon_text_starts_at_its_paths_first_point() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = root.join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    let install = root.join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    if !file.exists() || !install.exists() {
        eprintln!("skipped: the crafty template or the install is not on this machine");
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    images.add_root(install);
    let out = render_page(&mut gpu, &pages.pages[0].page, &mut images, 200.0).unwrap();
    // The ribbon's purple (800080) on the wooden tag, not the plaid paper's purple threads at its
    // lower right.
    let purple = |p: &Px<u8>| p[1] < 60 && p[0] > p[1] + 50 && p[2] > p[1] + 30;
    let columns: Vec<u32> = (1380u32..2300)
        .filter(|&x| {
            (1840u32..2140).any(|y| !(x > 2053 && y > 2061) && purple(out.get_pixel(x, y)))
        })
        .collect();
    let (first, last) = (columns[0], *columns.last().unwrap());
    eprintln!("ribbon ink from page x {first} to {last} (original: 1446 to 2194)");
    assert!(
        first.abs_diff(1446) <= 8,
        "our ribbon ink starts at page x {first}, the original's at 1446"
    );
}

/// The original's own Save As Image of the crafty template's page 1 (Full Size, PNG, 2400 by
/// 2400: one pixel per page pixel), made under Wine by T32. Git-ignored, like all of `context/`.
const CRAFTY_SAVED_IMAGE: &str = "context/screenshots/t32/crafty-page1-full.png";

/// The ribbon's purple ink (800080) on a full-size crafty page 1: its pixels on the wooden tag,
/// clear of its drop shadow and of the plaid paper's purple threads at its lower right.
fn crafty_ribbon_ink(img: &image::RgbImage) -> std::collections::HashSet<(u32, u32)> {
    let purple = |p: [u8; 3]| p[1] < 60 && p[0] > p[1] + 50 && p[2] > p[1] + 30;
    let mut out = std::collections::HashSet::new();
    for y in 1840u32..2140 {
        for x in 1380u32..2300 {
            if !(x > 2053 && y > 2061) && purple(img.get_pixel(x, y).0) {
                out.insert((x, y));
            }
        }
    }
    out
}

/// The crafty ribbon at full size against the original's Save As Image, pixel for pixel: where
/// the words start and end, and how much of the original's ink ours covers in place. B4's check
/// read the start from a 48% screenshot and T26's from a 100% screenshot; this one needs no zoom
/// or screen offset.
#[test]
fn the_crafty_ribbon_matches_the_originals_saved_image() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = root.join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    let saved = root.join(CRAFTY_SAVED_IMAGE);
    let install = root.join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0");
    if !file.exists() || !saved.exists() || !install.exists() {
        eprintln!("skipped: the crafty template, its saved image or the install is not here");
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    images.add_root(install);
    let out = render_page(&mut gpu, &pages.pages[0].page, &mut images, 200.0).unwrap();
    save(&out, "crafty-page1-full");
    let ours = crafty_ribbon_ink(&image::DynamicImage::ImageRgba8(out).to_rgb8());
    let theirs_img = image::open(&saved).unwrap().to_rgb8();
    assert_eq!(theirs_img.dimensions(), (2400, 2400), "the saved image is the page at full size");
    let theirs = crafty_ribbon_ink(&theirs_img);
    assert!(theirs.len() > 10_000, "the original's ribbon ink: {} pixels", theirs.len());
    let span = |ink: &std::collections::HashSet<(u32, u32)>| {
        (ink.iter().map(|p| p.0).min().unwrap(), ink.iter().map(|p| p.0).max().unwrap())
    };
    let ((t0, t1), (o0, o1)) = (span(&theirs), span(&ours));
    let covered = theirs.intersection(&ours).count() as f64 / theirs.len() as f64;
    eprintln!(
        "ribbon ink: theirs x {t0} to {t1}, ours x {o0} to {o1}; ours covers {covered:.2} of theirs"
    );
    assert!(o0.abs_diff(t0) <= 8, "our ribbon ink starts at page x {o0}, the original's at {t0}");
    assert!(o1.abs_diff(t1) <= 16, "our ribbon ink ends at page x {o1}, the original's at {t1}");
    assert!(covered > 0.5, "ours covers {covered:.2} of the original's ribbon ink");
}

/// F44a's journal text, "words" at 12 pt on a page of 200 pixels per inch, against the original's
/// Save As Image under Wine (`context/dumps/f44a`, git-ignored; skipped where it is missing). The
/// original rounds each letter's advance up to a whole hundredth of the letters' height, so
/// letters laid out by their exact advances fall behind along the word (B15).
#[test]
fn journal_text_letters_stand_where_the_originals_do() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/f44a");
    if !root.join("p1.png").exists() {
        eprintln!("skipped: F44a's project and export are not on this machine");
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&root.join("save.sbm")).unwrap(),
    );
    let page = &pages.pages[0];
    let mut images = Images::new();
    images.add_project(&root);
    let ours = render_page(&mut gpu, &page.page, &mut images, page.dpi()).unwrap();
    let theirs = image::open(root.join("p1.png")).unwrap().to_rgba8();
    assert_eq!(ours.dimensions(), theirs.dimensions());
    // The text's box.
    let crop = |img: &RgbaImage| image::imageops::crop_imm(img, 800, 800, 400, 200).to_image();
    let (ours, theirs) = (crop(&ours), crop(&theirs));
    save(&ours, "journal-letters-ours");
    save(&theirs, "journal-letters-theirs");
    let off: u64 = ours
        .pixels()
        .zip(theirs.pixels())
        .map(|(a, b)| (0..3).map(|i| u64::from(a[i].abs_diff(b[i]))).sum::<u64>())
        .sum();
    let mean = off as f64 / f64::from(ours.width() * ours.height()) / 3.0;
    // The middle of the ink of the last letter, "s": the word's last 15 columns.
    let dark = |img: &RgbaImage, x: u32| -> f64 {
        (0..img.height()).map(|y| 255.0 - f64::from(img.get_pixel(x, y)[1])).sum()
    };
    let last_letter = |img: &RgbaImage| {
        let end = (0..img.width()).rev().find(|&x| dark(img, x) > 0.0).unwrap();
        let columns = || (end - 14..=end).map(|x| (f64::from(x), dark(img, x)));
        columns().map(|(x, d)| x * d).sum::<f64>() / columns().map(|(_, d)| d).sum::<f64>()
    };
    let (s_ours, s_theirs) = (last_letter(&ours), last_letter(&theirs));
    let ends = |img: &RgbaImage| {
        let mut inked = (0..img.width()).filter(|&x| dark(img, x) > 0.0);
        (inked.next().unwrap(), inked.next_back().unwrap())
    };
    eprintln!(
        "text box: mean {mean:.3} of 255; ink x {:?}, theirs {:?}; the s at {s_ours:.2}, theirs \
         {s_theirs:.2}",
        ends(&ours),
        ends(&theirs)
    );
    assert!(mean < 0.2, "the text box is {mean:.3} of 255 off");
    assert!((s_ours - s_theirs).abs() < 0.25, "the s is at {s_ours:.2}, theirs at {s_theirs:.2}");
}
