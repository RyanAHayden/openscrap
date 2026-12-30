//! Resizing each kind of item with and without Shift, and items snapping to the page's edge while
//! they are moved. What is expected was measured in the original, but for the reach
//! (research/snapping.md). Snapping to objects and middles is in tests/editor_snapping.rs, and while
//! resizing in tests/editor_resize_snapping.rs.

use std::cell::RefCell;

use egui::{Event, Modifiers, Pos2, Vec2, vec2};
use egui_kittest::Harness;
use openscrap::app::App;
use openscrap::editor::{
    Editor, Handle, Pointer, SNAP_REACH, bounds, corners, resized, snap_offset,
};
use openscrap::features::Extras;
use openscrap::model::{Item, ItemId, ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};
use openscrap::page_render::{Images, text_ink};
use openscrap::project::Document;
use openscrap::project_model::{LoadedPage, ProjectPages};

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers::COMMAND;

const BOX: Placement =
    Placement { x: 3.0, y: 3.0, size: Size { width: 4.0, height: 2.0 }, rotation: 0.0 };

fn photo() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

fn journal() -> ItemKind {
    ItemKind::Text(TextItem::new("Journal text", "", 20.0))
}

fn caption() -> ItemKind {
    ItemKind::Text(TextItem::caption("Caption"))
}

fn ribbon() -> ItemKind {
    ItemKind::Text(TextItem::ribbon("Ribbon"))
}

fn bendable_caption() -> ItemKind {
    ItemKind::Text(TextItem { bendable: true, ..TextItem::caption("Bendable") })
}

/// The app on a page of these items, all of them selected, the last one dominant.
fn app(items: &[(ItemKind, Placement)]) -> (RefCell<App>, Vec<ItemId>) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let ids: Vec<ItemId> =
        items.iter().map(|(kind, placement)| page.add(kind.clone(), *placement)).collect();
    let mut editor = Editor::new(page, Extras::none());
    editor.select(ids.clone());
    (RefCell::new(App::new(editor)), ids)
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 800.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn hold(h: &mut Harness<'_>, held: Modifiers) {
    h.event(Event::ModifiersChanged(held));
    h.run();
}

/// Press at this screen point with the first keys held, then move by each step with its keys held,
/// and let go.
fn drag(h: &mut Harness<'_>, from: Pos2, first: Modifiers, way: &[(Vec2, Modifiers)]) {
    hold(h, first);
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    let mut at = from;
    for (by, held) in way {
        hold(h, *held);
        for k in 1..=5 {
            h.hover_at(at + *by * (k as f32 / 5.0));
            h.run();
        }
        at += *by;
    }
    h.drop_at(at);
    h.run();
    hold(h, NONE);
}

fn item(app: &RefCell<App>, id: ItemId) -> Item {
    app.borrow().editor.page.get(id).unwrap().clone()
}

fn point_size(item: &Item) -> f64 {
    let ItemKind::Text(text) = &item.kind else { panic!("not a text") };
    text.point_size
}

/// Drag this handle of the box round one item of this kind by (across, down) inches.
fn resize(kind: ItemKind, handle: Handle, by: (f32, f32), held: Modifiers) -> Item {
    let (app, ids) = app(&[(kind, BOX)]);
    let mut h = harness(&app);
    let before = app.borrow().editor.page.clone();
    let handles = app.borrow().editor.handles();
    let at = handles.iter().find(|(which, _)| *which == handle).unwrap().1;
    // A side's middle handle turns the item on its outer half: take the inner one.
    let inward = match handle {
        Handle::Side(0) => vec2(0.0, 2.0),
        Handle::Side(1) => vec2(-2.0, 0.0),
        Handle::Side(2) => vec2(0.0, -2.0),
        Handle::Side(_) => vec2(2.0, 0.0),
        _ => Vec2::ZERO,
    };
    let scale = app.borrow().editor.points_per_inch;
    drag(&mut h, at + inward, held, &[(vec2(by.0, by.1) * scale, held)]);
    let after = item(&app, ids[0]);
    assert!(app.borrow_mut().editor.undo());
    assert_eq!(app.borrow().editor.page, before, "one Undo takes it all back");
    after
}

