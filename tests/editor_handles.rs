//! The selected item's resize and rotate handles, and Undo and Redo of moves, resizes and turns.
//! The last tests drive the handles through egui (egui_kittest, no GPU) and undo back to the start
//! page.

use std::cell::RefCell;

use egui::{Pos2, vec2};
use openscrap::editor::{
    EDGE_REACH, Editor, HANDLE_RADIUS, HANDLE_REACH, Handle, MIN_SIDE, Pointer, ROTATE_REACH,
    UNDO_LEVELS, corners, handle_under, keeps_aspect, resize_cursor, resized, rotated,
};
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size, TextItem};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn near_pt(a: (f64, f64), b: (f64, f64)) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

fn photo() -> ItemKind {
    ItemKind::Photo { source: "a.jpg".into() }
}

#[test]
fn a_corner_resize_keeps_the_opposite_corner() {
    let start = Placement::new(1.0, 1.0, 4.0, 2.0);
    let p = resized(&start, Handle::Corner(2), (7.0, 4.0), false);
    assert!(near_pt((p.x, p.y), (1.0, 1.0)), "{p:?}");
    assert!(near(p.size.width, 6.0) && near(p.size.height, 3.0), "{p:?}");

    let p = resized(&start, Handle::Corner(0), (2.0, 2.0), false);
    assert!(near_pt(corners(&p)[2], (5.0, 3.0)), "{p:?}");
    assert!(near(p.size.width, 3.0) && near(p.size.height, 1.0), "{p:?}");
}

#[test]
fn a_turned_item_resizes_in_its_own_frame() {
    let start = Placement::new(2.0, 2.0, 4.0, 2.0).rotated(30.0);
    let fixed = corners(&start)[0];
    // Drag the bottom-right corner to where a 6 x 3 box turned the same way has it.
    let want = Placement::new(0.0, 0.0, 6.0, 3.0).rotated(30.0);
    let shift = (fixed.0 - corners(&want)[0].0, fixed.1 - corners(&want)[0].1);
    let target = (corners(&want)[2].0 + shift.0, corners(&want)[2].1 + shift.1);
    let p = resized(&start, Handle::Corner(2), target, false);
    assert!(near(p.size.width, 6.0) && near(p.size.height, 3.0), "{p:?}");
    assert!(near(p.rotation, 30.0));
    assert!(near_pt(corners(&p)[0], fixed), "the top-left corner stays: {p:?}");
}

#[test]
fn a_side_resize_changes_one_side_only() {
    let start = Placement::new(1.0, 1.0, 4.0, 2.0);
    let p = resized(&start, Handle::Side(1), (8.0, 99.0), false);
    assert!(near_pt((p.x, p.y), (1.0, 1.0)) && near(p.size.width, 7.0), "{p:?}");
    assert!(near(p.size.height, 2.0), "{p:?}");
    let p = resized(&start, Handle::Side(0), (-5.0, 0.5), false);
    assert!(near(p.y, 0.5) && near(p.size.height, 2.5) && near(p.size.width, 4.0), "{p:?}");
}

#[test]
fn keeping_the_aspect_scales_both_sides() {
    let start = Placement::new(0.0, 0.0, 4.0, 2.0);
    let p = resized(&start, Handle::Corner(2), (8.0, 3.0), true);
    assert!(near(p.size.width, 8.0) && near(p.size.height, 4.0), "{p:?}");
    let p = resized(&start, Handle::Side(1), (6.0, 1.0), true);
    assert!(near(p.size.width, 6.0) && near(p.size.height, 3.0), "{p:?}");
    // It grows down from its top side, as in the original (research/snapping.md).
    assert!(near(p.y, 0.0), "{p:?}");
}

