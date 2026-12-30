//! How long the window's frames take while a preview is drawn beside it.

use std::time::{Duration, Instant};

use eframe::egui_wgpu::wgpu;
use egui::{Context, Pos2, RawInput, Rect, vec2};
use vello::Scene;
use vello::kurbo::Affine;
use vello::peniko::{Blob, ImageAlphaType, ImageData, ImageFormat};

use super::PageDrawer;
use crate::editor::Editor;
use crate::features::Extras;
use crate::model::{ItemKind, Page, Paper, Placement, Rgba, Size};
use crate::page_render;

/// Other programs can hold a frame up, not in most of a few tries.
const TRIES: usize = 9;
/// How long a frame may take at 60 a second.
const FRAME: Duration = Duration::from_millis(16);

/// An editor on a graphics card; `None` on a machine without one.
fn editor() -> Option<Editor> {
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            eframe::egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    if made.is_err() {
        assert!(std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none(), "no wgpu adapter");
        eprintln!("skipped: no wgpu adapter on this machine");
    }
    let mut editor = Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none());
    let made = made.ok()?;
    println!("on {}", made.adapter.get_info().name);
    editor.attach_gpu(&made).unwrap();
    Some(editor)
}

/// A red picture on a white page, as a preview is, and where it is looked up: another one each time.
fn preview() -> (Page, page_render::Images) {
    let mut page = Page::new(Size::new(6.0, 6.0));
    page.background = Paper::Solid(Rgba { r: 255, g: 255, b: 255, a: 255 });
    page.add(ItemKind::Photo { source: "red.png".into() }, Placement::new(1.0, 1.0, 4.0, 4.0));
    let red = image::RgbaImage::from_pixel(300, 300, image::Rgba([200, 30, 30, 255]));
    let mut images = page_render::Images::new();
    images.picture_added("red.png", None, page_render::picture_from_rgba(red));
    (page, images)
}

/// Leave no room for other pictures in the window's page renderer.
fn fill(drawer: &PageDrawer) {
    let mut scene = Scene::new();
    for _ in 0..2 {
        // Only their sizes count here, so they have no pixels.
        let picture = ImageData {
            data: Blob::from(Vec::new()),
            format: ImageFormat::Rgba8,
            alpha_type: ImageAlphaType::Alpha,
            width: 8000,
            height: 8000,
        };
        scene.draw_image(&picture, Affine::IDENTITY);
    }
    assert!(!drawer.has_room(&scene));
}

/// A frame of the window whose page changed: how long it took.
fn frame(ctx: &Context, editor: &mut Editor) -> Duration {
    let colour = match editor.page.background {
        Paper::Solid(Rgba { r, .. }) => r.wrapping_add(1),
        _ => 0,
    };
    editor.page.background = Paper::Solid(Rgba { r: colour, g: 90, b: 200, a: 255 });
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 500.0));
    let input = RawInput { screen_rect: Some(screen), ..RawInput::default() };
    let began = Instant::now();
    let mut output = ctx.run_ui(input, |ui| editor.ui(ui));
    let took = began.elapsed();
    // Nothing draws it.
    output.textures_delta.clear();
    took
}

/// Draw a preview on another thread, and frames of a changed page meanwhile: the longest of those,
/// and how long the preview took.
fn longest_frame(ctx: &Context, editor: &mut Editor) -> (Duration, Duration) {
    let (page, mut images) = preview();
    let drawer = editor.page_drawer().unwrap();
    let began = Instant::now();
    let drawing = std::thread::spawn(move || {
        let picture = drawer.preview_of(&page, &mut images, 600);
        (picture, began.elapsed())
    });
    let mut longest = Duration::ZERO;
    while !drawing.is_finished() {
        longest = longest.max(frame(ctx, editor));
        std::thread::sleep(Duration::from_millis(1));
    }
    let (picture, took) = drawing.join().unwrap();
    let picture = picture.unwrap().unwrap();
    assert_eq!(picture.get_pixel(300, 300).0, [200, 30, 30, 255]);
    assert_eq!(picture.get_pixel(20, 20).0, [255, 255, 255, 255]);
    (longest, took)
}

/// The middle one of the longest frames while previews are drawn: with room for their pictures in the
/// window's page renderer, or each with a new one.
fn middle_frame(ctx: &Context, editor: &mut Editor, new: bool) -> Duration {
    let mut frames = Vec::new();
    for _ in 0..TRIES {
        if new {
            let drawer = editor.page_drawer().unwrap();
            fill(&drawer);
            drawer.apart().forget();
        }
        frames.push(longest_frame(ctx, editor));
    }
    println!("new page renderer {new}: longest frame, preview took: {frames:?}");
    frames.sort();
    let middle = frames[TRIES / 2].0;
    println!("new page renderer {new}: middle longest frame {middle:?}");
    middle
}

/// The graphics driver does not make the window wait for a preview's new page renderer, neither where
/// the processor draws.
#[test]
fn a_changed_page_is_not_held_up_by_a_preview() {
    let Some(mut editor) = editor() else { return };
    let ctx = Context::default();
    for _ in 0..20 {
        frame(&ctx, &mut editor);
    }
    let usual = middle_frame(&ctx, &mut editor, false);
    let new = middle_frame(&ctx, &mut editor, true);
    assert!(new < FRAME.max(usual * 2), "{new:?}, with room {usual:?}");
}

/// A preview the window's page renderer has no room for leaves that alone, and the next one is drawn
/// with what the first was.
#[test]
fn a_preview_without_room_is_drawn_on_another_device() {
    let Some(mut editor) = editor() else { return };
    let ctx = Context::default();
    frame(&ctx, &mut editor);
    let drawer = editor.page_drawer().unwrap();
    longest_frame(&ctx, &mut editor);
    assert!(drawer.apart().device().is_none(), "there was room");
    fill(&drawer);
    let before = drawer.renderers();
    longest_frame(&ctx, &mut editor);
    let apart = drawer.apart().device().expect("it was drawn with the window's page renderer");
    assert_eq!(drawer.renderers(), before, "the window's page renderer was replaced");
    let (window, _) = editor.graphics_device().unwrap();
    // OpenGL has no other.
    if window.adapter_info().backend != wgpu::Backend::Gl {
        assert!(apart != window);
    }
    fill(&drawer);
    longest_frame(&ctx, &mut editor);
    assert!(drawer.apart().device() == Some(apart));
}
