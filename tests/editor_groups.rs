//! Group, Ungroup, Lock, Unlock All, Pin and Unpin: each rule, Undo, groups in groups, and what is
//! saved and read again. The page and the numbers are those measured in the original
//! (research/ui-inventory.md, "Groups, locks and pins"): 2400 page pixels are 12 inches.

use std::cell::RefCell;

use egui::{CursorIcon, Key, Modifiers, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::commands::Command;
use openscrap::app::{App, edit, status_bar};
use openscrap::editor::{
    Editor, GROUPED_OUTLINE, OutlineKind, PINNED_OUTLINE, Pointer, SELECTED_OUTLINE,
};
use openscrap::features::{Extra, Extras};
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size, TextItem};
use openscrap::project::{Document, Object, ObjectBody};
use openscrap::project_model::{LoadedPage, ProjectPages};

const NONE: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const CTRL: Modifiers = Modifiers::COMMAND;
/// Page pixels per inch.
const DPI: f64 = 200.0;
/// A bare spot of the page, in page pixels.
const BARE: (f64, f64) = (1800.0, 2200.0);

fn at(x: f64, y: f64, w: f64, h: f64, turn: f64) -> Placement {
    Placement::new(x / DPI, y / DPI, w / DPI, h / DPI).rotated(turn)
}

fn frame() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

struct Seven {
    a: ItemId,
    b: ItemId,
    c: ItemId,
    d: ItemId,
    e: ItemId,
    p: ItemId,
    f: ItemId,
}

/// The measured page as a project: seven frames, bottom first, named Photo1 to Photo7. E covers a
/// corner of D.
fn measured() -> (RefCell<App>, Seven) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    for placement in [
        at(200.0, 200.0, 600.0, 400.0, 0.0),
        at(1000.0, 200.0, 600.0, 400.0, 0.0),
        at(1700.0, 300.0, 400.0, 400.0, 30.0),
        at(200.0, 900.0, 600.0, 400.0, 0.0),
        at(500.0, 1100.0, 600.0, 400.0, 0.0),
        at(1300.0, 1000.0, 400.0, 300.0, 0.0),
        at(300.0, 1800.0, 500.0, 300.0, 0.0),
    ] {
        page.add(frame(), placement);
    }
    let mut pages = ProjectPages::load(&Document::new_blank(""));
    pages.pages = vec![LoadedPage::new("Page 1", page)];
    let app = open(&pages.save().unwrap());
    let ids = app.borrow().editor.page.ids();
    let [a, b, c, d, e, p, f] = ids[..] else { panic!("seven frames") };
    (app, Seven { a, b, c, d, e, p, f })
}

fn open(document: &Document) -> RefCell<App> {
    let pages = ProjectPages::load(document);
    RefCell::new(App::new(Editor::from_project(pages, None, Extras::none()).unwrap()))
}

fn run(app: &RefCell<App>, command: &Command) {
    assert!(command.run(&mut app.borrow_mut()), "{} is lit", command.name);
}

fn lit(app: &RefCell<App>, command: &Command) -> bool {
    command.enabled(&app.borrow())
}

fn select(app: &RefCell<App>, ids: &[ItemId]) {
    app.borrow_mut().editor.select(ids.to_vec());
}

fn selection(app: &RefCell<App>) -> Vec<ItemId> {
    app.borrow().editor.selection()
}

fn page(app: &RefCell<App>) -> Page {
    app.borrow().editor.page.clone()
}

/// Group these, the last one dominant, and give back the group.
fn group(app: &RefCell<App>, ids: &[ItemId]) -> ItemId {
    select(app, ids);
    run(app, &edit::GROUP);
    app.borrow().editor.selected.unwrap()
}

/// The first and third corner of an object, in page pixels: top-left and bottom-right when
/// upright.
fn ends(app: &RefCell<App>, id: ItemId) -> [f64; 4] {
    let [a, _, c, _] = page(app).placement(id).unwrap().corners();
    [a.0, a.1, c.0, c.1].map(|v| v * DPI)
}

#[track_caller]
fn assert_ends(app: &RefCell<App>, id: ItemId, expected: [f64; 4]) {
    let now = ends(app, id);
    assert!(now.iter().zip(expected).all(|(n, e)| (n - e).abs() < 0.2), "{now:?}, {expected:?}");
}

/// The project saved and read again.
fn saved(app: &RefCell<App>) -> Document {
    let document = app.borrow().editor.as_project().save().unwrap();
    Document::parse(&document.to_bytes()).unwrap()
}