fn assert_box(item: &Item, x: f64, y: f64, w: f64, h: f64, what: &str) {
    let p = item.placement;
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    let fits = near(p.x, x) && near(p.y, y) && near(p.size.width, w) && near(p.size.height, h);
    assert!(fits, "{what}: {p:?}, not {x}, {y}, {w} x {h}");
}

#[test]
fn pictures_keep_their_aspect_by_a_corner_and_not_by_a_side_and_shift_flips_it() {
    let paper = ItemKind::Paper { paper: Paper::Solid(Rgba::BLACK) };
    let embellishment = ItemKind::Embellishment { source: String::new() };
    for kind in [photo(), embellishment, paper] {
        let what = format!("{kind:?}");
        let by = (1.0, 0.2);
        assert_box(&resize(kind.clone(), Handle::Corner(2), by, NONE), 3.0, 3.0, 5.0, 2.5, &what);
        assert_box(&resize(kind.clone(), Handle::Corner(2), by, SHIFT), 3.0, 3.0, 5.0, 2.2, &what);
        assert_box(&resize(kind.clone(), Handle::Side(1), by, NONE), 3.0, 3.0, 5.0, 2.0, &what);
        assert_box(&resize(kind, Handle::Side(1), by, SHIFT), 3.0, 3.0, 5.0, 2.5, &what);
    }
}

#[test]
fn captions_and_journal_text_keep_their_aspect_only_with_shift() {
    for kind in [caption(), journal()] {
        let what = format!("{kind:?}");
        let by = (1.0, 0.2);
        assert_box(&resize(kind.clone(), Handle::Corner(2), by, NONE), 3.0, 3.0, 5.0, 2.2, &what);
        assert_box(&resize(kind.clone(), Handle::Side(1), by, NONE), 3.0, 3.0, 5.0, 2.0, &what);
        assert_box(&resize(kind.clone(), Handle::Side(1), by, SHIFT), 3.0, 3.0, 5.0, 2.5, &what);
        let resized = resize(kind.clone(), Handle::Corner(2), by, SHIFT);
        assert_box(&resized, 3.0, 3.0, 5.0, 2.5, &what);
        let ItemKind::Text(text) = &kind else { unreachable!() };
        assert_eq!(point_size(&resized), text.point_size, "the letters keep their size: {what}");
    }
}

#[test]
fn ribbon_text_and_bendable_captions_resize_only_with_shift() {
    for (kind, letters) in [(ribbon(), 1.25), (bendable_caption(), 1.0)] {
        let what = format!("{kind:?}");
        let ItemKind::Text(text) = &kind else { unreachable!() };
        let size = text.point_size;
        // Without Shift the corners have control dots, that bend it (tests/editor_bend.rs).
        // Not by a whole inch: the letters' middle would snap to the page's.
        let moved = resize(kind.clone(), Handle::Side(1), (0.5, 0.2), NONE);
        assert_box(&moved, 3.5, 3.2, 4.0, 2.0, &what);
        assert_eq!(point_size(&moved), size);
        for handle in [Handle::Corner(2), Handle::Side(1)] {
            let resized = resize(kind.clone(), handle, (1.0, 0.2), SHIFT);
            assert_box(&resized, 3.0, 3.0, 5.0, 2.5, &what);
            let grown = point_size(&resized) / size;
            assert!((grown - letters).abs() < 0.01, "{what}: letters {grown} times as big");
        }
    }
}

#[test]
fn ribbon_text_goes_on_keeping_its_aspect_when_shift_is_let_go() {
    let (app, ids) = app(&[(ribbon(), BOX)]);
    let mut h = harness(&app);
    let (at, scale) =
        (app.borrow().editor.to_screen((7.0, 5.0)), app.borrow().editor.points_per_inch);
    let half = vec2(0.5, 0.1) * scale;
    drag(&mut h, at, SHIFT, &[(half, SHIFT), (half, NONE)]);
    assert_box(&item(&app, ids[0]), 3.0, 3.0, 5.0, 2.5, "ribbon text");
}

