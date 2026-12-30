//! How fast the app draws a heavy page: 60 objects, 40 of them photos of 6000 x 4000, on an
//! 11 x 8.5 inch page at 400 pixels per inch, in a window of 3840 x 2160 pixels. It drags, resizes,
//! turns, zooms, scrolls, selects, opens the page and opens Properties, as a person does with the
//! mouse, and prints how long the frames took and what the time went to. The numbers and what they
//! say are in research/performance.md.
//!
//! It needs a graphics card, so it only runs when asked to. All it checks is that the page opens
//! smoothly, in `opening_a_heavy_page_is_smooth`, a drag, in `dragging_on_a_heavy_page_is_smooth`, a zoom, in `zooming_on_a_heavy_page_is_smooth`, with
//! shadows, zoomed in and for a double-click in `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`,
//! changing what has a shadow, in `resizing_and_turning_with_a_shadow_is_smooth`, and a drag after many
//! double-clicks, in `the_first_drag_after_double_clicks_is_smooth`; add one of those names to run it
//! alone.
//!
//! ```text
//! cargo test --release --test speed -- --ignored --nocapture
//! ```
//!
//! `OPENSCRAP_SPEED_FRAMES=20` times fewer frames than 200, for a slow build. The photos (some
//! 300 MB) are made once and kept in `target/tmp/speed`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use eframe::egui_wgpu::{RenderState, RendererOptions, ScreenDescriptor};
use egui::{
    CentralPanel, Context, Event, Frame, FullOutput, Key, Modifiers, MouseWheelSource,
    MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, Shape, TouchPhase, Vec2, ViewportId,
    ViewportInfo, pos2, vec2,
};
use openscrap::app::{App, device};
use openscrap::editor::{Editor, Handle};
use openscrap::features::Extras;
use openscrap::model::{
    ItemId, ItemKind, Mask, Page, Paper, PictureLook, Placement, Resolution, Shadow, ShadowStyle,
    Size, TextItem,
};
use openscrap::page_render::{Step, StepTimes, take_step_times};
use vello::wgpu;

const WINDOW: (u32, u32) = (3840, 2160);
const MIDDLE: Pos2 = pos2(WINDOW.0 as f32 / 2.0, WINDOW.1 as f32 / 2.0);
const PHOTO: (u32, u32) = (6000, 4000);
const PHOTOS: usize = 40;
const OBJECTS: usize = 60;
/// How often the page and Properties are opened: each time takes long.
const OPENINGS: usize = 5;

fn frames_wanted() -> usize {
    let set = std::env::var("OPENSCRAP_SPEED_FRAMES").ok();
    set.and_then(|frames| frames.parse().ok()).unwrap_or(200).max(1)
}

// ------------------------------------------------------------------ the scrapbook

/// A photo that is no other one, with coarse and fine detail so that its file is as large as a
/// camera's.
fn photo(number: u32) -> image::RgbImage {
    let mut noise = number.wrapping_mul(0x9e37_79b9) | 1;
    image::RgbImage::from_fn(PHOTO.0, PHOTO.1, |x, y| {
        noise ^= noise << 13;
        noise ^= noise >> 17;
        noise ^= noise << 5;
        let grain = noise % 24;
        let patch = (x / 250 + y / 250 + number) % 5 * 20;
        let c = |v: u32| (v % 130 + patch + grain) as u8;
        image::Rgb([c(x / 40 + number * 17), c(y / 30 + number * 31), c((x + y) / 60)])
    })
}

/// The scrapbook's folder, with the photos in its `Resources`.
fn folder() -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("speed");
    let resources = folder.join("Resources");
    fs::create_dir_all(&resources).unwrap();
    let next = AtomicU32::new(0);
    std::thread::scope(|threads| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().min(16)) {
            threads.spawn(|| {
                loop {
                    let number = next.fetch_add(1, Ordering::Relaxed);
                    if number as usize >= PHOTOS {
                        break;
                    }
                    let file = resources.join(photo_name(number as usize));
                    if !file.is_file() {
                        // Under its own name only once it is whole.
                        let part = file.with_extension("part");
                        photo(number)
                            .save_with_format(&part, image::ImageFormat::Jpeg)
                            .and_then(|()| Ok(fs::rename(&part, &file)?))
                            .unwrap();
                    }
                }
            });
        }
    });
    folder
}

fn photo_name(number: usize) -> String {
    format!("photo-{number:02}.jpg")
}

/// One of the pictures that come with the app.
fn gallery(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Gallery/Images").join(file);
    assert!(path.is_file(), "{}", path.display());
    path.to_str().unwrap().to_string()
}

