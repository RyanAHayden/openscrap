//! R23: how long each part of each frame takes when a photo is picked for an empty photo frame.
//! A measuring tool, not a test of the gate. To run it, copy it to `tests/` and:
//! `cargo test --release --test zz_r23_timing -- --nocapture`
//! `R23_PHOTO=6000x4000` picks the photo's size, `R23_ADAPTER=cpu` draws with the software renderer.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::{egui_wgpu, egui_wgpu::wgpu};
use egui::{Modifiers, PointerButton, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size};

/// The times of one frame's upload and drawing, in ms.
#[derive(Default, Clone, Copy)]
struct Parts {
    upload: f64,
    tessellate: f64,
    buffers: f64,
    submit: f64,
    wait: f64,
}

struct Timed {
    state: egui_wgpu::RenderState,
    parts: Arc<Mutex<Parts>>,
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

/// Milliseconds on the clock the temporary lines in the product code use too.
fn now() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() % 1_000_000
}

impl egui_kittest::TestRenderer for Timed {
    fn handle_delta(&mut self, delta: &mut egui::TexturesDelta) {
        let began = Instant::now();
        let mut renderer = self.state.renderer.write();
        for (id, images) in delta.set.drain() {
            for image in images {
                renderer.update_texture(&self.state.device, &self.state.queue, id, &image);
            }
        }
        for id in delta.free.drain() {
            renderer.free_texture(&id);
        }
        self.parts.lock().unwrap().upload += ms(began);
    }

    fn render(
        &mut self,
        ctx: &egui::Context,
        output: &egui::FullOutput,
    ) -> Result<image::RgbaImage, String> {
        let (device, queue) = (&self.state.device, &self.state.queue);
        let size = ctx.content_rect().size() * ctx.pixels_per_point();
        let screen = egui_wgpu::ScreenDescriptor {
            pixels_per_point: ctx.pixels_per_point(),
            size_in_pixels: [size.x.round() as u32, size.y.round() as u32],
        };
        let began = Instant::now();
        let shapes = ctx.tessellate(output.shapes.clone(), ctx.pixels_per_point());
        let tessellate = ms(began);

        let began = Instant::now();
        let mut renderer = self.state.renderer.write();
        let mut encoder = device.create_command_encoder(&Default::default());
        let user = renderer.update_buffers(device, queue, &mut encoder, &shapes, &screen);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: screen.size_in_pixels[0],
                height: screen.size_in_pixels[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.state.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations::default(),
                        depth_slice: None,
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            renderer.render(&mut pass, &shapes, &screen);
        }
        let buffers = ms(began);
        let began = Instant::now();
        let sent = queue.submit(user.into_iter().chain([encoder.finish()]));
        let submit = ms(began);
        let began = Instant::now();
        device
            .poll(wgpu::PollType::Wait { submission_index: Some(sent), timeout: None })
            .map_err(|why| why.to_string())?;
        let wait = ms(began);
        let mut parts = self.parts.lock().unwrap();
        (parts.tessellate, parts.buffers) = (tessellate, buffers);
        (parts.submit, parts.wait) = (submit, wait);
        Ok(image::RgbaImage::new(1, 1))
    }
}

fn graphics() -> egui_wgpu::RenderState {
    let mut setup = egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    let software = std::env::var("R23_ADAPTER").is_ok_and(|name| name == "cpu");
    setup.native_adapter_selector = Some(Arc::new(move |adapters, _| {
        for a in adapters {
            println!("adapter there: {:?}", a.get_info());
        }
        let rank = |a: &&wgpu::Adapter| {
            let info = a.get_info();
            let cpu = info.device_type == wgpu::DeviceType::Cpu;
            // On Windows the software renderer is DirectX 12's (WARP), not another one installed.
            let dx12 = cfg!(windows) && info.backend != wgpu::Backend::Dx12;
            let gl = info.backend == wgpu::Backend::Gl;
            (dx12, gl, cpu != software)
        };
        let chosen = adapters.iter().min_by_key(rank).ok_or("no adapter")?;
        println!("adapter used: {:?}", chosen.get_info());
        Ok(chosen.clone())
    }));
    egui_kittest::wgpu::create_render_state(
        egui_wgpu::WgpuSetup::CreateNew(setup),
        egui_wgpu::RendererOptions::PREDICTABLE,
    )
}

