//! An object dragged partly or fully off the page stays visible on the stage, the grey area round
//! the page: whole, in its layer order, turned and with its shadow. It can be scrolled to, selected
//! there and dragged back. The page itself still ends at its edge, and so does an exported page.

use std::cell::RefCell;

use eframe::egui_wgpu;
use egui::accesskit::Role;
use egui::{
    Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, Vec2, pos2, vec2,
};
use egui_kittest::kittest::{NodeT, Queryable};
use image::{Rgba as Pixel, RgbaImage};
use openscrap::editor::{Editor, STAGE};
use openscrap::features::Extras;
use openscrap::model::{ItemId, ItemKind, Page, Paper, Placement, Rgba, Shadow, Size, TextItem};
use openscrap::page_render::{Gpu, Images, picture_from_rgba, pixel_size, render_page};

const WINDOW: (f32, f32) = (700.0, 560.0);
const SCALE: f32 = 60.0;
const PAGE: Size = Size { width: 5.0, height: 4.0 };
const RED: Rgba = Rgba { r: 200, g: 30, b: 30, a: 255 };
const CREAM: Rgba = Rgba { r: 250, g: 240, b: 215, a: 255 };

/// egui's wgpu device, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make
/// that a failure instead of a skip.
fn card() -> Option<egui_wgpu::RenderState> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    match made {
        Ok(rs) => Some(rs),
        Err(_) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: no wgpu adapter (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => std::panic::resume_unwind(e),
    }
}

fn paper(colour: Rgba) -> ItemKind {
    ItemKind::Paper { paper: Paper::Solid(colour) }
}

/// A page with one red paper in its middle.
fn with_paper() -> (Page, ItemId) {
    let mut page = Page::new(PAGE);
    page.background = Paper::Solid(CREAM);
    let id = page.add(paper(RED), Placement::new(1.75, 1.25, 1.5, 1.5));
    (page, id)
}

/// The editor in a window, with the page renderer when there is a graphics card.
struct Window<'a> {
    harness: egui_kittest::Harness<'a>,
    editor: &'a RefCell<Editor>,
}

fn editor(page: Page) -> RefCell<Editor> {
    let mut editor = Editor::new(page, Extras::none());
    editor.points_per_inch = SCALE;
    // No guide lines over what is looked at.
    editor.snap = false;
    RefCell::new(editor)
}

impl<'a> Window<'a> {
    fn new(editor: &'a RefCell<Editor>, rs: Option<&egui_wgpu::RenderState>) -> Window<'a> {
        let mut builder = egui_kittest::Harness::builder()
            .with_size(vec2(WINDOW.0, WINDOW.1))
            .with_max_steps(200)
            // The stage is grey.
            .with_theme(egui::Theme::Light)
            .with_render_cursor(false);
        if let Some(rs) = rs {
            editor.borrow_mut().attach_gpu(rs).unwrap();
            let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs.clone());
            builder = builder.renderer(renderer);
        }
        let mut harness = builder.build_ui(|ui| editor.borrow_mut().ui(ui));
        harness.run();
        while editor.borrow().page_loads() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            harness.step();
        }
        Window { harness, editor }
    }

    fn move_to(&mut self, at: Pos2) {
        self.harness.event(Event::PointerMoved(at));
        self.harness.step();
    }

    fn button(&mut self, pos: Pos2, pressed: bool) {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        self.harness.event(Event::PointerButton { pos, button, pressed, modifiers });
        self.harness.step();
    }

    /// Press at `from` and carry it to `to`, the button still down.
    fn carry(&mut self, from: Pos2, to: Pos2) {
        self.move_to(from);
        self.button(from, true);
        for part in 1..=4 {
            self.move_to(from + (to - from) * (part as f32 / 4.0));
        }
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.carry(from, to);
        self.button(to, false);
        self.harness.run();
    }

    fn click(&mut self, at: Pos2) {
        self.move_to(at);
        self.button(at, true);
        self.button(at, false);
        self.harness.run();
    }

    fn scroll(&mut self, delta: Vec2) {
        self.move_to(pos2(WINDOW.0 / 2.0, WINDOW.1 / 2.0));
        self.harness.event(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        });
        self.harness.run();
    }

    fn at(&self, page: (f64, f64)) -> Pos2 {
        self.editor.borrow().to_screen(page)
    }

    fn middle_of(&self, id: ItemId) -> Pos2 {
        let centre = self.editor.borrow().page.placement(id).unwrap().centre();
        self.at(centre)
    }

    fn shown(&mut self, name: &str) -> RgbaImage {
        let picture = self.harness.render().unwrap();
        let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("off-page");
        std::fs::create_dir_all(&folder).unwrap();
        picture.save(folder.join(format!("{name}.png"))).unwrap();
        picture
    }
}

