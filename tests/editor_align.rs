//! The Align menu and toolbar: each command, to the dominant object and to the page. The numbers
//! are what the original saved for the same page (research/align.md): 2400 page pixels are 12
//! inches.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::commands::Command;
use openscrap::app::{App, align};
use openscrap::editor::{Editor, bounds, corners};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size, TextItem, TextKind};
use openscrap::page_render::text_ink;
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};

/// Page pixels per inch.
const DPI: f64 = 200.0;

fn frame() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

/// A placement in page pixels.
fn at(x: f64, y: f64, w: f64, h: f64, turn: f64) -> Placement {
    Placement::new(x / DPI, y / DPI, w / DPI, h / DPI).rotated(turn)
}

/// The page measured in the original: A, B turned by 30 degrees, C, D turned by 340, and F.
fn measured() -> (App, [ItemId; 5]) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let ids = [
        at(200.0, 250.0, 600.0, 400.0, 0.0),
        at(1100.0, 300.0, 500.0, 300.0, 30.0),
        at(300.0, 1100.0, 300.0, 700.0, 0.0),
        at(1200.0, 1300.0, 400.0, 200.0, 340.0),
        at(1700.0, 900.0, 350.0, 250.0, 0.0),
    ]
    .map(|placement| page.add(frame(), placement));
    (App::new(Editor::new(page, Extras::none())), ids)
}

fn placed(app: &App, id: ItemId) -> Placement {
    app.editor.page.get(id).unwrap().placement
}

/// An item's middle, width and height in page pixels.
fn pixels(app: &App, id: ItemId) -> [f64; 4] {
    let p = placed(app, id);
    let (w, h) = (p.size.width, p.size.height);
    [p.x + w / 2.0, p.y + h / 2.0, w, h].map(|v| v * DPI)
}

/// Run a command on A, B and C of the measured page, B turned and A the dominant one, and check
/// where the three are: middle, width and height.
fn check(command: &Command, to_page: bool, expected: [[f64; 4]; 3]) {
    let (mut app, ids) = measured();
    let [a, b, c, ..] = ids;
    app.editor.select(vec![c, b, a]);
    if to_page {
        assert!(align::TO_PAGE.run(&mut app));
    }
    let before = app.editor.page.clone();
    assert!(command.run(&mut app), "{} is lit", command.name);
    for (id, expected) in [a, b, c].into_iter().zip(expected) {
        let now = pixels(&app, id);
        let close = now.iter().zip(expected).all(|(n, e)| (n - e).abs() < 0.03);
        assert!(close, "{} to page {to_page}: {now:?}, not {expected:?}", command.name);
    }
    assert_eq!(placed(&app, b).rotation, 30.0, "turns are kept");
    assert_eq!(app.editor.selection(), [c, b, a]);
    app.editor.undo();
    assert_eq!(app.editor.page, before, "{} is one Undo step", command.name);
    assert!(!app.editor.can_undo());
}

const A: [f64; 4] = [500.0, 450.0, 600.0, 400.0];
const B: [f64; 4] = [1350.0, 450.0, 500.0, 300.0];
const C: [f64; 4] = [450.0, 1450.0, 300.0, 700.0];

/// An item moved to this middle.
fn moved(item: [f64; 4], x: f64, y: f64) -> [f64; 4] {
    [x, y, item[2], item[3]]
}

#[test]
fn edges_and_centers_line_up_with_the_dominant_object() {
    check(&align::LEFT, false, [A, moved(B, 491.51, 450.0), moved(C, 350.0, 1450.0)]);
    check(&align::CENTER_HORIZONTAL, false, [A, moved(B, 500.0, 450.0), moved(C, 500.0, 1450.0)]);
    check(&align::RIGHT, false, [A, moved(B, 508.49, 450.0), moved(C, 650.0, 1450.0)]);
    check(&align::TOP, false, [A, moved(B, 1350.0, 504.90), moved(C, 450.0, 600.0)]);
    check(&align::CENTER_VERTICAL, false, [A, B, moved(C, 450.0, 450.0)]);
    check(&align::BOTTOM, false, [A, moved(B, 1350.0, 395.10), moved(C, 450.0, 300.0)]);
}

