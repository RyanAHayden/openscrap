//! The App window is made larger and smaller again and again while another thread draws on the same
//! graphics card. wgpu then fails to set the window up now and then: that must not end the app.
//!
//! It opens a real window, so it runs only with `OPENSCRAP_WINDOW_TESTS=1`: see `docs/SETUP.md`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use openscrap::app::device;
use openscrap::app::surface::Surface;
use openscrap::page_render::Gpu;
use vello::Scene;
use vello::kurbo::{Affine, Rect};
use vello::peniko::{Color, Fill};

const LASTS: Duration = Duration::from_secs(10);

fn main() {
    if std::env::var_os("OPENSCRAP_WINDOW_TESTS").is_none() {
        return println!("skipped: it opens a window (set OPENSCRAP_WINDOW_TESTS=1 to run it)");
    }
    let surface = Surface::default();
    let mut wgpu_options = device::configuration();
    surface.listen(&mut wgpu_options);
    let options = eframe::NativeOptions {
        wgpu_options,
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 400.0]),
        ..Default::default()
    };
    let end = Arc::new(AtomicBool::new(false));
    let told = Arc::clone(&end);
    let mut started = None;
    let (mut frames, mut sizes, mut again) = (0u32, 0u32, 0u32);
    let counted = Arc::new(AtomicBool::new(false));
    let done = Arc::clone(&counted);
    let mut last = egui::Vec2::ZERO;
    let ran = eframe::run_ui_native("resize race", options, move |ui, frame| {
        surface.begin_frame();
        let began = *started.get_or_insert_with(|| {
            let card = frame.wgpu_render_state().expect("a graphics card");
            println!("{:?}", card.adapter.get_info());
            surface.outlive(&card.device, ui.ctx());
            let (device, queue, end) = (card.device.clone(), card.queue.clone(), end.clone());
            std::thread::spawn(move || {
                let mut gpu = Gpu::new(device, queue).unwrap();
                let texture = gpu.texture(64, 64);
                let mut scene = Scene::new();
                let all = Rect::new(0.0, 0.0, 64.0, 64.0);
                scene.fill(Fill::NonZero, Affine::IDENTITY, Color::BLACK, None, &all);
                while !end.load(Ordering::SeqCst) {
                    gpu.render(&scene, &texture).unwrap();
                }
            });
            Instant::now()
        });
        frames += 1;
        let size = ui.ctx().content_rect().size();
        if size != last {
            sizes += 1;
            last = size;
        }
        let step = (frames % 50) as f32 * 4.0;
        let size = egui::vec2(500.0 + step, 300.0 + step);
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        ui.ctx().request_repaint();
        if began.elapsed() > LASTS {
            println!("{frames} frames, {sizes} sizes, set up again {again} times");
            // The error came, so it was outlived.
            done.store(sizes > 20 && again > 0, Ordering::SeqCst);
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        again += u32::from(surface.end_frame(ui.ctx(), frame));
    });
    told.store(true, Ordering::SeqCst);
    ran.unwrap();
    assert!(
        counted.load(Ordering::SeqCst),
        "the window was not resized, or no thread came between"
    );
}