/// The whole paper is red, but for its middle's pointer and its rim, where its outline and handles
/// are. The grey stage is seen just beside it.
fn paper_is_whole(shown: &RgbaImage, middle: Pos2, what: &str) {
    let half = 0.75 * SCALE;
    let all = Rect::from_center_size(middle, Vec2::splat(2.0 * half)).shrink(8.0);
    for y in all.top() as u32..all.bottom() as u32 {
        for x in all.left() as u32..all.right() as u32 {
            let pixel = shown.get_pixel(x, y).0;
            assert_eq!(pixel[..3], [RED.r, RED.g, RED.b], "{what}: at {x}, {y}");
        }
    }
}

fn pixel_at(shown: &RgbaImage, at: Pos2) -> [u8; 3] {
    let [r, g, b, _] = shown.get_pixel(at.x as u32, at.y as u32).0;
    [r, g, b]
}

const GREY: [u8; 3] = [STAGE[0], STAGE[1], STAGE[2]];

/// Half over each edge, and fully off it: how far the paper goes from the page's middle.
const WAYS: [(&str, Vec2, Vec2); 4] = [
    ("left", vec2(-2.5, 0.0), vec2(-3.6, 0.0)),
    ("right", vec2(2.5, 0.0), vec2(3.6, 0.0)),
    ("top", vec2(0.0, -2.0), vec2(0.0, -3.1)),
    ("bottom", vec2(0.0, 2.0), vec2(0.0, 3.1)),
];

#[test]
fn a_paper_dragged_off_the_page_is_seen_on_the_stage_and_comes_back() {
    for (side, half, off) in WAYS {
        let Some(rs) = card() else { return };
        let (page, id) = with_paper();
        let shared = editor(page);
        let mut window = Window::new(&shared, Some(&rs));
        let start = window.middle_of(id);
        for (how, to) in [("half", start + half * SCALE), ("fully", start + off * SCALE)] {
            let what = format!("{how}-{side}");
            let from = window.middle_of(id);
            window.carry(from, to);
            let middle = window.middle_of(id);
            assert!((middle - to).length() < 12.0, "{what}: {middle:?}, not {to:?}");
            paper_is_whole(&window.shown(&format!("{what}-drag")), middle, &what);
            window.button(to, false);
            window.harness.run();
            assert_eq!(window.middle_of(id), middle, "{what}: letting go moved it");
            let shown = window.shown(&what);
            paper_is_whole(&shown, middle, &what);
            // The page ends at its edge, the stage goes on.
            let corner = window.at((0.0, 0.0));
            assert_eq!(pixel_at(&shown, corner + vec2(2.0, 2.0)), [CREAM.r, CREAM.g, CREAM.b]);
            assert_eq!(pixel_at(&shown, corner - vec2(2.0, 2.0)), GREY);
        }
        // Off the page it is let go of, selected by a click, and dragged back.
        window.click(window.at((0.3, 0.3)));
        assert_eq!(shared.borrow().selected, None);
        let there = window.middle_of(id);
        paper_is_whole(&window.shown(&format!("{side}-not-selected")), there, side);
        window.click(there);
        assert_eq!(shared.borrow().selected, Some(id), "{side}: a click does not select it");
        window.drag(there, start);
        let back = window.middle_of(id);
        assert!((back - start).length() < 12.0, "{side}: {back:?}, not {start:?}");
        paper_is_whole(&window.shown(&format!("{side}-back")), back, side);
    }
}

/// A page with objects over all its edges: turned, with shadows, see-through and one over another.
fn busy_page() -> (Page, Images) {
    let mut images = Images::new();
    let photo = RgbaImage::from_fn(300, 300, |x, y| Pixel([40, (x / 2) as u8, (y / 2) as u8, 255]));
    images.picture_added("photo", None, picture_from_rgba(photo));
    let mut page = Page::new(PAGE);
    page.background = Paper::Solid(CREAM);
    let mut add = |kind: ItemKind, place: Placement, opacity: f64| {
        let id = page.add(kind, place);
        let mut look = page.get(id).unwrap().look.clone();
        look.shadow = Shadow { enabled: true, ..Shadow::default() };
        look.opacity = opacity;
        page.set_look(id, look).unwrap();
    };
    let photo = || ItemKind::Photo { source: "photo".into() };
    add(photo(), Placement::new(-1.0, 0.5, 2.0, 1.5).rotated(25.0), 1.0);
    add(photo(), Placement::new(-1.4, 1.2, 1.5, 1.5), 0.6);
    add(photo(), Placement::new(4.0, -0.9, 1.8, 1.4).rotated(-40.0), 1.0);
    add(photo(), Placement::new(5.5, 2.0, 1.0, 1.0), 1.0);
    add(
        ItemKind::Text(TextItem::caption("Over the edge")),
        Placement::new(1.0, 3.6, 4.8, 0.9),
        1.0,
    );
    // Its edge is the page's: only its shadow is off the page.
    add(photo(), Placement::new(1.5, 3.0, 1.0, 1.0), 1.0);
    (page, images)
}