#[test]
fn a_caption_goes_on_keeping_its_aspect_only_when_its_resize_started_with_shift() {
    let (corner, side) = ((7.0, 5.0), (7.0, 4.0));
    for (kind, grabbed, first, height) in [
        (caption(), corner, SHIFT, 2.5),
        (caption(), side, SHIFT, 2.5),
        (caption(), corner, NONE, 2.2),
        (caption(), side, NONE, 2.0),
        // Journal text's corner is free again either way.
        (journal(), corner, SHIFT, 2.2),
        (journal(), corner, NONE, 2.2),
    ] {
        let (app, ids) = app(&[(kind.clone(), BOX)]);
        let mut h = harness(&app);
        let scale = app.borrow().editor.points_per_inch;
        // Just inside the outline: a side's middle handle turns the item on its outer half.
        let at = app.borrow().editor.to_screen(grabbed) - vec2(2.0, 0.0);
        let half = vec2(0.5, 0.1) * scale;
        drag(&mut h, at, first, &[(half, SHIFT), (half, NONE)]);
        let what = format!("{kind:?} by {grabbed:?}, pressed with {first:?}");
        assert_box(&item(&app, ids[0]), 3.0, 3.0, 5.0, height, &what);
    }
}

/// Drag one item placed at `start` from this page point by `with` inches with Shift held, then by
/// `without` with Shift let go.
fn let_go_halfway(
    kind: ItemKind,
    start: Placement,
    grabbed: (f64, f64),
    with: Vec2,
    without: Vec2,
) -> Item {
    let (app, ids) = app(&[(kind, start)]);
    let mut h = harness(&app);
    let before = app.borrow().editor.page.clone();
    let scale = app.borrow().editor.points_per_inch;
    let at = app.borrow().editor.to_screen(grabbed);
    drag(&mut h, at, SHIFT, &[(with * scale, SHIFT), (without * scale, NONE)]);
    let after = item(&app, ids[0]);
    assert!(app.borrow_mut().editor.undo());
    assert_eq!(app.borrow().editor.page, before, "one Undo takes it all back");
    after
}

#[test]
fn a_photos_corner_keeps_the_aspect_it_had_when_shift_was_let_go() {
    // The original's drag, in its 200 pixels an inch: a 600x400 photo, 60 screen pixels to the
    // right at 25% zoom, Shift let go after 25 of them, gives 837x479.
    let start = Placement::new(1.5, 1.5, 3.0, 2.0);
    let inches = |screen: f32| vec2(screen / 0.2531 / 200.0, 0.0);
    let p = let_go_halfway(photo(), start, (4.5, 3.5), inches(25.0), inches(35.0)).placement;
    let (w, h) = (p.size.width * 200.0, p.size.height * 200.0);
    assert!((w - 837.0).abs() < 1.0 && (h - 479.0).abs() < 1.0, "{w} x {h}, not 837 x 479");
    assert!((p.x - 1.5).abs() < 0.01 && (p.y - 1.5).abs() < 0.01, "the other corner stays: {p:?}");

    // By the top left corner, the bottom right one stays.
    let half = vec2(-0.5, 0.0);
    let grown = let_go_halfway(photo(), BOX, (3.0, 3.0), half, half);
    assert_box(&grown, 2.0, 5.0 - 2.0 / 0.9, 5.0, 2.0 / 0.9, "top left");
}

#[test]
fn a_side_keeps_the_other_measure_it_had_when_shift_was_let_go() {
    let half = vec2(0.5, 0.0);
    for kind in [journal(), photo()] {
        // Just inside the outline: a side's middle handle turns the item on its outer half.
        let what = format!("{kind:?}");
        let right = let_go_halfway(kind.clone(), BOX, (6.97, 4.0), half, half);
        assert_box(&right, 3.0, 3.0, 5.0, 2.25, &what);
        let left = let_go_halfway(kind.clone(), BOX, (3.03, 4.0), -half, -half);
        assert_box(&left, 2.0, 3.0, 5.0, 2.25, &what);
        let up = vec2(0.0, -0.5);
        let top = let_go_halfway(kind, BOX, (5.0, 3.03), up, up);
        assert_box(&top, 3.0, 2.0, 5.0, 3.0, &what);
    }
}