/// The page: 8 paper scraps, 40 photos in 5 rows (10 cut by a shape, 14 with a shadow, a third
/// turned), 2 embellishments and 10 texts (2 with a shadow), over a background picture.
fn heavy_page() -> Page {
    let mut page = Page::new(Size::new(11.0, 8.5));
    page.resolution = Resolution::per_inch(400.0);
    page.background = Paper::Image(gallery("Backgrounds/Watercolor Washes/Ocean Wash.jpg"));
    let shadowed = || Shadow { enabled: true, ..Shadow::default() };
    for (i, paper) in ["Kraft", "Linen", "Plaid", "Cork"].iter().cycle().take(8).enumerate() {
        let set = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/Gallery/Images/Paper Scraps")
            .join(paper);
        let mut files: Vec<_> =
            fs::read_dir(set).unwrap().map(|file| file.unwrap().path()).collect();
        files.retain(|file| !file.file_name().unwrap().to_str().unwrap().starts_with('_'));
        files.sort();
        let source = files[0].to_str().unwrap().to_string();
        let (x, y) = ((i % 4) as f64 * 2.7 + 0.2, (i / 4) as f64 * 4.1 + 0.2);
        let kind = ItemKind::Paper { paper: Paper::Image(source) };
        page.add(kind, Placement::new(x, y, 2.5, 3.9));
    }
    let shapes = ["Basic/Oval.png", "Basic/Hexagon.png", "Basic/Arch.png"];
    for i in 0..PHOTOS {
        let (x, y) = ((i % 8) as f64 * 1.32 + 0.15, (i / 8) as f64 * 1.62 + 0.3);
        let turn = if i % 3 == 0 { 8.0 - (i % 7) as f64 * 3.0 } else { 0.0 };
        let kind = ItemKind::Photo { source: photo_name(i) };
        let id = page.add(kind, Placement::new(x, y, 1.65, 1.1).rotated(turn));
        let mut look = PictureLook::default();
        if i % 4 == 1 {
            let source = gallery(&format!("Shapes/{}", shapes[i % shapes.len()]));
            look.shape = Some(Mask { source, invert: false });
        }
        if i % 3 == 0 {
            look.shadow = shadowed();
        }
        page.set_look(id, look).unwrap();
    }
    for (file, x) in
        [("Hearts & Stickers/Balloons.png", 0.3), ("Botanicals & Frames/Fern.png", 9.4)]
    {
        let source = gallery(&format!("Embellishments/{file}"));
        page.add(ItemKind::Embellishment { source }, Placement::new(x, 7.0, 1.2, 1.2));
    }
    for i in 0..10 {
        let text = match i % 3 {
            0 => TextItem::caption("Summer by the sea"),
            1 => {
                TextItem::new("We walked along the beach all day and found many shells.", "", 14.0)
            }
            _ => TextItem::ribbon("The best days of the year"),
        };
        let (x, y) = ((i % 5) as f64 * 2.15 + 0.3, (i / 5) as f64 * 4.0 + 1.35);
        let id = page.add(ItemKind::Text(text), Placement::new(x, y, 1.9, 0.5));
        if i % 5 == 0 {
            page.set_shadow(id, shadowed()).unwrap();
        }
    }
    assert_eq!(page.len(), OBJECTS);
    page
}

/// Save a scrapbook of this one page in the folder.
fn save(folder: &Path, name: &str, page: Page) -> PathBuf {
    let file = folder.join(name);
    let project = Editor::new(page, Extras::none()).as_project();
    project.save_in(folder).unwrap().write(&file).unwrap();
    file
}

// ------------------------------------------------------------------ the window

/// What one frame took.
#[derive(Clone, Copy, Default)]
struct Timed {
    whole: Duration,
    steps: StepTimes,
    /// Waiting for the graphics card to finish.
    waited: Duration,
}

impl Timed {
    fn card(&self) -> Duration {
        self.steps.of(Step::Card) + self.waited
    }

    /// What is left: the menus, the toolbars, the outlines and the editor's own work.
    fn window(&self) -> Duration {
        self.whole.saturating_sub(self.steps.total() + self.waited)
    }

    fn add(&mut self, other: &Timed) {
        self.whole += other.whole;
        self.waited += other.waited;
        self.steps = self.steps.plus(&other.steps);
    }
}

/// The app in a window that is drawn as eframe draws it, but on no screen: a frame is not held up
/// until the screen can show it.
struct Window {
    app: App,
    ctx: Context,
    card: RenderState,
    shown: wgpu::TextureView,
    screen: ScreenDescriptor,
    time: f64,
    held: Modifiers,
    /// The texts the last frame drew.
    texts: Vec<String>,
}

