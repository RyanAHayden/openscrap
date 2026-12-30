//! The edge or corner dragged in a resize snaps to the lines a move snaps to: a side, a corner that
//! is free and one that keeps the object's shape, and what stops it. The rules are in
//! research/snapping.md, "Snapping while resizing".

use std::cell::RefCell;
use std::path::Path;

use eframe::egui_wgpu;
use egui::{Event, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::Harness;
use openscrap::editor::{Editor, Handle, SNAP_GUIDE, SNAP_REACH, SnapGuide, resized};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size, TextItem};

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers::COMMAND;

/// Screen points per inch.
const ZOOM: f64 = 60.0;
const PAGE: Size = Size { width: 10.0, height: 8.0 };
/// What is resized: twice as wide as high, no line of it near another.
const RESIZED: Placement =
    Placement { x: 1.0, y: 5.0, size: Size { width: 2.0, height: 1.0 }, rotation: 0.0 };
/// Its lines are 4, 5.4 and 6.8 across and 1.2, 2.1 and 3 down.
const OTHER: Placement =
    Placement { x: 4.0, y: 1.2, size: Size { width: 2.8, height: 1.8 }, rotation: 0.0 };

fn photo() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

fn editor(items: &[(ItemKind, Placement)]) -> (RefCell<Editor>, Vec<ItemId>) {
    let mut page = Page::new(PAGE);
    let ids = items.iter().map(|(kind, at)| page.add(kind.clone(), *at)).collect();
    let mut editor = Editor::new(page, Extras::none());
    editor.points_per_inch = ZOOM as f32;
    (RefCell::new(editor), ids)
}

/// The other photo, and this item selected.
fn beside_other(kind: ItemKind, at: Placement) -> (RefCell<Editor>, ItemId) {
    let (editor, ids) = editor(&[(photo(), OTHER), (kind, at)]);
    editor.borrow_mut().select(vec![ids[1]]);
    (editor, ids[1])
}

/// The editor in a window, with a pointer that drags on it.
struct Window<'a> {
    harness: Harness<'a>,
    editor: &'a RefCell<Editor>,
    at: Pos2,
}