#[test]
fn shift_counts_when_the_button_goes_down_on_ribbon_text() {
    for (first, then, x, w) in [(SHIFT, NONE, 3.0, 5.0), (NONE, SHIFT, 4.0, 4.0)] {
        let (app, ids) = app(&[(ribbon(), BOX)]);
        let mut h = harness(&app);
        // Just inside the right side: a corner has a control dot without Shift.
        let at = app.borrow().editor.to_screen((7.0, 4.0)) - vec2(2.0, 0.0);
        let scale = app.borrow().editor.points_per_inch;
        drag(&mut h, at, first, &[(vec2(1.0, 0.0) * scale, then)]);
        let p = item(&app, ids[0]).placement;
        assert!((p.x - x).abs() < 0.01 && (p.size.width - w).abs() < 0.01, "{p:?}");
    }
}

#[test]
fn the_pointer_over_ribbon_texts_corner_resizes_only_with_shift() {
    let (app, _) = app(&[(ribbon(), BOX)]);
    let mut h = harness(&app);
    let pointer = |app: &RefCell<App>| {
        let app = app.borrow();
        app.editor.pointer_at(app.editor.to_screen((7.0, 5.0)))
    };
    assert_eq!(pointer(&app), Pointer::Bend);
    hold(&mut h, SHIFT);
    assert_eq!(pointer(&app), Pointer::Resize(egui::CursorIcon::ResizeNwSe));
}

#[test]
fn a_side_that_keeps_the_aspect_grows_from_the_top_or_left_side() {
    // Which corner stays: the top side keeps the bottom left, the left side the top right.
    let top = resize(photo(), Handle::Side(0), (0.0, -1.0), SHIFT);
    assert_box(&top, 3.0, 2.0, 6.0, 3.0, "top");
    let bottom = resize(photo(), Handle::Side(2), (0.0, 1.0), SHIFT);
    assert_box(&bottom, 3.0, 3.0, 6.0, 3.0, "bottom");
    let left = resize(photo(), Handle::Side(3), (-1.0, 0.0), SHIFT);
    assert_box(&left, 2.0, 3.0, 5.0, 2.5, "left");
}

#[test]
fn letters_grow_with_several_items_but_not_a_captions() {
    let at = |y| Placement::new(2.0, y, 4.0, 2.0);
    let (app, ids) = app(&[(caption(), at(1.0)), (journal(), at(3.0)), (ribbon(), at(5.0))]);
    let before: Vec<f64> = ids.iter().map(|id| point_size(&item(&app, *id))).collect();
    let mut h = harness(&app);
    let (at, scale) =
        (app.borrow().editor.to_screen((6.0, 7.0)), app.borrow().editor.points_per_inch);
    drag(&mut h, at, SHIFT, &[(vec2(-2.0, -3.0) * scale, SHIFT)]);
    let grown = |n: usize| point_size(&item(&app, ids[n])) / before[n];
    assert_eq!(grown(0), 1.0);
    assert!((grown(1) - 0.5).abs() < 0.01 && (grown(2) - 0.5).abs() < 0.01, "{}", grown(1));
}

#[test]
fn a_bendable_caption_is_known_from_its_project_file() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    page.add(caption(), BOX);
    let mut pages = ProjectPages::load(&Document::new_blank(""));
    pages.pages = vec![LoadedPage::new("Page 1", page)];
    let xml = pages.save().unwrap().to_xml();
    for (mode, bendable) in [("1", false), ("0", true)] {
        let xml = xml.replace("RectangleMode=\"1\"", &format!("RectangleMode=\"{mode}\""));
        let loaded = ProjectPages::load(&Document::parse_str(&xml).unwrap());
        let ItemKind::Text(text) = &loaded.pages[0].page.items()[0].kind else { panic!() };
        assert_eq!(text.bendable, bendable);
        let saved = loaded.save().unwrap().to_xml();
        assert!(saved.contains(&format!("RectangleMode=\"{mode}\"")), "saving keeps it");
    }
}

