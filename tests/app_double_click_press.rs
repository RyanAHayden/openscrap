//! A double-click on the page opens its window on the second press, before the button is let go.
//! Letting go then presses nothing in the new window, and moves nothing on the page. The rule is in
//! research/opening.md; the lists' double-click is tested in tests/app_double_click.rs.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Paper, Placement, Rgba, Size, TextItem};

const PLACE: Placement = Placement::new(0.5, 0.5, 7.0, 7.0);

/// The app on a page of 8 by 8 inches that this object nearly fills.
fn app(kind: ItemKind) -> RefCell<App> {
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.add(kind, PLACE);
    let mut app = App::new(Editor::new(page, Extras::none()));
    // Not the person's own folder.
    app.pictures.pictures = None;
    app.pictures.documents = None;
    RefCell::new(app)
}

fn photo() -> ItemKind {
    ItemKind::Photo { source: "beach.png".to_string() }
}

fn text() -> ItemKind {
    ItemKind::Text(TextItem::caption("Summer"))
}

fn empty_frame() -> ItemKind {
    ItemKind::Photo { source: String::new() }
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .with_step_dt(1.0 / 60.0)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn button(pos: Pos2, pressed: bool) -> Event {
    let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
    Event::PointerButton { pos, button, pressed, modifiers }
}

/// Draw a frame with these events, this long after the last one, in seconds.
fn frame(h: &mut Harness<'_>, after: f64, events: Vec<Event>) {
    let now = h.ctx.input(|input| input.time);
    h.input_mut().time = Some(now + after);
    h.input_mut().events.extend(events);
    h.step();
    h.input_mut().time = None;
}

/// Click the first place, wait this many quick frames, and press the button on the second place,
/// without letting go. The second press has a frame of its own, and one frame comes after it.
fn click_and_press(h: &mut Harness<'_>, places: [Pos2; 2], frames: usize) {
    const QUICK: f64 = 1.0 / 60.0;
    // None of the clicks before counts.
    frame(h, 1.0, vec![Event::PointerMoved(places[0])]);
    frame(h, QUICK, vec![button(places[0], true)]);
    frame(h, QUICK, vec![button(places[0], false)]);
    for _ in 0..frames {
        frame(h, QUICK, vec![Event::PointerMoved(places[1])]);
    }
    frame(h, QUICK, vec![Event::PointerMoved(places[1]), button(places[1], true)]);
    frame(h, QUICK, Vec::new());
}

fn is_open(h: &Harness<'_>) -> bool {
    h.query_by_role_and_label(Role::Button, "Cancel").is_some()
}

fn placement(app: &RefCell<App>) -> Placement {
    let app = app.borrow();
    let page = &app.editor.page;
    page.placement(page.ids()[0]).unwrap()
}

#[test]
fn the_window_is_there_before_the_button_is_let_go() {
    for (what, kind) in [("photo", photo()), ("text", text()), ("empty frame", empty_frame())] {
        let app = app(kind);
        let mut h = harness(&app);
        let at = app.borrow().editor.to_screen((4.0, 4.0));
        click_and_press(&mut h, [at, at], 3);
        assert!(is_open(&h), "no window for the {what} yet");
        frame(&mut h, 0.05, vec![button(at, false)]);
        h.run();
        assert!(is_open(&h), "letting go closed the window of the {what}");
    }
}

#[test]
fn letting_go_over_a_button_does_not_press_it() {
    for (kind, over_object) in [(photo(), true), (text(), true), (empty_frame(), false)] {
        let app = app(kind);
        let mut h = harness(&app);
        let middle = app.borrow().editor.to_screen((4.0, 4.0));
        click_and_press(&mut h, [middle, middle], 3);
        assert!(is_open(&h));
        let cancel = h.get_by_role_and_label(Role::Button, "Cancel").rect().center();

        // The pointer goes to the button first.
        frame(&mut h, 0.05, vec![Event::PointerMoved(cancel)]);
        frame(&mut h, 0.05, vec![button(cancel, false)]);
        h.run();
        assert!(is_open(&h), "Cancel was pressed");

        // A click of its own does press it.
        frame(&mut h, 0.05, vec![button(cancel, true)]);
        frame(&mut h, 0.05, vec![button(cancel, false)]);
        h.run();
        assert!(!is_open(&h));

        // The button comes up right under the pointer. Select Photo is larger than the page, with
        // its buttons beside the object.
        let on_object = app.borrow().editor.to_page(cancel);
        let is_over = (0.6..7.4).contains(&on_object.0) && (0.6..7.4).contains(&on_object.1);
        assert_eq!(is_over, over_object);
        if !is_over {
            continue;
        }
        click_and_press(&mut h, [cancel, cancel], 3);
        assert!(is_open(&h));
        frame(&mut h, 0.05, vec![button(cancel, false)]);
        h.run();
        assert!(is_open(&h), "Cancel under the pointer was pressed");
    }
}

#[test]
fn the_button_still_held_drags_nothing() {
    for kind in [photo(), text(), empty_frame()] {
        let app = app(kind);
        let mut h = harness(&app);
        let at = app.borrow().editor.to_screen((4.0, 4.0));
        click_and_press(&mut h, [at, at], 3);
        for step in 1..6_u8 {
            let to = at + vec2(15.0, 10.0) * f32::from(step);
            frame(&mut h, 0.05, vec![Event::PointerMoved(to)]);
        }
        frame(&mut h, 0.05, vec![button(at + vec2(75.0, 50.0), false)]);
        h.run();
        assert!(is_open(&h));
        assert_eq!(placement(&app), PLACE);
        assert!(!app.borrow().editor.can_undo(), "a move to undo");

        // The page is dragged as ever once the window is closed.
        h.get_by_role_and_label(Role::Button, "Cancel").click();
        h.run();
        assert!(!is_open(&h));
        frame(&mut h, 1.0, vec![Event::PointerMoved(at), button(at, true)]);
        frame(&mut h, 0.05, vec![Event::PointerMoved(at + vec2(60.0, 0.0))]);
        frame(&mut h, 0.05, vec![button(at + vec2(60.0, 0.0), false)]);
        h.run();
        assert!(placement(&app).x > PLACE.x);
    }
}

/// A slow frame can bring the end of the first click and the second press together.
#[test]
fn a_slow_frame_with_the_first_release_and_the_second_press_counts() {
    for (apart, double) in [(0.0, true), (20.0, false)] {
        let app = app(photo());
        let mut h = harness(&app);
        let at = app.borrow().editor.to_screen((4.0, 4.0));
        let second = at + vec2(apart, 0.0);
        frame(&mut h, 1.0, vec![Event::PointerMoved(at), button(at, true)]);
        let events = vec![button(at, false), Event::PointerMoved(second), button(second, true)];
        frame(&mut h, 0.4, events);
        frame(&mut h, 0.05, Vec::new());
        assert_eq!(is_open(&h), double, "{apart} points apart");
        frame(&mut h, 0.05, vec![Event::PointerMoved(second + vec2(60.0, 0.0))]);
        frame(&mut h, 0.05, vec![button(second + vec2(60.0, 0.0), false)]);
        h.run();
        assert_eq!(is_open(&h), double);
        assert_eq!(placement(&app) == PLACE, double, "the page is dragged only with no window");
    }
}

/// A plain colour has no window, so a quick second press drags it.
#[test]
fn an_object_with_no_window_is_still_dragged() {
    let app = app(ItemKind::Paper { paper: Paper::Solid(Rgba::BLACK) });
    let mut h = harness(&app);
    let at = app.borrow().editor.to_screen((4.0, 4.0));
    click_and_press(&mut h, [at, at], 3);
    frame(&mut h, 0.05, vec![Event::PointerMoved(at + vec2(60.0, 0.0))]);
    frame(&mut h, 0.05, vec![button(at + vec2(60.0, 0.0), false)]);
    h.run();
    assert!(!is_open(&h));
    assert!(placement(&app).x > PLACE.x);
}

#[test]
fn two_presses_far_apart_are_no_double_click() {
    let app = app(photo());
    let mut h = harness(&app);
    let at = app.borrow().editor.to_screen((4.0, 4.0));
    for (what, places, frames) in [("time", [at, at], 30), ("place", [at, at + vec2(20.0, 0.0)], 3)]
    {
        click_and_press(&mut h, places, frames);
        assert!(!is_open(&h), "far apart in {what}, at the press");
        frame(&mut h, 0.05, vec![button(places[1], false)]);
        h.run();
        assert!(!is_open(&h), "far apart in {what}, at the release");
    }
}

/// The words of a text are ready to be typed over, as they are when its window opens in another way.
#[test]
fn letting_go_leaves_the_words_ready_to_type() {
    let app = app(text());
    let mut h = harness(&app);
    let at = app.borrow().editor.to_screen((4.0, 4.0));
    click_and_press(&mut h, [at, at], 3);
    let words = h.get_by_role_and_label(Role::TextInput, "Text").rect();
    assert!(!words.contains(at), "the button is let go over the words");
    frame(&mut h, 0.05, vec![button(at, false)]);
    frame(&mut h, 0.05, vec![Event::Text("Winter".to_string())]);
    h.run();
    h.get_by_role_and_label(Role::Button, "OK").click();
    h.run();
    let app = app.borrow();
    let page = &app.editor.page;
    let ItemKind::Text(text) = &page.get(page.ids()[0]).unwrap().kind else { panic!("no text") };
    assert_eq!(text.text, "Winter");
}

/// A graphics card to draw with; `None` on a machine without one.
fn graphics() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    if made.is_err() {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter on this machine");
    }
    made.ok()
}

