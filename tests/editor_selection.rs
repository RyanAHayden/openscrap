//! Selecting several items: by click, by rectangle, by menu and by key, and moving, resizing and
//! turning them as one. What is expected was seen in the original (research/ui-inventory.md,
//! "Selecting several objects").

use std::cell::RefCell;

use egui::{Key, Modifiers, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::{App, edit};
use openscrap::editor::{
    Editor, Handle, MIN_SIDE, OutlineKind, Pointer, distance, resized_together, touches,
};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size};

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers::COMMAND;
/// A bare spot of the test page, far from every item.
const EMPTY: (f64, f64) = (11.0, 11.0);

fn frame() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

/// A page of five frames, bottom first: A and B side by side at the top, C turned at their
/// right, D under them and E over D's corner.
fn five() -> (RefCell<App>, [ItemId; 5]) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let ids = [
        Placement::new(1.0, 1.0, 3.0, 2.0),
        Placement::new(5.0, 1.0, 3.0, 2.0),
        Placement::new(8.5, 1.5, 2.0, 2.0).rotated(30.0),
        Placement::new(1.0, 4.5, 3.0, 2.0),
        Placement::new(2.5, 5.5, 3.0, 2.0),
    ]
    .map(|placement| page.add(frame(), placement));
    (RefCell::new(App::new(Editor::new(page, Extras::none()))), ids)
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 800.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn selection(app: &RefCell<App>) -> Vec<ItemId> {
    app.borrow().editor.selection()
}

fn placed(app: &RefCell<App>, id: ItemId) -> Placement {
    app.borrow().editor.page.get(id).unwrap().placement
}

fn screen(app: &RefCell<App>, page: (f64, f64)) -> Pos2 {
    app.borrow().editor.to_screen(page)
}

/// Press at one screen point and let go at another, with these keys held.
fn drag_screen(h: &mut Harness<'_>, from: Pos2, to: Pos2, held: Modifiers) {
    hold(h, from, to, held);
    h.drop_at(to);
    h.run();
    h.event(egui::Event::ModifiersChanged(NONE));
    h.run();
}

/// The same without letting go.
fn hold(h: &mut Harness<'_>, from: Pos2, to: Pos2, held: Modifiers) {
    h.event(egui::Event::ModifiersChanged(held));
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    for k in 1..=4 {
        h.hover_at(from + (to - from) * (k as f32 / 4.0));
        h.run();
    }
}

fn drag(
    h: &mut Harness<'_>,
    app: &RefCell<App>,
    from: (f64, f64),
    to: (f64, f64),
    held: Modifiers,
) {
    let (from, to) = (screen(app, from), screen(app, to));
    drag_screen(h, from, to, held);
}

fn click(h: &mut Harness<'_>, app: &RefCell<App>, at: (f64, f64), held: Modifiers) {
    drag(h, app, at, at, held);
}

fn press(h: &mut Harness<'_>, key: Key, held: Modifiers) {
    h.key_press_modifiers(held, key);
    h.run();
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.03
}

const IN_A: (f64, f64) = (2.0, 2.0);
const IN_B: (f64, f64) = (6.0, 2.0);
const IN_C: (f64, f64) = (9.5, 2.5);
const IN_D: (f64, f64) = (1.5, 5.0);
const IN_E: (f64, f64) = (5.0, 7.0);

#[test]
fn shift_click_adds_and_ctrl_click_adds_or_takes_out() {
    let (app, [a, b, c, ..]) = five();
    let mut h = harness(&app);
    click(&mut h, &app, IN_A, NONE);
    click(&mut h, &app, IN_B, SHIFT);
    click(&mut h, &app, IN_C, CTRL);
    assert_eq!(selection(&app), [a, b, c]);
    assert_eq!(app.borrow().editor.selected, Some(c), "the last one selected is the dominant one");

    click(&mut h, &app, IN_C, SHIFT);
    click(&mut h, &app, EMPTY, SHIFT);
    click(&mut h, &app, EMPTY, CTRL);
    assert_eq!(selection(&app), [a, b, c], "none of these changes the selection");

    click(&mut h, &app, IN_C, CTRL);
    assert_eq!(selection(&app), [a, b], "Ctrl takes a selected item out");
    click(&mut h, &app, IN_A, CTRL);
    assert_eq!(selection(&app), [b]);
    assert!(!app.borrow().editor.can_undo(), "selecting is no change to the page");
}