impl<'a> Window<'a> {
    fn new(editor: &'a RefCell<Editor>) -> Window<'a> {
        Window::with(editor, Harness::builder())
    }

    fn with(editor: &'a RefCell<Editor>, builder: egui_kittest::HarnessBuilder<()>) -> Window<'a> {
        let harness =
            builder.with_size(vec2(1000.0, 800.0)).build_ui(|ui| editor.borrow_mut().ui(ui));
        let mut window = Window { harness, editor, at: Pos2::ZERO };
        window.harness.run();
        window
    }

    fn hold(&mut self, held: Modifiers) {
        self.harness.event(Event::ModifiersChanged(held));
        self.harness.step();
    }

    fn move_to(&mut self, at: Pos2) {
        self.at = at;
        self.harness.event(Event::PointerMoved(at));
        self.harness.step();
    }

    fn button(&mut self, pressed: bool, modifiers: Modifiers) {
        let button = PointerButton::Primary;
        self.harness.event(Event::PointerButton { pos: self.at, button, pressed, modifiers });
        self.harness.step();
    }

    /// Press on this page point with these keys held.
    fn grab(&mut self, point: (f64, f64), held: Modifiers) {
        self.hold(held);
        let at = self.editor.borrow().to_screen(point);
        self.move_to(at);
        self.button(true, held);
    }

    /// Move the pointer by this many inches with these keys held, in a few steps.
    fn carry(&mut self, by: (f64, f64), held: Modifiers) {
        self.hold(held);
        let from = self.at;
        let by = vec2(by.0 as f32, by.1 as f32) * ZOOM as f32;
        for part in 1..=4 {
            self.move_to(from + by * (part as f32 / 4.0));
        }
    }

    fn placement(&self, id: ItemId) -> Placement {
        self.editor.borrow().page.placement(id).unwrap()
    }

    fn guides(&self) -> Vec<SnapGuide> {
        self.editor.borrow().snap_guides()
    }

    /// Where the upright guide lines are, and the level ones.
    fn lines(&self) -> (Vec<f64>, Vec<f64>) {
        let (upright, level): (Vec<SnapGuide>, Vec<SnapGuide>) =
            self.guides().into_iter().partition(|g| g.from.0 == g.to.0);
        (upright.iter().map(|g| g.from.0).collect(), level.iter().map(|g| g.from.1).collect())
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-5
}

/// Whether the placement goes from this corner to that one.
#[track_caller]
fn assert_box(p: Placement, from: (f64, f64), to: (f64, f64), what: &str) {
    let fits = near(p.x, from.0)
        && near(p.y, from.1)
        && near(p.x + p.size.width, to.0)
        && near(p.y + p.size.height, to.1);
    assert!(fits, "{what}: {p:?}, not {from:?} to {to:?}");
}

#[track_caller]
fn assert_lines(window: &Window, upright: &[f64], level: &[f64], what: &str) {
    let same =
        |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(*a, *b));
    let shown = window.lines();
    assert!(same(&shown.0, upright) && same(&shown.1, level), "{what}: guides at {shown:?}");
}

#[test]
fn a_dragged_side_snaps_to_each_line_of_an_object_and_of_the_page() {
    let (from, to) = ((RESIZED.x, RESIZED.y), (3.0, 6.0));
    // The side, a point on it off its middle handle, and the lines it can come to.
    let sides: [(usize, (f64, f64), &[f64]); 4] = [
        (0, (1.5, 5.0), &[1.2, 2.1, 3.0, 0.0, 4.0]),
        (1, (3.0, 5.2), &[4.0, 5.4, 6.8, 5.0, 10.0]),
        (2, (1.5, 6.0), &[8.0]),
        (3, (1.0, 5.2), &[0.0]),
    ];
    for (side, grabbed, lines) in sides {
        let level = side % 2 == 0;
        for (line, points) in lines.iter().flat_map(|line| [2.0, -2.0].map(|by| (*line, by))) {
            let what = format!("side {side} to {points} points from {line}");
            let (editor, id) = beside_other(photo(), RESIZED);
            let mut window = Window::new(&editor);
            window.grab(grabbed, NONE);
            let by = line + points / ZOOM - if level { grabbed.1 } else { grabbed.0 };
            // Along the side too: that does nothing.
            window.carry(if level { (0.3, by) } else { (by, 0.3) }, NONE);
            let (mut a, mut b) = (from, to);
            *[&mut a.1, &mut b.0, &mut b.1, &mut a.0][side] = line;
            assert_box(window.placement(id), a, b, &what);
            let (upright, across): (&[f64], &[f64]) =
                if level { (&[], &[line]) } else { (&[line], &[]) };
            assert_lines(&window, upright, across, &what);
        }
    }
}

#[test]
fn the_reach_is_a_moves() {
    for (points, snaps) in [(-0.5, true), (0.5, false)] {
        for sign in [1.0, -1.0] {
            let (editor, id) = beside_other(photo(), RESIZED);
            let mut window = Window::new(&editor);
            window.grab((3.0, 5.2), NONE);
            let right = 4.0 + sign * (f64::from(SNAP_REACH) + points) / ZOOM;
            window.carry((right - 3.0, 0.0), NONE);
            let to = if snaps { 4.0 } else { right };
            assert_box(window.placement(id), (1.0, 5.0), (to, 6.0), "the right side");
            assert_eq!(window.guides().len(), usize::from(snaps));
        }
    }
}

#[test]
fn a_free_corner_snaps_each_way_by_itself() {
    // Journal text's corner is free without Shift, a photo's with it.
    let journal = ItemKind::Text(TextItem::new("Journal text", "", 20.0));
    for (kind, held) in [(journal, NONE), (photo(), SHIFT)] {
        let (editor, id) = beside_other(kind, RESIZED);
        let mut window = Window::new(&editor);
        window.grab((3.0, 5.0), held);
        // Its top right corner near the other's left and bottom.
        window.carry((1.05, -1.9), held);
        assert_box(window.placement(id), (1.0, 3.0), (4.0, 6.0), "both");
        assert_lines(&window, &[4.0], &[3.0], "both");
        window.carry((0.3, 0.0), held);
        assert_box(window.placement(id), (1.0, 3.0), (4.35, 6.0), "only down");
        assert_lines(&window, &[], &[3.0], "only down");
        window.carry((-0.3, -0.35), held);
        assert_box(window.placement(id), (1.0, 2.75), (4.0, 6.0), "only across");
        assert_lines(&window, &[4.0], &[], "only across");
    }
}

#[test]
fn a_corner_that_keeps_the_shape_goes_to_the_nearest_line() {
    // Twice as wide as high from the bottom left corner at 1, 6.5: its top is at 5 when its right
    // is on the other's left, 4, and the top of the second photo is a little below that.
    let start = Placement { y: 5.5, ..RESIZED };
    for (gap, right, top) in [(0.02, 4.0, 5.0), (0.08, 3.92, 5.04)] {
        let second = Placement::new(7.0, 5.04, 1.5, 1.3);
        let (editor, ids) = editor(&[(photo(), OTHER), (photo(), second), (photo(), start)]);
        editor.borrow_mut().select(vec![ids[2]]);
        let mut window = Window::new(&editor);
        window.grab((3.0, 5.5), NONE);
        window.carry((1.0 - gap, -0.1), NONE);
        let p = window.placement(ids[2]);
        assert_box(p, (1.0, top), (right, 6.5), &format!("{gap} from the other's left"));
        assert!(near(p.size.width, 2.0 * p.size.height), "its shape: {p:?}");
        match right == 4.0 {
            true => assert_lines(&window, &[4.0], &[], "the nearest across"),
            false => assert_lines(&window, &[], &[5.04], "the nearest down"),
        }
    }
}

#[test]
fn a_side_that_keeps_the_shape_snaps_and_what_grows_along_does_not() {
    let (editor, id) = beside_other(photo(), RESIZED);
    let mut window = Window::new(&editor);
    window.grab((3.0, 5.2), SHIFT);
    window.carry((1.05, 0.0), SHIFT);
    assert_box(window.placement(id), (1.0, 5.0), (4.0, 6.5), "the right side");
    assert_lines(&window, &[4.0], &[], "the right side");
    // Its bottom, not dragged, 2 points from the page's.
    window.carry((2.95 - 2.0 / 30.0, 0.0), SHIFT);
    let right = 7.0 - 2.0 / 30.0;
    assert_box(window.placement(id), (1.0, 5.0), (right, 8.0 - 1.0 / 30.0), "the bottom");
    assert_lines(&window, &[], &[], "the bottom");
}

#[test]
fn ctrl_stops_it_while_it_is_held() {
    let (editor, id) = beside_other(photo(), RESIZED);
    let mut window = Window::new(&editor);
    window.grab((3.0, 5.2), NONE);
    window.carry((1.05, 0.0), CTRL);
    assert_box(window.placement(id), (1.0, 5.0), (4.05, 6.0), "with Ctrl");
    assert_eq!(window.guides(), []);
    window.carry((-0.02, 0.0), NONE);
    assert_box(window.placement(id), (1.0, 5.0), (4.0, 6.0), "Ctrl let go");
    assert_lines(&window, &[4.0], &[], "Ctrl let go");
    window.carry((0.01, 0.0), CTRL);
    assert_box(window.placement(id), (1.0, 5.0), (4.04, 6.0), "Ctrl pressed again");
    assert_eq!(window.guides(), []);
}

#[test]
fn the_switch_off_stops_it() {
    let (editor, id) = beside_other(photo(), RESIZED);
    editor.borrow_mut().snap = false;
    let mut window = Window::new(&editor);
    window.grab((3.0, 5.2), NONE);
    window.carry((1.05, 0.0), NONE);
    assert_box(window.placement(id), (1.0, 5.0), (4.05, 6.0), "off");
    assert_eq!(window.guides(), []);
}

#[test]
fn a_turned_object_does_not_snap() {
    for degrees in [30.0, 90.0] {
        let turned = Placement::new(2.0, 4.6, 2.0, 1.0).rotated(degrees);
        let (editor, id) = beside_other(photo(), turned);
        let mut window = Window::new(&editor);
        let corner = turned.corners()[2];
        window.grab(corner, SHIFT);
        // The corner 2 points from the page's middle, both ways.
        let to = (5.0 - 2.0 / ZOOM, 4.0 + 2.0 / ZOOM);
        // By way of a place farther out, so that it is not turned inside out on the way.
        window.carry((to.0 - corner.0, 1.0), SHIFT);
        window.carry((0.0, to.1 - corner.1 - 1.0), SHIFT);
        assert_eq!(window.guides(), [], "turned {degrees}");
        let free = resized(&turned, Handle::Corner(2), to, false);
        let p = window.placement(id);
        assert!(near(p.size.width, free.size.width) && near(p.x, free.x), "{p:?}, not {free:?}");
    }
}

#[test]
fn several_objects_and_a_group_snap_by_the_box_round_them() {
    // The box is 1 to 3 across and 5 to 6 down, as the one photo's; the second is turned.
    let (a, b) =
        (Placement::new(1.0, 5.0, 0.8, 0.9), Placement::new(2.4, 5.4, 0.6, 0.6).rotated(90.0));
    for grouped in [false, true] {
        let (editor, ids) = editor(&[(photo(), OTHER), (photo(), a), (photo(), b)]);
        let mut chosen = vec![ids[1], ids[2]];
        if grouped {
            chosen = vec![editor.borrow_mut().page.group_objects(&chosen).unwrap()];
        }
        editor.borrow_mut().select(chosen);
        let held = if grouped { NONE } else { SHIFT };
        let mut window = Window::new(&editor);
        window.grab((3.0, 6.0), held);
        // A little: not caught by their own lines.
        window.carry((0.05, 0.0), held);
        assert_eq!(window.guides(), [], "a small resize");
        window.carry((0.98, 0.0), held);
        // One and a half times as big from the top left corner, their right on the other's left.
        assert_box(window.placement(ids[1]), (1.0, 5.0), (2.2, 6.35), "the first");
        assert_box(window.placement(ids[2]), (3.1, 5.6), (4.0, 6.5), "the second");
        assert_lines(&window, &[4.0], &[], "grouped or not");
    }
}

#[test]
fn it_never_snaps_to_nothing_or_past_the_side_that_stays() {
    // The other's left is on the left side that stays, and its middle is past it.
    let other = Placement { x: 1.0, size: Size::new(5.0, 1.8), ..OTHER };
    for held in [NONE, SHIFT] {
        let (editor, ids) = editor(&[(photo(), other), (photo(), RESIZED)]);
        editor.borrow_mut().select(vec![ids[1]]);
        let mut window = Window::new(&editor);
        window.grab((3.0, 5.2), held);
        window.carry((-1.9, 0.0), held);
        let p = window.placement(ids[1]);
        assert!(near(p.x, 1.0) && near(p.size.width, 0.1), "{p:?}");
        assert_eq!(window.guides(), []);
        window.carry((-1.0, 0.0), held);
        let p = window.placement(ids[1]);
        assert!(near(p.x, 1.0) && p.size.width > 0.04 && p.size.height > 0.04, "{p:?}");
        assert_eq!(window.guides(), []);
    }
}

#[test]
fn guide_lines_go_along_both_objects_and_only_while_the_button_is_held() {
    let (editor, id) = beside_other(photo(), RESIZED);
    let mut window = Window::new(&editor);
    window.grab((3.0, 5.2), NONE);
    assert_eq!(window.guides(), [], "pressed, not moved");
    window.carry((1.05, 0.0), NONE);
    let guides = window.guides();
    assert_eq!(guides.len(), 1, "{guides:?}");
    assert!(near(guides[0].from.1, 1.2) && near(guides[0].to.1, 6.0), "{guides:?}");
    // Held still, it stays.
    window.harness.run();
    assert_eq!(window.guides(), guides);
    window.button(false, NONE);
    assert_eq!(window.guides(), []);
    assert_box(window.placement(id), (1.0, 5.0), (4.0, 6.0), "let go");
    assert!(editor.borrow_mut().undo());
    assert_box(window.placement(id), (1.0, 5.0), (3.0, 6.0), "one Undo");
}

#[test]
fn back_where_it_started_there_is_no_guide_line() {
    // Its right side is 3 points from the other's left at the start.
    let start = Placement { x: 1.95, ..RESIZED };
    let (editor, id) = beside_other(photo(), start);
    let mut window = Window::new(&editor);
    window.grab((3.95, 5.2), NONE);
    let from = window.at;
    window.move_to(from + vec2(12.0, 0.0));
    window.move_to(from + vec2(1.0, 0.0));
    assert_lines(&window, &[4.0], &[], "a point away");
    window.move_to(from);
    assert_eq!(window.placement(id), start);
    assert_eq!(window.guides(), []);
}

#[test]
fn a_ribbon_text_almost_without_height_snaps_by_its_width_only() {
    // Its bottom near the page's middle would make it many times as wide.
    let flat = Placement::new(1.0, 3.96, 2.0, 0.01);
    let (editor, id) = beside_other(ItemKind::Text(TextItem::ribbon("Ribbon")), flat);
    let mut window = Window::new(&editor);
    window.grab((3.0, 3.97), SHIFT);
    window.carry((0.6, 0.0), SHIFT);
    assert!(near(window.placement(id).size.width, 2.6), "{:?}", window.placement(id));
    window.carry((0.45, 0.0), SHIFT);
    assert!(near(window.placement(id).size.width, 3.0), "{:?}", window.placement(id));
}

#[test]
fn the_window_shows_the_guide_line_of_a_resize() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let Ok(rs) = made else {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
        return;
    };
    let (editor, _) = beside_other(photo(), RESIZED);
    editor.borrow_mut().attach_gpu(&rs).unwrap();
    let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs);
    let mut window = Window::with(&editor, Harness::builder().renderer(renderer));
    window.grab((3.0, 5.0), NONE);
    window.carry((1.05, -0.5), NONE);
    window.harness.run();
    let shown = window.harness.render().unwrap();
    shown.save(Path::new(env!("CARGO_TARGET_TMPDIR")).join("resize-snap-guide.png")).unwrap();
    let near = |p: &image::Rgba<u8>| (0..3).all(|c| p[c].abs_diff(SNAP_GUIDE[c]) < 12);
    let pixels = shown.pixels().filter(|p| near(p)).count();
    // From the other's top, 1.2, to the resized one's bottom, 6, at 60 pixels an inch.
    assert!((150..600).contains(&pixels), "{pixels} pixels: one thin line");
}
