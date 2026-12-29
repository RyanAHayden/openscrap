//! While the page is zoomed with the wheel, its shadows are the ones made before, stretched: no frame
//! waits for new ones. Once the zoom stops the sharp ones come by themselves, and the page is as a
//! full drawing has it: an editor that never drew it at another zoom, and the page as it is exported.

use eframe::egui_wgpu::{RenderState, RendererOptions};
use egui::{
    CentralPanel, Context, Event, Frame, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2,
    RawInput, Rect, TouchPhase, ViewportId, ViewportInfo, pos2, vec2,
};
use image::{Rgba, RgbaImage};
use openscrap::app::device;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{
    ItemKind, Mask, Page, PictureLook, Placement, Resolution, Shadow, ShadowStyle, Size, TextItem,
};
use openscrap::page_render::{Gpu, Images, picture_from_rgba, render_page};
use vello::wgpu;

const WINDOW: (u32, u32) = (900, 700);
const POINTER: Pos2 = pos2(400.0, 300.0);

/// A graphics card, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make that
/// a failure instead of a skip.
fn card() -> Option<RenderState> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let configuration = device::configuration();
    let made = RenderState::create(&configuration, &instance, None, RendererOptions::default());
    match pollster::block_on(made) {
        Ok(card) => Some(card),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: no wgpu adapter: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

/// A page of 11 x 8.5 inches with 12 photos, all with a shadow, turned, cut by a disc and
/// see-through among them, and a text with a shadow over them.
fn page() -> (Page, Images) {
    let mut images = Images::new();
    let photo = RgbaImage::from_fn(1200, 900, |x, y| {
        Rgba([120 + (x / 12) as u8, 200 - (y / 9) as u8, 90, 255])
    });
    let disc = RgbaImage::from_fn(600, 600, |x, y| {
        let off = (f64::from(x) - 300.0).hypot(f64::from(y) - 300.0);
        let v = ((290.0 - off) * 5.0).clamp(0.0, 255.0) as u8;
        Rgba([v, v, v, 255])
    });
    // A shape is read from a file.
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("zoom-shadows");
    std::fs::create_dir_all(&folder).unwrap();
    // Each test writes its own.
    let name = std::thread::current().name().unwrap_or("disc").replace(':', "-");
    let file = folder.join(name).with_extension("png");
    disc.save(&file).unwrap();
    let source = file.to_str().unwrap().to_string();

    let mut page = Page::new(Size::new(11.0, 8.5));
    page.resolution = Resolution::per_inch(200.0);
    let style = ShadowStyle { distance: 0.25, blur: 0.1, ..Shadow::default().style };
    let shadow = Shadow { enabled: true, global: false, style };
    for at in 0..12 {
        images.picture_added(&at.to_string(), None, picture_from_rgba(photo.clone()));
        let (x, y) = ((at % 4) as f64 * 2.6 + 0.4, (at / 4) as f64 * 2.7 + 0.4);
        let turn = if at % 3 == 0 { 9.0 } else { 0.0 };
        let kind = ItemKind::Photo { source: at.to_string() };
        let id = page.add(kind, Placement::new(x, y, 2.0, 1.5).rotated(turn));
        let shape = (at % 4 == 1).then(|| Mask { source: source.clone(), invert: false });
        let opacity = if at % 5 == 2 { 0.6 } else { 1.0 };
        page.set_look(id, PictureLook { shadow, shape, opacity, ..PictureLook::default() })
            .unwrap();
    }
    let text = ItemKind::Text(TextItem::caption("Summer by the sea"));
    let text = page.add(text, Placement::new(3.0, 3.6, 4.0, 0.9));
    page.set_shadow(text, shadow).unwrap();
    (page, images)
}

/// The editor in a window that is on no screen.
struct Window {
    editor: Editor,
    ctx: Context,
    card: RenderState,
    time: f64,
}

impl Window {
    fn new(card: &RenderState, page: Page, images: &Images) -> Window {
        let mut editor = Editor::new(page, Extras::none());
        editor.images = images.clone();
        editor.attach_gpu(card).unwrap();
        editor.fit_all();
        Window { editor, ctx: Context::default(), card: card.clone(), time: 0.0 }
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        let viewport =
            ViewportInfo { native_pixels_per_point: Some(1.0), ..ViewportInfo::default() };
        let size = vec2(WINDOW.0 as f32, WINDOW.1 as f32);
        let input = RawInput {
            viewports: [(ViewportId::ROOT, viewport)].into_iter().collect(),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };
        let editor = &mut self.editor;
        let mut output = self.ctx.run_ui(input, |ui| {
            CentralPanel::default().frame(Frame::NONE).show(ui, |ui| editor.ui(ui));
        });
        // Only the page is looked at.
        output.textures_delta.clear();
        self.card.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    }

    /// Frames in which nothing happens, until the page waits for nothing more.
    fn rest(&mut self) {
        for _ in 0..5 {
            self.frame(Vec::new());
        }
        while self.editor.page_loads() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.frame(Vec::new());
        }
    }

    /// One notch of the wheel with Ctrl held.
    fn notch(&mut self, up: f32) {
        let modifiers = Modifiers::COMMAND | Modifiers::CTRL;
        let wheel = Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, up),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers,
        };
        self.frame(vec![Event::PointerMoved(POINTER), wheel]);
    }

    /// The part of the page in view, as the window has it.
    fn shown(&self) -> RgbaImage {
        self.editor.page_on_screen().unwrap().unwrap()
    }
}