#[test]
fn a_resize_past_the_fixed_corner_stops_at_the_smallest_size() {
    let start = Placement::new(1.0, 1.0, 4.0, 2.0);
    let p = resized(&start, Handle::Corner(2), (-3.0, -3.0), false);
    assert!(near(p.size.width, MIN_SIDE) && near(p.size.height, MIN_SIDE), "{p:?}");
    assert!(near_pt((p.x, p.y), (1.0, 1.0)), "{p:?}");
    // Keeping the aspect, the shorter side stops at the smallest size and the shape is kept.
    let p = resized(&start, Handle::Corner(2), (-3.0, -3.0), true);
    assert!(near(p.size.height, MIN_SIDE) && near(p.size.width, 2.0 * MIN_SIDE), "{p:?}");
}

#[test]
fn which_handles_keep_the_aspect() {
    let text = ItemKind::Text(TextItem::new("Hi", "Noto Sans", 20.0));
    assert!(keeps_aspect(&photo(), Handle::Corner(0), false));
    assert!(!keeps_aspect(&photo(), Handle::Side(1), false));
    assert!(!keeps_aspect(&photo(), Handle::Corner(0), true), "Shift flips it");
    assert!(keeps_aspect(&photo(), Handle::Side(1), true));
    assert!(!keeps_aspect(&text, Handle::Corner(0), false));
    assert!(keeps_aspect(&text, Handle::Corner(0), true));
}

#[test]
fn the_rotate_handle_turns_by_the_angle_swept_round_the_centre() {
    let start = Placement::new(0.0, 0.0, 2.0, 2.0).rotated(10.0);
    // Centre (1, 1): from straight right to straight down is a quarter turn clockwise.
    let p = rotated(&start, (3.0, 1.0), (1.0, 4.0));
    assert!(near(p.rotation, 100.0), "{p:?}");
    assert!(near_pt((p.x, p.y), (0.0, 0.0)) && near(p.size.width, 2.0), "{p:?}");
    let p = rotated(&start, (3.0, 1.0), (1.0, -4.0));
    assert!(near(p.rotation, 280.0), "{p:?}");
}

#[test]
fn undo_and_redo_walk_the_history() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id = page.add(photo(), Placement::new(1.0, 1.0, 2.0, 2.0));
    let start = page.clone();
    let mut ed = Editor::new(page, Extras::none());
    assert!(!ed.can_undo() && !ed.undo());

    let before = ed.page.clone();
    ed.move_by(id, 1.0, 0.0);
    ed.remember(before);
    let moved = ed.page.clone();
    let before = ed.page.clone();
    ed.place(id, Placement::new(2.0, 1.0, 3.0, 3.0).rotated(45.0));
    ed.remember(before);
    let turned = ed.page.clone();

    assert!(ed.undo());
    assert_eq!(ed.page, moved);
    assert!(ed.undo());
    assert_eq!(ed.page, start);
    assert!(!ed.undo());
    assert!(ed.redo() && ed.redo());
    assert_eq!(ed.page, turned);
    assert!(!ed.redo());

    // A new change after an undo drops what was undone.
    ed.undo();
    let before = ed.page.clone();
    ed.move_by(id, 0.0, 1.0);
    ed.remember(before);
    assert!(!ed.can_redo());
}

#[test]
fn undo_keeps_the_originals_ten_levels() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id = page.add(photo(), Placement::new(1.0, 1.0, 2.0, 2.0));
    let mut ed = Editor::new(page, Extras::none());
    for _ in 0..UNDO_LEVELS + 3 {
        let before = ed.page.clone();
        ed.move_by(id, 0.1, 0.0);
        ed.remember(before);
    }
    let mut n = 0;
    while ed.undo() {
        n += 1;
    }
    assert_eq!(n, UNDO_LEVELS);
    let x = ed.page.get(id).unwrap().placement.x;
    assert!(near(x, 1.0 + 0.1 * 3.0), "the oldest three moves are kept: {x}");
}

// ------------------------------------------------------------------ through egui