// ------------------------------------------------------------------ snapping

/// Move one item, grabbed in its middle, by this many screen points: where it was and is.
fn slide(kind: ItemKind, start: Placement, first: Modifiers, way: &[(Vec2, Modifiers)]) -> Item {
    let (app, ids) = app(&[(kind, start)]);
    let mut h = harness(&app);
    let middle = (start.x + start.size.width / 2.0, start.y + start.size.height / 2.0);
    let at = app.borrow().editor.to_screen(middle);
    drag(&mut h, at, first, way);
    item(&app, ids[0])
}

/// The screen points per inch of the page [`slide`] shows.
fn scale() -> f32 {
    let (app, _) = app(&[]);
    let _h = harness(&app);
    app.borrow().editor.points_per_inch
}

#[test]
fn an_edge_less_than_the_reach_from_the_pages_snaps_to_it() {
    let snap =
        |from: f64, to: f64| snap_offset([from, (from + to) / 2.0, to], [0.0, 6.0, 12.0], 0.06);
    assert_eq!(snap(0.05, 2.0), Some(-0.05));
    assert_eq!(snap(-0.05, 2.0), Some(0.05));
    assert_eq!(snap(0.06, 2.0), None);
    assert!((snap(9.0, 11.97).unwrap() - 0.03).abs() < 1e-9);
    assert_eq!(snap(0.02, 11.995), Some(12.0 - 11.995), "the nearest line");
}

#[test]
fn a_moved_photo_snaps_to_each_edge_of_the_page_within_the_reach() {
    let s = scale();
    for (gap, snaps) in
        [(SNAP_REACH - 0.5, true), (0.5 - SNAP_REACH, true), (SNAP_REACH + 0.5, false)]
    {
        let left = f64::from(gap / s);
        // The page's 12 inches less the photo's far edge at 7 across and 5 down.
        let ways = [
            (vec2(-3.0 * s + gap, 0.0), (if snaps { 0.0 } else { left }, 3.0)),
            (vec2(5.0 * s - gap, 0.0), (if snaps { 8.0 } else { 8.0 - left }, 3.0)),
            (vec2(0.0, -3.0 * s + gap), (3.0, if snaps { 0.0 } else { left })),
            (vec2(0.0, 7.0 * s - gap), (3.0, if snaps { 10.0 } else { 10.0 - left })),
        ];
        for (by, (x, y)) in ways {
            let p = slide(photo(), BOX, NONE, &[(by, NONE)]).placement;
            let near = (p.x - x).abs() < 1e-4 && (p.y - y).abs() < 1e-4;
            assert!(near, "gap {gap}, by {by}: {p:?}, not {x}, {y}");
        }
    }
}

#[test]
fn past_the_reach_the_item_is_back_under_the_pointer() {
    let s = scale();
    let to_edge = vec2(-3.0 * s + 1.0, 0.0);
    let p = slide(photo(), BOX, NONE, &[(to_edge, NONE), (vec2(40.0, 0.0), NONE)]).placement;
    assert!((p.x - f64::from(41.0 / s)).abs() < 1e-4, "{p:?}");
}

#[test]
fn ctrl_held_while_moving_stops_the_snapping() {
    let s = scale();
    let by = vec2(-3.0 * s + 2.0, 0.0);
    let free = slide(photo(), BOX, NONE, &[(by, CTRL)]).placement;
    assert!((free.x - f64::from(2.0 / s)).abs() < 1e-4, "{free:?}");
}

#[test]
fn a_move_kept_sideways_snaps_only_sideways() {
    let s = scale();
    let start = Placement::new(3.0, f64::from(2.0 / s), 4.0, 2.0);
    let p = slide(photo(), start, NONE, &[(vec2(-3.0 * s + 2.0, 0.0), SHIFT)]).placement;
    assert!(p.x.abs() < 1e-4 && p.y == start.y, "{p:?}");
}

