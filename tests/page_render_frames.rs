//! Empty photo frames (a template's photo slot with no file chosen, `File=""`) are drawn as the
//! original draws them: light grey, not the warm placeholder of a picture that is not found.

use std::path::Path;

use image::RgbaImage;
use openscrap::model::{ItemId, ItemKind, Page, Paper, Placement, Rgba, Size};
use openscrap::page_render::{
    EMPTY_FRAME, EMPTY_FRAME_PROMPT_COLOUR, Gpu, Images, PLACEHOLDER, render_page,
};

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

fn save(img: &RgbaImage, name: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("page-render-shots");
    std::fs::create_dir_all(&dir).unwrap();
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

/// A point given in an item's own frame (fractions of its width and height, unturned) on the
/// page, in pixels at `ppi`.
fn on_page(p: &Placement, fx: f64, fy: f64, ppi: f64) -> (u32, u32) {
    let (w, h) = (p.size.width, p.size.height);
    let (dx, dy) = ((fx - 0.5) * w, (fy - 0.5) * h);
    let (sin, cos) = p.rotation.to_radians().sin_cos();
    let x = p.x + w / 2.0 + dx * cos - dy * sin;
    let y = p.y + h / 2.0 + dx * sin + dy * cos;
    ((x * ppi) as u32, (y * ppi) as u32)
}

fn max_diff(a: [u8; 3], b: [u8; 3]) -> u8 {
    (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap()
}

#[test]
fn an_empty_frame_is_grey_and_a_missing_photo_keeps_the_placeholder() {
    let Some(mut gpu) = gpu() else { return };
    let mut page = Page::new(Size::new(4.0, 2.0));
    page.background = Paper::Solid(Rgba { r: 30, g: 60, b: 90, a: 255 });
    let empty = Placement::new(0.25, 0.25, 1.5, 1.5).rotated(45.0);
    page.add(ItemKind::Photo { source: String::new() }, empty);
    let missing = Placement::new(2.25, 0.25, 1.5, 1.5);
    page.add(ItemKind::Photo { source: r"AutoPlay\Images\gone.jpg".into() }, missing);
    let ppi = 50.0;
    let out = render_page(&mut gpu, &page, &mut Images::new(), ppi).unwrap();
    save(&out, "empty-frame");
    let px = |(x, y): (u32, u32)| {
        let p = out.get_pixel(x, y).0;
        [p[0], p[1], p[2]]
    };
    let grey = [EMPTY_FRAME[0], EMPTY_FRAME[1], EMPTY_FRAME[2]];
    let warm = [PLACEHOLDER[0], PLACEHOLDER[1], PLACEHOLDER[2]];
    // Near a turned corner of the empty frame, and in its middle.
    for (fx, fy) in [(0.1, 0.1), (0.9, 0.85), (0.5, 0.3)] {
        let at = on_page(&empty, fx, fy, ppi);
        assert!(max_diff(px(at), grey) <= 2, "empty frame at {at:?}: {:?}", px(at));
    }
    let at = on_page(&missing, 0.5, 0.2, ppi);
    assert!(max_diff(px(at), warm) <= 2, "missing photo at {at:?}: {:?}", px(at));
}

/// The crafty template from the original (in the git-ignored `context/`, skipped where it is
/// missing): inside each empty frame, our page has the colour of the original's page image.
#[test]
fn the_crafty_templates_empty_frames_match_the_originals_page_image() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    let page = &pages.pages[0].page;
    let original = image::open(base.join("_pgImage_0.jpg")).unwrap().to_rgb8();
    let ppi = f64::from(original.width()) / page.size.width;
    let out = render_page(&mut gpu, page, &mut images, ppi).unwrap();
    save(&out, "crafty-frames");
    let frames: Vec<&Placement> = page
        .items()
        .iter()
        .filter(|it| matches!(&it.kind, ItemKind::Photo { source } if source.is_empty()))
        .map(|it| &it.placement)
        .collect();
    assert_eq!(frames.len(), 2, "crafty page 1 has two empty photo frames");
    for p in frames {
        // Above, beside and below the prompt (which is about 0.45 of the frame wide), well inside
        // the frame's edges (the page image is a small JPEG).
        for (fx, fy) in [(0.5, 0.25), (0.2, 0.5), (0.5, 0.75)] {
            let (x, y) = on_page(p, fx, fy, ppi);
            let theirs = original.get_pixel(x, y).0;
            let o = out.get_pixel(x, y).0;
            let ours = [o[0], o[1], o[2]];
            eprintln!("frame at ({x}, {y}): ours {ours:?}, original {theirs:?}");
            assert!(max_diff(ours, theirs) <= 6, "({x}, {y}): ours {ours:?}, original {theirs:?}");
        }
    }
}

/// The prompt in the crafty template's upper-right empty frame, measured in the running original
/// at 100% zoom (page pixels, 200 per inch; `research/empty-frame-prompt.md`): the ink of its
/// first line, "Double-click to", spans columns 1560 to 2016, from the top of its tall letters
/// (row 544) to its baseline (row 595); the second line's baseline is row 662 and its ink spans
/// columns 1569 to 2004; its colour is 128 grey. (F24 read the rows 27 pixels too high; T27
/// measured them again against a frame's edge.)
const ORIGINAL_PROMPT_LINE_1: (u32, u32, u32, u32) = (1560, 544, 2016, 595);
const ORIGINAL_PROMPT_LINE_2_BASELINE: u32 = 662;
const ORIGINAL_PROMPT_LINE_2_COLUMNS: (u32, u32) = (1569, 2004);

/// The prompt's ink lines in a box of a page drawn at 200 pixels per inch: for each line (rows
/// of ink with no gap), its first and last column and first and last row.
fn prompt_lines(img: &RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32) -> Vec<(u32, u32, u32, u32)> {
    let ink = |x: u32, y: u32| {
        let p = img.get_pixel(x, y).0;
        p[0] < 185 && p[0].abs_diff(p[2]) < 6 && p[0].abs_diff(p[1]) < 6
    };
    let mut lines: Vec<(u32, u32, u32, u32)> = Vec::new();
    for y in y0..y1 {
        let cols: Vec<u32> = (x0..x1).filter(|&x| ink(x, y)).collect();
        let (Some(&a), Some(&b)) = (cols.first(), cols.last()) else { continue };
        match lines.last_mut() {
            Some(l) if l.3 + 1 >= y => *l = (l.0.min(a), l.1, l.2.max(b), y),
            _ => lines.push((a, y, b, y)),
        }
    }
    lines
}

/// The crafty template drawn at the original's full size (200 pixels per inch): the empty
/// frame's prompt has the size, place, line spacing and colour the running original gives it.
#[test]
fn the_crafty_templates_prompt_matches_the_original_at_full_size() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    let page = &pages.pages[0].page;
    let out = render_page(&mut gpu, page, &mut images, 200.0).unwrap();
    save(&out, "crafty-prompt-full-size");
    // Inside the frame, clear of the embellishment's grey button above it.
    let lines = prompt_lines(&out, 1450, 520, 2130, 720);
    eprintln!("prompt lines: {lines:?}");
    // The first line has no descenders, so its last ink row is its baseline.
    let (l1, l2) = match lines.as_slice() {
        [a, b] => (*a, *b),
        other => panic!("two lines of prompt, found {other:?}"),
    };
    let (a, b) = (ORIGINAL_PROMPT_LINE_1, l1);
    for (what, theirs, ours) in
        [("left", a.0, b.0), ("top", a.1, b.1), ("right", a.2, b.2), ("baseline", a.3, b.3)]
    {
        assert!(theirs.abs_diff(ours) <= 3, "line 1 {what}: original {theirs}, ours {ours}");
    }
    let (c0, c1) = ORIGINAL_PROMPT_LINE_2_COLUMNS;
    assert!(c0.abs_diff(l2.0) <= 3 && c1.abs_diff(l2.2) <= 3, "line 2 columns: {l2:?}");
    // The second line's baseline: the last ink row of "select a", which has no descenders.
    let baseline_2 = prompt_lines(&out, l2.0, l2.1, l2.0 + 150, l2.3 + 1)[0].3;
    assert!(
        baseline_2.abs_diff(ORIGINAL_PROMPT_LINE_2_BASELINE) <= 3,
        "line 2 baseline: original {ORIGINAL_PROMPT_LINE_2_BASELINE}, ours {baseline_2}"
    );
    // The letters' solid middle is the prompt's colour.
    let mut counts = std::collections::HashMap::new();
    for x in l1.0..=l1.2 {
        for y in l1.1..=l1.3 {
            *counts.entry(out.get_pixel(x, y).0).or_insert(0u32) += 1;
        }
    }
    let ink = counts.iter().filter(|(p, _)| p[0] < 185).max_by_key(|(_, n)| **n).unwrap().0;
    let grey =
        [EMPTY_FRAME_PROMPT_COLOUR[0], EMPTY_FRAME_PROMPT_COLOUR[1], EMPTY_FRAME_PROMPT_COLOUR[2]];
    assert!(max_diff([ink[0], ink[1], ink[2]], grey) <= 2, "the prompt's ink is {ink:?}");
    assert_eq!(grey, [128, 128, 128], "the original's prompt grey");
    // The lower-left frame's prompt sits the same way on its frame's centre, as the original's
    // does (its 48% screenshot): its centre is 1195 page pixels left of and below the other's.
    let lower = prompt_lines(&out, 1450 - 1195, 520 + 1195, 2130 - 1195, 720 + 1195);
    let shifted: Vec<_> =
        lines.iter().map(|l| (l.0 - 1195, l.1 + 1195, l.2 - 1195, l.3 + 1195)).collect();
    assert_eq!(lower.len(), 2, "two lines of prompt in the lower-left frame: {lower:?}");
    for (theirs, ours) in shifted.iter().zip(&lower) {
        let near = |a: u32, b: u32| a.abs_diff(b) <= 2;
        assert!(
            near(theirs.0, ours.0) && near(theirs.1, ours.1) && near(theirs.2, ours.2),
            "lower-left prompt {ours:?}, expected near {theirs:?}"
        );
    }
}

