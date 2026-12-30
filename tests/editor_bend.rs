//! Bending text on the page: control dots of ribbon text and bendable captions, dragging them,
//! adding one with a right-click, the Bendable command, and saving it all (research/bending.md).

use std::cell::RefCell;

use egui::{Event, Modifiers, PointerButton, Pos2, Role, Vec2, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::object::BENDABLE;
use openscrap::editor::{BendLine, DOT_REACH, Editor, Handle, Pointer, resized};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Placement, Size, TextItem};
use openscrap::page_render::nearest_on_ribbon;
use openscrap::project::Document;
use openscrap::project_model::ProjectPages;

const BOX: Placement =
    Placement { x: 3.0, y: 3.0, size: Size { width: 4.0, height: 2.0 }, rotation: 0.0 };

fn ribbon() -> ItemKind {
    ItemKind::Text(TextItem::ribbon("Ribbon"))
}

fn caption(bendable: bool) -> ItemKind {
    ItemKind::Text(TextItem { bendable, ..TextItem::caption("Caption") })
}

fn app_of(editor: Editor) -> RefCell<App> {
    RefCell::new(App::new(editor))
}

/// The app on a page with one item, selected.
fn app(kind: ItemKind, placement: Placement) -> (RefCell<App>, ItemId) {
    let mut page = Page::new(Size::new(12.0, 12.0));
    let id = page.add(kind, placement);
    let mut editor = Editor::new(page, Extras::none());
    editor.selected = Some(id);
    (app_of(editor), id)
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

fn drag(h: &mut Harness<'_>, from: Pos2, by: Vec2) {
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    for k in 1..=5 {
        h.hover_at(from + by * (k as f32 / 5.0));
        h.run();
    }
    h.drop_at(from + by);
    h.run();
}

fn right_click(h: &mut Harness<'_>, at: Pos2) {
    h.hover_at(at);
    h.run();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.run();
    }
}

fn menu_is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::MenuItem, "Properties").is_some()
}

fn scale(app: &RefCell<App>) -> f32 {
    app.borrow().editor.points_per_inch
}

fn screen(app: &RefCell<App>, at: (f64, f64)) -> Pos2 {
    app.borrow().editor.to_screen(at)
}

/// Where the dots of a line are on the page, in inches.
fn dots(app: &RefCell<App>, line: BendLine) -> Vec<(f64, f64)> {
    let editor = &app.borrow().editor;
    let dots = editor.control_dots().into_iter().filter(|(dot, _)| dot.line == line);
    dots.map(|(_, at)| editor.to_page(at)).collect()
}

fn assert_dots(app: &RefCell<App>, line: BendLine, want: &[(f64, f64)]) {
    let got = dots(app, line);
    let near = |a: &(f64, f64), b: &(f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) < 0.01;
    let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| near(a, b));
    assert!(same, "{line:?}: {got:?}, not {want:?}");
}

fn text(app: &RefCell<App>, id: ItemId) -> TextItem {
    let app = app.borrow();
    let ItemKind::Text(text) = &app.editor.page.get(id).unwrap().kind else { panic!() };
    text.clone()
}

/// The page saved and opened again, its one item selected.
fn reopened(app: &RefCell<App>) -> (RefCell<App>, ItemId) {
    let saved = app.borrow().editor.as_project().save().unwrap();
    let pages = ProjectPages::load(&Document::parse(&saved.to_bytes()).unwrap());
    let mut editor = Editor::from_project(pages, None, Extras::none()).unwrap();
    let id = editor.page.items()[0].id;
    editor.selected = Some(id);
    (app_of(editor), id)
}