/// Press at `from`, move to `to` in a few steps, release.
fn drag(h: &mut egui_kittest::Harness<'_>, from: Pos2, to: Pos2) {
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 4.0));
        h.run();
    }
    h.drop_at(to);
    h.run();
}

fn handle_pos(ed: &Editor, which: Handle) -> Pos2 {
    ed.handles().into_iter().find(|(h, _)| *h == which).unwrap().1
}

fn press_key(h: &mut egui_kittest::Harness<'_>, key: egui::Key, modifiers: egui::Modifiers) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

#[test]
fn the_handles_resize_and_turn_and_undo_goes_back_to_the_start_page() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id = page.add(photo(), Placement::new(3.0, 3.0, 4.0, 2.0));
    let mut ed = Editor::new(page, Extras::none());
    ed.selected = Some(id);
    let start = ed.page.clone();
    let ed = RefCell::new(ed);
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 560.0))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let ppi = f64::from(ed.borrow().points_per_inch);

    // The right side handle's inner half (its outer half turns), one inch further right: wider,
    // same height.
    let from = handle_pos(&ed.borrow(), Handle::Side(1)) - vec2(2.0, 0.0);
    drag(&mut h, from, from + vec2(ppi as f32, 0.0));
    let after_side = ed.borrow().page.get(id).unwrap().placement;
    assert!((after_side.size.width - 5.0).abs() < 0.02, "{after_side:?}");
    assert!((after_side.size.height - 2.0).abs() < 1e-9, "{after_side:?}");
    assert!((after_side.x - 3.0).abs() < 1e-9, "the left side stays: {after_side:?}");

    // The bottom-right corner, half an inch down: a photo keeps its aspect.
    let from = handle_pos(&ed.borrow(), Handle::Corner(2));
    drag(&mut h, from, from + vec2(0.0, (ppi / 2.0) as f32));
    let after_corner = ed.borrow().page.get(id).unwrap().placement;
    let aspect = after_corner.size.width / after_corner.size.height;
    assert!((aspect - 2.5).abs() < 0.02, "aspect kept: {after_corner:?}");
    assert!(after_corner.size.height > 2.4, "{after_corner:?}");
    assert!((after_corner.x - 3.0).abs() < 1e-6 && (after_corner.y - 3.0).abs() < 1e-6);

    // Just outside the top-right corner (the rotate zone), swept a quarter turn clockwise
    // about the centre.
    let (centre, from) = {
        let e = ed.borrow();
        let p = after_corner;
        let centre = e.to_screen((p.x + p.size.width / 2.0, p.y + p.size.height / 2.0));
        let corner = handle_pos(&e, Handle::Corner(1));
        (centre, corner + (corner - centre).normalized() * 10.0)
    };
    assert_eq!(ed.borrow().handle_at(from), Some(Handle::Rotate));
    let r = from - centre;
    let to = centre + vec2(-r.y, r.x);
    drag(&mut h, from, to);
    let after_turn = ed.borrow().page.get(id).unwrap().placement;
    assert!((after_turn.rotation - 90.0).abs() < 1.0, "{after_turn:?}");
    assert!((after_turn.size.width - after_corner.size.width).abs() < 1e-9);
    assert_eq!(ed.borrow().selected, Some(id), "dragging a handle keeps the selection");

    // A move of the body, then Ctrl+Z four times: back to the start page.
    let body = {
        let e = ed.borrow();
        let p = after_turn;
        e.to_screen((p.x + p.size.width / 2.0, p.y + p.size.height / 2.0))
    };
    drag(&mut h, body, body + vec2(30.0, 30.0));
    let moved = ed.borrow().page.clone();
    assert_ne!(moved.get(id).unwrap().placement.x, after_turn.x);
    assert_eq!(ed.borrow().selected, Some(id));

    for _ in 0..4 {
        press_key(&mut h, egui::Key::Z, egui::Modifiers::COMMAND);
    }
    assert_eq!(ed.borrow().page, start, "four undos go back to the start page");
    assert!(!ed.borrow().can_undo());

    // Ctrl+Y does them all again.
    for _ in 0..4 {
        press_key(&mut h, egui::Key::Y, egui::Modifiers::COMMAND);
    }
    assert_eq!(ed.borrow().page, moved);
}