#[test]
fn a_plain_click_on_a_selected_item_makes_it_the_dominant_one() {
    let (app, [a, b, c, ..]) = five();
    let mut h = harness(&app);
    app.borrow_mut().editor.select(vec![a, b, c]);
    click(&mut h, &app, IN_A, NONE);
    assert_eq!(selection(&app), [b, c, a]);
    click(&mut h, &app, EMPTY, NONE);
    assert_eq!(selection(&app), []);
    app.borrow_mut().editor.select(vec![a, b]);
    click(&mut h, &app, IN_C, NONE);
    assert_eq!(selection(&app), [c], "a click on another item selects it alone");
}

#[test]
fn a_rectangle_selects_what_it_touches_the_one_nearest_its_end_last() {
    let (app, [a, b, _, d, e]) = five();
    let mut h = harness(&app);
    drag(&mut h, &app, (0.3, 0.3), (6.0, 2.0), NONE);
    assert_eq!(selection(&app), [a, b]);
    drag(&mut h, &app, (8.2, 0.3), (2.0, 2.0), NONE);
    assert_eq!(selection(&app), [b, a], "dragged the other way");
    drag(&mut h, &app, (0.3, 4.0), (5.7, 9.0), NONE);
    assert_eq!(selection(&app), [d, e]);
    assert!(!app.borrow().editor.can_undo());

    // The corner of the box round C, outside its turned frame.
    drag(&mut h, &app, (8.15, 1.15), (8.4, 1.4), NONE);
    assert_eq!(selection(&app), []);
}

#[test]
fn a_rectangle_is_not_dragged_with_a_key_held_and_something_selected() {
    let (app, [a, b, ..]) = five();
    let mut h = harness(&app);
    app.borrow_mut().editor.select(vec![b]);
    for held in [SHIFT, CTRL] {
        drag(&mut h, &app, (0.3, 0.3), (2.0, 2.0), held);
        assert_eq!(selection(&app), [b]);
    }
    app.borrow_mut().editor.deselect();
    drag(&mut h, &app, (0.3, 0.3), (2.0, 2.0), SHIFT);
    assert_eq!(selection(&app), [a], "with nothing selected Shift does not matter");
}

#[test]
fn a_drag_with_a_key_held_on_an_unselected_item_only_adds_it() {
    let (app, [a, b, ..]) = five();
    let mut h = harness(&app);
    let before = app.borrow().editor.page.clone();
    for held in [SHIFT, CTRL] {
        app.borrow_mut().editor.select(vec![a]);
        drag(&mut h, &app, IN_B, (7.0, 3.0), held);
        assert_eq!(selection(&app), [a, b]);
    }
    assert_eq!(app.borrow().editor.page, before);
}

#[test]
fn select_all_deselect_and_inverse_by_menu_and_by_key() {
    let (app, [a, b, c, d, e]) = five();
    let mut h = harness(&app);
    press(&mut h, Key::A, CTRL);
    assert_eq!(selection(&app), [a, b, c, d, e], "the top one is the dominant one");
    press(&mut h, Key::A, CTRL | SHIFT);
    assert_eq!(selection(&app), []);
    assert!(!edit::DESELECT.enabled(&app.borrow()), "greyed with nothing selected");

    app.borrow_mut().editor.select(vec![e, a]);
    h.get_by_role_and_label(Role::Button, "Edit").click();
    h.run();
    h.get_by_role_and_label(Role::MenuItem, "Select").hover();
    h.run_steps(8);
    h.get_by_role_and_label(Role::MenuItem, "Inverse").click();
    h.run();
    assert_eq!(selection(&app), [d, c, b], "the bottom one is the dominant one");

    let empty = App::blank(Extras::none());
    for command in [&edit::SELECT_ALL, &edit::SELECT_INVERSE, &edit::NEXT_BELOW, &edit::NEXT_ABOVE]
    {
        assert!(command.enabled(&app.borrow()) && !command.enabled(&empty), "{}", command.name);
    }
}