#[test]
fn a_dot_of_ribbon_text_is_dragged_and_one_added_and_both_undone() {
    let (app, id) = app(ribbon(), BOX);
    let mut h = harness(&app);
    let arch = [(3.0, 5.0), (5.0, 3.0), (7.0, 5.0)];
    assert_dots(&app, BendLine::Ribbon, &arch);
    let first = app.borrow().editor.page.clone();

    let by = vec2(0.5, -1.0) * scale(&app);
    drag(&mut h, screen(&app, (5.0, 3.0)), by);
    let bent = [(3.0, 5.0), (5.5, 2.0), (7.0, 5.0)];
    assert_dots(&app, BendLine::Ribbon, &bent);
    assert_eq!(text(&app, id).point_size, 24.0, "the letters keep their size");
    let second = app.borrow().editor.page.clone();

    // A place on the curve between its first two dots.
    let (_, at, _) = nearest_on_ribbon(&bent, 1.0, false, (3.8, 3.4)).unwrap();
    right_click(&mut h, screen(&app, at));
    assert!(!menu_is_open(&h), "a right-click on the line only adds a dot");
    let four = [bent[0], at, bent[1], bent[2]];
    assert_dots(&app, BendLine::Ribbon, &four);

    // Saved and opened again it is the same, and bends on.
    {
        let (app, _) = reopened(&app);
        let mut h = harness(&app);
        assert_dots(&app, BendLine::Ribbon, &four);
        drag(&mut h, screen(&app, at), vec2(-0.5, 0.0) * scale(&app));
        let moved = [bent[0], (at.0 - 0.5, at.1), bent[1], bent[2]];
        assert_dots(&app, BendLine::Ribbon, &moved);
        let (app, _) = reopened(&app);
        let _h = harness(&app);
        assert_dots(&app, BendLine::Ribbon, &moved);
    }

    assert!(app.borrow_mut().editor.undo());
    assert_eq!(app.borrow().editor.page, second);
    assert!(app.borrow_mut().editor.undo());
    assert_eq!(app.borrow().editor.page, first);
    assert!(!app.borrow().editor.can_undo());
}

#[test]
fn a_dot_of_a_caption_is_dragged_and_one_added_and_both_undone() {
    let (app, id) = app(caption(true), BOX);
    let mut h = harness(&app);
    let top = [(3.0, 3.0), (5.0, 3.0), (7.0, 3.0)];
    let bottom = [(3.0, 5.0), (5.0, 5.0), (7.0, 5.0)];
    assert_dots(&app, BendLine::Top, &top);
    assert_dots(&app, BendLine::Bottom, &bottom);
    let first = app.borrow().editor.page.clone();

    drag(&mut h, screen(&app, (5.0, 3.0)), vec2(0.0, -1.0) * scale(&app));
    let bent = [(3.0, 3.0), (5.0, 2.0), (7.0, 3.0)];
    assert_dots(&app, BendLine::Top, &bent);
    assert_dots(&app, BendLine::Bottom, &bottom);
    assert_eq!(app.borrow().editor.page.placement(id), Some(BOX), "the frame goes by the ends");

    right_click(&mut h, screen(&app, (4.0, 5.0)));
    let four = [(3.0, 5.0), (4.0, 5.0), (5.0, 5.0), (7.0, 5.0)];
    assert_dots(&app, BendLine::Bottom, &four);
    {
        let (app, _) = reopened(&app);
        let mut h = harness(&app);
        assert_dots(&app, BendLine::Top, &bent);
        assert_dots(&app, BendLine::Bottom, &four);
        // An end of a line takes the frame with it, and leaves the other dots.
        drag(&mut h, screen(&app, (7.0, 5.0)), vec2(1.0, 0.5) * scale(&app));
        let (app, _) = reopened(&app);
        let _h = harness(&app);
        assert_dots(&app, BendLine::Top, &bent);
        assert_dots(&app, BendLine::Bottom, &[four[0], four[1], four[2], (8.0, 5.5)]);
    }

    assert!(app.borrow_mut().editor.undo());
    assert_dots(&app, BendLine::Bottom, &bottom);
    assert!(app.borrow_mut().editor.undo());
    assert_eq!(app.borrow().editor.page, first);
}

#[test]
fn a_drag_on_a_captions_line_moves_that_line_and_on_a_ribbons_curve_the_text() {
    let by = vec2(0.5, 1.0);
    let (caption, _) = app(caption(true), BOX);
    let mut h = harness(&caption);
    drag(&mut h, screen(&caption, (4.0, 5.0)), by * scale(&caption));
    assert_dots(&caption, BendLine::Bottom, &[(3.5, 6.0), (5.5, 6.0), (7.5, 6.0)]);
    assert_dots(&caption, BendLine::Top, &[(3.0, 3.0), (5.0, 3.0), (7.0, 3.0)]);

    let (ribbon, _) = app(ribbon(), BOX);
    // The text is to go exactly as far as the pointer.
    ribbon.borrow_mut().editor.snap = false;
    let mut h = harness(&ribbon);
    let arch = [(3.0, 5.0), (5.0, 3.0), (7.0, 5.0)];
    let (_, at, _) = nearest_on_ribbon(&arch, 1.0, false, (3.8, 3.4)).unwrap();
    drag(&mut h, screen(&ribbon, at), by * scale(&ribbon));
    assert_dots(&ribbon, BendLine::Ribbon, &[(3.5, 6.0), (5.5, 4.0), (7.5, 6.0)]);
}

