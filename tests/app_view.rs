//! The View menu, the zoom, the scroll bars, the rulers and the status bar, driven as a person
//! does. What the original does was measured on it (research/ui-inventory.md, "Zoom, scrolling
//! and rulers").

use std::cell::RefCell;

use egui::accesskit::Toggled;
use egui::{
    Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, Rect, Role, TouchPhase, Vec2,
    pos2, vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::rulers::marks;
use openscrap::app::status_bar::{Cells, IDLE, cells};
use openscrap::app::{App, rulers};
use openscrap::editor::{BAR, Editor, STAGE_MARGIN, ZOOM_BOUNDS, fit_scale, lay_out_stage};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Paper, Placement, Rgba, Size};
use openscrap::project::Document;
use openscrap::project_model::ProjectPages;

const RED: Rgba = Rgba { r: 200, g: 30, b: 30, a: 255 };

/// An 8 x 8 inch page (1600 x 1600 page pixels) with one red paper, 1.5 x 1 inches at (3, 3.5).
fn with_paper() -> (RefCell<App>, ItemId) {
    let mut page = Page::new(Size::new(8.0, 8.0));
    let paper = ItemKind::Paper { paper: Paper::Solid(RED) };
    let id = page.add(paper, Placement::new(3.0, 3.5, 1.5, 1.0));
    (RefCell::new(App::new(Editor::new(page, Extras::none()))), id)
}

fn harness(app: &RefCell<App>) -> Harness<'_> {
    let mut h =
        Harness::builder().with_size(vec2(900.0, 640.0)).build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    h
}

fn said(app: &RefCell<App>) -> Cells {
    cells(&app.borrow().editor)
}

/// Open View (a menu title is the topmost button of its name).
fn open_view(h: &mut Harness<'_>) {
    h.get_by_role_and_label(Role::Button, "View").click();
    h.run();
}

fn pick(h: &mut Harness<'_>, item: &str) {
    open_view(h);
    h.get_by_role_and_label(Role::MenuItem, item).click();
    h.run();
}

fn pick_level(h: &mut Harness<'_>, level: &str) {
    open_view(h);
    h.get_by_role_and_label(Role::MenuItem, "Zoom Level").hover();
    h.run_steps(8);
    h.get_by_role_and_label(Role::MenuItem, level).click();
    h.run();
}

/// The rows that are ticked now, among those on screen.
fn ticked(h: &Harness<'_>) -> Vec<String> {
    h.query_all_by_role(Role::MenuItem)
        .filter(|row| row.accesskit_node().toggled() == Some(Toggled::True))
        .map(|row| row.accesskit_node().label().unwrap_or_default().to_string())
        .collect()
}

fn wheel(h: &mut Harness<'_>, at: Pos2, notches: f32, modifiers: Modifiers) {
    h.hover_at(at);
    h.run();
    h.event(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, notches),
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers,
    });
    // The scrolling is spread over some frames.
    h.run_steps(20);
}