#[test]
fn a_click_without_a_drag_leaves_nothing_to_undo() {
    let ed = RefCell::new(Editor::sample(Extras::none()));
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 520.0))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    let at = handle_pos(&ed.borrow(), Handle::Corner(0));
    drag(&mut h, at, at);
    h.run();
    assert!(!ed.borrow().can_undo());
}

#[test]
fn a_handle_grabbed_off_its_centre_does_not_jump() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id = page.add(photo(), Placement::new(3.0, 3.0, 4.0, 2.0));
    let mut ed = Editor::new(page, Extras::none());
    ed.selected = Some(id);
    let ed = RefCell::new(ed);
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(560.0, 560.0))
        .build_ui(|ui| ed.borrow_mut().ui(ui));
    h.run();
    // Two points inside the right side's handle (outside it turns), then one inch (40 points)
    // further right.
    let from = handle_pos(&ed.borrow(), Handle::Side(1)) + vec2(-2.0, 1.0);
    drag(&mut h, from, from + vec2(40.0, 0.0));
    let p = ed.borrow().page.get(id).unwrap().placement;
    assert!((p.size.width - 5.0).abs() < 1e-3, "{p:?}");
}

/// A 100 x 60 point box with its top-left at (100, 100), unturned, as screen corners.
fn screen_box() -> [Pos2; 4] {
    [
        Pos2::new(100.0, 100.0),
        Pos2::new(200.0, 100.0),
        Pos2::new(200.0, 160.0),
        Pos2::new(100.0, 160.0),
    ]
}

#[test]
fn the_pointer_finds_handles_sides_and_the_rotate_zone_as_in_the_original() {
    let c = screen_box();
    // Round handles: a corner and a side middle grab within their reach.
    assert_eq!(handle_under(c, Pos2::new(200.0, 160.0)), Some(Handle::Corner(2)));
    assert_eq!(handle_under(c, Pos2::new(204.0, 164.0)), Some(Handle::Corner(2)));
    assert_eq!(handle_under(c, Pos2::new(150.0, 104.0)), Some(Handle::Side(0)));
    // The whole side grabs, not only its middle handle.
    assert_eq!(handle_under(c, Pos2::new(120.0, 100.0 + EDGE_REACH)), Some(Handle::Side(0)));
    assert_eq!(handle_under(c, Pos2::new(203.0, 110.0)), Some(Handle::Side(1)));
    assert_eq!(handle_under(c, Pos2::new(120.0, 157.0)), Some(Handle::Side(2)));
    assert_eq!(handle_under(c, Pos2::new(97.0, 150.0)), Some(Handle::Side(3)));
    // Just outside a corner, beyond both sides: the rotate zone, out to ROTATE_REACH.
    assert_eq!(handle_under(c, Pos2::new(208.0, 168.0)), Some(Handle::Rotate));
    assert_eq!(handle_under(c, Pos2::new(92.0, 92.0)), Some(Handle::Rotate));
    assert_eq!(handle_under(c, Pos2::new(200.0 + ROTATE_REACH - 1.0, 161.0)), Some(Handle::Rotate));
    assert_eq!(handle_under(c, Pos2::new(214.0, 174.0)), None, "past the reach");
    // Beside a side but outside its band and away from its middle, or inside the box: no handle.
    assert_eq!(handle_under(c, Pos2::new(120.0, 90.0)), None);
    assert_eq!(handle_under(c, Pos2::new(150.0, 130.0)), None);
    // Outside a side's middle handle, even on it: the rotate half disc (B7).
    assert_eq!(handle_under(c, Pos2::new(150.0, 90.0)), Some(Handle::Rotate));
    assert_eq!(handle_under(c, Pos2::new(203.0, 130.0)), Some(Handle::Rotate));
    // A corner handle grabs a little beyond its drawn circle.
    let just_past_drawn = Pos2::new(200.0 - HANDLE_REACH + 0.5, 160.0 - HANDLE_REACH + 4.0);
    assert!((just_past_drawn - c[2]).length() > HANDLE_RADIUS);
    assert_eq!(handle_under(c, just_past_drawn), Some(Handle::Corner(2)));
}

