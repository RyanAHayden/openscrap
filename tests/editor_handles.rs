//! The selected item's resize and rotate handles, and Undo and Redo of moves, resizes and turns.
//! The last tests drive the handles through egui (egui_kittest, no GPU) and undo back to the start
//! page.

use std::cell::RefCell;

use egui::{Pos2, vec2};
use openscrap::editor::{
    Editor, Handle, MIN_SIDE, UNDO_LEVELS, corners, keeps_aspect, resized, rotated,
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
    // The side's centre line stays.
    assert!(near(p.y + p.size.height / 2.0, 1.0), "{p:?}");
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

    // The right side handle, one inch further right: wider, same height.
    let from = handle_pos(&ed.borrow(), Handle::Side(1));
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

    // The rotate handle, swept a quarter turn clockwise about the centre.
    let (centre, from) = {
        let e = ed.borrow();
        let p = after_corner;
        (
            e.to_screen((p.x + p.size.width / 2.0, p.y + p.size.height / 2.0)),
            handle_pos(&e, Handle::Rotate),
        )
    };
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
    // Two points right of the right side's handle, then one inch (40 points) further.
    let from = handle_pos(&ed.borrow(), Handle::Side(1)) + vec2(2.0, 1.0);
    drag(&mut h, from, from + vec2(40.0, 0.0));
    let p = ed.borrow().page.get(id).unwrap().placement;
    assert!((p.size.width - 5.0).abs() < 1e-3, "{p:?}");
}