impl Window {
    fn new() -> Window {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let configuration = device::configuration();
        let made = RenderState::create(&configuration, &instance, None, RendererOptions::default());
        let card = pollster::block_on(made).expect("a graphics card");
        let size = wgpu::Extent3d { width: WINDOW.0, height: WINDOW.1, depth_or_array_layers: 1 };
        let shown = card.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("window"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: card.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let mut app = App::blank(Extras::none());
        app.editor.attach_gpu(&card).unwrap();
        Window {
            app,
            ctx: Context::default(),
            shown: shown.create_view(&Default::default()),
            card,
            screen: ScreenDescriptor {
                size_in_pixels: [WINDOW.0, WINDOW.1],
                pixels_per_point: 1.0,
            },
            time: 0.0,
            held: Modifiers::NONE,
            texts: Vec::new(),
        }
    }

    /// One frame, `before` counted in, with these events.
    fn frame_after(&mut self, before: impl FnOnce(&mut App), events: Vec<Event>) -> Timed {
        self.time += 1.0 / 60.0;
        let window = Rect::from_min_size(Pos2::ZERO, vec2(WINDOW.0 as f32, WINDOW.1 as f32));
        let viewport =
            ViewportInfo { native_pixels_per_point: Some(1.0), ..ViewportInfo::default() };
        let input = RawInput {
            viewports: [(ViewportId::ROOT, viewport)].into_iter().collect(),
            screen_rect: Some(window),
            max_texture_side: Some(self.card.device.limits().max_texture_dimension_2d as usize),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };
        take_step_times();
        let began = Instant::now();
        before(&mut self.app);
        let (ctx, app) = (self.ctx.clone(), &mut self.app);
        let output = ctx.run_ui(input, |ui| {
            CentralPanel::default().frame(Frame::NONE).show(ui, |ui| app.ui(ui));
        });
        let texts = texts(&output);
        self.paint(output);
        let steps = take_step_times();
        let given = Instant::now();
        self.card.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        self.texts = texts;
        Timed { whole: began.elapsed(), steps, waited: given.elapsed() }
    }

    fn frame(&mut self, events: Vec<Event>) -> Timed {
        self.frame_after(|_| {}, events)
    }

    /// Give the graphics card what the window shows, as eframe does.
    fn paint(&mut self, mut output: FullOutput) {
        let RenderState { device, queue, renderer, .. } = &self.card;
        let mut renderer = renderer.write();
        for (id, images) in &output.textures_delta.set {
            for image in images {
                renderer.update_texture(device, queue, *id, image);
            }
        }
        let shapes = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        let mut encoder = device.create_command_encoder(&Default::default());
        let more = renderer.update_buffers(device, queue, &mut encoder, &shapes, &self.screen);
        {
            let target = wgpu::RenderPassColorAttachment {
                view: &self.shown,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            };
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(target)],
                ..Default::default()
            });
            renderer.render(&mut pass.forget_lifetime(), &shapes, &self.screen);
        }
        queue.submit(more.into_iter().chain([encoder.finish()]));
        for id in &output.textures_delta.free {
            renderer.free_texture(id);
        }
        // Debug builds stop when they are dropped as if nobody had seen to them.
        output.textures_delta.clear();
    }

    /// Frames in which nothing happens, until what went before has settled.
    fn rest(&mut self) {
        for _ in 0..40 {
            self.frame(Vec::new());
        }
        self.until_whole();
    }

    /// Frames until the page waits for nothing any more: each of them.
    fn until_whole(&mut self) -> Vec<Timed> {
        let began = Instant::now();
        let mut timed = Vec::new();
        while self.app.editor.page_loads() {
            assert!(began.elapsed() < Duration::from_secs(60), "the page loads for ever");
            timed.push(self.frame(Vec::new()));
        }
        timed
    }

    /// Open the heavy page over the empty one, as often as this: every frame until it is whole.
    fn openings(&mut self, empty: &Path, heavy: &Path, times: usize) -> Vec<Timed> {
        let open = |file: &Path| {
            let file = file.to_path_buf();
            move |app: &mut App| {
                app.editor.show_instead(Editor::open(&file, Extras::none()).unwrap());
            }
        };
        let mut timed = Vec::new();
        for _ in 0..times {
            self.frame_after(open(empty), Vec::new());
            self.rest();
            let began = Instant::now();
            timed.push(self.frame_after(open(heavy), Vec::new()));
            while self.app.editor.page_loads() {
                timed.push(self.frame(Vec::new()));
            }
            println!("The page was whole after {:.0} ms", ms(began.elapsed()));
            let editor = &mut self.app.editor;
            assert_eq!(editor.page.len(), OBJECTS);
            assert!(editor.images.missing(&editor.page).is_empty());
            self.rest();
        }
        timed
    }

    fn button(&self, at: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: self.held,
        }
    }

    fn click(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![self.button(at, true)]);
        self.frame(vec![self.button(at, false)]);
    }

    /// Press the button here, time each frame of a drag round a circle, and let go.
    fn drag(&mut self, from: Pos2, frames: usize) -> Vec<Timed> {
        self.drag_from_start(from, frames).1
    }

    /// [`Window::drag`], and before it the frames of the press and of the first moves.
    fn drag_from_start(&mut self, from: Pos2, frames: usize) -> (Vec<Timed>, Vec<Timed>) {
        let was = self.app.editor.page.clone();
        self.frame(vec![Event::PointerMoved(from)]);
        let mut start = vec![self.frame(vec![self.button(from, true)])];
        let mut at = from;
        // Past the distance a click may shake.
        for _ in 0..4 {
            at += vec2(6.0, 4.0);
            start.push(self.frame(vec![Event::PointerMoved(at)]));
        }
        let centre = at + vec2(80.0, 0.0);
        let timed = (1..=frames).map(|i| {
            let turned = std::f32::consts::PI + i as f32 / 40.0;
            let to = centre + Vec2::angled(turned) * 80.0;
            let before = self.app.editor.page.clone();
            let timed = self.frame(vec![Event::PointerMoved(to)]);
            assert!(self.app.editor.page != before, "frame {i} of the drag changed nothing");
            at = to;
            timed
        });
        let timed = timed.collect();
        self.frame(vec![self.button(at, false)]);
        assert!(self.app.editor.can_undo());
        self.app.editor.undo();
        assert!(self.app.editor.page == was);
        self.rest();
        (start, timed)
    }

    /// Each frame of a drag from here, from the press until all is sharp after it. It is undone.
    fn gesture(&mut self, from: Pos2, frames: usize) -> Vec<Timed> {
        let was = self.app.editor.page.clone();
        self.frame(vec![Event::PointerMoved(from)]);
        let mut timed = vec![self.frame(vec![self.button(from, true)])];
        let mut at = from;
        for i in 1..=frames {
            // Out and back again, each time to another place.
            let out = (i as f32 / 30.0).sin() * 90.0;
            at = from + vec2(6.0 + out.abs() + i as f32 / 50.0, 4.0 + out / 2.0);
            timed.push(self.frame(vec![Event::PointerMoved(at)]));
        }
        timed.push(self.frame(vec![self.button(at, false)]));
        assert!(self.app.editor.page != was);
        for _ in 0..20 {
            timed.push(self.frame(Vec::new()));
        }
        timed.extend(self.until_whole());
        self.app.editor.undo();
        assert!(self.app.editor.page == was);
        self.rest();
        timed
    }

    /// Where to press to turn the selected object: just outside its lower right corner; and that corner.
    fn turn_and_corner(&self) -> (Pos2, Pos2) {
        let editor = &self.app.editor;
        let corner = |(handle, _): &(Handle, Pos2)| *handle == Handle::Corner(2);
        let corner = editor.handles().into_iter().find(corner).unwrap().1;
        let out = (0..60).map(|i| corner + Vec2::splat(i as f32));
        let turn = out.into_iter().find(|at| editor.handle_at(*at) == Some(Handle::Rotate));
        (turn.expect("a place to turn it from"), corner)
    }

    /// Double-click here and close the window with this title that it opens: each frame from the
    /// second press until the window is on the screen, and for a moment after.
    fn double_click_to(&mut self, title: &str, at: Pos2) -> Vec<Timed> {
        self.click(at);
        let mut timed = vec![self.frame(vec![self.button(at, true)])];
        timed.push(self.frame(vec![self.button(at, false)]));
        while !self.texts.iter().any(|text| text == title) {
            assert!(timed.len() < 30, "{title} did not open");
            timed.push(self.frame(Vec::new()));
        }
        // Its preview is drawn beside the window meanwhile.
        let shown = Instant::now();
        while shown.elapsed() < Duration::from_millis(300) {
            timed.push(self.frame(Vec::new()));
        }
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        timed
    }

    fn wheel(&mut self, at: Pos2, unit: MouseWheelUnit, delta: Vec2) -> Timed {
        let modifiers = self.held;
        let (phase, source) = (TouchPhase::Move, MouseWheelSource::Unknown);
        let wheel = Event::MouseWheel { unit, delta, phase, source, modifiers };
        self.frame(vec![Event::PointerMoved(at), wheel])
    }

    /// Zoom with the wheel in the middle of the window, 20 notches in and 20 out and so on, one each
    /// frame.
    fn zoom(&mut self, frames: usize) -> Vec<Timed> {
        self.held = Modifiers::COMMAND;
        self.frame(vec![Event::ModifiersChanged(self.held)]);
        let timed = (0..frames).map(|i| {
            let before = self.app.editor.zoom_percent();
            let notch = if i / 20 % 2 == 0 { 1.0 } else { -1.0 };
            let timed = self.wheel(MIDDLE, MouseWheelUnit::Line, vec2(0.0, notch));
            assert!(self.app.editor.zoom_percent() != before);
            timed
        });
        let timed = timed.collect();
        self.held = Modifiers::NONE;
        self.frame(vec![Event::ModifiersChanged(self.held)]);
        timed
    }

    /// The frames after a zoom of 20 notches until all is sharp, as often as this, from Fit All.
    fn get_sharp(&mut self, times: usize) -> Vec<Timed> {
        let mut timed = Vec::new();
        for _ in 0..times {
            self.app.editor.fit_all();
            self.rest();
            self.zoom(20);
            timed.push(self.frame(Vec::new()));
            while self.app.editor.page_loads() {
                timed.push(self.frame(Vec::new()));
            }
        }
        timed
    }

    /// Scroll down and up, turning round every so many frames. The frames in which the page moved.
    fn scroll(&mut self, frames: usize, turn: usize) -> Vec<Timed> {
        let mut timed = Vec::new();
        for i in 0..frames {
            let before = self.app.editor.to_screen((0.0, 0.0));
            let down = if i / turn % 2 == 0 { -40.0 } else { 40.0 };
            let frame = self.wheel(MIDDLE, MouseWheelUnit::Point, vec2(0.0, down));
            if self.app.editor.to_screen((0.0, 0.0)) != before {
                timed.push(frame);
            }
        }
        assert!(timed.len() * 10 >= frames * 9, "only {} frames scrolled", timed.len());
        timed
    }

    /// A point of the screen where a click selects this item.
    fn spot(&self, id: ItemId) -> Pos2 {
        let editor = &self.app.editor;
        let place = editor.page.get(id).unwrap().placement;
        let steps =
            |from: f64, length: f64| (1..20).map(move |i| from + length * f64::from(i) / 20.0);
        let spots = steps(place.y, place.size.height)
            .flat_map(|y| steps(place.x, place.size.width).map(move |x| (x, y)));
        let seen = spots.filter(|at| editor.hit_test(*at) == Some(id));
        // The one nearest to its middle.
        let off = |at: &(f64, f64)| (at.0 - place.centre().0).hypot(at.1 - place.centre().1);
        let best = seen.min_by(|a, b| off(a).total_cmp(&off(b)));
        editor.to_screen(best.expect("some of it is seen"))
    }
}