/// Read in the original under Wine (T34), upright and turned: inside the item, a side's middle
/// handle grabs no deeper than the rest of its side.
#[test]
fn a_side_handle_grabs_no_deeper_than_its_side_as_in_the_original() {
    for degrees in [0.0, 10.0, 30.0, 45.0, 90.0, 120.0, 210.0] {
        let c = measured_frame(degrees);
        let centre = c[0] + (c[2] - c[0]) / 2.0;
        for i in 0..4 {
            let along = (c[(i + 1) % 4] - c[i]).normalized();
            let middle = c[i] + (c[(i + 1) % 4] - c[i]) / 2.0;
            let inward = (centre - middle).normalized();
            for aside in [0.0, 25.0] {
                let at = |depth: f32| handle_under(c, middle + along * aside + inward * depth);
                let what = format!("{degrees} degrees, side {i}, {aside} px aside");
                assert_eq!(at(EDGE_REACH - 0.5), Some(Handle::Side(i)), "{what}");
                assert_eq!(at(EDGE_REACH + 0.5), None, "{what}");
            }
        }
    }
}

#[test]
fn the_zones_turn_with_the_item() {
    let p = Placement::new(2.0, 2.0, 4.0, 2.0).rotated(30.0);
    let c = corners(&p).map(|(x, y)| Pos2::new(x as f32 * 40.0, y as f32 * 40.0));
    let centre = c[0] + (c[2] - c[0]) / 2.0;
    let out = (c[1] - centre).normalized();
    assert_eq!(handle_under(c, c[1] + out * 10.0), Some(Handle::Rotate));
    // On the right side's band, just inside (just outside, near the middle, it turns).
    let side =
        c[1] + (c[2] - c[1]) / 3.0 + (centre - c[1] - (c[2] - c[1]) / 2.0).normalized() * 2.0;
    assert_eq!(handle_under(c, side), Some(Handle::Side(1)));
    let mid = c[1] + (c[2] - c[1]) / 2.0;
    assert_eq!(handle_under(c, mid + (mid - centre).normalized() * 10.0), Some(Handle::Rotate));
}

/// The screen corners of the 1038 x 519 frame of `research/ui-inventory.md` ("Rotate zones round
/// the side handles"), centred at (1700, 600) on the 2400 px page and turned `degrees` clockwise,
/// as the original drew it at 25% zoom (0.25314 screen px per page px, page at (336.03, 117.03)).
fn measured_frame(degrees: f64) -> [Pos2; 4] {
    let p = Placement::new((1700.0 - 519.2) / 200.0, (600.0 - 259.6) / 200.0, 5.192, 2.596)
        .rotated(degrees);
    corners(&p).map(|(x, y)| {
        Pos2::new((x * 200.0 * 0.25314 + 336.03) as f32, (y * 200.0 * 0.25314 + 117.03) as f32)
    })
}

/// Points read in the original (Windows, B7): for each side middle, (x, y, what it does), with
/// `None` for the move or plain pointer. `out` is about 10 px outside the middle handle, `aside`
/// 10 px out and 9 px along the side, `past` 20 px out, beyond the half disc.
fn assert_measured(degrees: f64, points: &[(f32, f32, Option<Handle>)]) {
    let c = measured_frame(degrees);
    for &(x, y, want) in points {
        assert_eq!(handle_under(c, Pos2::new(x, y)), want, "{degrees} degrees, ({x}, {y})");
    }
}