/// How far apart two drawings are: the largest difference of a colour, and the mean one.
fn apart(a: &RgbaImage, b: &RgbaImage) -> (u8, f64) {
    assert_eq!(a.dimensions(), b.dimensions());
    let off = a.pixels().zip(b.pixels()).map(|(a, b)| {
        let off = (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap();
        (off, f64::from(off))
    });
    let (most, sum) = off.fold((0, 0.0), |(most, sum), (off, more)| (most.max(off), sum + more));
    (most, sum / f64::from(a.width() * a.height()))
}

/// What a window shows that never had this page at another zoom, after the same notches of the wheel,
/// and the page as it is exported, the same part of it.
fn drawn_anew(
    window: &Window,
    notches: &[f32],
    page: &Page,
    images: &Images,
) -> (RgbaImage, RgbaImage) {
    let theirs = card().unwrap();
    let mut fresh = Window::new(&theirs, Page::new(page.size), &Images::new());
    fresh.editor.page.resolution = page.resolution;
    fresh.rest();
    for up in notches {
        fresh.notch(*up);
    }
    fresh.editor.page = page.clone();
    fresh.editor.images = images.clone();
    fresh.rest();
    assert_eq!(fresh.editor.points_per_inch, window.editor.points_per_inch);
    assert_eq!(fresh.editor.to_screen((0.0, 0.0)), window.editor.to_screen((0.0, 0.0)));
    let shown = fresh.shown();
    let mut gpu = Gpu::new(theirs.device.clone(), theirs.queue.clone()).unwrap();
    let scale = f64::from(window.editor.points_per_inch);
    let whole = render_page(&mut gpu, page, &mut images.clone(), scale).unwrap();
    let corner = window.editor.to_screen((0.0, 0.0));
    let off = (window.editor.stage().min - corner).max(vec2(0.0, 0.0)).round();
    let (x, y) = (off.x as u32, off.y as u32);
    let part = image::imageops::crop_imm(&whole, x, y, shown.width(), shown.height());
    (shown, part.to_image())
}

#[test]
fn a_page_looks_the_same_after_zooming_as_drawn_anew() {
    let Some(rs) = card() else { return };
    let (page, images) = page();
    let mut window = Window::new(&rs, page.clone(), &images);
    window.rest();
    let mut turned = Vec::new();
    for (what, notches) in [("in", 25), ("out", -14), ("further out", -20), ("in again", 9)] {
        for _ in 0..i32::abs(notches) {
            let up = notches.signum() as f32;
            window.notch(up);
            turned.push(up);
        }
        assert!(window.editor.page_loads(), "zoomed {what}: the shadows were not stretched");
        let meanwhile = window.shown();
        window.rest();
        let shown = window.shown();
        let (anew, exported) = drawn_anew(&window, &turned, &page, &images);
        let (most, _) = apart(&shown, &anew);
        // A picture elsewhere in the atlas is rounded differently here and there.
        assert!(most <= 1, "zoomed {what}: {most} from the page drawn anew");
        let (_, mean) = apart(&shown, &exported);
        assert!(mean <= 1.5, "zoomed {what}: {mean} in the mean from the page as exported");
        // While it was zoomed everything was there and in its place, only less sharp.
        let (most, mean) = apart(&meanwhile, &anew);
        assert!(mean <= 3.0, "while zooming {what}: {most} at most, {mean} in the mean");
    }
}