#[test]
fn edges_and_centers_line_up_with_the_page() {
    let across = |a, b, c| [moved(A, a, 450.0), moved(B, b, 450.0), moved(C, c, 1450.0)];
    let down = |a, b, c| [moved(A, 500.0, a), moved(B, 1350.0, b), moved(C, 450.0, c)];
    check(&align::LEFT, true, across(300.0, 291.51, 150.0));
    check(&align::CENTER_HORIZONTAL, true, across(1200.0, 1200.0, 1200.0));
    check(&align::RIGHT, true, across(2100.0, 2108.49, 2250.0));
    check(&align::TOP, true, down(200.0, 254.90, 350.0));
    check(&align::CENTER_VERTICAL, true, down(1200.0, 1200.0, 1200.0));
    check(&align::BOTTOM, true, down(2200.0, 2145.10, 2050.0));
}

#[test]
fn distribute_leaves_even_gaps_between_the_outer_two_or_the_pages_edges() {
    check(&align::DISTRIBUTE_VERTICAL, false, [moved(A, 500.0, 902.45), B, C]);
    check(&align::DISTRIBUTE_HORIZONTAL, false, [A, B, moved(C, 929.25, 1450.0)]);
    let down = [moved(A, 500.0, 1104.90), moved(B, 1350.0, 254.90), moved(C, 450.0, 2050.0)];
    check(&align::DISTRIBUTE_VERTICAL, true, down);
    let across = [moved(A, 300.0, 450.0), moved(B, 2108.49, 450.0), moved(C, 1208.49, 1450.0)];
    check(&align::DISTRIBUTE_HORIZONTAL, true, across);
}

#[test]
fn same_width_and_height_go_by_the_turned_outline_and_keep_shape_and_center() {
    let c_as_wide = [450.0, 1450.0, 600.0, 1400.0];
    check(&align::SAME_WIDTH, false, [A, [1350.0, 450.0, 514.57, 308.74], c_as_wide]);
    let c_as_high = [450.0, 1450.0, 171.43, 400.0];
    check(&align::SAME_HEIGHT, false, [A, [1350.0, 450.0, 392.30, 235.38], c_as_high]);
    let b = [1350.0, 450.0, 2058.29, 1234.97];
    let wide = [[500.0, 450.0, 2400.0, 1600.0], b, [450.0, 1450.0, 2400.0, 5600.0]];
    check(&align::SAME_WIDTH, true, wide);
    let b = [1350.0, 450.0, 2353.82, 1412.29];
    let high = [[500.0, 450.0, 3600.0, 2400.0], b, [450.0, 1450.0, 1028.57, 2400.0]];
    check(&align::SAME_HEIGHT, true, high);
}

#[test]
fn same_size_is_the_size_before_the_turn_and_keeps_the_top_left_corner() {
    let b = [1368.30, 518.30, 600.0, 400.0];
    check(&align::SAME_SIZE, false, [A, b, [600.0, 1300.0, 600.0, 400.0]]);
    let whole = |x, y| [x, y, 2400.0, 2400.0];
    let all = [whole(1400.0, 1450.0), whole(1647.73, 1834.33), whole(1500.0, 2300.0)];
    check(&align::SAME_SIZE, true, all);
}

#[test]
fn a_turned_dominant_object_counts_by_its_outline_but_gives_its_own_size() {
    for (command, a) in [
        (&align::LEFT, [1358.49, 450.0, 600.0, 400.0]),
        (&align::TOP, [500.0, 395.10, 600.0, 400.0]),
        (&align::SAME_WIDTH, [500.0, 450.0, 583.01, 388.68]),
        (&align::SAME_HEIGHT, [500.0, 450.0, 764.71, 509.81]),
        (&align::SAME_SIZE, [450.0, 400.0, 500.0, 300.0]),
    ] {
        let (mut app, [first, turned, ..]) = measured();
        app.editor.select(vec![first, turned]);
        assert!(command.run(&mut app));
        let now = pixels(&app, first);
        assert!(now.iter().zip(a).all(|(n, e)| (n - e).abs() < 0.03), "{}: {now:?}", command.name);
        let kept = pixels(&app, turned);
        assert!(kept.iter().zip(B).all(|(n, e)| (n - e).abs() < 1e-9), "the dominant one stays");
    }
}

