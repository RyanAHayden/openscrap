//! While an object that is dragged, resized or turned is held still, and after it, the editor shows
//! the page as a full drawing has it: what lies over and under the object, its shadow, its shape, and
//! what is see-through. A full drawing here is an editor that never drew the page before, and the
//! page as it is exported.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use eframe::egui_wgpu;
use egui::{Event, Modifiers, PointerButton, Pos2, pos2, vec2};
use image::RgbaImage;
use openscrap::editor::{Editor, Handle};
use openscrap::features::Extras;
use openscrap::model::{
    ItemId, ItemKind, Mask, Page, Paper, PictureLook, Placement, Shadow, Size, TextItem,
};
use openscrap::page_render::{Gpu, render_page};

const WINDOW: (f32, f32) = (700.0, 560.0);
const PIXELS_PER_INCH: f32 = 60.0;

/// egui's wgpu device, for the editor and egui_kittest's renderer to share, or `None` when this
/// machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
fn render_state() -> Option<egui_wgpu::RenderState> {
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

/// A picture of this side with soft colours, far more pixels than it shows at.
fn picture(folder: &Path, name: &str, side: u32, colour: [u8; 3]) -> String {
    let part = |v: u32| (v * 60 / side) as u8;
    let drawn = RgbaImage::from_fn(side, side, |x, y| {
        let [r, g, b] = colour;
        image::Rgba([r + part(x), g + part(y), b + part(side - x), 255])
    });
    let file = folder.join(name);
    drawn.save(&file).unwrap();
    file.to_str().unwrap().to_string()
}

/// A shape: a white disc on black, soft at its edge, so that it looks the same however it is shrunk.
fn disc(folder: &Path) -> String {
    let drawn = image::GrayImage::from_fn(800, 800, |x, y| {
        let off = (f64::from(x) - 400.0).hypot(f64::from(y) - 400.0);
        image::Luma([((390.0 - off) * 5.0).clamp(0.0, 255.0) as u8])
    });
    let file = folder.join("disc.png");
    drawn.save(&file).unwrap();
    file.to_str().unwrap().to_string()
}

/// A page where everything overlaps, and the object to drag: a photo with a shape and a shadow,
/// see-through, under a text with a shadow and over another photo.
fn page(name: &str) -> (Page, ItemId) {
    let folder: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join("drag-drawing").join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let shadow = || Shadow { enabled: true, ..Shadow::default() };
    let photo = |page: &mut Page, source: String, at: Placement, look: PictureLook| {
        let id = page.add(ItemKind::Photo { source }, at);
        page.set_look(id, look).unwrap();
        id
    };
    let mut page = Page::new(Size::new(9.0, 7.0));
    page.background = Paper::Image(picture(&folder, "back.png", 1500, [150, 170, 190]));
    let under = picture(&folder, "under.png", 1200, [190, 60, 40]);
    let look = PictureLook { shadow: shadow(), ..PictureLook::default() };
    photo(&mut page, under, Placement::new(1.0, 1.0, 3.0, 3.0).rotated(12.0), look);
    let dragged = picture(&folder, "dragged.png", 1100, [40, 140, 60]);
    let shape = Some(Mask { source: disc(&folder), invert: false });
    // So far away that it is seen beyond the outline.
    let mut far = shadow();
    far.style.distance = 0.5;
    let look = PictureLook { shape, shadow: far, opacity: 0.7, ..PictureLook::default() };
    let dragged = photo(&mut page, dragged, Placement::new(2.5, 2.0, 2.5, 2.5), look);
    let over = picture(&folder, "over.png", 900, [60, 50, 180]);
    let look = PictureLook { opacity: 0.5, shadow: shadow(), ..PictureLook::default() };
    photo(&mut page, over, Placement::new(4.2, 3.4, 2.5, 2.0), look);
    let text = ItemKind::Text(TextItem::caption("Summer by the sea"));
    let text = page.add(text, Placement::new(2.0, 4.0, 4.0, 0.8));
    page.set_shadow(text, shadow()).unwrap();
    (page, dragged)
}

/// The editor in a window.
struct Window<'a> {
    harness: egui_kittest::Harness<'a>,
    editor: &'a RefCell<Editor>,
}

fn editor(page: Page, rs: &egui_wgpu::RenderState) -> RefCell<Editor> {
    let mut editor = Editor::new(page, Extras::none());
    editor.points_per_inch = PIXELS_PER_INCH;
    // No guide lines over what is looked at.
    editor.snap = false;
    editor.attach_gpu(rs).unwrap();
    RefCell::new(editor)
}

impl<'a> Window<'a> {
    fn new(editor: &'a RefCell<Editor>, rs: &egui_wgpu::RenderState) -> Window<'a> {
        let renderer = egui_kittest::wgpu::WgpuTestRenderer::from_render_state(rs.clone());
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(WINDOW.0, WINDOW.1))
            .with_max_steps(200)
            .renderer(renderer)
            .with_render_cursor(false)
            .build_ui(|ui| editor.borrow_mut().ui(ui));
        harness.run();
        let mut window = Window { harness, editor };
        window.rest();
        window
    }