#[test]
fn a_dot_is_grabbed_within_its_reach_and_turns_the_text_beyond_it() {
    let (app, _) = app(ribbon(), BOX);
    let _h = harness(&app);
    let end = screen(&app, (7.0, 5.0));
    let out = vec2(1.0, 1.0).normalized();
    let editor = &app.borrow().editor;
    assert_eq!(editor.pointer_at(end + out * (DOT_REACH - 0.5)), Pointer::Bend);
    assert_eq!(editor.pointer_at(end + out * (DOT_REACH + 1.0)), Pointer::Rotate);
}

#[test]
fn the_dots_are_there_only_for_one_free_text_and_without_shift() {
    let (app, id) = app(ribbon(), BOX);
    let mut h = harness(&app);
    let shown = || app.borrow().editor.control_dots().len();
    assert_eq!(shown(), 3);
    hold(&mut h, Modifiers::SHIFT);
    assert_eq!(shown(), 0);
    hold(&mut h, Modifiers::NONE);
    app.borrow_mut().editor.pin();
    assert_eq!(shown(), 0, "pinned");
    app.borrow_mut().editor.unpin();
    assert_eq!(shown(), 3);
    let other = app.borrow_mut().editor.page.add(caption(true), BOX);
    app.borrow_mut().editor.select(vec![id, other]);
    assert_eq!(shown(), 0, "several");
    app.borrow_mut().editor.select(vec![other]);
    assert_eq!(shown(), 6);
    app.borrow_mut().editor.switch_bendable();
    assert_eq!(shown(), 0, "a straight caption");
}

#[test]
fn a_right_click_on_a_dot_or_the_words_opens_the_menu() {
    for at in [(5.0, 3.0), (5.0, 4.0)] {
        let (app, _) = app(caption(true), BOX);
        let mut h = harness(&app);
        right_click(&mut h, screen(&app, at));
        assert!(menu_is_open(&h), "{at:?}");
        assert_eq!(app.borrow().editor.control_dots().len(), 6);
    }
}

#[test]
fn bendable_in_the_right_click_menu_switches_a_caption() {
    let (app, id) = app(caption(false), BOX);
    let mut h = harness(&app);
    for bendable in [true, false] {
        right_click(&mut h, screen(&app, (5.0, 4.0)));
        h.get_by_role_and_label(Role::MenuItem, "Bendable").click();
        h.run();
        assert_eq!(text(&app, id).bendable, bendable);
        assert_eq!(app.borrow().editor.control_dots().is_empty(), !bendable);
    }
    assert!(app.borrow_mut().editor.undo());
    assert!(text(&app, id).bendable);
}

#[test]
fn bendable_is_greyed_and_ticked_for_ribbon_text_and_greyed_for_journal_text() {
    let ticked = BENDABLE.ticked.unwrap();
    for (kind, on) in [(ribbon(), true), (ItemKind::Text(TextItem::new("Words", "", 20.0)), false)]
    {
        let (app, _) = app(kind, BOX);
        assert!(!BENDABLE.enabled(&app.borrow()));
        assert_eq!(ticked(&app.borrow()), on);
    }
}

#[test]
fn bent_text_is_clicked_where_it_stands_outside_its_frame() {
    // Ribbon text bent flat has no height at all: its letters stand above it.
    let (flat, id) = app(ribbon(), BOX);
    let mut h = harness(&flat);
    drag(&mut h, screen(&flat, (5.0, 3.0)), vec2(0.0, 2.0) * scale(&flat));
    let editor = &mut flat.borrow_mut().editor;
    assert!(editor.page.placement(id).unwrap().size.height < 0.01);
    assert_eq!(editor.hit_test((4.0, 4.85)), Some(id));
    assert_eq!(editor.hit_test((4.0, 4.0)), None);

    let (arched, id) = app(caption(true), BOX);
    let mut h = harness(&arched);
    drag(&mut h, screen(&arched, (5.0, 3.0)), vec2(0.0, -1.5) * scale(&arched));
    let editor = &arched.borrow().editor;
    assert_eq!(editor.hit_test((5.0, 2.0)), Some(id));
    assert_eq!(editor.hit_test((3.1, 2.0)), None);
}