/// The same objects on a page as large as the window, grey like the stage, on which the page is a
/// paper: how the stage is to look.
fn as_one_page(page: &Page, corner: Pos2) -> Page {
    let scale = f64::from(SCALE);
    let size = Size::new(f64::from(WINDOW.0) / scale, f64::from(WINDOW.1) / scale);
    let mut whole = Page::new(size);
    let [r, g, b, a] = STAGE;
    whole.background = Paper::Solid(Rgba { r, g, b, a });
    let (dx, dy) = (f64::from(corner.x) / scale, f64::from(corner.y) / scale);
    whole.add(paper(CREAM), Placement::new(dx, dy, page.size.width, page.size.height));
    for item in page.items() {
        let mut place = item.placement;
        (place.x, place.y) = (place.x + dx, place.y + dy);
        let id = whole.add(item.kind.clone(), place);
        whole.set_look(id, item.look.clone()).unwrap();
    }
    whole
}

/// While a turned object with a shadow is carried over the edge, it looks as it does at rest.
#[test]
fn a_turned_object_with_a_shadow_is_whole_during_the_drag() {
    let Some(rs) = card() else { return };
    let (page, images) = busy_page();
    let id = page.items()[2].id;
    let shared = editor(page);
    shared.borrow_mut().images = images.clone();
    let mut window = Window::new(&shared, Some(&rs));
    let from = window.middle_of(id);
    window.carry(from, from + vec2(63.0, 41.0));
    let mut shown = window.shown("turned-drag");
    let now = shared.borrow().page.clone();
    let place = now.placement(id).unwrap();
    assert!(place != busy_page().0.placement(id).unwrap(), "the drag changed nothing");
    let mut gpu = Gpu::new(rs.device.clone(), rs.queue.clone()).unwrap();
    let whole = as_one_page(&now, window.at((0.0, 0.0)));
    let mut wanted = render_page(&mut gpu, &whole, &mut images.clone(), f64::from(SCALE)).unwrap();
    // Not looked at: its outline and handles, and the harness's rim round the editor.
    let middle = window.middle_of(id);
    let stage = shared.borrow().stage();
    let (sin, cos) = (place.rotation as f32).to_radians().sin_cos();
    let half = vec2(place.size.width as f32, place.size.height as f32) * SCALE / 2.0;
    for (x, y, pixel) in shown.enumerate_pixels_mut() {
        let at = pos2(x as f32 + 0.5, y as f32 + 0.5);
        let off = at - middle;
        let across = (off.x * cos + off.y * sin).abs() - half.x;
        let down = (off.y * cos - off.x * sin).abs() - half.y;
        // Its shadow reaches further than the outline.
        let on_outline = across.max(down).abs() < 2.0;
        let on_handle = shared.borrow().handles().iter().any(|(_, p)| (*p - at).length() < 8.0);
        if on_outline || on_handle || !stage.contains(at) {
            *pixel = Pixel([0, 0, 0, 255]);
            wanted.put_pixel(x, y, *pixel);
        }
    }
    let most = apart(&shown, &wanted);
    assert!(most <= 8, "{most} from what the stage should show");
}

/// The largest difference of a colour.
fn apart(a: &RgbaImage, b: &RgbaImage) -> u8 {
    assert_eq!(a.dimensions(), b.dimensions());
    let off = |(a, b): (&Pixel<u8>, &Pixel<u8>)| (0..3).map(|c| a[c].abs_diff(b[c])).max();
    a.pixels().zip(b.pixels()).filter_map(off).max().unwrap()
}

