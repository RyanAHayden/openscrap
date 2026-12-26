//! Holding Shift while moving items keeps the move in one direction, sideways or up and down. What
//! is expected was seen in the original (research/ui-inventory.md, "Selecting several objects"),
//! but for its first small step, which it lets through in the other direction.

use std::cell::RefCell;

use egui::{Event, Modifiers, vec2};
use egui_kittest::Harness;
use openscrap::app::App;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size};

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const IN_A: (f64, f64) = (2.0, 2.0);

/// A page of two empty frames, A and B, and the app on it.
fn two() -> (RefCell<App>, [ItemId; 2]) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let ids =
        [Placement::new(1.0, 1.0, 3.0, 2.0), Placement::new(6.0, 4.0, 3.0, 2.0).rotated(20.0)]
            .map(|placement| page.add(ItemKind::Photo { source: String::new() }, placement));
    (RefCell::new(App::new(Editor::new(page, Extras::none()))), ids)
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 800.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

/// Press on A, take the pointer through these page points with these keys held on the way to each,
/// and let go.
fn drag(h: &mut Harness<'_>, app: &RefCell<App>, way: &[((f64, f64), Modifiers)]) {
    let screen = |at| app.borrow().editor.to_screen(at);
    let mut at = screen(IN_A);
    h.event(Event::ModifiersChanged(way[0].1));
    h.hover_at(at);
    h.run();
    h.drag_at(at);
    h.run();
    for (to, held) in way {
        h.event(Event::ModifiersChanged(*held));
        h.run();
        let (from, to) = (at, screen(*to));
        for k in 1..=5 {
            h.hover_at(from + (to - from) * (k as f32 / 5.0));
            h.run();
        }
        at = to;
    }
    h.drop_at(at);
    h.run();
    h.event(Event::ModifiersChanged(NONE));
    h.run();
}

/// How far an item is from where it was on this page.
fn moved(app: &RefCell<App>, before: &Page, id: ItemId) -> (f64, f64) {
    let app = app.borrow();
    let (was, is) = (before.get(id).unwrap().placement, app.editor.page.get(id).unwrap().placement);
    assert_eq!((was.size, was.rotation), (is.size, is.rotation));
    (is.x - was.x, is.y - was.y)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.03
}

#[test]
fn shift_keeps_the_move_of_one_item_sideways_or_up_and_down() {
    for (to, wanted) in [((5.0, 3.0), (3.0, 0.0)), ((1.5, 5.0), (0.0, 3.0))] {
        let (app, [a, b]) = two();
        app.borrow_mut().editor.select(vec![a]);
        let before = app.borrow().editor.page.clone();
        let mut h = harness(&app);
        drag(&mut h, &app, &[(to, SHIFT)]);
        let (dx, dy) = moved(&app, &before, a);
        assert!(near(dx, wanted.0) && near(dy, wanted.1), "moved {dx}, {dy}");
        assert!(dx == 0.0 || dy == 0.0, "not even the first step goes the other way: {dx}, {dy}");
        assert_eq!(moved(&app, &before, b), (0.0, 0.0));
        assert!(app.borrow_mut().editor.undo());
        assert_eq!(app.borrow().editor.page, before);
    }
}

#[test]
fn shift_keeps_the_move_of_several_items_in_one_direction() {
    for (to, wanted) in [((4.0, 2.5), (2.0, 0.0)), ((2.5, 4.0), (0.0, 2.0))] {
        let (app, [a, b]) = two();
        app.borrow_mut().editor.select(vec![b, a]);
        let before = app.borrow().editor.page.clone();
        let mut h = harness(&app);
        drag(&mut h, &app, &[(to, SHIFT)]);
        for id in [a, b] {
            let (dx, dy) = moved(&app, &before, id);
            assert!(near(dx, wanted.0) && near(dy, wanted.1), "moved {dx}, {dy}");
            assert!(dx == 0.0 || dy == 0.0, "moved {dx}, {dy}");
        }
    }
}

#[test]
fn the_direction_stays_until_shift_is_let_go() {
    let (app, [a, _]) = two();
    app.borrow_mut().editor.select(vec![a]);
    let before = app.borrow().editor.page.clone();
    let mut h = harness(&app);
    // Sideways first, then further down than it went sideways: still sideways.
    drag(&mut h, &app, &[((3.0, 2.0), SHIFT), ((3.0, 6.0), SHIFT)]);
    let (dx, dy) = moved(&app, &before, a);
    assert!(near(dx, 1.0) && dy == 0.0, "moved {dx}, {dy}");
}

#[test]
fn only_the_part_of_the_move_with_shift_held_is_kept_straight() {
    let (app, [a, _]) = two();
    app.borrow_mut().editor.select(vec![a]);
    let before = app.borrow().editor.page.clone();
    let mut h = harness(&app);
    drag(&mut h, &app, &[((3.0, 3.0), NONE), ((5.0, 3.5), SHIFT), ((5.0, 5.5), NONE)]);
    let (dx, dy) = moved(&app, &before, a);
    assert!(near(dx, 3.0) && near(dy, 3.0), "moved {dx}, {dy}");
}