    /// Wait for what is made beside the window: the pictures, and the sharp shadow of an object that
    /// was changed, which is drawn stretched until then.
    fn rest(&mut self) {
        while self.editor.borrow().page_loads() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.harness.step();
        }
    }

    fn move_to(&mut self, at: Pos2) {
        self.harness.event(Event::PointerMoved(at));
        self.harness.step();
    }

    fn button(&mut self, pos: Pos2, pressed: bool) {
        let button = PointerButton::Primary;
        self.harness.event(Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        });
        self.harness.step();
    }

    /// The page as the window shows it.
    fn shown(&mut self) -> RgbaImage {
        let window = self.harness.render().unwrap();
        let corner = self.editor.borrow().to_screen((0.0, 0.0));
        let size = self.editor.borrow().page.size;
        let long = |inches: f64| (inches * f64::from(PIXELS_PER_INCH)).round() as u32;
        let (x, y) = (corner.x.round() as u32, corner.y.round() as u32);
        assert!(x + long(size.width) <= window.width() && y + long(size.height) <= window.height());
        image::imageops::crop_imm(&window, x, y, long(size.width), long(size.height)).to_image()
    }
}

/// How far apart the pixels of two drawings are: the largest difference of a colour. Not
/// looked at: what lies near the edge of the object in `but`, where the window draws its outline and
/// handles, and near the pointer there.
fn apart(a: &RgbaImage, b: &RgbaImage, but: Option<(Placement, Pos2)>) -> u8 {
    assert_eq!(a.dimensions(), b.dimensions());
    const ROOM: f64 = 14.0;
    let hidden = |x: u32, y: u32| {
        but.is_some_and(|(p, pointer)| {
            let scale = f64::from(PIXELS_PER_INCH);
            let (sin, cos) = p.rotation.to_radians().sin_cos();
            let (dx, dy) =
                (f64::from(x) / scale - p.centre().0, f64::from(y) / scale - p.centre().1);
            let across = ((dx * cos + dy * sin).abs() - p.size.width / 2.0) * scale;
            let down = ((dy * cos - dx * sin).abs() - p.size.height / 2.0) * scale;
            let off = (pos2(x as f32, y as f32) - pointer).length();
            across.max(down).abs() < ROOM || off < 30.0
        })
    };
    let (mut most, mut seen) = (0, 0u32);
    for (x, y, pixel) in a.enumerate_pixels().filter(|(x, y, _)| !hidden(*x, *y)) {
        let other = b.get_pixel(x, y);
        let diff = (0..3).map(|c| pixel[c].abs_diff(other[c])).max().unwrap();
        most = most.max(diff);
        seen += 1;
    }
    assert!(f64::from(seen) > 0.7 * f64::from(a.width() * a.height()));
    most
}

/// Check what the window shows against the page drawn by an editor that never drew it before, and
/// against the page as it is exported.
fn check(
    shown: &RgbaImage,
    page: &Page,
    rs: &egui_wgpu::RenderState,
    but: Option<(Placement, Pos2)>,
    what: &str,
) {
    let theirs = render_state().unwrap();
    let fresh = editor(page.clone(), &theirs);
    let anew = Window::new(&fresh, &theirs).shown();
    let most = apart(shown, &anew, but);
    // A picture elsewhere in the atlas is rounded differently here and there.
    assert!(most <= 1, "{what}: {most} from the page drawn anew");
    let mut gpu = Gpu::new(rs.device.clone(), rs.queue.clone()).unwrap();
    let mut images = fresh.borrow().images.clone();
    let exported = render_page(&mut gpu, page, &mut images, f64::from(PIXELS_PER_INCH)).unwrap();
    let most = apart(shown, &exported, but);
    // The export shrinks the pictures while it draws them.
    assert!(most <= 8, "{what}: {most} from the page as exported");
}

#[test]
fn a_page_looks_the_same_in_a_drag_as_drawn_anew() {
    for what in ["move", "resize", "turn"] {
        let Some(rs) = render_state() else { return };
        let (page, dragged) = page(what);
        let shared = editor(page.clone(), &rs);
        let mut window = Window::new(&shared, &rs);
        let before = window.shown();
        shared.borrow_mut().select(vec![dragged]);
        window.harness.step();
        let start = {
            let editor = shared.borrow();
            let corner = |(handle, _): &(Handle, Pos2)| *handle == Handle::Corner(2);
            let corner = editor.handles().into_iter().find(corner).unwrap().1;
            match what {
                "move" => editor.to_screen((3.2, 2.8)),
                "resize" => corner,
                _ => (0..60)
                    .map(|i| corner + egui::Vec2::splat(i as f32))
                    .find(|at| editor.handle_at(*at) == Some(Handle::Rotate))
                    .unwrap(),
            }
        };
        window.move_to(start);
        window.button(start, true);
        let mut at = start;
        for step in [vec2(23.0, 11.0), vec2(14.0, 27.5)] {
            at += step;
            window.move_to(at);
            window.rest();
            let now = shared.borrow().page.clone();
            assert!(now != page, "{what}: the drag changed nothing");
            let pointer = at - shared.borrow().to_screen((0.0, 0.0)).to_vec2();
            let but = now.placement(dragged).map(|place| (place, pointer));
            check(&window.shown(), &now, &rs, but, &format!("{what} at {at:?}"));
        }
        window.button(at, false);
        assert!(shared.borrow().can_undo());
        shared.borrow_mut().select(Vec::new());
        window.move_to(pos2(2.0, 2.0));
        window.harness.run();
        window.rest();
        let now = shared.borrow().page.clone();
        check(&window.shown(), &now, &rs, None, &format!("after the {what}"));
        shared.borrow_mut().undo();
        shared.borrow_mut().select(Vec::new());
        window.harness.run();
        window.rest();
        let most = apart(&window.shown(), &before, None);
        assert!(most <= 1, "{what}: {most} from the page before, once undone");
    }
}