#[test]
fn one_object_alone_goes_only_to_the_page() {
    let (mut app, [_, b, ..]) = measured();
    app.editor.select(vec![b]);
    assert!(!align::LEFT.run(&mut app) && !align::SAME_SIZE.run(&mut app));
    align::TO_PAGE.run(&mut app);
    assert!(align::DISTRIBUTE_VERTICAL.run(&mut app));
    assert!(align::DISTRIBUTE_HORIZONTAL.run(&mut app));
    let now = pixels(&app, b);
    assert!((now[0] - 1200.0).abs() < 1e-6 && (now[1] - 1200.0).abs() < 1e-6, "{now:?}");
    app.editor.deselect();
    assert!(!align::LEFT.enabled(&app) && align::TO_PAGE.enabled(&app));
}

#[test]
fn distribute_takes_objects_by_their_left_edges_not_their_right_ones() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let wide = page.add(frame(), at(100.0, 1700.0, 2000.0, 200.0, 0.0));
    let inside = page.add(frame(), at(300.0, 1950.0, 300.0, 100.0, 0.0));
    let last = page.add(frame(), at(1500.0, 2100.0, 200.0, 150.0, 0.0));
    let mut app = App::new(Editor::new(page, Extras::none()));
    app.editor.select(vec![last, wide, inside]);
    align::DISTRIBUTE_HORIZONTAL.run(&mut app);
    let left = |id| (placed(&app, id).x * DPI).round();
    assert_eq!([left(wide), left(inside), left(last)], [100.0, 1650.0, 1500.0]);
}

#[test]
fn a_command_that_moves_nothing_is_no_undo_step() {
    let (mut app, [a, b, ..]) = measured();
    app.editor.select(vec![a, b]);
    assert!(align::DISTRIBUTE_HORIZONTAL.run(&mut app), "two objects are the outer two");
    assert!(!app.editor.can_undo());
}