/// An empty frame of another size than the crafty template's, and its prompt as the running
/// original draws it at 100% zoom (T27, T30, `research/empty-frame-prompt.md`), in page pixels at
/// 200 per inch: the frame's corners before its turn, its turn (degrees clockwise, about its
/// centre), and in the frame's own unturned axes the first line's ink (first and last column, top
/// row and baseline), the second line's baseline and its first and last column.
struct SizedFrame {
    frame: (f64, f64, f64, f64),
    turn: f64,
    line_1: (u32, u32, u32, u32),
    line_2_baseline: u32,
    line_2_columns: (u32, u32),
}

/// The crafty page with its upper-right and lower-left frames moved and resized: each frame
/// paired with the original's prompt in it. Saved in the original's file as the same template
/// with only the frames' corner points changed.
const SIZED_FRAMES: [(SizedFrame, SizedFrame); 2] = [
    // Square frames of 0.7 and 0.5 of the template's size.
    (
        SizedFrame {
            frame: (1424.59, 247.53, 2151.47, 974.41),
            turn: 0.0,
            line_1: (1628, 563, 1947, 599),
            line_2_baseline: 646,
            line_2_columns: (1634, 1938),
        },
        SizedFrame {
            frame: (333.44, 1546.41, 852.64, 2065.61),
            turn: 0.0,
            line_1: (479, 1772, 707, 1797),
            line_2_baseline: 1830,
            line_2_columns: (484, 701),
        },
    ),
    // A frame as wide as the template's and half as tall, and one half as wide and as tall.
    (
        SizedFrame {
            frame: (1268.83, 351.37, 2307.23, 870.57),
            turn: 0.0,
            line_1: (1636, 566, 1939, 600),
            line_2_baseline: 644,
            line_2_columns: (1642, 1931),
        },
        SizedFrame {
            frame: (333.44, 1286.81, 852.64, 2325.21),
            turn: 0.0,
            line_1: (479, 1772, 707, 1797),
            line_2_baseline: 1830,
            line_2_columns: (484, 701),
        },
    ),
];