#[test]
fn tab_goes_down_the_items_and_shift_tab_up() {
    let (app, [a, b, c, d, e]) = five();
    let mut h = harness(&app);
    for next in [e, d, c, b, a, e] {
        press(&mut h, Key::Tab, NONE);
        assert_eq!(selection(&app), [next]);
        assert_eq!(h.ctx.memory(|memory| memory.focused()), None, "egui left Tab alone");
    }
    for next in [a, b] {
        press(&mut h, Key::Tab, SHIFT);
        assert_eq!(selection(&app), [next]);
        assert_eq!(h.ctx.memory(|memory| memory.focused()), None);
    }
    app.borrow_mut().editor.deselect();
    press(&mut h, Key::Tab, SHIFT);
    assert_eq!(selection(&app), [a], "from nothing Shift+Tab starts at the bottom");

    app.borrow_mut().editor.select(vec![b, a, c]);
    press(&mut h, Key::Tab, NONE);
    assert_eq!(selection(&app), [b], "only the one below the dominant one");
}

#[test]
fn a_selected_item_under_another_can_be_dragged() {
    let (app, [_, _, _, d, e]) = five();
    let mut h = harness(&app);
    let (start, cover) = (placed(&app, d), placed(&app, e));
    app.borrow_mut().editor.select(vec![d]);
    click(&mut h, &app, (3.0, 6.0), NONE);
    assert_eq!(selection(&app), [d], "a click where E covers it keeps it");
    drag(&mut h, &app, (3.0, 6.0), (4.0, 6.0), NONE);
    assert!(near(placed(&app, d).x, start.x + 1.0));
    assert_eq!(placed(&app, e), cover);
}

#[test]
fn a_move_of_three_items_is_one_undo_step() {
    let (app, [a, b, c, d, e]) = five();
    let mut h = harness(&app);
    let before = app.borrow().editor.page.clone();
    app.borrow_mut().editor.select(vec![a, b, e]);
    drag(&mut h, &app, IN_A, (2.5, 2.75), NONE);
    for id in [a, b, e] {
        let (was, is) = (before.get(id).unwrap().placement, placed(&app, id));
        assert!(near(is.x - was.x, 0.5) && near(is.y - was.y, 0.75), "{was:?} {is:?}");
    }
    for id in [c, d] {
        assert_eq!(placed(&app, id), before.get(id).unwrap().placement);
    }
    assert_eq!(selection(&app), [b, e, a], "the one dragged is the dominant one");
    let after = app.borrow().editor.page.clone();

    click(&mut h, &app, EMPTY, NONE);
    press(&mut h, Key::Z, CTRL);
    assert_eq!(app.borrow().editor.page, before, "one Undo puts all three back");
    assert_eq!(selection(&app), [b, e, a], "and selects them again");
    assert!(!app.borrow().editor.can_undo());
    click(&mut h, &app, EMPTY, NONE);
    press(&mut h, Key::Y, CTRL);
    assert_eq!(app.borrow().editor.page, after);
    assert_eq!(selection(&app), [b, e, a]);
}

#[test]
fn several_items_resize_only_with_shift_and_as_one_undo_step() {
    let (app, [a, b, _, _, e]) = five();
    let mut h = harness(&app);
    let before = app.borrow().editor.page.clone();
    app.borrow_mut().editor.select(vec![a, b, e]);

    // Without Shift the dominant item's corner moves them all.
    drag(&mut h, &app, (5.5, 7.5), (6.0, 7.5), NONE);
    assert!(near(placed(&app, a).x, 1.5) && near(placed(&app, b).x, 5.5));
    assert_eq!(placed(&app, e).size, Size::new(3.0, 2.0));
    press(&mut h, Key::Z, CTRL);
    assert_eq!(app.borrow().editor.page, before);

    // With Shift, the corner of the box round them all: 1,1 to 8,7.5. Half its size.
    drag(&mut h, &app, (8.0, 7.5), (4.5, 4.25), SHIFT);
    for (id, x, y) in [(a, 1.0, 1.0), (b, 3.0, 1.0), (e, 1.75, 3.25)] {
        let is = placed(&app, id);
        assert!(near(is.x, x) && near(is.y, y), "{is:?}");
        assert!(near(is.size.width, 1.5) && near(is.size.height, 1.0), "{is:?}");
    }
    assert_eq!(selection(&app), [a, b, e]);
    press(&mut h, Key::Z, CTRL);
    assert_eq!(app.borrow().editor.page, before, "one Undo");
    assert!(!app.borrow().editor.can_undo());
}