/// A folder with a font, so letters are the same size on every machine.
///
/// The font is put there once, before any test looks, and left alone when it is there already:
/// a folder listed while a file in it is being replaced can come out empty, and the text would
/// then be measured in another font of this machine.
fn fonts() -> PathBuf {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    let make = || {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("editor-align-fonts");
        let file = root.join("Fonts").join("Ubuntu-Light.ttf");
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

/// An upright frame, and a turned text of this kind that is selected first.
fn with_text(kind: TextKind, turn: f64) -> (App, ItemId, ItemId) {
    let mut text = TextItem::new("Beach day", "Ubuntu", 20.0);
    text.kind = kind;
    let mut page = Page::new(Size::new(12.0, 12.0));
    let words = page.add(ItemKind::Text(text), at(1200.0, 1300.0, 600.0, 200.0, turn));
    let photo = page.add(frame(), at(200.0, 250.0, 600.0, 400.0, 0.0));
    let mut app = App::new(Editor::new(page, Extras::none()));
    app.editor.images.add_root(fonts());
    app.editor.select(vec![words, photo]);
    (app, words, photo)
}

fn ink(app: &App, id: ItemId) -> [f64; 4] {
    let item = app.editor.page.get(id).unwrap();
    let ItemKind::Text(text) = &item.kind else { panic!("{item:?}") };
    let [from, to] = text_ink(&item.placement, text, &app.editor.images).unwrap();
    [from.0, from.1, to.0, to.1].map(|v| v * DPI)
}

fn point_size(app: &App, id: ItemId) -> f64 {
    let ItemKind::Text(text) = &app.editor.page.get(id).unwrap().kind else { panic!() };
    text.point_size
}

#[test]
fn text_lines_up_by_its_letters_not_its_box() {
    for kind in [TextKind::Caption, TextKind::Journal, TextKind::Ribbon] {
        let (mut app, words, _) = with_text(kind, 340.0);
        let [from, _] = bounds(&placed(&app, words));
        assert!((ink(&app, words)[0] - from.0 * DPI).abs() > 1.0, "{kind:?}: the two differ");
        align::LEFT.run(&mut app);
        align::BOTTOM.run(&mut app);
        let now = ink(&app, words);
        assert!((now[0] - 200.0).abs() < 0.1 && (now[3] - 650.0).abs() < 0.1, "{kind:?}: {now:?}");
    }
}

#[test]
fn same_width_scales_text_about_the_middle_of_its_letters() {
    for kind in [TextKind::Caption, TextKind::Journal, TextKind::Ribbon] {
        let (mut app, words, _) = with_text(kind, 340.0);
        let before = ink(&app, words);
        align::SAME_WIDTH.run(&mut app);
        let now = ink(&app, words);
        // Ribbon text keeps its 3 pixels between curve and letters, whatever their size, as the
        // original does (its file's `DistBelowPath` stays): they are that much less than grown.
        let grown = 600.0 / (before[2] - before[0]);
        let near = if kind == TextKind::Ribbon { 3.0 * (grown - 1.0) } else { 1.0 };
        assert!((now[2] - now[0] - 600.0).abs() < near, "{kind:?}: {now:?}");
        let middle = |i: [f64; 4]| (i[0] + i[2], i[1] + i[3]);
        let (was, is) = (middle(before), middle(now));
        let off = (was.0 - is.0).abs().max((was.1 - is.1).abs());
        assert!(off < 2.0 * near, "{kind:?}: {was:?} {is:?}");
        // A caption's letters fill its box whatever their size.
        let expected = if kind == TextKind::Caption { 20.0 } else { 20.0 * grown };
        assert!((point_size(&app, words) - expected).abs() < 0.05, "{kind:?}");
    }
}

#[test]
fn same_size_gives_a_caption_and_journal_text_the_box_and_keeps_the_letters_size() {
    for kind in [TextKind::Caption, TextKind::Journal] {
        let (mut app, words, _) = with_text(kind, 340.0);
        let corner = corners(&placed(&app, words))[0];
        align::SAME_SIZE.run(&mut app);
        let p = placed(&app, words);
        assert!((p.size.width - 3.0).abs() < 1e-9 && (p.size.height - 2.0).abs() < 1e-9);
        let now = corners(&p)[0];
        assert!((now.0 - corner.0).abs() < 1e-9 && (now.1 - corner.1).abs() < 1e-9);
        assert_eq!(point_size(&app, words), 20.0, "{kind:?}");
    }
}

/// Ribbon text's control points on the page, in page pixels.
fn curve(app: &App, id: ItemId) -> Vec<(f64, f64)> {
    let item = app.editor.page.get(id).unwrap();
    let ItemKind::Text(text) = &item.kind else { panic!("{item:?}") };
    let [a, b, _, d] = corners(&item.placement);
    let point = |&(x, y): &(f64, f64)| {
        let along = |a: f64, b: f64, d: f64| (a + (b - a) * x + (d - a) * y) * DPI;
        (along(a.0, b.0, d.0), along(a.1, b.1, d.1))
    };
    let arch = vec![(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)];
    if text.curve.is_empty() { &arch } else { &text.curve }.iter().map(point).collect()
}

/// Same Size stretches a ribbon's curve across and down the page, about the middle of its two
/// ends, even when it is turned, and a saved project keeps the new shape.
#[test]
fn same_size_stretches_ribbon_text_about_the_middle_of_its_ends() {
    for turn in [0.0, 340.0] {
        let (mut app, words, _) = with_text(TextKind::Ribbon, turn);
        // Its page in a project, so it can be saved.
        let blank = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project/blank.sbm");
        let mut project = ProjectPages::load(&Document::read(&blank).unwrap());
        project.pages = vec![LoadedPage::new("Page 1", app.editor.page)];
        app.editor = Editor::from_project(project, None, Extras::none()).unwrap();
        app.editor.images.add_root(fonts());
        app.editor.select(app.editor.page.ids());

        let (was, before, size) = (curve(&app, words), ink(&app, words), point_size(&app, words));
        align::SAME_SIZE.run(&mut app);
        let by = (600.0 / (before[2] - before[0]), 400.0 / (before[3] - before[1]));
        let middle = ((was[0].0 + was[2].0) / 2.0, (was[0].1 + was[2].1) / 2.0);
        let expected = was
            .iter()
            .map(|p| (middle.0 + (p.0 - middle.0) * by.0, middle.1 + (p.1 - middle.1) * by.1));
        let now = curve(&app, words);
        for (now, expected) in now.iter().zip(expected) {
            let off = (now.0 - expected.0).hypot(now.1 - expected.1);
            assert!(off < 0.01, "turned {turn}: {now:?}, not {expected:?}");
        }
        let mean = ((by.0 * by.0 + by.1 * by.1) / 2.0).sqrt();
        assert!((point_size(&app, words) - size * mean).abs() < 0.001);

        let saved = app.editor.project().unwrap().save().unwrap();
        let again = ProjectPages::load(&saved).pages.remove(0).page;
        let id = again.ids()[0];
        let again = curve(&App::new(Editor::new(again, Extras::none())), id);
        for (now, again) in now.iter().zip(again) {
            assert!((now.0 - again.0).hypot(now.1 - again.1) < 0.01, "turned {turn}: saved as is");
        }
    }
}

#[test]
fn a_pinned_object_stays_but_others_align_with_it() {
    for command in [&align::LEFT, &align::BOTTOM, &align::SAME_WIDTH, &align::SAME_SIZE] {
        let (mut app, [a, b, c, ..]) = measured();
        app.editor.page.set_pinned(b, true);
        app.editor.select(vec![c, b, a]);
        assert!(command.run(&mut app));
        assert_eq!(pixels(&app, b), pixels(&measured().0, b), "{}", command.name);
        assert_ne!(pixels(&app, c), pixels(&measured().0, c), "{}", command.name);
    }
    let (mut app, [a, _, c, ..]) = measured();
    app.editor.page.set_pinned(a, true);
    app.editor.select(vec![c, a]);
    assert!(align::LEFT.run(&mut app));
    assert!((placed(&app, c).x - 1.0).abs() < 1e-9, "a pinned object can be the dominant one");
    // To Page would move the dominant object too.
    app.editor.align_to_page = true;
    assert!(align::LEFT.run(&mut app));
    assert!((placed(&app, a).x - 1.0).abs() < 1e-9 && placed(&app, c).x.abs() < 1e-9);
}

#[test]
fn distribute_passes_over_a_pinned_object() {
    // The original's page and numbers: the third frame is pinned, and the second goes to 1051.
    let mut page = Page::new(Size::new(12.0, 12.0));
    let ids = [
        at(300.0, 1800.0, 500.0, 300.0, 0.0),
        at(502.0, 1100.0, 600.0, 400.0, 0.0),
        at(1300.0, 1000.0, 400.0, 300.0, 0.0),
        at(1902.0, 1000.0, 400.0, 300.0, 0.0),
    ]
    .map(|placement| page.add(frame(), placement));
    page.set_pinned(ids[2], true);
    let mut app = App::new(Editor::new(page, Extras::none()));
    app.editor.select(ids.to_vec());
    assert!(align::DISTRIBUTE_HORIZONTAL.run(&mut app));
    let lefts = ids.map(|id| (placed(&app, id).x * DPI).round());
    assert_eq!(lefts, [300.0, 1051.0, 1300.0, 1902.0]);
}

/// A at the top and a group of two frames, as measured in the original: 300 by 200 pixels at
/// (1000, 850).
fn with_group() -> (App, ItemId, [ItemId; 3]) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let a = page.add(frame(), at(200.0, 250.0, 600.0, 400.0, 0.0));
    let first = page.add(frame(), at(1000.0, 850.0, 200.0, 150.0, 0.0));
    let second = page.add(frame(), at(1150.0, 900.0, 150.0, 150.0, 0.0));
    let group = page.group_objects(&[first, second]).unwrap();
    let mut app = App::new(Editor::new(page, Extras::none()));
    app.editor.select(vec![group, a]);
    (app, a, [group, first, second])
}

/// The left, top, width and height of an object, in page pixels.
fn frame_of(app: &App, id: ItemId) -> [f64; 4] {
    let p = app.editor.page.placement(id).unwrap();
    [p.x, p.y, p.size.width, p.size.height].map(|v| (v * DPI * 100.0).round() / 100.0)
}

#[test]
fn a_group_is_aligned_and_sized_by_its_box_and_keeps_its_shape() {
    for (command, expected) in [
        (
            &align::LEFT,
            [
                [200.0, 850.0, 300.0, 200.0],
                [200.0, 850.0, 200.0, 150.0],
                [350.0, 900.0, 150.0, 150.0],
            ],
        ),
        (
            &align::SAME_WIDTH,
            [
                [850.0, 750.0, 600.0, 400.0],
                [850.0, 750.0, 400.0, 300.0],
                [1150.0, 850.0, 300.0, 300.0],
            ],
        ),
        (
            &align::SAME_SIZE,
            [
                [1000.0, 850.0, 600.0, 400.0],
                [1000.0, 850.0, 400.0, 300.0],
                [1300.0, 950.0, 300.0, 300.0],
            ],
        ),
    ] {
        let (mut app, _, group) = with_group();
        let before = app.editor.page.clone();
        assert!(command.run(&mut app));
        assert_eq!(group.map(|id| frame_of(&app, id)), expected, "{}", command.name);
        app.editor.undo();
        assert_eq!(app.editor.page, before, "{}", command.name);
    }
    // Into a target of another shape it fits whole: 265 by 238 gives 265 by 176.67.
    let (mut app, a, [group, ..]) = with_group();
    app.editor.place(a, at(200.0, 250.0, 265.0, 238.0, 0.0));
    assert!(align::SAME_SIZE.run(&mut app));
    assert_eq!(frame_of(&app, group), [1000.0, 850.0, 265.0, 176.67]);
    // And as the dominant object, its box is what others follow.
    app.editor.select(vec![a, group]);
    assert!(align::LEFT.run(&mut app));
    assert_eq!(frame_of(&app, a)[0], 1000.0);
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(1000.0, 720.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

#[test]
fn the_shortcuts_and_the_toolbar_run_the_commands() {
    let (mut app, [a, _, c, ..]) = measured();
    app.toolbars.align = true;
    app.editor.select(vec![c, a]);
    let app = RefCell::new(app);
    let mut h = harness(&app);
    let on = |h: &Harness<'_>| {
        let button = h.get_by_role_and_label(Role::Button, "To Page");
        button.accesskit_node().toggled() == Some(Toggled::True)
    };
    assert!(!on(&h), "To Page is off at first");

    h.key_press_modifiers(Modifiers::COMMAND.plus(Modifiers::ALT), Key::Num1);
    h.run();
    assert!((placed(&app.borrow(), c).x - 1.0).abs() < 1e-9, "Ctrl+Alt+1 is Left");

    h.get_by_role_and_label(Role::Button, "To Page").click();
    h.run();
    assert!(on(&h) && app.borrow().editor.align_to_page);
    h.get_by_role_and_label(Role::Button, "Align Left").click();
    h.run();
    assert!(placed(&app.borrow(), c).x.abs() < 1e-9 && placed(&app.borrow(), a).x.abs() < 1e-9);

    h.key_press_modifiers(Modifiers::COMMAND.plus(Modifiers::ALT), Key::Num9);
    h.run();
    assert!(!on(&h), "Ctrl+Alt+9 turns it off again");
}