#[test]
fn every_side_handle_has_a_rotate_half_disc_outside_as_in_the_original() {
    use Handle::{Rotate, Side};
    // Upright: out, aside and past for the top, right, bottom and left middles.
    #[rustfmt::skip]
    assert_measured(0.0, &[
        (766.0, 193.0, Some(Rotate)), (776.0, 195.0, Some(Rotate)), (766.0, 183.0, None),
        (908.0, 269.0, Some(Rotate)), (908.0, 277.0, Some(Rotate)), (918.0, 269.0, None),
        (766.0, 345.0, Some(Rotate)), (758.0, 345.0, Some(Rotate)), (766.0, 355.0, None),
        (625.0, 269.0, Some(Rotate)), (625.0, 261.0, Some(Rotate)), (615.0, 269.0, None),
    ]);
    // Turned 30 degrees clockwise (T33's case, where all four middles have the zone too).
    #[rustfmt::skip]
    assert_measured(30.0, &[
        (805.0, 204.0, Some(Rotate)), (811.0, 210.0, Some(Rotate)), (809.0, 194.0, None),
        (888.0, 339.0, Some(Rotate)), (884.0, 347.0, Some(Rotate)), (898.0, 345.0, None),
        (728.0, 334.0, Some(Rotate)), (720.0, 330.0, Some(Rotate)), (724.0, 344.0, None),
        (643.0, 199.0, Some(Rotate)), (649.0, 191.0, Some(Rotate)), (635.0, 193.0, None),
    ]);
    #[rustfmt::skip]
    assert_measured(10.0, &[
        (780.0, 194.0, Some(Rotate)), (788.0, 196.0, Some(Rotate)), (782.0, 184.0, None),
        (906.0, 294.0, Some(Rotate)), (904.0, 302.0, Some(Rotate)), (916.0, 296.0, None),
        (753.0, 344.0, Some(Rotate)), (745.0, 342.0, Some(Rotate)), (751.0, 354.0, None),
        (627.0, 244.0, Some(Rotate)), (629.0, 236.0, Some(Rotate)), (617.0, 242.0, None),
    ]);
    #[rustfmt::skip]
    assert_measured(45.0, &[
        (819.0, 216.0, Some(Rotate)), (825.0, 222.0, Some(Rotate)), (827.0, 208.0, None),
        (867.0, 368.0, Some(Rotate)), (861.0, 374.0, Some(Rotate)), (873.0, 376.0, None),
        (712.0, 323.0, Some(Rotate)), (706.0, 317.0, Some(Rotate)), (706.0, 331.0, None),
        (667.0, 168.0, Some(Rotate)), (673.0, 164.0, Some(Rotate)), (659.0, 162.0, None),
    ]);
    #[rustfmt::skip]
    assert_measured(60.0, &[
        (831.0, 232.0, Some(Rotate)), (835.0, 238.0, Some(Rotate)), (841.0, 226.0, None),
        (838.0, 391.0, Some(Rotate)), (830.0, 395.0, Some(Rotate)), (842.0, 401.0, None),
        (703.0, 306.0, Some(Rotate)), (697.0, 298.0, Some(Rotate)), (691.0, 312.0, None),
        (695.0, 147.0, Some(Rotate)), (703.0, 143.0, Some(Rotate)), (691.0, 137.0, None),
    ]);
    #[rustfmt::skip]
    assert_measured(90.0, &[
        (842.0, 269.0, Some(Rotate)), (840.0, 277.0, Some(Rotate)), (852.0, 269.0, None),
        (766.0, 410.0, Some(Rotate)), (758.0, 410.0, Some(Rotate)), (766.0, 420.0, None),
        (691.0, 269.0, Some(Rotate)), (691.0, 259.0, Some(Rotate)), (681.0, 269.0, None),
        (766.0, 127.0, Some(Rotate)), (776.0, 129.0, Some(Rotate)), (766.0, 117.0, None),
    ]);
    #[rustfmt::skip]
    assert_measured(120.0, &[
        (831.0, 306.0, Some(Rotate)), (827.0, 314.0, Some(Rotate)), (841.0, 312.0, None),
        (695.0, 391.0, Some(Rotate)), (687.0, 387.0, Some(Rotate)), (691.0, 401.0, None),
        (701.0, 232.0, Some(Rotate)), (705.0, 224.0, Some(Rotate)), (691.0, 226.0, None),
        (838.0, 147.0, Some(Rotate)), (842.0, 151.0, Some(Rotate)), (842.0, 137.0, None),
    ]);
    // The inner half of each middle handle still resizes, at every angle measured.
    for degrees in [0.0, 10.0, 30.0, 45.0, 60.0, 90.0, 120.0] {
        let c = measured_frame(degrees);
        let centre = c[0] + (c[2] - c[0]) / 2.0;
        for i in 0..4 {
            let mid = c[i] + (c[(i + 1) % 4] - c[i]) / 2.0;
            let inner = mid + (centre - mid).normalized() * 2.5;
            assert_eq!(handle_under(c, inner), Some(Side(i)), "{degrees} degrees, side {i}");
        }
    }
}