#[test]
fn text_bent_flat_still_resizes_by_its_width() {
    let flat = Placement::new(3.0, 5.0, 4.0, 0.001);
    let grown = resized(&flat, Handle::Corner(2), (8.0, 5.2), true);
    assert!((grown.size.width - 5.0).abs() < 1e-9, "{grown:?}");
    assert!((grown.size.height - 0.00125).abs() < 1e-9, "{grown:?}");
}

#[test]
fn a_turned_captions_dots_bend_it_where_the_pointer_goes() {
    let (app, id) = app(caption(true), BOX.rotated(30.0));
    let mut h = harness(&app);
    let before = dots(&app, BendLine::Top);
    drag(&mut h, screen(&app, before[1]), vec2(0.4, -0.6) * scale(&app));
    let bent = [before[0], (before[1].0 + 0.4, before[1].1 - 0.6), before[2]];
    assert_dots(&app, BendLine::Top, &bent);
    let turn = app.borrow().editor.page.placement(id).unwrap().rotation;
    assert!((turn - 30.0).abs() < 1e-9);
    let (app, _) = reopened(&app);
    let _h = harness(&app);
    assert_dots(&app, BendLine::Top, &bent);
}

#[test]
fn a_connected_curve_that_ends_on_its_first_point_stays_joined() {
    let mut text = TextItem::ribbon("Round");
    text.curve = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    text.style.closed = true;
    let (app, _) = app(ItemKind::Text(text), BOX);
    let mut h = harness(&app);
    drag(&mut h, screen(&app, (3.0, 3.0)), vec2(-0.5, -0.5) * scale(&app));
    let first = (2.5, 2.5);
    assert_dots(&app, BendLine::Ribbon, &[first, (7.0, 3.0), (7.0, 5.0), (3.0, 5.0), first]);
}

/// Pictures to look at: `target/tmp/bend-shots`.
#[test]
fn the_dots_are_drawn_on_the_lines() {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            eframe::egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let Ok(made) = made else {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter on this machine");
        return;
    };
    let mut page = Page::new(Size::new(12.0, 12.0));
    let words = page.add(caption(true), Placement::new(2.0, 2.5, 7.0, 1.6));
    let mut long = TextItem::ribbon("A ribbon text along its curve");
    long.point_size = 40.0;
    let band = page.add(ItemKind::Text(long), Placement::new(1.5, 7.0, 9.0, 1.5));
    let app = app_of(Editor::new(page, Extras::none()));
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("bend-shots");
    std::fs::create_dir_all(&folder).unwrap();
    let mut h = Harness::builder()
        .with_size(vec2(900.0, 800.0))
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    for (id, by, name) in [(words, -1.2, "caption.png"), (band, 1.8, "ribbon.png")] {
        app.borrow_mut().editor.select(vec![id]);
        h.run();
        let middle = app.borrow().editor.control_dots()[1].1;
        let by = vec2(0.6, by) * scale(&app);
        drag(&mut h, middle, by);
        h.remove_cursor();
        h.run();
        let shot = h.render().unwrap();
        shot.save(folder.join(name)).unwrap();
        let at = middle + by;
        let [red, green, blue, _] = shot.get_pixel(at.x as u32, at.y as u32).0;
        let want = openscrap::editor::SELECTED_OUTLINE;
        let near = |a: u8, b: u8| a.abs_diff(b) < 4;
        assert!(near(red, want[0]) && near(green, want[1]) && near(blue, want[2]), "{name}");
    }
}

#[test]
fn a_dot_added_past_the_last_one_of_a_connected_curve_goes_at_the_end() {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let at = |points: &[(f64, f64)]| nearest_on_ribbon(points, 0.0, true, (-0.1, 0.5)).unwrap();
    assert_eq!(at(&square).0, 4);
    // Its first point again at its end: before that one.
    let mut round = square.to_vec();
    round.push(square[0]);
    assert_eq!(at(&round).0, 4);
    assert!(pos2(at(&square).1.0 as f32, at(&square).1.1 as f32).distance(pos2(0.0, 0.5)) < 0.01);
}