/// The prompt is scaled with its frame, as a 4:3 picture fitted inside it, and sits where the
/// running original puts it in frames of four other sizes.
#[test]
fn the_prompt_in_frames_of_other_sizes_matches_the_original() {
    check_sized_frames(&SIZED_FRAMES, false, "prompt-sizes");
}

/// Frames bigger than the template's, and turned frames (T30). Measured in copies of the crafty
/// template whose page 1 keeps only its two empty frames (the template's mats and borders would
/// hide parts of these prompts), with the frames' corner points changed.
const BIGGER_AND_TURNED_FRAMES: [(SizedFrame, SizedFrame); 2] = [
    // A 1500-pixel square frame (scale 1.446) and one 1400 wide and 900 tall (scale 1.151).
    (
        SizedFrame {
            frame: (880.0, 20.0, 2380.0, 1520.0),
            turn: 0.0,
            line_1: (1302, 675, 1962, 749),
            line_2_baseline: 845,
            line_2_columns: (1315, 1944),
        },
        SizedFrame {
            frame: (20.0, 1480.0, 1420.0, 2380.0),
            turn: 0.0,
            line_1: (459, 1854, 984, 1913),
            line_2_baseline: 1990,
            line_2_columns: (469, 970),
        },
    ),
    // The template's frames turned 30 degrees about their centres: one 1038 wide and 519 tall,
    // and the 1038 square. The prompt turns with its frame and is sized by the frame's own sides,
    // as in the unturned frames of those sizes (within the 1 pixel the turn back costs).
    (
        SizedFrame {
            frame: (1268.83, 351.37, 2307.23, 870.57),
            turn: 30.0,
            line_1: (1637, 567, 1941, 601),
            line_2_baseline: 645,
            line_2_columns: (1643, 1932),
        },
        SizedFrame {
            frame: (73.84, 1286.81, 1112.24, 2325.21),
            turn: 30.0,
            line_1: (366, 1740, 823, 1791),
            line_2_baseline: 1858,
            line_2_columns: (375, 810),
        },
    ),
];

