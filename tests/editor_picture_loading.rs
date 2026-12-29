//! Opening a page with big photos, or changing to one, does not freeze the window: the page shows at
//! once with a light stand-in for each photo, and each photo appears when it is read. An export
//! made meanwhile has them all.
//!
//! How long the frames take is measured with 20 photos of 6000 x 4000, only when asked to, as it needs
//! a graphics card and a release build:
//!
//! ```text
//! cargo test --release --test editor_picture_loading -- --ignored --nocapture
//! ```
//!
//! The photos are made once and kept in `target/tmp/picture-loading`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui_wgpu::{RenderState, RendererOptions};
use egui::{CentralPanel, Context, Frame, Pos2, RawInput, Rect, ViewportId, ViewportInfo, vec2};
use image::{Rgb, RgbImage, RgbaImage};
use openscrap::app::device;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Mask, Page, Paper, PictureLook, Placement, Rgba, Shadow, Size};
use openscrap::page_render::{Gpu, Images, Step, render_page, take_step_times};
use vello::wgpu;

/// Across and down.
const PHOTOS: (usize, usize) = (5, 4);
/// So far apart are the photos' corners, in inches; each is 1.8 x 1.2.
const APART: (f64, f64) = (2.1, 2.0);
const PAGE: Rgba = Rgba { r: 20, g: 30, b: 90, a: 255 };
const LONG: Duration = Duration::from_secs(300);

/// The colour of a photo, far from the page's and from any grey.
fn colour(number: usize) -> [u8; 3] {
    [200, 40 + number as u8 * 9, 30]
}

/// A folder with the photos and a shape in its `Resources`. The photos have some grain, so that
/// reading one takes as long as a camera's.
fn folder(name: &str, size: (u32, u32)) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("picture-loading").join(name);
    let resources = folder.join("Resources");
    fs::create_dir_all(&resources).unwrap();
    std::thread::scope(|threads| {
        for number in 0..PHOTOS.0 * PHOTOS.1 {
            let file = resources.join(photo_name(number));
            threads.spawn(move || {
                if file.is_file() {
                    return;
                }
                let mut noise = 0x9e37_79b9u32.wrapping_mul(number as u32 + 1) | 1;
                let photo = RgbImage::from_fn(size.0, size.1, |_, _| {
                    noise ^= noise << 13;
                    noise ^= noise >> 17;
                    noise ^= noise << 5;
                    Rgb(colour(number).map(|c| c - 8 + (noise % 17) as u8))
                });
                // Under its own name only once it is whole.
                let part = file.with_extension("part");
                photo.save_with_format(&part, image::ImageFormat::Jpeg).unwrap();
                fs::rename(&part, &file).unwrap();
            });
        }
    });
    image::GrayImage::from_pixel(600, 400, image::Luma([255]))
        .save(resources.join("shape.png"))
        .unwrap();
    folder
}

fn photo_name(number: usize) -> String {
    format!("photo-{number:02}.jpg")
}

fn place(number: usize) -> Placement {
    let (column, row) = (number % PHOTOS.0, number / PHOTOS.0);
    Placement::new(0.3 + column as f64 * APART.0, 0.4 + row as f64 * APART.1, 1.8, 1.2)
}

/// A page with every photo, a third of them with a shadow and some cut by a shape that keeps all.
fn page() -> Page {
    let mut page = Page::new(Size::new(11.0, 8.5));
    page.background = Paper::Solid(PAGE);
    for number in 0..PHOTOS.0 * PHOTOS.1 {
        let id = page.add(ItemKind::Photo { source: photo_name(number) }, place(number));
        let mut look = PictureLook::default();
        look.shadow = Shadow { enabled: number % 3 == 0, ..look.shadow };
        look.shape = (number % 4 == 1).then(|| Mask { source: "shape.png".into(), invert: false });
        page.set_look(id, look).unwrap();
    }
    page
}

/// A scrapbook with an empty page and then the one with the photos, in a file in the folder.
fn scrapbook(folder: &Path) -> PathBuf {
    let mut project = Editor::new(Page::new(Size::new(11.0, 8.5)), Extras::none()).as_project();
    let photos = Editor::new(page(), Extras::none()).as_project();
    project.pages.extend(photos.pages);
    let file = folder.join("Photos.sbm");
    project.save_in(folder).unwrap().write(&file).unwrap();
    file
}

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

/// The editor in a window of this many pixels that is on no screen.
struct Window {
    editor: Editor,
    ctx: Context,
    card: RenderState,
    size: (u32, u32),
    time: f64,
}

impl Window {
    fn new(card: RenderState, size: (u32, u32)) -> Window {
        let mut editor = Editor::new(Page::new(Size::new(11.0, 8.5)), Extras::none());
        editor.attach_gpu(&card).unwrap();
        editor.fit_all();
        let mut window = Window { editor, ctx: Context::default(), card, size, time: 0.0 };
        for _ in 0..5 {
            window.frame(|_| {});
        }
        window
    }