/// The texts in what a frame draws.
fn texts(output: &FullOutput) -> Vec<String> {
    fn add(shape: &Shape, texts: &mut Vec<String>) {
        match shape {
            Shape::Text(text) => texts.push(text.galley.text().to_string()),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| add(shape, texts)),
            _ => {}
        }
    }
    let mut texts = Vec::new();
    output.shapes.iter().for_each(|shape| add(&shape.shape, &mut texts));
    texts
}

// ------------------------------------------------------------------ the report

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

/// A row for the frame in the middle and one for the slowest, each with where its time went.
fn row(report: &mut String, what: &str, mut timed: Vec<Timed>) {
    timed.sort_by_key(|frame| frame.whole);
    let picked = [("middle", timed[timed.len() / 2]), ("slowest", timed[timed.len() - 1])];
    for (which, frame) in picked {
        let step = |step| ms(frame.steps.of(step));
        let line = format!(
            "| {what} | {} | {which} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
            timed.len(),
            ms(frame.whole),
            step(Step::Scene),
            step(Step::Shadows),
            step(Step::Read),
            step(Step::Fit),
            ms(frame.card()),
            ms(frame.window()),
        );
        println!("{line}");
        writeln!(report, "{line}").unwrap();
    }
}

fn first_line_with(file: &str, what: &str) -> String {
    let text = fs::read_to_string(file).unwrap_or_default();
    let line = text.lines().find(|line| line.starts_with(what)).unwrap_or("unknown");
    line.trim_start_matches(what).trim_start_matches([' ', '\t', ':']).to_string()
}

