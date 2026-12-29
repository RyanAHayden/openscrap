//! Zoomed in on a page with many large photos, the photos in view are as sharp as when they are alone
//! on the page: only what is in view counts against the graphics card's room. What is scrolled into
//! view is there too, and so is a shadow whose photo is out of view.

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
    ItemId, ItemKind, Page, PictureLook, Placement, Resolution, Shadow, ShadowStyle, Size,
};
use openscrap::page_render::{Images, picture_from_rgba};
use vello::wgpu;

const WINDOW: (u32, u32) = (900, 700);
/// Together more than the graphics card has room for.
const PHOTOS: usize = 12;
const PHOTO: (u32, u32) = (3000, 2000);
const PIXELS_PER_INCH: f64 = 400.0;
/// One pixel of a photo to about one of the screen.
const ZOOM: f64 = 250.0;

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

/// The photos, by the names `0`, `1` and so on: fine stripes, which a smaller copy blurs, on a
/// colour that changes from place to place.
fn photos() -> Images {
    let mut images = Images::new();
    let drawn = RgbaImage::from_fn(PHOTO.0, PHOTO.1, |x, y| {
        let stripe = if (x + y) / 2 % 2 == 0 { 40 } else { 200 };
        Rgba([stripe, (x / 12) as u8, (y / 8) as u8, 255])
    });
    for at in 0..PHOTOS {
        // Pixels of its own, as another photo has.
        images.picture_added(&at.to_string(), None, picture_from_rgba(drawn.clone()));
    }
    images
}

fn place(at: usize) -> Placement {
    Placement::new((at % 4) as f64 * 3.4 + 0.3, (at / 4) as f64 * 2.4 + 0.3, 3.0, 2.0)
}

fn page() -> (Page, Vec<ItemId>) {
    let mut page = Page::new(Size::new(14.0, 7.6));
    page.resolution = Resolution::per_inch(PIXELS_PER_INCH);
    let ids = (0..PHOTOS)
        .map(|at| page.add(ItemKind::Photo { source: at.to_string() }, place(at)))
        .collect();
    (page, ids)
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
        let mut window = Window { editor, ctx: Context::default(), card: card.clone(), time: 0.0 };
        window.rest();
        window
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
        for _ in 0..20 {
            self.frame(Vec::new());
        }
        while self.editor.page_loads() {
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.frame(Vec::new());
        }
    }

    /// Zoom in from Fit All on this place of the page (inches).
    fn zoom_on(&mut self, at: (f64, f64)) {
        self.editor.fit_all();
        self.rest();
        let at = self.editor.to_screen(at);
        self.editor.zoom_about(at, ZOOM);
        self.rest();
    }

    fn scroll(&mut self, delta: egui::Vec2) {
        let wheel = Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos2(400.0, 300.0)), wheel]);
        self.rest();
    }

    /// The part of the page in view, as the window has it.
    fn shown(&self) -> RgbaImage {
        self.editor.page_on_screen().unwrap().unwrap()
    }

    /// The part of the window (pixels) this item covers, a little less at each edge, in
    /// [`Window::shown`]. The page fills the window's stage when it is zoomed in.
    fn part_of(&self, id: ItemId) -> Rect {
        let place = self.editor.page.placement(id).unwrap();
        let corner = self.editor.to_screen((place.x, place.y));
        let end = self.editor.to_screen((place.x + place.size.width, place.y + place.size.height));
        let stage = self.editor.stage();
        let shown = Rect::from_min_max(corner, end).shrink(2.0).intersect(stage);
        shown.translate(-stage.min.to_vec2())
    }
}

/// The largest difference of a colour in this part.
fn apart(a: &RgbaImage, b: &RgbaImage, part: Rect) -> u8 {
    assert_eq!(a.dimensions(), b.dimensions());
    assert!(part.width() > 200.0 && part.height() > 200.0, "too little of it is seen: {part:?}");
    let mut most = 0;
    for y in part.min.y.ceil() as u32..part.max.y as u32 {
        for x in part.min.x.ceil() as u32..part.max.x as u32 {
            let (a, b) = (a.get_pixel(x, y), b.get_pixel(x, y));
            most = (0..3).map(|c| a[c].abs_diff(b[c])).fold(most, u8::max);
        }
    }
    most
}

#[test]
fn a_photo_in_view_is_as_sharp_as_alone_on_the_page() {
    let Some(rs) = card() else { return };
    let images = photos();
    let (page, ids) = page();
    let mut window = Window::new(&rs, page.clone(), &images);
    for at in [5, 0] {
        let mut alone = page.clone();
        for id in ids.iter().filter(|id| **id != ids[at]) {
            alone.remove(*id).unwrap();
        }
        let mut other = Window::new(&rs, alone, &images);
        for window in [&mut window, &mut other] {
            window.zoom_on(place(at).centre());
        }
        let part = window.part_of(ids[at]);
        assert_eq!(part, other.part_of(ids[at]));
        let most = apart(&window.shown(), &other.shown(), part);
        assert!(most <= 1, "photo {at} is {most} from what it is alone");
    }
}

#[test]
fn a_photo_scrolled_into_view_is_there_and_sharp() {
    let Some(rs) = card() else { return };
    let images = photos();
    let (page, ids) = page();
    let mut alone = page.clone();
    for id in ids.iter().filter(|id| **id != ids[6]) {
        alone.remove(*id).unwrap();
    }
    let mut windows = [page, alone].map(|page| Window::new(&rs, page, &images));
    for window in &mut windows {
        window.zoom_on(place(4).centre());
        for _ in 0..34 {
            window.scroll(vec2(-200.0, 0.0));
        }
    }
    let [window, other] = &windows;
    let part = window.part_of(ids[6]);
    assert_eq!(part, other.part_of(ids[6]));
    let most = apart(&window.shown(), &other.shown(), part);
    assert!(most <= 1, "{most} from what it is alone");
}

/// Its shadow lies so far from the photo that only the shadow is in view.
#[test]
fn the_shadow_of_a_photo_out_of_view_is_drawn() {
    let Some(rs) = card() else { return };
    let mut page = Page::new(Size::new(14.0, 7.6));
    page.resolution = Resolution::per_inch(PIXELS_PER_INCH);
    let id = page.add(ItemKind::Photo { source: "0".into() }, Placement::new(1.0, 2.0, 1.0, 1.0));
    // To the right.
    let style = ShadowStyle { angle: 270.0, distance: 5.0, ..Shadow::default().style };
    let shadow = Shadow { enabled: true, global: false, style };
    page.set_look(id, PictureLook { shadow, ..PictureLook::default() }).unwrap();
    let mut images = Images::new();
    let photo = RgbaImage::from_pixel(300, 300, Rgba([200, 40, 40, 255]));
    images.picture_added("0", None, picture_from_rgba(photo));
    let mut window = Window::new(&rs, page, &images);
    window.zoom_on((6.5, 2.5));
    assert!(window.editor.to_screen((2.0, 2.5)).x < window.editor.stage().min.x);
    let at = window.editor.to_screen((6.5, 2.5)) - window.editor.stage().min;
    let [r, g, b, _] = window.shown().get_pixel(at.x as u32, at.y as u32).0;
    assert!(r < 230 && g < 230 && b < 230, "no shadow there: {r} {g} {b}");
}