#[test]
fn a_turned_photo_snaps_by_its_corners_and_text_by_its_letters() {
    let s = scale();
    let turned = BOX.rotated(30.0);
    let left = bounds(&turned)[0].0 as f32;
    let p = slide(photo(), turned, NONE, &[(vec2(-left * s + 2.0, 0.0), NONE)]).placement;
    assert!(bounds(&p)[0].0.abs() < 1e-4, "{p:?}");

    for kind in [ribbon(), journal(), caption(), bendable_caption()] {
        let ItemKind::Text(text) = &kind else { unreachable!() };
        let letters = |p: &Placement| text_ink(p, text, &Images::new()).unwrap()[0].0;
        let by = vec2(-letters(&BOX) as f32 * s + 2.0, 0.0);
        let p = slide(kind.clone(), BOX, NONE, &[(by, NONE)]).placement;
        assert!(letters(&p).abs() < 1e-3, "{kind:?}: letters at {}", letters(&p));
    }
}

#[test]
fn several_items_snap_as_one_box() {
    let s = scale();
    let (a, b) = (Placement::new(2.0, 2.0, 2.0, 2.0), Placement::new(5.0, 5.0, 2.0, 2.0));
    for (by, x) in [(-2.0 * s + 2.0, 0.0), (-5.0 * s + 2.0, f64::from(2.0 / s) - 3.0)] {
        let (app, ids) = app(&[(photo(), a), (photo(), b)]);
        let mut h = harness(&app);
        let at = app.borrow().editor.to_screen((6.0, 6.0));
        drag(&mut h, at, NONE, &[(vec2(by, 0.0), NONE)]);
        let (a, b) = (item(&app, ids[0]).placement, item(&app, ids[1]).placement);
        assert!((a.x - x).abs() < 1e-4 && (b.x - a.x - 3.0).abs() < 1e-9, "{a:?} {b:?}");
    }
}

#[test]
fn a_resized_photos_side_snaps_to_the_pages_edge() {
    let s = scale();
    let p = resize(photo(), Handle::Side(3), (-3.0 + 2.0 / s, 0.0), NONE).placement;
    assert!(p.x.abs() < 1e-9 && (p.size.width - 7.0).abs() < 1e-9, "{p:?}");
}

/// A 400 px photo turned 30 degrees, its sides dragged with Shift held in the original.
#[test]
fn a_turned_photos_sides_keep_the_corner_the_original_keeps() {
    let pixels = |x: f64, y: f64| (x / 200.0, y / 200.0);
    let start = Placement::new(8.5, 1.5, 2.0, 2.0).rotated(30.0);
    let middles = |p: &Placement| {
        let c = corners(p);
        [0, 1, 2, 3].map(|i| ((c[i].0 + c[(i + 1) % 4].0) / 2.0, (c[i].1 + c[(i + 1) % 4].1) / 2.0))
    };
    // The side, how far it was dragged in page pixels, and the first and third corner it gave.
    let moved = |x: f64, y: f64| (x / 0.34855, y / 0.34855);
    for (side, by, first, third) in [
        (0, moved(20.0, -35.0), (1884.62, 126.63), (2073.37, 831.04)),
        (1, moved(35.0, 20.0), (1826.79, 226.79), (2015.54, 931.2)),
        (2, moved(-20.0, 35.0), (1826.79, 226.79), (2015.54, 931.2)),
        (3, moved(-35.0, -20.0), (1726.63, 168.96), (1915.38, 873.37)),
    ] {
        let (at, by) = (middles(&start)[side], pixels(by.0, by.1));
        let c = corners(&resized(&start, Handle::Side(side), (at.0 + by.0, at.1 + by.1), true));
        for (got, want) in [(c[0], pixels(first.0, first.1)), (c[2], pixels(third.0, third.1))] {
            let near = (got.0 - want.0).abs() < 0.002 && (got.1 - want.1).abs() < 0.002;
            assert!(near, "side {side}: {got:?}, not {want:?}");
        }
    }
}