#[test]
#[ignore = "a measurement that can take over an hour, for a machine with a graphics card"]
fn the_speed_of_a_heavy_page() {
    let frames = frames_wanted();
    let folder = folder();
    let heavy = save(&folder, "Heavy.sbm", heavy_page());
    let empty = save(&folder, "Empty.sbm", Page::new(Size::new(11.0, 8.5)));
    let mut report = String::new();

    let mut window = Window::new();
    let info = window.card.adapter.get_info();
    println!(
        "{} build, {}, {}, {} ({:?})",
        if cfg!(debug_assertions) { "debug" } else { "release" },
        first_line_with("/proc/cpuinfo", "model name"),
        first_line_with("/proc/meminfo", "MemTotal"),
        info.name,
        info.backend,
    );
    println!("Load before: {}", first_line_with("/proc/loadavg", ""));
    println!(
        "| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|");
    window.rest();

    let opening = window.openings(&empty, &heavy, OPENINGS.min(frames));
    row(&mut report, "Open the page", opening);

    // Photos somewhere in the middle of the stack: with no shape or shadow, upright; and ten of all
    // sorts.
    let photos: Vec<ItemId> = {
        let page = &window.app.editor.page;
        let photos = page.items().iter().filter(|item| matches!(item.kind, ItemKind::Photo { .. }));
        photos.map(|item| item.id).collect()
    };
    assert_eq!(photos.len(), PHOTOS);
    let one = photos[20];
    let shadowed = photos[18];
    let idle: Vec<Timed> = (0..frames).map(|_| window.frame(Vec::new())).collect();
    row(&mut report, "Nothing happens", idle);

    let at = window.spot(one);
    window.click(at);
    assert_eq!(window.app.editor.selection(), [one]);
    let timed = window.drag(at, frames);
    row(&mut report, "Drag one object", timed);

    window.app.editor.select(photos[14..24].to_vec());
    window.rest();
    let at = window.spot(photos[23]);
    let timed = window.drag(at, frames);
    row(&mut report, "Drag ten objects", timed);

    for (what, id) in [("one object", one), ("a photo with a shadow", shadowed)] {
        window.app.editor.select(vec![id]);
        window.rest();
        let (turn, corner) = window.turn_and_corner();
        let timed = window.drag(corner, frames);
        row(&mut report, &format!("Resize {what}"), timed);
        let timed = window.drag(turn, frames);
        row(&mut report, &format!("Turn {what}"), timed);
    }

    let timed = window.zoom(frames);
    row(&mut report, "Zoom", timed);
    row(&mut report, "Get sharp after a zoom", window.get_sharp(5));

    for (percent, step) in [(100.0, 15), (300.0, 60)] {
        window.app.editor.zoom_to(percent);
        window.rest();
        let timed = window.scroll(frames, step);
        row(&mut report, &format!("Scroll at {percent}%"), timed);
    }
    window.app.editor.fit_all();
    window.rest();

    let mut timed = Vec::new();
    for i in 0..frames.div_ceil(2) {
        let id = photos[i * 7 % PHOTOS];
        let at = window.spot(id);
        window.frame(vec![Event::PointerMoved(at)]);
        timed.push(window.frame(vec![window.button(at, true)]));
        timed.push(window.frame(vec![window.button(at, false)]));
        assert_eq!(window.app.editor.selection(), [id]);
    }
    row(&mut report, "Select", timed);

    let open = |window: &Window| window.texts.iter().any(|text| text == "Photo Properties");
    let mut timed = Vec::new();
    for i in 0..(OPENINGS * 4).min(frames) {
        // Long enough for the next click to be a first one.
        window.rest();
        let at = window.spot(photos[i * 7 % PHOTOS]);
        window.click(at);
        window.frame(vec![window.button(at, true)]);
        assert!(!open(&window));
        // From letting go of the second click until the window is on the screen.
        let mut whole = window.frame(vec![window.button(at, false)]);
        let mut waited = 1;
        while !open(&window) {
            assert!(waited < 30, "Properties did not open");
            whole.add(&window.frame(Vec::new()));
            waited += 1;
        }
        timed.push(whole);
        let escape = |pressed| Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        window.frame(vec![escape(true)]);
        window.frame(vec![escape(false)]);
        window.rest();
        assert!(!open(&window));
    }
    row(&mut report, "Double-click to Properties", timed);

    let build = if cfg!(debug_assertions) { "debug" } else { "release" };
    fs::write(folder.join(format!("{build}.md")), report).unwrap();
}

