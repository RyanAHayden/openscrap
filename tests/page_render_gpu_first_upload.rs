//! The first time pictures go to the graphics card or come back from it, the driver makes shaders of
//! its own, and locks its saved-shader files on disk for that. Another program can have them locked,
//! or the disk can be slow. All that is done by the window's first frame, before the window is seen:
//! no frame after it waits. Alone in this file, as the driver is told where its files are before it
//! starts. Only Mesa's drivers have such files; with another this checks no more than that all is drawn.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use eframe::egui_wgpu::{RenderState, RendererOptions, ScreenDescriptor};
use egui::{CentralPanel, Context, Frame, Pos2, RawInput, Rect, vec2};
use image::{Rgba, RgbaImage};
use openscrap::app::{App, device};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, PictureLook, Placement, Shadow, Size, TextItem};
use openscrap::page_render::picture_from_rgba;
use vello::wgpu;

/// Set in the process this test starts: the driver's own folder of saved shaders, empty.
const FOLDER: &str = "OPENSCRAP_TEST_EMPTY_SHADER_FOLDER";
/// Another program has the driver's files until all is drawn, or as long as this: a frame that waits
/// for them at all waits for the rest of it.
const HELD: Duration = Duration::from_secs(30);
const WINDOW: (u32, u32) = (900, 700);

#[test]
fn nothing_waits_for_the_drivers_files_after_the_first_frame() {
    if let Some(folder) = std::env::var_os(FOLDER) {
        return first_pictures(Path::new(&folder));
    }
    let folder =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("first-upload-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let made = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "nothing_waits_for_the_drivers_files_after_the_first_frame",
            "--nocapture",
        ])
        .env(FOLDER, &folder)
        .env("MESA_SHADER_CACHE_DIR", &folder)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&folder);
    let said = String::from_utf8_lossy(&made.stdout);
    let problem = String::from_utf8_lossy(&made.stderr);
    println!("{said}{problem}");
    assert!(made.status.success(), "{said}{problem}");
}

/// Start as the app does, with an empty page, and have pictures come to the page while another program
/// has the driver's files.
fn first_pictures(folder: &Path) {
    let Some(card) = card() else { return };
    let mut window = Window::new(card);
    // The app's window is not on the screen before its first frame is drawn.
    window.app.editor.attach_gpu(&window.card).unwrap();
    println!("the first frame took {:?}", window.frame());
    let locked = lock_all(folder);
    println!("{} files of the driver are locked", locked.len());
    let driver = window.card.adapter.get_info().driver;
    assert!(driver != "radv" || !locked.is_empty(), "no files of the driver were found");
    let began = Instant::now();
    let (done, over) = channel::<()>();
    let other = std::thread::spawn(move || {
        let _ = over.recv_timeout(HELD);
        drop(locked);
    });
    let mut longest = Duration::ZERO;
    let time = |what: &str, window: &mut Window, longest: &mut Duration| {
        for _ in 0..5 {
            *longest = (*longest).max(window.frame());
        }
        while window.app.editor.page_loads() {
            assert!(began.elapsed() < Duration::from_secs(60), "{what}: it never comes");
            std::thread::sleep(Duration::from_millis(5));
            *longest = (*longest).max(window.frame());
        }
        println!("{what}: the longest frame so far {longest:?}, at {:?}", began.elapsed());
    };
    window.add_photo("small", 300, [30, 160, 90, 255], false);
    time("a picture", &mut window, &mut longest);
    // The room for pictures on the card gets larger.
    window.add_photo("large", 1600, [160, 30, 90, 255], true);
    time("a large picture with a shadow", &mut window, &mut longest);
    let from = Instant::now();
    window.app.editor.page_picture(0, 200).expect("a graphics card").unwrap();
    println!("a thumbnail took {:?}", from.elapsed());
    longest = longest.max(from.elapsed());
    // How much is copied decides how: a page that fills up goes through many sizes.
    for at in 0..80 {
        window.add_text(at);
        longest = longest.max(window.frame());
    }
    time("many texts", &mut window, &mut longest);
    window.app.editor.zoom_to(200.0);
    time("zoomed", &mut window, &mut longest);
    window.app.editor.fit_all();
    time("back", &mut window, &mut longest);
    drop(done);
    other.join().unwrap();
    println!("the driver is {driver}, all took {:?}", began.elapsed());
    assert!(longest < HELD / 3, "a frame or a thumbnail waited for the driver: {longest:?}");
    assert!(began.elapsed() < HELD, "the files were not locked all the time");
    let shown = window.app.editor.page_on_screen().expect("a graphics card").unwrap();
    let middle = shown.get_pixel(shown.width() / 2, shown.height() / 2);
    assert_eq!(middle.0, [160, 30, 90, 255], "the picture is not there");
}