fn drag(h: &mut Harness<'_>, from: Pos2, to: Pos2) {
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

fn close(a: Pos2, b: Pos2, slack: f32) -> bool {
    (a - b).length() <= slack
}

#[test]
fn fit_all_is_the_default_and_follows_the_window() {
    let (app, _) = with_paper();
    let mut h = harness(&app);
    let whole = |app: &App| {
        let e = &app.editor;
        let page = Rect::from_min_max(e.to_screen((0.0, 0.0)), e.to_screen((8.0, 8.0)));
        let stage = e.stage();
        assert!(e.fits_all() && stage.contains_rect(page), "{page:?} in {stage:?}");
        let free = stage.size() - page.size();
        assert!((free.min_elem() - 2.0 * STAGE_MARGIN).abs() < 1.5, "as big as fits: {free:?}");
    };
    whole(&app.borrow());
    let before = app.borrow().editor.zoom_percent();
    h.set_size(vec2(700.0, 400.0));
    h.run();
    whole(&app.borrow());
    assert!(app.borrow().editor.zoom_percent() < before);
    assert!(h.query_all_by_role(Role::ScrollBar).next().is_none());
}

#[test]
fn zoom_by_menu_status_bar_and_ctrl_0() {
    let (app, _) = with_paper();
    let mut h = harness(&app);
    let middle = |app: &App| app.editor.to_page(app.editor.stage().center());

    pick_level(&mut h, "200%");
    assert_eq!(said(&app).zoom, "200%");
    // One page pixel is two screen pixels, and the middle of the page stays in the middle.
    let one_inch = {
        let e = &app.borrow().editor;
        e.to_screen((1.0, 0.0)).x - e.to_screen((0.0, 0.0)).x
    };
    assert_eq!(one_inch, 400.0);
    let at = middle(&app.borrow());
    assert!((at.0 - 4.0).abs() < 0.05 && (at.1 - 4.0).abs() < 0.05, "{at:?}");

    // The next levels up and down the list, and no further than its end.
    let mut seen = Vec::new();
    for item in ["Zoom In", "Zoom In", "Zoom In", "Zoom Out"] {
        pick(&mut h, item);
        seen.push(said(&app).zoom);
    }
    assert_eq!(seen, ["300%", "400%", "400%", "300%"]);

    // The status bar's zoom opens the same list, the level ticked.
    h.get_by_role_and_label(Role::Button, "300%").click();
    h.run();
    assert_eq!(ticked(&h), ["300%"]);
    let rows: Vec<String> = h
        .query_all_by_role(Role::MenuItem)
        .map(|row| row.accesskit_node().label().unwrap_or_default().to_string())
        .collect();
    let list = "Fit All 10% 20% 25% 50% 75% 100% 150% 200% 300% 400%";
    assert_eq!(rows.join(" "), list);
    h.get_by_role_and_label(Role::MenuItem, "50%").click();
    h.run();
    assert_eq!(said(&app).zoom, "50%");
    assert!(h.query_all_by_role(Role::MenuItem).next().is_none(), "picking closes the list");

    h.key_press_modifiers(Modifiers::COMMAND, Key::Num0);
    h.run();
    assert!(app.borrow().editor.fits_all());
    assert_eq!(h.ctx.zoom_factor(), 1.0, "Ctrl+0 is not egui's own zoom");
    let fitted = said(&app).zoom;
    h.get_by_role_and_label(Role::Button, &fitted).click();
    h.run();
    assert_eq!(ticked(&h), ["Fit All"]);
}

#[test]
fn ctrl_and_the_wheel_zoom_about_the_pointer() {
    let (app, _) = with_paper();
    let mut h = harness(&app);
    pick_level(&mut h, "100%");
    let at = app.borrow().editor.stage().center() + vec2(-120.0, 70.0);
    let under = app.borrow().editor.to_page(at);
    let mut seen = Vec::new();
    for notches in [1.0, 1.0, -1.0, -1.0, -1.0] {
        wheel(&mut h, at, notches, Modifiers::COMMAND);
        seen.push(said(&app).zoom);
        let now = app.borrow().editor.to_screen(under);
        assert!(close(now, at, 1.0), "the page point under the pointer moved to {now:?}");
    }
    // As the original goes, notch by notch.
    assert_eq!(seen, ["105%", "110%", "105%", "100%", "95%"]);
    h.get_by_role_and_label(Role::Button, "95%").click();
    h.run();
    assert!(ticked(&h).is_empty(), "no level stands");
    h.key_press(Key::Escape);
    h.run();

    for (notches, bound) in [(-200.0, ZOOM_BOUNDS[0]), (400.0, ZOOM_BOUNDS[1])] {
        wheel(&mut h, at, notches, Modifiers::COMMAND);
        assert!((app.borrow().editor.zoom_percent() - bound).abs() < 0.01 * bound);
    }
}

#[test]
fn the_wheel_and_the_scroll_bars_scroll_a_page_bigger_than_the_view() {
    let (app, _) = with_paper();
    let mut h = harness(&app);
    pick_level(&mut h, "100%");
    let corner = || app.borrow().editor.to_screen((0.0, 0.0));
    let stage = app.borrow().editor.stage();
    let start = corner();
    wheel(&mut h, stage.center(), -1.0, Modifiers::NONE);
    assert!(close(corner(), start - vec2(0.0, 72.0), 1.0), "{start:?} to {:?}", corner());

    let bar = |h: &Harness<'_>, name: &str| h.get_by_role_and_label(Role::ScrollBar, name).rect();
    let down = bar(&h, "Vertical scroll bar");
    let across = bar(&h, "Horizontal scroll bar");
    assert_eq!((down.width(), across.height()), (BAR, BAR));

    // The thumbs, dragged as far as they go: the page's last corner, then its first.
    let thumb = down.center();
    drag(&mut h, thumb, thumb + vec2(0.0, 2000.0));
    let thumb = across.center();
    drag(&mut h, thumb, thumb + vec2(2000.0, 0.0));
    let last = app.borrow().editor.to_screen((8.0, 8.0));
    assert!(close(last, stage.max - Vec2::splat(STAGE_MARGIN), 1.5), "{last:?} in {stage:?}");
    let thumb = pos2(down.center().x, down.bottom() - BAR - 20.0);
    drag(&mut h, thumb, thumb - vec2(0.0, 2000.0));
    let first = corner();
    assert!((first.y - stage.top() - STAGE_MARGIN).abs() < 1.5, "{first:?} in {stage:?}");

    // An arrow button, then the track under the thumb: a little, then a view.
    for (at, step) in [(down.bottom() - 5.0, 24.0), (down.bottom() - BAR - 5.0, stage.height())] {
        let before = corner();
        let at = pos2(down.center().x, at);
        drag(&mut h, at, at);
        let moved = before.y - corner().y;
        assert!((moved - step).abs() < 1.5, "{moved}, not {step}");
    }
}

#[test]
fn an_item_dragged_at_200_percent_lands_on_the_right_page_pixel() {
    let (app, id) = with_paper();
    let mut h = harness(&app);
    pick_level(&mut h, "200%");
    // Scrolled a little, so the page's corner is nowhere special.
    let middle = app.borrow().editor.stage().center();
    wheel(&mut h, middle, 1.0, Modifiers::NONE);
    assert_eq!((said(&app).position, said(&app).size), ("0,0".into(), "1600x1600".into()));

    let from = app.borrow().editor.to_screen((3.75, 4.0));
    drag(&mut h, from, from);
    assert_eq!(app.borrow().editor.selected, Some(id));
    let cells = said(&app);
    assert_eq!((cells.pointer, cells.position, cells.size), {
        ("750,800".into(), "600,700".into(), "300x200".into())
    });

    // 90 screen pixels right and 64 up are 45 and 32 page pixels.
    drag(&mut h, from, from + vec2(90.0, -64.0));
    let cells = said(&app);
    assert_eq!((cells.pointer, cells.position, cells.size), {
        ("795,768".into(), "645,668".into(), "300x200".into())
    });
    let placed = app.borrow().editor.page.get(id).unwrap().placement;
    assert!((placed.x * 200.0 - 645.0).abs() < 0.01 && (placed.y * 200.0 - 668.0).abs() < 0.01);
    for text in ["795,768", "645,668", "300x200"] {
        h.get_by_role_and_label(Role::Label, text);
    }
}

#[test]
fn a_turned_object_is_said_by_the_box_round_it_and_its_own_size() {
    // T34's empty frame: the original says 1120,115 and 1038x519.
    let corners = [(1380.16, 115.58), (2279.44, 634.78), (2019.84, 1084.42), (1120.56, 565.22)];
    let mut page = Page::new(Size::new(12.0, 12.0));
    let frame = ItemKind::Photo { source: String::new() };
    let id = page.add(frame, Placement::from_corners(corners, 200.0));
    let mut editor = Editor::new(page, Extras::none());
    editor.selected = Some(id);
    let cells = cells(&editor);
    assert_eq!((cells.position.as_str(), cells.size.as_str()), ("1120,115", "1038x519"));
}

#[test]
fn the_status_bar_explains_the_command_under_the_pointer() {
    let (app, _) = with_paper();
    let mut h = harness(&app);
    let says = |h: &Harness<'_>, text: &str| {
        h.query_all_by_role_and_label(Role::Label, text).next().is_some()
    };
    assert!(says(&h, IDLE));
    open_view(&mut h);
    h.get_by_role_and_label(Role::MenuItem, "Ruler").hover();
    h.run();
    assert!(says(&h, "Show or hide the ruler bars") && !says(&h, IDLE));
    assert_eq!(ticked(&h), ["Status Bar"], "the ruler is off by default");
    h.get_by_role_and_label(Role::Button, "Edit").hover();
    h.run_steps(8);
    h.get_by_role_and_label(Role::MenuItem, "Cut").hover();
    h.run();
    assert!(!says(&h, IDLE), "a greyed command is explained too");
}