/// Only saves the heavy page, as `Heavy.sbm`, for a check that opens it in the real app
/// (tools/mac_many_photos.py). It draws nothing.
#[test]
#[ignore = "makes some 300 MB of photos, for the check many-photos"]
fn the_heavy_page_is_saved() {
    let file = save(&folder(), "Heavy.sbm", heavy_page());
    assert!(file.is_file());
}

/// Opening the page keeps every frame shorter than a screen's own at 60 a second. One of three tries of
/// five openings must be smooth, as other programs hold up a frame now and then.
#[test]
#[ignore = "a measurement, for a machine with a graphics card and in release"]
fn opening_a_heavy_page_is_smooth() {
    let folder = folder();
    let heavy = save(&folder, "Opened.sbm", heavy_page());
    let empty = save(&folder, "Closed.sbm", Page::new(Size::new(11.0, 8.5)));
    let mut window = Window::new();
    window.rest();
    println!("Load before: {}", first_line_with("/proc/loadavg", ""));
    let mut slowest = f64::MAX;
    for _ in 0..3 {
        let timed = window.openings(&empty, &heavy, OPENINGS);
        slowest = slowest.min(ms(timed.iter().map(|frame| frame.whole).max().unwrap()));
        row(&mut String::new(), "Open the page", timed);
        if slowest < 16.0 {
            break;
        }
    }
    println!("Load after: {}", first_line_with("/proc/loadavg", ""));
    assert!(slowest < 16.0, "the slowest frame took too long: {slowest:.1} ms");
}

/// Dragging one object, and ten together, keeps every frame shorter than a screen's own at 60 a
/// second.
#[test]
#[ignore = "a measurement, for a machine with a graphics card and in release"]
fn dragging_on_a_heavy_page_is_smooth() {
    let folder = folder();
    let heavy = save(&folder, "Dragged.sbm", heavy_page());
    let mut window = Window::new();
    window.app.editor.show_instead(Editor::open(&heavy, Extras::none()).unwrap());
    window.rest();
    let items = window.app.editor.page.items().iter();
    let photos: Vec<ItemId> = items
        .filter(|item| matches!(item.kind, ItemKind::Photo { .. }))
        .map(|item| item.id)
        .collect();
    println!("Load before: {}", first_line_with("/proc/loadavg", ""));
    let mut slow = Vec::new();
    let drags =
        [("Drag one object", &photos[20..21], 20), ("Drag ten objects", &photos[14..24], 23)];
    for (what, items, by) in drags {
        window.app.editor.select(items.to_vec());
        window.rest();
        let at = window.spot(photos[by]);
        let (mut timed, moves) = window.drag_from_start(at, frames_wanted());
        timed.extend(moves);
        let slowest = ms(timed.iter().map(|frame| frame.whole).max().unwrap());
        row(&mut String::new(), what, timed);
        if slowest >= 16.0 {
            slow.push(format!("{what}: {slowest:.1} ms"));
        }
    }
    println!("Load after: {}", first_line_with("/proc/loadavg", ""));
    assert!(slow.is_empty(), "the slowest frame took too long: {slow:?}");
}

/// Zooming with the wheel keeps every frame shorter than a screen's own at 60 a second.
#[test]
#[ignore = "a measurement, for a machine with a graphics card and in release"]
fn zooming_on_a_heavy_page_is_smooth() {
    let folder = folder();
    let heavy = save(&folder, "Zoomed.sbm", heavy_page());
    let mut window = Window::new();
    window.app.editor.show_instead(Editor::open(&heavy, Extras::none()).unwrap());
    window.rest();
    println!("Load before: {}", first_line_with("/proc/loadavg", ""));
    let timed = window.zoom(frames_wanted());
    let slowest = ms(timed.iter().map(|frame| frame.whole).max().unwrap());
    let print = |what: &str, timed: Vec<Timed>| {
        let late = timed.iter().filter(|frame| ms(frame.whole) >= 16.0).count();
        row(&mut String::new(), what, timed);
        println!("{what}: {late} frames of 16 ms or more");
    };
    print("Zoom", timed);
    // Not checked: a frame may be late while the graphics card is given sharper pictures.
    print("Get sharp after a zoom", window.get_sharp(5));
    window.app.editor.zoom_to(300.0);
    window.rest();
    print("Scroll at 300%", window.scroll(frames_wanted(), 60));
    println!("Load after: {}", first_line_with("/proc/loadavg", ""));
    assert!(slowest < 16.0, "the slowest frame took too long: {slowest:.1} ms");
}