/// The driver's files in this folder, each locked as another program locks them.
fn lock_all(folder: &Path) -> Vec<File> {
    let mut found: Vec<PathBuf> = vec![folder.to_path_buf()];
    let mut locked = Vec::new();
    while let Some(path) = found.pop() {
        if path.is_dir() {
            found.extend(fs::read_dir(path).unwrap().map(|entry| entry.unwrap().path()));
        } else if let Ok(file) = File::open(&path)
            && file.lock().is_ok()
        {
            locked.push(file);
        }
    }
    locked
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

/// The app in a window that is drawn as eframe draws it, but on no screen.
struct Window {
    app: App,
    ctx: Context,
    card: RenderState,
    shown: wgpu::TextureView,
}

impl Window {
    fn new(card: RenderState) -> Window {
        let app = App::new(Editor::new(Page::new(Size::new(8.0, 6.0)), Extras::none()));
        let shown = card.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("window"),
            size: wgpu::Extent3d { width: WINDOW.0, height: WINDOW.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: card.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let shown = shown.create_view(&Default::default());
        Window { app, ctx: Context::default(), card, shown }
    }

    /// A photo of one colour in the middle of the page, this many pixels wide.
    fn add_photo(&mut self, name: &str, side: u32, colour: [u8; 4], shadow: bool) {
        let photo = picture_from_rgba(RgbaImage::from_pixel(side, side, Rgba(colour)));
        self.app.editor.images.picture_added(name, None, photo);
        let kind = ItemKind::Photo { source: name.into() };
        let id = self.app.editor.page.add(kind, Placement::new(2.0, 1.0, 4.0, 4.0));
        let shadow = Shadow { enabled: shadow, ..Shadow::default() };
        self.app
            .editor
            .page
            .set_look(id, PictureLook { shadow, ..PictureLook::default() })
            .unwrap();
    }

    /// A text at the left or right edge of the page, one below the other.
    fn add_text(&mut self, at: usize) {
        let text = TextItem::new("We walked along the beach. ".repeat(1 + at / 8), "", 9.0);
        let (x, y) = ((at % 2) as f64 * 6.2 + 0.1, at as f64 * 0.06);
        self.app.editor.page.add(ItemKind::Text(text), Placement::new(x, y, 1.6, 0.9));
    }

    /// One frame: how long it took.
    fn frame(&mut self) -> Duration {
        let size = vec2(WINDOW.0 as f32, WINDOW.1 as f32);
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            ..RawInput::default()
        };
        let began = Instant::now();
        let app = &mut self.app;
        let mut output = self.ctx.run_ui(input, |ui| {
            CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
                app.ui(ui);
            });
        });
        let RenderState { device, queue, renderer, .. } = &self.card;
        let mut renderer = renderer.write();
        for (id, images) in &output.textures_delta.set {
            for image in images {
                renderer.update_texture(device, queue, *id, image);
            }
        }
        let shapes = self.ctx.tessellate(std::mem::take(&mut output.shapes), 1.0);
        let screen =
            ScreenDescriptor { size_in_pixels: [WINDOW.0, WINDOW.1], pixels_per_point: 1.0 };
        let mut encoder = device.create_command_encoder(&Default::default());
        let more = renderer.update_buffers(device, queue, &mut encoder, &shapes, &screen);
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
            renderer.render(&mut pass.forget_lifetime(), &shapes, &screen);
        }
        queue.submit(more.into_iter().chain([encoder.finish()]));
        for id in &output.textures_delta.free {
            renderer.free_texture(id);
        }
        output.textures_delta.clear();
        began.elapsed()
    }
}