#[test]
fn the_status_bar_and_the_rulers_show_and_hide() {
    let (app, _) = with_paper();
    let mut h = harness(&app);
    let stage = || app.borrow().editor.stage();
    let before = stage();
    pick(&mut h, "Ruler");
    assert_eq!(stage().min, before.min + Vec2::splat(rulers::WIDTH));
    pick(&mut h, "Status Bar");
    assert!(stage().bottom() > before.bottom() + 20.0);
    assert!(h.query_by_role_and_label(Role::Label, IDLE).is_none());
    open_view(&mut h);
    assert_eq!(ticked(&h), ["Ruler"]);
    h.get_by_role_and_label(Role::MenuItem, "Ruler").click();
    h.run();
    pick(&mut h, "Status Bar");
    assert_eq!(stage(), before);
}

#[test]
fn ruler_marks_are_inches_from_the_page_with_eighths_between() {
    let numbers = |from, to, scale| -> Vec<i64> {
        marks(from, to, scale).iter().filter_map(|m| m.number).collect()
    };
    // Points per inch at the original's 200 page pixels per inch: 25%, 20% and 10%.
    assert_eq!(numbers(-2.5, 2.5, 50.0), [-2, -1, 0, 1, 2]);
    assert_eq!(numbers(-5.0, 5.0, 40.0), [-4, -2, 0, 2, 4]);
    assert_eq!(numbers(-9.0, 9.0, 20.0), [-8, -4, 0, 4, 8]);
    let inch = marks(0.0, 1.0, 200.0);
    assert_eq!(inch.len(), 9);
    assert_eq!((inch[1].inches, inch[1].number), (0.125, None));
}