#[test]
fn turned_and_see_through_objects_and_shadows_look_the_same_off_the_page() {
    let Some(rs) = card() else { return };
    let (page, images) = busy_page();
    let shared = editor(page.clone());
    shared.borrow_mut().images = images.clone();
    let mut window = Window::new(&shared, Some(&rs));
    let shown = window.shown("busy");
    let corner = window.at((0.0, 0.0));
    let mut gpu = Gpu::new(rs.device.clone(), rs.queue.clone()).unwrap();
    let whole = as_one_page(&page, corner);
    let wanted = render_page(&mut gpu, &whole, &mut images.clone(), f64::from(SCALE)).unwrap();
    // The harness leaves a rim round the editor.
    let stage = shared.borrow().stage();
    let (x, y) = (stage.left() as u32, stage.top() as u32);
    let (width, height) = (stage.width() as u32, stage.height() as u32);
    let [shown, seen] = [&shown, &wanted]
        .map(|whole| image::imageops::crop_imm(whole, x, y, width, height).to_image());
    let most = apart(&shown, &seen);
    // The export shrinks the pictures while it draws them.
    assert!(most <= 8, "{most} from what the stage should show");

    // Exported, the page is as large as ever and ends at its edge.
    let exported = render_page(&mut gpu, &page, &mut images.clone(), f64::from(SCALE)).unwrap();
    assert_eq!(exported.dimensions(), pixel_size(&page, f64::from(SCALE)));
    assert_eq!(exported.dimensions(), (300, 240));
    let (x, y) = (corner.x.round() as u32, corner.y.round() as u32);
    let part = image::imageops::crop_imm(&wanted, x, y, 300, 240).to_image();
    let most = apart(&exported, &part);
    assert!(most <= 1, "the exported page is {most} from what it was");
}

#[test]
fn the_view_scrolls_to_an_object_off_the_page_and_the_page_does_not_jump() {
    let rs = card();
    let (mut page, id) = with_paper();
    page.move_to(id, -7.0, 1.25).unwrap();
    let shared = editor(page);
    let mut window = Window::new(&shared, rs.as_ref());
    // The page fits, and stands where it would without the paper.
    let corner = window.at((0.0, 0.0));
    assert_eq!(corner, pos2(200.0, 160.0));
    let bars = |window: &Window<'_>| {
        let all = window.harness.query_all_by_role(Role::ScrollBar);
        all.map(|bar| bar.accesskit_node().label().unwrap_or_default()).collect::<Vec<_>>()
    };
    assert_eq!(bars(&window), ["Horizontal scroll bar"]);
    assert!(window.middle_of(id).x < 0.0);
    window.scroll(vec2(5000.0, 0.0));
    let there = window.middle_of(id);
    assert!(there.x > 0.75 * SCALE && there.x < WINDOW.0, "not scrolled to: {there:?}");
    if rs.is_some() {
        paper_is_whole(&window.shown("scrolled"), there, "scrolled");
    }
    window.click(there);
    assert_eq!(shared.borrow().selected, Some(id));
    // Carried towards the page: nothing scrolls under the pointer meanwhile.
    let to = there + vec2(300.0, 0.0);
    let before = window.at((0.0, 0.0));
    window.carry(there, to);
    assert_eq!(window.at((0.0, 0.0)), before);
    assert!((window.middle_of(id) - to).length() < 12.0);
    window.button(to, false);
    window.harness.run();
    // Back on the page there is nothing to scroll to, and the page is in the middle again.
    shared.borrow_mut().undo();
    shared.borrow_mut().page.move_to(id, 1.0, 1.0).unwrap();
    window.harness.run();
    assert_eq!(bars(&window), Vec::<String>::new());
    assert_eq!(window.at((0.0, 0.0)), corner);
}

#[test]
fn zooming_keeps_its_place_and_fit_all_shows_the_page_with_an_object_far_off() {
    let (mut page, id) = with_paper();
    page.move_to(id, 14.0, 11.0).unwrap();
    let shared = editor(page);
    let mut window = Window::new(&shared, None);
    window.scroll(vec2(-150.0, -90.0));
    let at = pos2(320.0, 240.0);
    let under = shared.borrow().to_page(at);
    for percent in [22.0, 60.0, 40.0] {
        shared.borrow_mut().zoom_about(at, percent);
        window.harness.run();
        let now = window.at(under);
        assert!((now - at).length() < 1.5, "at {percent}%: {now:?}, not {at:?}");
    }
    shared.borrow_mut().fit_all();
    window.harness.run();
    let page = Rect::from_min_max(window.at((0.0, 0.0)), window.at((5.0, 4.0)));
    // The scroll bars for the object cover none of it.
    let stage = shared.borrow().stage();
    assert!(stage.width() < WINDOW.0 - 16.0 && stage.height() < WINDOW.1 - 16.0, "no bars");
    assert!(stage.contains_rect(page), "{page:?} in {stage:?}");
    let middle = pos2(WINDOW.0 / 2.0, WINDOW.1 / 2.0);
    assert!((page.center() - middle).length() < 1.5, "{page:?}");
}
