//! The window is seen as soon as its first frame is handed to the graphics card, and answers nobody
//! until that is drawn. So the page is drawn before: nothing of it is left to do then.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use eframe::egui_wgpu::{RenderState, RendererOptions, ScreenDescriptor};
use egui::{CentralPanel, Context, Frame, Pos2, RawInput, Rect, vec2};
use openscrap::app::{App, device, first_frame};
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};
use vello::wgpu;

const WINDOW: (u32, u32) = (1000, 720);

/// A graphics card, or `None` when this machine has none. Set `OPENSCRAP_REQUIRE_GPU=1` to make that
/// a failure instead of a skip.
fn card() -> Option<RenderState> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let configuration = device::configuration();
    let made = RenderState::create(&configuration, &instance, None, RendererOptions { dithering: std::env::var_os("NODITHER").is_none(), ..Default::default() });
    match pollster::block_on(made) {
        Ok(card) => Some(card),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: no wgpu adapter: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            None
        }
        Err(e) => panic!("{e}"),
    }
}

/// Draw egui's part of a frame off screen, as eframe does, without waiting for it.
fn draw(ctx: &Context, card: &RenderState, window: &wgpu::TextureView, app: &mut App) {
    let size = vec2(WINDOW.0 as f32, WINDOW.1 as f32);
    let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, size));
    let began = Instant::now();
    let mut output = ctx.run_ui(RawInput { screen_rect, ..RawInput::default() }, |ui| {
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| app.ui(ui));
    });
    let drawn = Arc::new(AtomicBool::new(false));
    let told = Arc::clone(&drawn);
    card.queue.on_submitted_work_done(move || told.store(true, Ordering::SeqCst));
    first_frame::wait_until_drawn(&card.device);
    assert!(drawn.load(Ordering::SeqCst), "the page is not drawn yet");
    let page = began.elapsed();

    let mut egui = card.renderer.write();
    for (id, images) in &output.textures_delta.set {
        for image in images {
            egui.update_texture(&card.device, &card.queue, *id, image);
        }
    }
    let shapes = ctx.tessellate(std::mem::take(&mut output.shapes), 1.0);
    let screen = ScreenDescriptor { size_in_pixels: [WINDOW.0, WINDOW.1], pixels_per_point: 1.0 };
    let area = |c: &egui::ClippedPrimitive| -> f32 {
        let egui::epaint::Primitive::Mesh(m) = &c.primitive else { return 0.0 };
        m.indices.chunks(3).map(|t| {
            let [a, b, d] = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize].pos);
            ((b - a).x * (d - a).y - (b - a).y * (d - a).x).abs() / 2.0
        }).sum()
    };
    println!("{} pieces, area {} of {}", shapes.len(), shapes.iter().map(area).sum::<f32>(), WINDOW.0 * WINDOW.1);
    let mut time = |name: String, part: &[egui::ClippedPrimitive]| {
        let began = Instant::now();
    let mut encoder = card.device.create_command_encoder(&Default::default());
    let more = egui.update_buffers(&card.device, &card.queue, &mut encoder, part, &screen);
    let target = wgpu::RenderPassColorAttachment {
        view: window,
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
    egui.render(&mut pass.forget_lifetime(), part, &screen);
    card.queue.submit(more.into_iter().chain([encoder.finish()]));
        first_frame::wait_until_drawn(&card.device);
        println!("  {name}: {:?}", began.elapsed());
    };
    time("all".into(), &shapes);
    time("all again".into(), &shapes);
    time("none".into(), &[]);
    for (at, one) in shapes.iter().enumerate() {
        let egui::epaint::Primitive::Mesh(m) = &one.primitive else { continue };
        time(format!("{at} {:?} {} triangles area {} clip {:?}", m.texture_id, m.indices.len() / 3, area(one), one.clip_rect), std::slice::from_ref(one));
    }
    for id in &output.textures_delta.free {
        egui.free_texture(id);
    }
    output.textures_delta.clear();
    let began = Instant::now();
    first_frame::wait_until_drawn(&card.device);
    println!("the page took {page:?}, the rest of the window {:?}", began.elapsed());
}

#[test]
fn the_first_page_is_drawn_before_the_window_is_seen() {
    let Some(card) = card() else { return };
    let mut app = App::new(Editor::new(Page::new(Size::new(11.0, 8.5)), Extras::none()));
    if let Err(e) = app.editor.attach_gpu(&card) {
        eprintln!("skipped: {e}");
        return;
    }
    let window = card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("window"),
        size: wgpu::Extent3d { width: WINDOW.0, height: WINDOW.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: card.target_format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let window = window.create_view(&Default::default());
    let ctx = Context::default();
    for _ in 0..2 {
        draw(&ctx, &card, &window, &mut app);
    }
}