#[test]
fn each_page_keeps_its_zoom_and_a_new_one_opens_whole() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/project/blank.sbm");
    let mut pages = ProjectPages::load(&Document::read(path.as_ref()).unwrap());
    pages.pages.push(pages.pages[0].clone());
    let editor = Editor::from_project(pages, None, Extras::none()).unwrap();
    let app = RefCell::new(App::new(editor));
    let mut h = harness(&app);
    pick_level(&mut h, "150%");
    let corner = app.borrow().editor.to_screen((0.0, 0.0));
    pick(&mut h, "Next Page");
    assert!(app.borrow().editor.fits_all());
    pick(&mut h, "Previous Page");
    assert_eq!(said(&app).zoom, "150%");
    assert_eq!(app.borrow().editor.to_screen((0.0, 0.0)), corner);
}

#[test]
fn the_page_is_centred_where_it_fits_and_scrolled_where_not() {
    let room = Rect::from_min_size(pos2(10.0, 20.0), vec2(300.0, 200.0));
    let small = lay_out_stage(room, vec2(100.0, 50.0), vec2(40.0, 40.0));
    assert_eq!((small.origin, small.bars), (pos2(110.0, 95.0), [false, false]));
    assert_eq!(small.scroll, Vec2::ZERO);
    // Too tall only: its scroll bar takes width, which is still enough.
    let tall = lay_out_stage(room, vec2(100.0, 400.0), vec2(0.0, 1e6));
    assert_eq!(tall.bars, [false, true]);
    assert_eq!(tall.origin.y + 400.0, room.bottom() - STAGE_MARGIN);
    // Just as wide as the room: the vertical bar makes it too wide.
    let wide = room.width() - 2.0 * STAGE_MARGIN;
    assert_eq!(lay_out_stage(room, vec2(wide, 400.0), Vec2::ZERO).bars, [true, true]);
    let scale = fit_scale(room.size(), vec2(8.0, 8.0));
    assert_eq!(lay_out_stage(room, Vec2::splat(8.0) * scale, Vec2::ZERO).bars, [false, false]);
}