/// The prompt keeps scaling with its frame above the template's size, and turns with a turned
/// frame, sized by the frame's own sides, as the running original draws it.
#[test]
fn the_prompt_in_bigger_and_turned_frames_matches_the_original() {
    check_sized_frames(&BIGGER_AND_TURNED_FRAMES, true, "prompt-bigger-turned");
}

/// The page as seen in a turned frame's own axes: each pixel of the result is the page at that
/// point turned `degrees` clockwise about `centre` (page pixels), sampled bilinearly.
fn unturned(img: &RgbaImage, centre: (f64, f64), degrees: f64) -> RgbaImage {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (w, h) = img.dimensions();
    let at = |x: i64, y: i64, c: usize| -> f64 {
        if x < 0 || y < 0 || x >= i64::from(w) || y >= i64::from(h) {
            255.0
        } else {
            f64::from(img.get_pixel(x as u32, y as u32).0[c])
        }
    };
    RgbaImage::from_fn(w, h, |x, y| {
        let (dx, dy) = (f64::from(x) + 0.5 - centre.0, f64::from(y) + 0.5 - centre.1);
        let sx = centre.0 + dx * cos - dy * sin - 0.5;
        let sy = centre.1 + dx * sin + dy * cos - 0.5;
        let (x0, y0) = (sx.floor(), sy.floor());
        let (fx, fy) = (sx - x0, sy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let mut p = [0u8; 4];
        for (c, v) in p.iter_mut().enumerate() {
            let top = at(x0, y0, c) * (1.0 - fx) + at(x0 + 1, y0, c) * fx;
            let bottom = at(x0, y0 + 1, c) * (1.0 - fx) + at(x0 + 1, y0 + 1, c) * fx;
            *v = (top * (1.0 - fy) + bottom * fy).round() as u8;
        }
        image::Rgba(p)
    })
}

/// The crafty page with its upper-right and lower-left empty frames moved, resized and turned as
/// `pairs` give, each pair drawn once: each frame's prompt is checked against the original's in
/// the frame's own axes, within 3 pixels. `bare` keeps only the two frames on the page.
fn check_sized_frames(pairs: &[(SizedFrame, SizedFrame)], bare: bool, name: &str) {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/dumps/r3/crafty");
    let file = base.join("_sbm_template.sbm");
    if !file.exists() {
        eprintln!("skipped: {} is not on this machine", file.display());
        return;
    }
    let Some(mut gpu) = gpu() else { return };
    let pages = openscrap::project_model::ProjectPages::load(
        &openscrap::project::Document::read(&file).unwrap(),
    );
    let mut images = Images::new();
    images.add_project(&base);
    let ppi = 200.0;
    for (n, (upper, lower)) in pairs.iter().enumerate() {
        let mut page = pages.pages[0].page.clone();
        if bare {
            let others: Vec<ItemId> = page
                .items()
                .iter()
                .filter(|it| !matches!(&it.kind, ItemKind::Photo { source } if source.is_empty()))
                .map(|it| it.id)
                .collect();
            for id in others {
                page.remove(id).unwrap();
            }
        }
        let mut frames: Vec<(ItemId, f64)> = page
            .items()
            .iter()
            .filter(|it| matches!(&it.kind, ItemKind::Photo { source } if source.is_empty()))
            .map(|it| (it.id, it.placement.y))
            .collect();
        assert_eq!(frames.len(), 2, "crafty page 1 has two empty photo frames");
        frames.sort_by(|a, b| a.1.total_cmp(&b.1));
        for ((id, _), sized) in frames.iter().zip([upper, lower]) {
            let (x0, y0, x1, y1) = sized.frame;
            page.move_to(*id, x0 / ppi, y0 / ppi).unwrap();
            page.resize(*id, Size::new((x1 - x0) / ppi, (y1 - y0) / ppi)).unwrap();
            page.rotate_to(*id, sized.turn).unwrap();
        }
        let page_image = render_page(&mut gpu, &page, &mut images, ppi).unwrap();
        save(&page_image, &format!("{name}-{n}"));
        for sized in [upper, lower] {
            let (x0, y0, x1, y1) = sized.frame;
            let turned_back;
            let out = if sized.turn == 0.0 {
                &page_image
            } else {
                turned_back = unturned(&page_image, ((x0 + x1) / 2.0, (y0 + y1) / 2.0), sized.turn);
                &turned_back
            };
            let (a, top, b, base_1) = sized.line_1;
            let below = sized.line_2_baseline + (sized.line_2_baseline - base_1) / 2;
            let lines = prompt_lines(out, a - 30, top - 15, b + 30, below);
            eprintln!("frame {:?}: prompt lines {lines:?}", sized.frame);
            let (l1, l2) = match lines.as_slice() {
                [l1, l2] => (*l1, *l2),
                other => panic!("two lines of prompt in {:?}, found {other:?}", sized.frame),
            };
            for (what, theirs, ours) in [
                ("line 1 left", a, l1.0),
                ("line 1 top", top, l1.1),
                ("line 1 right", b, l1.2),
                ("line 1 baseline", base_1, l1.3),
                ("line 2 left", sized.line_2_columns.0, l2.0),
                ("line 2 right", sized.line_2_columns.1, l2.2),
            ] {
                assert!(
                    theirs.abs_diff(ours) <= 3,
                    "{what} in {:?}: original {theirs}, ours {ours}",
                    sized.frame
                );
            }
            // The second line's baseline: the last ink row of "select a", which has no
            // descenders (its first third).
            let third = (l2.2 - l2.0) / 3;
            let base_2 = prompt_lines(out, l2.0, l2.1, l2.0 + third, l2.3 + 1)[0].3;
            assert!(
                base_2.abs_diff(sized.line_2_baseline) <= 3,
                "line 2 baseline in {:?}: original {}, ours {base_2}",
                sized.frame,
                sized.line_2_baseline
            );
        }
    }
}