/// A file of the test's own, gone when the test ends.
struct File(PathBuf);

impl Drop for File {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// While a photo is still being read there is no window yet, and the button is still held over the
/// page: it drags nothing then either, and the window comes.
#[test]
fn a_photo_that_is_still_read_is_not_dragged() {
    let Some(made) = graphics() else { return };
    let name = format!("openscrap-double-click-press-{}.jpg", std::process::id());
    let file = File(std::env::temp_dir().join(name));
    image::RgbImage::from_pixel(3000, 2000, image::Rgb([200, 30, 30])).save(&file.0).unwrap();
    let app = app(ItemKind::Photo { source: file.0.to_str().unwrap().to_string() });
    let mut h = harness(&app);
    let at = app.borrow().editor.to_screen((4.0, 4.0));
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    click_and_press(&mut h, [at, at], 1);
    for step in 1..6_u8 {
        let to = at + vec2(15.0, 10.0) * f32::from(step);
        frame(&mut h, 0.01, vec![Event::PointerMoved(to)]);
    }
    frame(&mut h, 0.01, vec![button(at + vec2(75.0, 50.0), false)]);
    let until = Instant::now() + Duration::from_secs(60);
    while !is_open(&h) {
        assert!(Instant::now() < until, "Properties did not open");
        std::thread::sleep(Duration::from_millis(2));
        h.step();
    }
    assert_eq!(placement(&app), PLACE);
    assert!(!app.borrow().editor.can_undo(), "a move to undo");
}

/// Quick clicks after the two open nothing by themselves: the second one is used up.
#[test]
fn a_third_quick_click_is_a_first_one_again() {
    let app = app(photo());
    let mut h = harness(&app);
    let at = app.borrow().editor.to_screen((4.0, 4.0));
    click_and_press(&mut h, [at, at], 1);
    frame(&mut h, 0.02, vec![button(at, false)]);
    let escape = |pressed| Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    frame(&mut h, 0.02, vec![escape(true), escape(false)]);
    frame(&mut h, 0.02, Vec::new());
    assert!(!is_open(&h));
    frame(&mut h, 0.02, vec![button(at, true)]);
    frame(&mut h, 0.02, vec![button(at, false)]);
    frame(&mut h, 0.02, Vec::new());
    assert!(!is_open(&h), "one click opened it again");
}