/// The same for what [`dragging_on_a_heavy_page_is_smooth`] leaves out: objects with a shadow, and
/// a page that is zoomed in. One of three tries must be smooth. And of 20 double-clicks at most two
/// hold a frame up while the window opens and the preview in it is drawn: the first may wait for the
/// disk, and one finds the card's room for pictures full.
#[test]
#[ignore = "a measurement, for a machine with a graphics card and in release"]
fn a_heavy_page_is_smooth_with_shadows_and_zoomed_in() {
    let folder = folder();
    let heavy = save(&folder, "Zoomed.sbm", heavy_page());
    let mut window = Window::new();
    window.app.editor.show_instead(Editor::open(&heavy, Extras::none()).unwrap());
    window.rest();
    let items = window.app.editor.page.items();
    let of = |wanted: fn(&ItemKind) -> bool| -> Vec<ItemId> {
        items.iter().filter(|item| wanted(&item.kind)).map(|item| item.id).collect()
    };
    let photos = of(|kind| matches!(kind, ItemKind::Photo { .. }));
    let texts = of(|kind| matches!(kind, ItemKind::Text(_)));
    println!("Load before: {}", first_line_with("/proc/loadavg", ""));
    let mut slow = Vec::new();
    let drags = [
        ("a photo", &photos[20..21], photos[20]),
        ("a photo with a shadow", &photos[18..19], photos[18]),
        ("a text with a shadow", &texts[..1], texts[0]),
        ("ten photos", &photos[14..24], photos[23]),
    ];
    for zoom in [None, Some(100.0), Some(200.0), Some(400.0)] {
        for (what, items, by) in drags {
            window.app.editor.fit_all();
            window.rest();
            window.app.editor.select(items.to_vec());
            let at = window.spot(by);
            if let Some(percent) = zoom {
                window.app.editor.zoom_about(at, percent);
            }
            window.rest();
            // Near the page's edge zooming moves the page along.
            let at = window.spot(by);
            let zoom = zoom.map_or("Fit All".to_string(), |percent| format!("{percent} %"));
            let what = format!("Drag {what}, {zoom}");
            // Other programs hold up a frame now and then, another one each time.
            let mut slowest = f64::MAX;
            for _ in 0..3 {
                let (mut timed, moves) = window.drag_from_start(at, frames_wanted());
                // Not a resize, a turn or a bend.
                assert_eq!(window.app.editor.redo_name(), Some("object move"), "{what}");
                timed.extend(moves);
                slowest = slowest.min(ms(timed.iter().map(|frame| frame.whole).max().unwrap()));
                row(&mut String::new(), &what, timed);
                if slowest < 16.0 {
                    break;
                }
            }
            if slowest >= 16.0 {
                slow.push(format!("{what}: {slowest:.1} ms"));
            }
        }
    }
    window.app.editor.fit_all();
    let mut timed = Vec::new();
    for i in 0..OPENINGS * 4 {
        window.rest();
        let at = window.spot(photos[i * 7 % PHOTOS]);
        let frames = window.double_click_to("Photo Properties", at);
        timed.push(frames.into_iter().max_by_key(|frame| frame.whole).unwrap());
    }
    timed.sort_by_key(|frame| frame.whole);
    let held_up = timed.iter().filter(|frame| ms(frame.whole) >= 16.0).count();
    println!("{held_up} of {} double-clicks held a frame up", timed.len());
    if held_up > 2 {
        slow.push(format!("{held_up} double-clicks held a frame up"));
    }
    row(&mut String::new(), "The slowest frame of each double-click", timed);
    println!("Load after: {}", first_line_with("/proc/loadavg", ""));
    assert!(slow.is_empty(), "the slowest frame took too long: {slow:?}");
}