struct Run<'a> {
    h: Harness<'a>,
    parts: Arc<Mutex<Parts>>,
}

impl Run<'_> {
    /// One whole frame: ours, the upload and the drawing. Printed when `say`, or over 30 ms.
    fn frame(&mut self, what: &str, say: bool) -> f64 {
        *self.parts.lock().unwrap() = Parts::default();
        let start = now();
        let began = Instant::now();
        self.h.step();
        let step = ms(began);
        self.h.render().unwrap();
        let whole = ms(began);
        let p = *self.parts.lock().unwrap();
        if say || whole > 30.0 {
            println!(
                "FRAME {what} at {start}: whole {whole:.1}, ours {:.1}, upload {:.1}, drawing {:.1} \
                 (tessellate {:.1}, buffers {:.1}, submit {:.1}, wait {:.1})",
                step - p.upload,
                p.upload,
                whole - step,
                p.tessellate,
                p.buffers,
                p.submit,
                p.wait,
            );
        }
        whole
    }

    fn idle(&mut self, what: &str, time: Duration) {
        let until = Instant::now() + time;
        let mut frames = 0;
        let mut longest = 0.0f64;
        while Instant::now() < until {
            frames += 1;
            longest = longest.max(self.frame(&format!("{what} {frames}"), frames <= 6));
            std::thread::sleep(Duration::from_millis(2));
        }
        println!("{what}: {frames} frames, longest {longest:.1} ms");
    }
}

#[test]
fn time_the_frames() {
    let photo = std::env::var("R23_PHOTO").unwrap_or_else(|_| "1200x800".to_string());
    let (width, height) = photo.split_once('x').unwrap();
    let (width, height): (u32, u32) = (width.parse().unwrap(), height.parse().unwrap());
    let folder = std::env::temp_dir().join(format!("openscrap-r23-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let noise = |x: u32, y: u32| {
        let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
        image::Rgb([200, (mixed >> 27) as u8, 30])
    };
    let file = folder.join("photo.jpg");
    image::RgbImage::from_fn(width, height, noise).save(&file).unwrap();

    let made = graphics();
    let mut page = Page::new(Size::new(8.0, 8.0));
    page.add(ItemKind::Photo { source: String::new() }, Placement::new(1.0, 1.0, 3.0, 3.0));
    let mut app = App::new(Editor::new(page, Extras::none()));
    app.pictures.pictures = Some(folder.clone());
    app.pictures.documents = None;
    app.editor.attach_gpu(&made).unwrap();
    let app = RefCell::new(app);
    let parts = Arc::new(Mutex::new(Parts::default()));
    let renderer = Timed { state: made, parts: parts.clone() };
    let h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_step_dt(1.0 / 60.0)
        .renderer(renderer)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    let mut run = Run { h, parts };
    println!("photo {width}x{height}");
    run.idle("start", Duration::from_secs(3));

    let at = app.borrow().editor.to_screen((2.0, 2.0));
    for pressed in [true, false, true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        run.h.event(egui::Event::PointerMoved(at));
        run.h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        run.frame("double-click", true);
    }
    run.idle("Select Photo", Duration::from_secs(3));
    run.h.get_by_role_and_label(Role::ListBoxOption, "photo.jpg").click();
    run.idle("photo picked", Duration::from_secs(3));
    run.h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
    println!("OK clicked at {}", now());
    run.idle("Adjust to Fit", Duration::from_secs(4));
    assert!(run.h.query_by_label_contains("Please select the area").is_some());
    // Again, now that everything has been made once.
    run.h.query_all_by_role_and_label(Role::Button, "Cancel").last().unwrap().click();
    run.idle("cancelled", Duration::from_secs(2));
    for pressed in [true, false, true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        run.h.event(egui::Event::PointerMoved(at));
        run.h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        run.frame("double-click again", true);
    }
    run.idle("Select Photo again", Duration::from_secs(2));
    run.h.get_by_role_and_label(Role::ListBoxOption, "photo.jpg").click();
    run.idle("photo picked again", Duration::from_secs(2));
    run.h.query_all_by_role_and_label(Role::Button, "OK").last().unwrap().click();
    println!("OK clicked again at {}", now());
    run.idle("Adjust to Fit again", Duration::from_secs(4));
    let _ = std::fs::remove_dir_all(&folder);
}