#[test]
fn a_resize_of_several_goes_on_when_shift_is_let_go() {
    let (app, [a, b, ..]) = five();
    let mut h = harness(&app);
    app.borrow_mut().editor.select(vec![a, b]);
    let (from, to) = (screen(&app, (8.0, 3.0)), screen(&app, (4.5, 2.0)));
    hold(&mut h, from, from + (to - from) / 2.0, SHIFT);
    h.event(egui::Event::ModifiersChanged(NONE));
    h.hover_at(to);
    h.run();
    assert_eq!(app.borrow().editor.outlines()[0].kind, OutlineKind::SelectionBox);
    h.drop_at(to);
    h.run();
    assert!(near(placed(&app, b).size.width, 1.5), "{:?}", placed(&app, b));
    assert_eq!(app.borrow().editor.outlines()[0].kind, OutlineKind::AlsoSelected);
}

#[test]
fn a_side_of_the_box_scales_everything_too() {
    let frame = Placement::new(1.0, 1.0, 8.0, 4.0);
    let item = Placement::new(3.0, 3.0, 2.0, 1.0).rotated(30.0);
    let half = |handle, to| resized_together(&frame, &[item], handle, to)[0];
    // Which corner of the box stays, as in the original: the bottom left for the top side, the
    // top left for the right and the bottom side, the top right for the left side.
    for (handle, to, x, y) in [
        (Handle::Side(0), (5.0, 3.0), 2.0, 4.0),
        (Handle::Side(1), (5.0, 3.0), 2.0, 2.0),
        (Handle::Side(2), (5.0, 3.0), 2.0, 2.0),
        (Handle::Side(3), (5.0, 3.0), 6.0, 2.0),
    ] {
        let is = half(handle, to);
        assert!(near(is.x, x) && near(is.y, y), "{handle:?} {is:?}");
        assert!(near(is.size.width, 1.0) && near(is.size.height, 0.5), "{handle:?} {is:?}");
        assert!(near(is.rotation, 30.0));
    }
    let least = half(Handle::Corner(2), (0.0, 0.0));
    assert!((least.size.height - MIN_SIDE).abs() < 1e-9, "{least:?}");
}

#[test]
fn several_items_turn_as_one() {
    let (app, [a, b, ..]) = five();
    let mut h = harness(&app);
    let centre = |id| {
        let p = placed(&app, id);
        (p.x + p.size.width / 2.0, p.y + p.size.height / 2.0)
    };
    let before = app.borrow().editor.page.clone();
    // A quarter turn clockwise, grabbed just outside a corner.
    let turn = |h: &mut Harness<'_>, middle: (f64, f64), corner: (f64, f64), held| {
        let (middle, corner) = (screen(&app, middle), screen(&app, corner));
        let from = corner + (corner - middle).normalized() * 10.0;
        let out = from - middle;
        drag_screen(h, from, middle + vec2(-out.y, out.x), held);
    };

    // About the dominant item's centre.
    app.borrow_mut().editor.select(vec![b, a]);
    turn(&mut h, (2.5, 2.0), (4.0, 3.0), NONE);
    assert!(near(centre(a).0, 2.5) && near(centre(a).1, 2.0), "{:?}", centre(a));
    assert!(near(centre(b).0, 2.5) && near(centre(b).1, 6.0), "{:?}", centre(b));
    assert!([a, b].iter().all(|id| (placed(&app, *id).rotation - 90.0).abs() < 1.0));
    press(&mut h, Key::Z, CTRL);
    assert_eq!(app.borrow().editor.page, before, "one Undo");

    // With Shift, about the middle of the box round them.
    turn(&mut h, (4.5, 2.0), (8.0, 3.0), SHIFT);
    assert!(near(centre(a).0, 4.5) && near(centre(a).1, 0.0), "{:?}", centre(a));
    assert!(near(centre(b).0, 4.5) && near(centre(b).1, 4.0), "{:?}", centre(b));
}