    /// Show this editor's page in the window, at Fit All as the app does, and draw the next frame.
    fn open(&mut self, other: Editor) -> Duration {
        self.frame(|editor| {
            editor.show_instead(other);
            editor.fit_all();
        })
    }

    /// Do this and draw the next frame, the graphics card's part too. Gives back how long it took.
    fn frame(&mut self, before: impl FnOnce(&mut Editor)) -> Duration {
        self.time += 1.0 / 60.0;
        let viewport =
            ViewportInfo { native_pixels_per_point: Some(1.0), ..ViewportInfo::default() };
        let size = vec2(self.size.0 as f32, self.size.1 as f32);
        let input = RawInput {
            viewports: [(ViewportId::ROOT, viewport)].into_iter().collect(),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.time),
            ..RawInput::default()
        };
        let began = Instant::now();
        before(&mut self.editor);
        let editor = &mut self.editor;
        let mut output = self.ctx.run_ui(input, |ui| {
            CentralPanel::default().frame(Frame::NONE).show(ui, |ui| editor.ui(ui));
        });
        // Only the page is looked at.
        output.textures_delta.clear();
        self.card.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        began.elapsed()
    }

    /// The page as the window has it.
    fn shown(&self) -> RgbaImage {
        self.editor.page_on_screen().unwrap().unwrap()
    }

    /// Which photos the page in the window shows; the others must be a light grey stand-in.
    fn photos_shown(&self) -> Vec<bool> {
        let shown = self.shown();
        let scale = f64::from(shown.width()) / 11.0;
        let look = |number| {
            let (x, y) = place(number).centre();
            let [r, g, b, _] = shown.get_pixel((x * scale) as u32, (y * scale) as u32).0;
            if near([r, g, b], colour(number)) {
                return true;
            }
            let light = r > 200 && r.abs_diff(g) < 12 && g.abs_diff(b) < 12;
            assert!(light, "photo {number} is neither there nor a stand-in: {r} {g} {b}");
            false
        };
        (0..PHOTOS.0 * PHOTOS.1).map(look).collect()
    }

    /// Draw a frame whenever one is asked for, until the page waits for nothing more. Gives back how
    /// long each took.
    fn until_loaded(&mut self) -> Vec<Duration> {
        let (began, mut frames) = (Instant::now(), Vec::new());
        while self.editor.page_loads() {
            assert!(began.elapsed() < LONG, "the photos never came");
            if self.ctx.has_requested_repaint() {
                frames.push(self.frame(|_| {}));
            } else {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        frames
    }
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    (0..3).all(|c| a[c].abs_diff(b[c]) <= 14)
}

/// The page drawn as an export draws it, with a copy of the editor's pictures.
fn export(editor: &Editor, card: &RenderState) -> RgbaImage {
    let mut gpu = Gpu::new(card.device.clone(), card.queue.clone()).unwrap();
    let mut images: Images = editor.images.clone();
    render_page(&mut gpu, &editor.page, &mut images, 40.0).unwrap()
}

fn assert_has_all(exported: &RgbaImage) {
    for number in 0..PHOTOS.0 * PHOTOS.1 {
        let (x, y) = place(number).centre();
        let [r, g, b, _] = exported.get_pixel((x * 40.0) as u32, (y * 40.0) as u32).0;
        assert!(
            near([r, g, b], colour(number)),
            "photo {number} is not in the export: {r} {g} {b}"
        );
    }
}

/// The largest difference of a colour between two drawings of a page.
fn apart(a: &RgbaImage, b: &RgbaImage) -> u8 {
    assert_eq!(a.dimensions(), b.dimensions());
    a.as_raw().iter().zip(b.as_raw()).map(|(a, b)| a.abs_diff(*b)).max().unwrap()
}

#[test]
fn photos_appear_when_they_are_read_and_an_export_has_them_all_at_once() {
    let Some(card) = card() else { return };
    let file = scrapbook(&folder("small", (1500, 1000)));
    let mut window = Window::new(card.clone(), (1100, 900));
    window.open(Editor::open(&file, Extras::none()).unwrap());
    window.until_loaded();
    window.frame(|editor| assert!(editor.show_page(1)));
    assert_eq!(window.photos_shown(), [false; PHOTOS.0 * PHOTOS.1], "the frame waited for photos");
    assert!(window.editor.page_loads());
    assert_has_all(&export(&window.editor, &card));
    // A thumbnail is drawn with the editor's own pictures, those on their way too.
    let thumbnail = window.editor.page_picture(1, 440).unwrap().unwrap();
    assert_has_all(&thumbnail);
    // Nobody touches the window: it is drawn again because photos are there.
    window.until_loaded();
    assert_eq!(window.photos_shown(), [true; PHOTOS.0 * PHOTOS.1]);
    let loaded = window.shown();

    // As the page looks when nothing had to be waited for: all is there already.
    window.frame(|editor| editor.zoom_to(130.0));
    window.frame(|editor| editor.fit_all());
    window.frame(|_| {});
    assert!(!window.editor.page_loads());
    assert!(apart(&loaded, &window.shown()) <= 1, "the loaded page is not the page");

    // Away and back, where the zoom has the photos bigger than their halves.
    window.frame(|editor| editor.zoom_to(300.0));
    // Sharp a moment after the zoom.
    window.until_loaded();
    let near_by = window.shown();
    window.frame(|editor| assert!(editor.show_page(0)));
    window.until_loaded();
    window.frame(|editor| assert!(editor.show_page(1)));
    window.until_loaded();
    assert!(apart(&near_by, &window.shown()) <= 1, "the page is another one when shown again");
}

/// A photo that is not there keeps its placeholder, and the page comes to rest.
#[test]
fn a_page_with_a_missing_and_a_broken_photo_comes_to_rest() {
    let Some(card) = card() else { return };
    let folder = folder("broken", (300, 200));
    fs::write(folder.join("Resources").join(photo_name(1)), "no picture").unwrap();
    fs::remove_file(folder.join("Resources").join(photo_name(2))).unwrap();
    let mut editor = Editor::new(page(), Extras::none());
    editor.images.add_project(&folder);
    let mut window = Window::new(card, (1100, 900));
    window.open(editor);
    window.until_loaded();
    let shown = window.shown();
    let scale = f64::from(shown.width()) / 11.0;
    let at = |number| {
        let (x, y) = place(number).centre();
        let [r, g, b, _] = shown.get_pixel((x * scale) as u32, (y * scale) as u32).0;
        [r, g, b]
    };
    let [r, g, b, _] = openscrap::page_render::PLACEHOLDER;
    assert_eq!([at(1), at(2)], [[r, g, b]; 2]);
    assert!(near(at(3), colour(3)));
    fs::remove_file(folder.join("Resources").join(photo_name(1))).unwrap();
}

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

/// Opening the page, changing to it, and coming back to it: no frame is longer than a screen's own at
/// 60 a second.
#[test]
#[ignore = "a measurement, for a machine with a graphics card and in release"]
fn no_frame_is_long_while_big_photos_load() {
    let card = card().expect("a graphics card");
    let folder = folder("big", (6000, 4000));
    let file = scrapbook(&folder);
    let mut window = Window::new(card.clone(), (3840, 2160));
    let (mut slow, mut slow_near) = (Vec::new(), None);
    let mut report = |window: &mut Window, what: &str, first: Duration| {
        let began = Instant::now();
        let mut frames = window.until_loaded();
        let all = first + began.elapsed();
        assert_eq!(window.photos_shown(), [true; PHOTOS.0 * PHOTOS.1]);
        frames.push(first);
        frames.sort();
        let slowest = *frames.last().unwrap();
        println!(
            "{what}: first frame {:.1} ms, {} frames, middle {:.1} ms, slowest {:.1} ms, all photos after {:.0} ms",
            ms(first),
            frames.len(),
            ms(frames[frames.len() / 2]),
            ms(slowest),
            ms(all),
        );
        if ms(slowest) >= 16.0 {
            slow.push(format!("{what}: {:.1} ms", ms(slowest)));
        }
    };
    println!("Load: {}", fs::read_to_string("/proc/loadavg").unwrap_or_default().trim());

    let mut lone = Editor::new(page(), Extras::none());
    lone.images.add_project(&folder);
    let first = window.open(lone);
    let exported = export(&window.editor, &card);
    assert_has_all(&exported);
    report(&mut window, "Open the page", first);

    // Closes the page with the photos, too.
    let opened = Editor::open(&file, Extras::none()).unwrap();
    let first = window.open(opened);
    println!("Open another scrapbook in its place: {:.1} ms", ms(first));
    assert!(ms(first) < 16.0, "closing the page took too long: {:.1} ms", ms(first));
    window.until_loaded();
    take_step_times();
    let first = window.frame(|editor| assert!(editor.show_page(1)));
    let times = take_step_times();
    println!("Reading in the first frame: {:.1} ms", ms(times.of(Step::Read)));
    report(&mut window, "Change to the page", first);

    for zoom in [None, Some(300.0)] {
        if let Some(percent) = zoom {
            window.frame(|editor| editor.zoom_to(percent));
        }
        window.frame(|editor| assert!(editor.show_page(0)));
        window.until_loaded();
        // Long enough for the page's pictures to be let go.
        for _ in 0..20 {
            window.frame(|_| {});
        }
        let first = window.frame(|editor| assert!(editor.show_page(1)));
        if zoom.is_none() {
            report(&mut window, "Come back to the page", first);
            continue;
        }
        let mut frames = window.until_loaded();
        frames.push(first);
        let slowest = ms(*frames.iter().max().unwrap());
        println!(
            "Come back to the page at 300 %: {} frames, slowest {slowest:.1} ms",
            frames.len()
        );
        if slowest >= 16.0 {
            slow_near = Some(format!("Come back to the page at 300 %: {slowest:.1} ms"));
        }
    }
    slow.extend(slow_near);
    assert!(slow.is_empty(), "the slowest frame took too long: {slow:?}");
}