/// The names of objects, those in a group in brackets behind it; "+p" is pinned and "+l" locked.
fn outline(objects: &[Object]) -> String {
    let one = |object: &Object| {
        let mut text = object.name.clone();
        text.push_str(if object.pinned { "+p" } else { "" });
        text.push_str(if object.locked { "+l" } else { "" });
        if let ObjectBody::Group(group) = &object.body {
            text.push_str(&format!("[{}]", outline(&group.objects)));
        }
        text
    };
    objects.iter().map(one).collect::<Vec<_>>().join(" ")
}

#[track_caller]
fn assert_saved(app: &RefCell<App>, expected: &str) {
    let document = saved(app);
    assert_eq!(outline(&document.pages[0].objects), expected);
    // Read again, the page looks the same, and saves the same.
    let again = open(&document);
    let looks = |page: &Page| -> Vec<_> { page.items().iter().map(|i| i.kind.clone()).collect() };
    assert_eq!(looks(&page(&again)), looks(&page(app)), "the layers are kept");
    assert_eq!(saved(&again).to_bytes(), document.to_bytes());
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(1000.0, 900.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn screen(app: &RefCell<App>, at: (f64, f64)) -> Pos2 {
    app.borrow().editor.to_screen((at.0 / DPI, at.1 / DPI))
}

/// Press at one point of the page (pixels) and let go at another, with these keys held.
fn drag(
    h: &mut Harness<'_>,
    app: &RefCell<App>,
    from: (f64, f64),
    to: (f64, f64),
    held: Modifiers,
) {
    let (from, to) = (screen(app, from), screen(app, to));
    h.event(egui::Event::ModifiersChanged(held));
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
    h.event(egui::Event::ModifiersChanged(NONE));
    h.run();
}

fn click(h: &mut Harness<'_>, app: &RefCell<App>, at: (f64, f64), held: Modifiers) {
    drag(h, app, at, at, held);
}

fn press(h: &mut Harness<'_>, key: Key, held: Modifiers) {
    h.key_press_modifiers(held, key);
    h.run();
}

#[test]
fn a_group_takes_the_layer_of_its_lowest_object_and_is_selected() {
    let (app, s) = measured();
    assert!(!lit(&app, &edit::GROUP) && !lit(&app, &edit::UNGROUP));
    select(&app, &[s.e]);
    assert!(!lit(&app, &edit::GROUP), "one object is no group");
    let before = page(&app);
    // Selected from the top down: that changes nothing.
    let g = group(&app, &[s.e, s.a]);
    assert_eq!(selection(&app), [g]);
    assert_ends(&app, g, [200.0, 200.0, 1100.0, 1500.0]);
    assert!(!lit(&app, &edit::GROUP) && lit(&app, &edit::UNGROUP));
    assert_saved(&app, "Group1[Photo1 Photo5] Photo2 Photo3 Photo4 Photo6 Photo7");

    let document = saved(&app);
    let ObjectBody::Group(group) = &document.pages[0].objects[0].body else { panic!("a group") };
    assert!(!group.shadow.enabled && document.pages[0].objects[0].global_shadow_enabled);
    let points = group.rectangle.points.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>();
    assert_eq!(points, [(200.0, 200.0), (1100.0, 200.0), (1100.0, 1500.0), (200.0, 1500.0)]);

    // The original leaves the ratio at 1 until the group is resized.
    let ratio = |document: &Document| match &document.pages[0].objects[0].body {
        ObjectBody::Group(group) => group.rectangle.settings.aspect_ratio,
        _ => panic!("a group"),
    };
    assert_eq!(ratio(&document), 1.0);
    let grouped = page(&app);
    let half = at(200.0, 200.0, 450.0, 650.0, 0.0);
    app.borrow_mut().editor.page.place_group(&grouped, g, half);
    assert!((ratio(&saved(&app)) - 450.0 / 650.0).abs() < 1e-9);
    app.borrow_mut().editor.page = grouped;

    run(&app, &edit::UNDO);
    assert_eq!(page(&app), before);
    assert_eq!(selection(&app), [s.e, s.a], "the same one is dominant");
    run(&app, &edit::REDO);
    assert_eq!(selection(&app), [g]);
}

#[test]
fn ungroup_selects_the_members_and_leaves_groups_inside_alone() {
    let (app, s) = measured();
    let inner = group(&app, &[s.b, s.d]);
    let outer = group(&app, &[inner, s.f]);
    assert_saved(&app, "Photo1 Group2[Group1[Photo2 Photo4] Photo7] Photo3 Photo5 Photo6");
    run(&app, &edit::UNGROUP);
    assert_eq!(selection(&app), [s.f, inner], "the lowest is dominant");
    assert_saved(&app, "Photo1 Group1[Photo2 Photo4] Photo7 Photo3 Photo5 Photo6");
    // F stays selected beside what comes out of the group.
    run(&app, &edit::UNGROUP);
    assert_eq!(selection(&app), [s.f, s.d, s.b]);
    assert!(!lit(&app, &edit::UNGROUP));

    run(&app, &edit::UNDO);
    assert_eq!(selection(&app), [inner], "what the change was made to");
    run(&app, &edit::UNDO);
    assert_eq!(selection(&app), [outer]);
    run(&app, &edit::REDO);
    assert_eq!(selection(&app), [s.f, inner]);

    // A dominant object that is no group stays the dominant one.
    select(&app, &[inner, s.c]);
    run(&app, &edit::UNGROUP);
    assert_eq!(selection(&app), [s.d, s.b, s.c]);
}

#[test]
fn a_new_groups_name_is_the_first_no_object_outside_a_group_has() {
    let (app, s) = measured();
    let inner = group(&app, &[s.b, s.d]);
    group(&app, &[inner, s.f]);
    group(&app, &[s.c, s.e]);
    assert_saved(&app, "Photo1 Group2[Group1[Photo2 Photo4] Photo7] Group1[Photo3 Photo5] Photo6");
}

#[test]
fn a_group_of_a_turned_group_goes_round_its_box() {
    let (app, s) = measured();
    let inner = group(&app, &[s.b, s.d]);
    let box_ = page(&app).placement(inner).unwrap();
    app.borrow_mut().editor.place(inner, box_.rotated(20.0));
    let outer = group(&app, &[inner, s.f]);
    let corners = page(&app).placement(inner).unwrap().corners();
    let top = corners.iter().map(|c| c.1 * DPI).fold(f64::MAX, f64::min);
    assert!((ends(&app, outer)[1] - top).abs() < 1e-6, "not only round the frames");
    assert_eq!(page(&app).placement(outer).unwrap().rotation, 0.0);
}

#[test]
fn a_click_on_a_member_selects_the_group_and_its_bare_middle_only_moves_it() {
    let (app, s) = measured();
    let g = group(&app, &[s.a, s.e]);
    app.borrow_mut().editor.snap = false;
    let mut h = harness(&app);
    let gap = (900.0, 800.0);
    click(&mut h, &app, BARE, NONE);
    click(&mut h, &app, gap, NONE);
    assert!(selection(&app).is_empty(), "between the members is the bare page");
    click(&mut h, &app, (300.0, 300.0), NONE);
    assert_eq!(selection(&app), [g]);
    // Once it is selected, its whole box is its own, also over D.
    click(&mut h, &app, (300.0, 1000.0), NONE);
    assert_eq!(selection(&app), [g]);
    drag(&mut h, &app, gap, (gap.0 + 100.0, gap.1 + 60.0), NONE);
    assert_ends(&app, g, [300.0, 260.0, 1200.0, 1560.0]);
    assert_ends(&app, s.a, [300.0, 260.0, 900.0, 660.0]);
    assert_ends(&app, s.e, [600.0, 1160.0, 1200.0, 1560.0]);
    assert_ends(&app, s.d, [200.0, 900.0, 800.0, 1300.0]);
    press(&mut h, Key::ArrowRight, NONE);
    assert_ends(&app, s.a, [301.0, 260.0, 901.0, 660.0]);
}

#[test]
fn a_rectangle_selects_a_group_by_its_members_not_its_box() {
    let (app, s) = measured();
    let g = group(&app, &[s.a, s.e]);
    let mut h = harness(&app);
    click(&mut h, &app, BARE, NONE);
    drag(&mut h, &app, (890.0, 700.0), (950.0, 1000.0), NONE);
    assert!(selection(&app).is_empty(), "it is inside the box, off both members");
    drag(&mut h, &app, (890.0, 700.0), (950.0, 1150.0), NONE);
    assert_eq!(selection(&app), [g]);
}

#[test]
fn a_group_keeps_its_shape_when_resized_and_its_members_grow_with_it() {
    // Every handle and Shift do the same. The numbers are the original's.
    for (from, to, held) in [
        ((1100.0, 1500.0), (1262.9, 1735.2), NONE),
        ((1100.0, 1500.0), (1262.9, 1735.2), SHIFT),
        ((1100.0, 1300.0), (1262.9, 1300.0), NONE),
        ((1100.0, 1300.0), (1262.9, 1300.0), SHIFT),
    ] {
        let (app, s) = measured();
        let g = group(&app, &[s.a, s.e]);
        let before = page(&app);
        let mut h = harness(&app);
        drag(&mut h, &app, from, to, held);
        let near = |id, expected: [f64; 4]| {
            let now = ends(&app, id);
            let close = now.iter().zip(expected).all(|(n, e)| (n - e).abs() < 1.5);
            assert!(close, "{from:?}: {now:?}, not {expected:?}");
        };
        near(g, [200.0, 200.0, 1262.9, 1735.2]);
        near(s.a, [200.0, 200.0, 908.6, 672.4]);
        near(s.e, [554.3, 1262.9, 1262.9, 1735.2]);
        press(&mut h, Key::Z, CTRL);
        assert_eq!(page(&app), before);
        assert_eq!(selection(&app), [g]);
    }
}

#[test]
fn a_group_turns_as_one_and_its_box_keeps_the_turn() {
    let (app, s) = measured();
    let g = group(&app, &[s.a, s.e]);
    let mut h = harness(&app);
    // Round from just outside the bottom right corner.
    let (cx, cy) = (650.0, 850.0);
    let from = (1125.0, 1525.0);
    let (sin, cos) = 11.7325_f64.to_radians().sin_cos();
    let (dx, dy) = (from.0 - cx, from.1 - cy);
    drag(&mut h, &app, from, (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos), NONE);
    // The original's corners for this turn.
    assert_ends(&app, g, [341.6, 122.1, 958.4, 1577.9]);
    assert_ends(&app, s.a, [341.6, 122.1, 847.7, 635.7]);
    assert_ends(&app, s.e, [452.3, 1064.3, 958.4, 1577.9]);

    let again = open(&saved(&app));
    let page = again.borrow().editor.page.clone();
    let turn = page.groups()[0].placement.rotation;
    assert!((turn - 11.7325).abs() < 0.01, "{turn}");
    drop(page);
}

#[test]
fn the_letters_in_a_group_grow_with_it() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let words = page.add(
        ItemKind::Text(TextItem::new("Hello", "Noto Sans", 20.0)),
        Placement::new(1.0, 1.0, 2.0, 1.0),
    );
    let photo = page.add(frame(), Placement::new(3.0, 1.0, 2.0, 2.0));
    let app = RefCell::new(App::new(Editor::new(page, Extras::none())));
    group(&app, &[words, photo]);
    let mut h = harness(&app);
    // Right first, and back a little: the letters go by where the drag began.
    drag(&mut h, &app, (1000.0, 600.0), (1800.0, 1000.0), NONE);
    let page = app.borrow().editor.page.clone();
    let ItemKind::Text(text) = &page.get(words).unwrap().kind else { panic!("text") };
    let grown = page.get(words).unwrap().placement.size.width / 2.0;
    assert!((grown - 2.0).abs() < 0.02 && (text.point_size - 20.0 * grown).abs() < 1e-6);
}

#[test]
fn arrange_moves_a_group_as_one_and_past_groups_whole() {
    let (app, s) = measured();
    let g = group(&app, &[s.b, s.d]);
    assert_saved(&app, "Photo1 Group1[Photo2 Photo4] Photo3 Photo5 Photo6 Photo7");
    run(&app, &edit::BRING_FORWARD);
    assert_saved(&app, "Photo1 Photo3 Group1[Photo2 Photo4] Photo5 Photo6 Photo7");
    run(&app, &edit::BRING_FORWARD);
    assert_saved(&app, "Photo1 Photo3 Photo5 Group1[Photo2 Photo4] Photo6 Photo7");
    for _ in 0..3 {
        run(&app, &edit::SEND_BACKWARD);
    }
    assert_saved(&app, "Group1[Photo2 Photo4] Photo1 Photo3 Photo5 Photo6 Photo7");
    assert!(!lit(&app, &edit::SEND_BACKWARD) && !lit(&app, &edit::SEND_TO_BACK));
    run(&app, &edit::BRING_TO_FRONT);
    assert_saved(&app, "Photo1 Photo3 Photo5 Photo6 Photo7 Group1[Photo2 Photo4]");
    assert_eq!(selection(&app), [g]);
    run(&app, &edit::UNDO);
    assert_saved(&app, "Group1[Photo2 Photo4] Photo1 Photo3 Photo5 Photo6 Photo7");
    // Another object steps over the whole group.
    select(&app, &[s.a]);
    run(&app, &edit::SEND_BACKWARD);
    assert_saved(&app, "Photo1 Group1[Photo2 Photo4] Photo3 Photo5 Photo6 Photo7");
}

#[test]
fn a_copied_group_is_pasted_as_a_group() {
    let (app, s) = measured();
    app.borrow_mut().editor.mark_uses(s.d, Extra::RemoveBackground);
    let inner = group(&app, &[s.b, s.d]);
    group(&app, &[inner, s.f]);
    run(&app, &edit::PIN);
    run(&app, &edit::COPY);
    run(&app, &edit::PASTE);
    // Like the original: Group1 is free outside groups, and what is inside keeps its name.
    let rest = "Photo1 Group2+p[Group1[Photo2 Photo4] Photo7] Photo3 Photo5 Photo6";
    assert_saved(&app, &format!("{rest} Group1+p[Group1[Photo2 Photo4] Photo7]"));
    let pasted = app.borrow().editor.selected.unwrap();
    assert_eq!(selection(&app), [pasted]);
    let items = page(&app).items_of(pasted);
    assert_ends(&app, items[0], [1010.0, 210.0, 1610.0, 610.0]);
    assert_eq!(app.borrow().editor.uses(items[1]), [Extra::RemoveBackground]);
    run(&app, &edit::PASTE);
    let all = saved(&app);
    assert!(outline(&all.pages[0].objects).ends_with("] Group3+p[Group1[Photo2 Photo4] Photo7]"));
    run(&app, &edit::UNDO);
    run(&app, &edit::UNDO);
    assert_saved(&app, rest);

    // Cut takes the group with all in it.
    let whole = page(&app).objects()[1];
    select(&app, &[whole]);
    run(&app, &edit::CUT);
    assert_saved(&app, "Photo1 Photo3 Photo5 Photo6");
    assert!(page(&app).groups().is_empty());
    run(&app, &edit::PASTE);
    assert_saved(&app, "Photo1 Photo3 Photo5 Photo6 Group2+p[Group1[Photo2 Photo4] Photo7]");
}

#[test]
fn a_group_on_a_lone_page_is_copied_too() {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let ids = [1.0, 4.0, 7.0].map(|x| page.add(frame(), Placement::new(x, x, 2.0, 1.5)));
    let app = RefCell::new(App::new(Editor::new(page, Extras::none())));
    let inner = group(&app, &[ids[0], ids[1]]);
    group(&app, &[inner, ids[2]]);
    run(&app, &edit::COPY);
    run(&app, &edit::PASTE);
    let page = app.borrow().editor.page.clone();
    assert_eq!((page.len(), page.objects().len(), page.groups().len()), (6, 2, 4));
    let copy = page.placement(page.objects()[1]).unwrap();
    assert!((copy.x - 1.05).abs() < 1e-9, "ten pixels right");
}

#[test]
fn a_locked_object_is_let_through_and_skipped() {
    let (app, s) = measured();
    select(&app, &[s.e]);
    let before = page(&app);
    run(&app, &edit::LOCK);
    assert!(selection(&app).is_empty(), "Lock drops the selection");
    assert!(!lit(&app, &edit::LOCK), "nothing is selected");
    assert_saved(&app, "Photo1 Photo2 Photo3 Photo4 Photo5+l Photo6 Photo7");

    let mut h = harness(&app);
    // Where E covers D, D is selected; elsewhere on E, nothing, and a drag there draws a rectangle.
    click(&mut h, &app, (650.0, 1200.0), NONE);
    assert_eq!(selection(&app), [s.d]);
    click(&mut h, &app, (1000.0, 1400.0), NONE);
    assert!(selection(&app).is_empty());
    drag(&mut h, &app, (1000.0, 1400.0), (1400.0, 1250.0), NONE);
    assert_eq!(selection(&app), [s.p], "the rectangle leaves E out");
    click(&mut h, &app, (1000.0, 1400.0), CTRL);
    assert_eq!(selection(&app), [s.p]);

    press(&mut h, Key::A, CTRL);
    assert_eq!(selection(&app), [s.a, s.b, s.c, s.d, s.p, s.f]);
    select(&app, &[s.p]);
    press(&mut h, Key::Tab, NONE);
    assert_eq!(selection(&app), [s.d]);
    press(&mut h, Key::Tab, SHIFT);
    assert_eq!(selection(&app), [s.p]);

    run(&app, &edit::UNDO);
    assert_eq!(page(&app), before);
    assert_eq!(selection(&app), [s.e]);
    run(&app, &edit::REDO);
    assert!(selection(&app).is_empty(), "it is locked again");
}

#[test]
fn inverse_is_the_one_way_to_a_locked_object() {
    let (app, s) = measured();
    select(&app, &[s.e]);
    run(&app, &edit::LOCK);
    select(&app, &[s.f]);
    run(&app, &edit::SELECT_INVERSE);
    assert_eq!(selection(&app), [s.p, s.e, s.d, s.c, s.b, s.a]);
    let mut h = harness(&app);
    // It is outlined as the others are, and the arrow keys move it with them.
    press(&mut h, Key::ArrowRight, NONE);
    assert_ends(&app, s.e, [501.0, 1100.0, 1101.0, 1500.0]);
    // The pointer does not take it.
    click(&mut h, &app, (1000.0, 1400.0), NONE);
    assert!(selection(&app).is_empty());

    // In a group it is locked no more, nor after that.
    group(&app, &[s.d, s.e]);
    assert_saved(&app, "Photo1 Photo2 Photo3 Group1[Photo4 Photo5] Photo6 Photo7");
    run(&app, &edit::UNGROUP);
    assert_saved(&app, "Photo1 Photo2 Photo3 Photo4 Photo5 Photo6 Photo7");
}

#[test]
fn unlock_all_unlocks_every_object_and_leaves_the_selection() {
    let (app, s) = measured();
    let g = group(&app, &[s.a, s.b]);
    run(&app, &edit::LOCK);
    select(&app, &[s.e]);
    run(&app, &edit::LOCK);
    assert_saved(&app, "Group1+l[Photo1 Photo2] Photo3 Photo4 Photo5+l Photo6 Photo7");
    let again = open(&saved(&app));
    let first = again.borrow().editor.page.objects()[0];
    assert!(again.borrow().editor.page.is_locked(first));

    let mut h = harness(&app);
    click(&mut h, &app, (300.0, 300.0), NONE);
    assert!(selection(&app).is_empty(), "the lock is on all of the group");
    select(&app, &[s.f]);
    press(&mut h, Key::L, CTRL.plus(SHIFT));
    assert!(!page(&app).is_locked(g) && !page(&app).is_locked(s.e));
    assert_eq!(selection(&app), [s.f]);
    press(&mut h, Key::Z, CTRL);
    assert!(page(&app).is_locked(g) && page(&app).is_locked(s.e), "one step");
    assert_eq!(selection(&app), [s.f]);
    run(&app, &edit::REDO);
    assert_eq!(selection(&app), [s.f]);
}

#[test]
fn a_pinned_object_is_selected_but_does_not_move() {
    let (app, s) = measured();
    app.borrow_mut().editor.snap = false;
    select(&app, &[s.p]);
    assert!(lit(&app, &edit::PIN) && !lit(&app, &edit::UNPIN));
    run(&app, &edit::PIN);
    assert!(!lit(&app, &edit::PIN) && lit(&app, &edit::UNPIN));
    assert_eq!(selection(&app), [s.p]);
    assert_saved(&app, "Photo1 Photo2 Photo3 Photo4 Photo5 Photo6+p Photo7");
    let pinned = page(&app);
    let mut h = harness(&app);
    click(&mut h, &app, BARE, NONE);
    let middle = (1500.0, 1150.0);
    drag(&mut h, &app, middle, (1600.0, 1250.0), NONE);
    assert_eq!(selection(&app), [s.p]);
    drag(&mut h, &app, (1700.0, 1300.0), (1800.0, 1400.0), NONE);
    select(&app, &[s.p]);
    press(&mut h, Key::ArrowRight, NONE);
    assert_eq!(page(&app), pinned, "no drag, handle or arrow key moves it");
    assert!(app.borrow().editor.handles().is_empty());
    assert_eq!(app.borrow().editor.pointer_at(screen(&app, middle)), Pointer::Arrow);

    // With others it stays and they go; a drag on it moves none of them.
    select(&app, &[s.p, s.b]);
    assert!(lit(&app, &edit::PIN) && lit(&app, &edit::UNPIN));
    drag(&mut h, &app, middle, (1600.0, 1250.0), NONE);
    assert_eq!(page(&app), pinned);
    assert_eq!(selection(&app), [s.b, s.p], "it is dominant now");
    drag(&mut h, &app, (1300.0, 300.0), (1360.0, 330.0), NONE);
    assert_ends(&app, s.b, [1060.0, 230.0, 1660.0, 630.0]);
    assert_ends(&app, s.p, [1300.0, 1000.0, 1700.0, 1300.0]);
    press(&mut h, Key::ArrowDown, SHIFT);
    assert_ends(&app, s.b, [1060.0, 240.0, 1660.0, 640.0]);
    assert_ends(&app, s.p, [1300.0, 1000.0, 1700.0, 1300.0]);

    run(&app, &edit::UNPIN);
    assert!(!page(&app).is_pinned(s.p));
    run(&app, &edit::UNDO);
    assert!(page(&app).is_pinned(s.p));
    assert_eq!(selection(&app), [s.p, s.b], "it selects both, B dominant since the drag");
}

#[test]
fn shifts_box_leaves_pinned_objects_out() {
    let (app, s) = measured();
    select(&app, &[s.p]);
    run(&app, &edit::PIN);
    select(&app, &[s.p, s.c, s.b]);
    // The original does not snap a resize.
    app.borrow_mut().editor.snap = false;
    let mut h = harness(&app);
    h.event(egui::Event::ModifiersChanged(SHIFT));
    h.run();
    let outlines: Vec<_> =
        app.borrow().editor.outlines().iter().map(|o| (o.item, o.kind, o.colour)).collect();
    let expected = [
        (s.p, OutlineKind::AlsoSelected, PINNED_OUTLINE),
        (s.b, OutlineKind::SelectionBox, SELECTED_OUTLINE),
    ];
    assert_eq!(outlines, expected);
    // The box round B and C, by its lower left corner. The numbers are the original's.
    drag(&mut h, &app, (1000.0, 773.2), (775.8, 882.8), SHIFT);
    let near = |id, expected: [f64; 4]| {
        let now = ends(&app, id);
        let close = now.iter().zip(expected).all(|(n, e)| (n - e).abs() < 1.5);
        assert!(close, "{now:?}, not {expected:?}");
    };
    near(s.b, [775.8, 200.0, 1490.4, 676.5]);
    near(s.c, [1760.6, 231.9, 1935.0, 882.8]);
    near(s.p, [1300.0, 1000.0, 1700.0, 1300.0]);
}

#[test]
fn a_pin_on_a_group_is_its_own_and_grouping_takes_pins_off() {
    let (app, s) = measured();
    select(&app, &[s.p]);
    run(&app, &edit::PIN);
    let g = group(&app, &[s.p, s.f]);
    assert_saved(&app, "Photo1 Photo2 Photo3 Photo4 Photo5 Group1[Photo6 Photo7]");
    assert!(!lit(&app, &edit::UNPIN));
    run(&app, &edit::PIN);
    assert_saved(&app, "Photo1 Photo2 Photo3 Photo4 Photo5 Group1+p[Photo6 Photo7]");
    let before = page(&app);
    let mut h = harness(&app);
    drag(&mut h, &app, (1500.0, 1150.0), (1600.0, 1250.0), NONE);
    assert_eq!(page(&app), before);
    assert_eq!(selection(&app), [g]);
    run(&app, &edit::UNGROUP);
    assert_saved(&app, "Photo1 Photo2 Photo3 Photo4 Photo5 Photo6 Photo7");
}

#[test]
fn outlines_are_blue_grey_green_for_a_group_and_maroon_when_pinned() {
    let (app, s) = measured();
    let looks = |app: &RefCell<App>| -> Vec<_> {
        let app = app.borrow();
        app.editor.outlines().iter().map(|o| (o.item, o.kind, o.colour)).collect()
    };
    use OutlineKind::{AlsoSelected, Selected};
    let g = group(&app, &[s.a, s.e]);
    assert_eq!(looks(&app), [(g, Selected, GROUPED_OUTLINE)]);
    assert_eq!(app.borrow().editor.handles().len(), 8);
    let corners = app.borrow().editor.outlines()[0].corners;
    assert_eq!(corners, page(&app).placement(g).unwrap().corners());
    select(&app, &[g, s.b]);
    assert_eq!(
        looks(&app),
        [(g, AlsoSelected, GROUPED_OUTLINE), (s.b, Selected, SELECTED_OUTLINE)]
    );
    select(&app, &[g]);
    run(&app, &edit::PIN);
    assert_eq!(looks(&app), [(g, Selected, PINNED_OUTLINE)], "pinned wins over grouped");
    assert!(app.borrow().editor.handles().is_empty());
}

#[test]
fn the_status_bar_shows_a_groups_box_and_the_pointer_its_handles() {
    let (app, s) = measured();
    group(&app, &[s.a, s.e]);
    let mut h = harness(&app);
    let cells = status_bar::cells(&app.borrow().editor);
    assert_eq!((cells.position.as_str(), cells.size.as_str()), ("200,200", "900x1300"));
    h.hover_at(screen(&app, (900.0, 800.0)));
    h.run();
    let pointer = |at| app.borrow().editor.pointer_at(screen(&app, at));
    assert_eq!(pointer((900.0, 800.0)), Pointer::Move);
    assert_eq!(pointer((1100.0, 1500.0)), Pointer::Resize(CursorIcon::ResizeNwSe));
}

#[test]
fn the_edit_menu_and_the_shortcuts_run_the_six_commands() {
    let (app, s) = measured();
    select(&app, &[s.a, s.b]);
    let mut h = harness(&app);
    let mut pick = |name: &str| {
        h.get_by_role_and_label(Role::Button, "Edit").click();
        h.run();
        h.get_by_role_and_label(Role::MenuItem, name).click();
        h.run();
    };
    let state = |expected: &str| {
        let objects = &saved(&app).pages[0].objects;
        assert_eq!(outline(objects).split(" Photo3").next().unwrap(), expected);
    };
    pick("Group");
    state("Group1[Photo1 Photo2]");
    pick("Pin");
    state("Group1+p[Photo1 Photo2]");
    pick("Unpin");
    state("Group1[Photo1 Photo2]");
    pick("Lock");
    state("Group1+l[Photo1 Photo2]");
    pick("Unlock All");
    state("Group1[Photo1 Photo2]");
    let whole = page(&app).objects()[0];
    select(&app, &[whole]);
    pick("Ungroup");
    state("Photo1 Photo2");

    press(&mut h, Key::G, CTRL);
    state("Group1[Photo1 Photo2]");
    press(&mut h, Key::P, CTRL);
    state("Group1+p[Photo1 Photo2]");
    press(&mut h, Key::P, CTRL.plus(SHIFT));
    press(&mut h, Key::G, CTRL.plus(SHIFT));
    state("Photo1 Photo2");
    press(&mut h, Key::L, CTRL);
    state("Photo1+l Photo2+l");
    press(&mut h, Key::L, CTRL.plus(SHIFT));
    state("Photo1 Photo2");
}

#[test]
fn undo_of_a_change_to_a_group_on_another_page_selects_it_there() {
    let (app, s) = measured();
    let mut document = saved(&app);
    document.pages.push(document.pages[0].clone());
    let app = open(&document);
    let g = group(&app, &[s.a, s.e]);
    app.borrow_mut().editor.show_page(1);
    run(&app, &edit::UNDO);
    app.borrow_mut().editor.show_page(0);
    assert_eq!(selection(&app), [s.a, s.e]);
    app.borrow_mut().editor.show_page(1);
    run(&app, &edit::REDO);
    app.borrow_mut().editor.show_page(0);
    assert_eq!(selection(&app), [g]);
}

#[test]
fn a_new_group_does_not_take_the_name_of_an_empty_group() {
    let (app, _) = measured();
    let first = {
        let ids = page(&app).ids();
        [ids[0], ids[1]]
    };
    group(&app, &first);
    let mut document = saved(&app);
    let ObjectBody::Group(empty) = &mut document.pages[0].objects[0].body else { panic!() };
    empty.objects.clear();
    let app = open(&document);
    let ids = page(&app).ids();
    group(&app, &[ids[0], ids[1]]);
    assert_saved(&app, "Group1[] Group2[Photo3 Photo4] Photo5 Photo6 Photo7");
}

#[test]
fn objects_openscrap_does_not_know_stay_beside_what_they_were_beside() {
    let (app, _) = measured();
    let mut document = saved(&app);
    let mut unknown = document.pages[0].objects[0].clone();
    unknown.name = "Mystery".to_string();
    unknown.body = ObjectBody::Other { type_code: 99, children: Vec::new() };
    document.pages[0].objects.insert(1, unknown);
    let app = open(&document);
    let ids = page(&app).ids();
    let g = group(&app, &[ids[0], ids[4]]);
    assert_saved(&app, "Group1[Photo1 Photo5] Mystery Photo2 Photo3 Photo4 Photo6 Photo7");
    select(&app, &[g]);
    run(&app, &edit::BRING_TO_FRONT);
    assert_saved(&app, "Photo2 Photo3 Photo4 Photo6 Photo7 Group1[Photo1 Photo5] Mystery");
}