#[test]
fn resize_pointers_follow_the_handle_and_the_turn() {
    use egui::CursorIcon::{ResizeHorizontal, ResizeNeSw, ResizeNwSe, ResizeVertical};
    assert_eq!(resize_cursor(Handle::Corner(0), 0.0), Some(ResizeNwSe));
    assert_eq!(resize_cursor(Handle::Corner(2), 0.0), Some(ResizeNwSe));
    assert_eq!(resize_cursor(Handle::Corner(1), 0.0), Some(ResizeNeSw));
    assert_eq!(resize_cursor(Handle::Corner(3), 0.0), Some(ResizeNeSw));
    assert_eq!(resize_cursor(Handle::Side(0), 0.0), Some(ResizeVertical));
    assert_eq!(resize_cursor(Handle::Side(3), 0.0), Some(ResizeHorizontal));
    assert_eq!(resize_cursor(Handle::Side(1), 90.0), Some(ResizeVertical));
    assert_eq!(resize_cursor(Handle::Corner(2), 45.0), Some(ResizeVertical));
    assert_eq!(resize_cursor(Handle::Rotate, 0.0), None);
}

#[test]
fn the_editor_shows_the_original_pointers() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id = page.add(photo(), Placement::new(3.0, 3.0, 4.0, 2.0));
    let other = page.add(photo(), Placement::new(3.0, 8.0, 2.0, 2.0));
    let mut ed = Editor::new(page, Extras::none());
    let at = |ed: &Editor, x: f64, y: f64| ed.pointer_at(ed.to_screen((x, y)));
    // Nothing selected: the arrow, even over an item.
    assert_eq!(at(&ed, 4.0, 4.0), Pointer::Arrow);
    ed.selected = Some(id);
    assert_eq!(at(&ed, 4.0, 4.0), Pointer::Move);
    assert_eq!(at(&ed, 4.0, 9.0), Pointer::Arrow, "another item: {other:?}");
    assert_eq!(at(&ed, 7.0, 5.0), Pointer::Resize(egui::CursorIcon::ResizeNwSe));
    assert_eq!(at(&ed, 6.95, 4.0), Pointer::Resize(egui::CursorIcon::ResizeHorizontal));
    assert_eq!(at(&ed, 7.1, 4.0), Pointer::Rotate, "outside the right side's middle handle");
    let corner = ed.to_screen((7.0, 5.0));
    assert_eq!(ed.pointer_at(corner + vec2(9.0, 9.0)), Pointer::Rotate);
    // Eight round handles, no rotate knob.
    assert_eq!(ed.handles().len(), 8);
}