#[test]
fn the_dominant_item_has_the_solid_outline_and_the_handles() {
    let (app, [a, b, c, ..]) = five();
    let mut h = harness(&app);
    app.borrow_mut().editor.select(vec![a, c, b]);
    let kinds = |app: &RefCell<App>| {
        let outlines = app.borrow().editor.outlines();
        outlines.iter().map(|o| (o.item, o.kind)).collect::<Vec<_>>()
    };
    use OutlineKind::{AlsoSelected, Selected, SelectionBox};
    assert_eq!(kinds(&app), [(a, AlsoSelected), (c, AlsoSelected), (b, Selected)]);
    let corner = |app: &RefCell<App>| app.borrow().editor.handles()[2].1;
    assert!((corner(&app) - screen(&app, (8.0, 3.0))).length() < 0.01);

    let at = |app: &RefCell<App>, page| app.borrow().editor.pointer_at(screen(app, page));
    assert_eq!(at(&app, IN_A), Pointer::Move);
    assert_eq!(at(&app, (8.0, 3.0)), Pointer::Move, "no resize pointer without Shift");
    assert_eq!(at(&app, IN_D), Pointer::Arrow);

    h.event(egui::Event::ModifiersChanged(SHIFT));
    h.run();
    assert_eq!(kinds(&app), [(b, SelectionBox)]);
    let round = app.borrow().editor.selection_box().unwrap();
    let end = (round.x + round.size.width, round.y + round.size.height);
    assert!((corner(&app) - screen(&app, end)).length() < 0.01);
    assert!(matches!(at(&app, end), Pointer::Resize(_)));
    assert_eq!(at(&app, (4.5, 2.0)), Pointer::Move, "anywhere in the box");
    assert_eq!(at(&app, IN_E), Pointer::Arrow);
}

#[test]
fn setting_the_selected_item_selects_it_alone() {
    let (app, [a, b, c, ..]) = five();
    let mut app = app.into_inner();
    app.editor.select(vec![a, b]);
    app.editor.selected = Some(c);
    assert_eq!(app.editor.selection(), [c]);
}

#[test]
fn a_rectangle_touches_the_turned_frame_not_the_box_round_it() {
    let turned = Placement::new(2.0, 2.0, 2.0, 2.0).rotated(45.0);
    assert!(!touches(&turned, (1.6, 1.6), (2.2, 2.2)));
    assert!(touches(&turned, (1.6, 1.6), (2.6, 2.6)));
    assert!(touches(&turned, (4.0, 4.0), (2.9, 2.9)), "whichever way it was dragged");
    assert!(touches(&turned, (0.0, 0.0), (9.0, 9.0)), "and when it is all inside");
    assert_eq!(distance(&turned, (3.0, 3.0)), 0.0);
    assert!((distance(&turned, (3.0, 6.0)) - (3.0 - 2.0_f64.sqrt())).abs() < 1e-9);
}

/// What the original does with its empty frames, drawn by ours: `target/tmp/selection-shots`.
#[test]
fn pictures_of_several_selected_items() {
    let (app, [a, b, _, _, e]) = five();
    let mut h = Harness::builder()
        .with_size(vec2(900.0, 800.0))
        .wgpu()
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    app.borrow_mut().rulers = true;
    app.borrow_mut().editor.select(vec![a, b, e]);
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("selection-shots");
    std::fs::create_dir_all(&folder).unwrap();
    let shoot = |h: &mut Harness<'_>, name: &str| {
        h.run();
        match h.render() {
            Ok(picture) => picture.save(folder.join(name)).unwrap(),
            Err(why) => eprintln!("no picture: {why}"),
        }
    };
    shoot(&mut h, "three.png");
    h.event(egui::Event::ModifiersChanged(SHIFT));
    shoot(&mut h, "shift.png");
    h.event(egui::Event::ModifiersChanged(NONE));
    let (from, to) = (screen(&app, (0.3, 3.8)), screen(&app, (6.0, 9.0)));
    hold(&mut h, from, to, NONE);
    shoot(&mut h, "rectangle.png");
}