/// Resizing, turning and bending what has a shadow keeps every frame short, until the sharp shadow is
/// there. One of three tries must be smooth, as other programs hold up a frame now and then.
#[test]
#[ignore = "a measurement, for a machine with a graphics card and in release"]
fn resizing_and_turning_with_a_shadow_is_smooth() {
    let folder = folder();
    let heavy = save(&folder, "Shadowed.sbm", heavy_page());
    let mut window = Window::new();
    window.app.editor.show_instead(Editor::open(&heavy, Extras::none()).unwrap());
    window.rest();
    let items = window.app.editor.page.items();
    let of = |wanted: fn(&ItemKind) -> bool| -> Vec<ItemId> {
        items.iter().filter(|item| wanted(&item.kind)).map(|item| item.id).collect()
    };
    let photos = of(|kind| matches!(kind, ItemKind::Photo { .. }));
    // The second is cut by a shape, and has the strongest blur there is: 50 pixels.
    // The third is cut too, and has a light one: its small shadows are the most work.
    let (photo, cut, light) = (photos[18], photos[21], photos[9]);
    let texts = of(|kind| matches!(kind, ItemKind::Text(_)));
    let (caption, ribbon) = (texts[0], texts[5]);
    // One more caption, with the strongest blur.
    let blurred = texts[3];
    let style = ShadowStyle { blur: 50.0 / 400.0, ..Shadow::default().style };
    window.app.editor.page.set_shadow(cut, Shadow { enabled: true, global: false, style }).unwrap();
    let shadow = Shadow { enabled: true, global: false, style };
    window.app.editor.page.set_shadow(blurred, shadow).unwrap();
    // And journal text and ribbon text with it.
    let (journal, soft_ribbon) = (texts[1], texts[2]);
    window.app.editor.page.set_shadow(journal, shadow).unwrap();
    window.app.editor.page.set_shadow(soft_ribbon, shadow).unwrap();
    let style = ShadowStyle { blur: 12.0 / 400.0, ..style };
    let shadow = Shadow { enabled: true, global: false, style };
    window.app.editor.page.set_shadow(light, shadow).unwrap();
    println!("Load before: {}", first_line_with("/proc/loadavg", ""));
    let gestures = [
        ("Resize a photo", photo, "object resize", None),
        ("Turn a photo", photo, "object rotate", None),
        ("Resize a photo", photo, "object resize", Some(300.0)),
        ("Turn a photo", photo, "object rotate", Some(300.0)),
        ("Resize a cut photo", cut, "object resize", None),
        ("Resize a cut photo", cut, "object resize", Some(300.0)),
        ("Resize a cut photo, light blur", light, "object resize", None),
        ("Resize a cut photo, light blur", light, "object resize", Some(300.0)),
        ("Resize a caption", caption, "object resize", Some(100.0)),
        ("Resize a caption, strong blur", blurred, "object resize", None),
        ("Resize a caption, strong blur", blurred, "object resize", Some(300.0)),
        ("Turn a caption", caption, "object rotate", Some(100.0)),
        ("Bend a ribbon text", ribbon, "bend text", Some(100.0)),
        ("Resize journal text, strong blur", journal, "object resize", None),
        ("Bend a ribbon text, strong blur", soft_ribbon, "bend text", None),
        ("Resize journal text, strong blur", journal, "object resize", Some(300.0)),
        ("Bend a ribbon text, strong blur", soft_ribbon, "bend text", Some(300.0)),
    ];
    let mut slow = Vec::new();
    for (what, id, name, zoom) in gestures {
        window.app.editor.fit_all();
        window.rest();
        window.app.editor.select(vec![id]);
        if let Some(percent) = zoom {
            let at = window.spot(id);
            window.app.editor.zoom_about(at, percent);
        }
        window.rest();
        let (turn, corner) = window.turn_and_corner();
        let from = match name {
            "object resize" => corner,
            "object rotate" => turn,
            _ => window.app.editor.control_dots()[1].1,
        };
        let zoom = zoom.map_or("Fit All".to_string(), |percent| format!("{percent} %"));
        let what = format!("{what} with a shadow, {zoom}");
        let mut slowest = f64::MAX;
        for _ in 0..3 {
            let timed = window.gesture(from, frames_wanted());
            assert_eq!(window.app.editor.redo_name(), Some(name), "{what}");
            slowest = slowest.min(ms(timed.iter().map(|frame| frame.whole).max().unwrap()));
            let late = timed.iter().filter(|frame| ms(frame.whole) >= 16.0).count();
            row(&mut String::new(), &what, timed);
            println!("{what}: {late} frames of 16 ms or more");
            if slowest < 16.0 {
                break;
            }
        }
        if slowest >= 16.0 {
            slow.push(format!("{what}: {slowest:.1} ms"));
        }
    }
    println!("Load after: {}", first_line_with("/proc/loadavg", ""));
    assert!(slow.is_empty(), "the slowest frame took too long: {slow:?}");
}

/// The first drag after 20 double-clicks to Photo Properties, each closed again, holds no frame up.
#[test]
#[ignore = "a measurement, for a machine with a graphics card and in release"]
fn the_first_drag_after_double_clicks_is_smooth() {
    let folder = folder();
    let heavy = save(&folder, "Clicked.sbm", heavy_page());
    let mut window = Window::new();
    window.app.editor.show_instead(Editor::open(&heavy, Extras::none()).unwrap());
    window.rest();
    let items = window.app.editor.page.items();
    let of = |wanted: fn(&ItemKind) -> bool| -> Vec<ItemId> {
        items.iter().filter(|item| wanted(&item.kind)).map(|item| item.id).collect()
    };
    let photos = of(|kind| matches!(kind, ItemKind::Photo { .. }));
    let caption = of(|kind| matches!(kind, ItemKind::Text(_)))[0];
    println!("Load before: {}", first_line_with("/proc/loadavg", ""));
    let mut slowest = Vec::new();
    for round in 0..3 {
        for i in 0..OPENINGS * 4 {
            let at = window.spot(photos[i * 7 % PHOTOS]);
            window.double_click_to("Photo Properties", at);
        }
        let at = window.spot(caption);
        let (mut timed, moves) = window.drag_from_start(at, frames_wanted());
        assert_eq!(window.app.editor.redo_name(), Some("object move"));
        timed.extend(moves);
        let first: Vec<String> =
            timed.iter().take(8).map(|frame| format!("{:.1}", ms(frame.whole))).collect();
        println!("Round {round}, the first frames: {}", first.join(", "));
        slowest.push(ms(timed.iter().map(|frame| frame.whole).max().unwrap()));
        row(&mut String::new(), "The first drag after double-clicks", timed);
    }
    println!("Load after: {}", first_line_with("/proc/loadavg", ""));
    assert!(slowest.iter().all(|slowest| *slowest < 16.0), "a frame took too long: {slowest:?}");
}