/// The window drawn with the page renderer, or `None` when this machine has no GPU. Set
/// `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
fn drawn(app: &RefCell<App>, size: Vec2, density: f32) -> Option<Harness<'_>> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let rs = match made {
        Ok(rs) => rs,
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => {
            eprintln!("skipped: no wgpu adapter on this machine");
            return None;
        }
    };
    app.borrow_mut().editor.attach_gpu(&rs).unwrap();
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(density)
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    Some(h)
}

/// Save a picture under the tests' temp folder, to compare with the original's by eye.
fn shot(h: &mut Harness<'_>, name: &str) -> image::RgbaImage {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("view-shots");
    std::fs::create_dir_all(&dir).unwrap();
    let picture = h.render().unwrap();
    picture.save(dir.join(format!("{name}.png"))).unwrap();
    picture
}

#[test]
fn the_part_of_the_page_in_view_is_drawn_in_its_place() {
    for density in [1.0, 2.0] {
        let (app, id) = with_paper();
        let Some(mut h) = drawn(&app, vec2(900.0, 640.0), density) else { return };
        for level in ["Fit All", "50%", "400%", "200%"] {
            pick_level(&mut h, level);
            let middle = app.borrow().editor.stage().center();
            wheel(&mut h, middle, 0.7, Modifiers::NONE);
            let picture = shot(&mut h, &format!("{density}x-{}", level.replace(['%', ' '], "")));
            // The paper's edges in the picture, against where the editor says they are.
            let e = &app.borrow().editor;
            let p = e.page.get(id).unwrap().placement;
            let (from, to) = (e.to_screen((p.x, p.y)), e.to_screen((p.x + 1.5, p.y + 1.0)));
            let mut checked = 0;
            for (inside, step) in [
                (pos2(from.x, (from.y + to.y) / 2.0), vec2(1.0, 0.0)),
                (pos2(to.x, (from.y + to.y) / 2.0), vec2(-1.0, 0.0)),
                (pos2((from.x + to.x) / 2.0, from.y), vec2(0.0, 1.0)),
                (pos2((from.x + to.x) / 2.0, to.y), vec2(0.0, -1.0)),
            ] {
                let red = |at: Pos2| {
                    let at = at * density;
                    let p = picture.get_pixel(at.x as u32, at.y as u32).0;
                    p[0] > 150 && p[1] < 90
                };
                if e.stage().shrink(3.0).contains(inside) {
                    checked += 1;
                    assert!(red(inside + step * 2.0), "{level} at {density}: {inside:?}");
                    assert!(!red(inside - step * 2.0), "{level} at {density}: {inside:?}");
                }
            }
            assert!(checked > 0, "{level}: no edge in view");
        }
    }
}

#[test]
fn the_rulers_and_the_zoom_list_are_drawn() {
    let (app, id) = with_paper();
    let Some(mut h) = drawn(&app, vec2(900.0, 640.0), 1.0) else { return };
    let plain = shot(&mut h, "plain");
    pick(&mut h, "Ruler");
    app.borrow_mut().editor.selected = Some(id);
    let at = app.borrow().editor.to_screen((6.0, 2.0));
    h.hover_at(at);
    h.run();
    let picture = shot(&mut h, "rulers");
    assert_ne!(plain, picture);
    let e = &app.borrow().editor.clone();
    let along = e.stage().top() - 4.0;
    let ink = |x: f32| picture.get_pixel(x as u32, along as u32).0;
    // A long mark at the page's corner, the pointer's line, and the band over the object only.
    assert_eq!(ink(e.to_screen((0.0, 0.0)).x)[..3], [0; 3]);
    assert_eq!(ink(at.x)[..3], [0; 3]);
    let band = [239, 213, 226];
    assert_eq!(ink(e.to_screen((3.05, 0.0)).x)[..3], band);
    assert_eq!(ink(e.to_screen((5.05, 0.0)).x)[..3], [255; 3]);

    let zoom = cells(e).zoom;
    h.get_by_role_and_label(Role::Button, &zoom).click();
    h.run();
    shot(&mut h, "zoom-list");
}
