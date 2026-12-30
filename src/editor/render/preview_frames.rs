//! How long the window's frames take while a preview is drawn beside it.

use std::time::{Duration, Instant};

use eframe::egui_wgpu::{RenderState, wgpu};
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
fn editor() -> Option<(Editor, RenderState)> {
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
    Some((editor, made))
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

/// So many pictures of this size.
fn pictures(count: usize, side: u32) -> Scene {
    let mut scene = Scene::new();
    for _ in 0..count {
        // Only their sizes count here, so they have no pixels.
        let picture = ImageData {
            data: Blob::from(Vec::new()),
            format: ImageFormat::Rgba8,
            alpha_type: ImageAlphaType::Alpha,
            width: side,
            height: side,
        };
        scene.draw_image(&picture, Affine::IDENTITY);
    }
    scene
}

/// Leave no room for other pictures in the window's page renderer.
fn fill(drawer: &PageDrawer) {
    assert!(!drawer.has_room(&pictures(2, 8000)));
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
            if let Some(apart) = drawer.apart() {
                apart.forget();
            }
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
/// the processor draws. Only there does it show, and only while the machine has little else to do: a
/// preview with a new page renderer takes long, so more of what others do falls into it.
/// [`a_preview_without_room_is_drawn_on_another_device`] is the check for everywhere.
#[test]
#[ignore = "a measurement, for software Vulkan on a quiet machine"]
fn a_changed_page_is_not_held_up_by_a_preview() {
    let Some((mut editor, _)) = editor() else { return };
    let ctx = Context::default();
    for _ in 0..20 {
        frame(&ctx, &mut editor);
    }
    let usual = middle_frame(&ctx, &mut editor, false);
    let new = middle_frame(&ctx, &mut editor, true);
    assert!(new < FRAME.max(usual * 2), "{new:?}, with room {usual:?}");
}

/// Nor is a preview with room drawn with the window's page renderer where the processor draws: a page
/// that changed meanwhile would wait until it is read back.
#[test]
fn a_preview_with_room_is_drawn_on_another_device() {
    let Some((mut editor, card)) = editor() else { return };
    frame(&Context::default(), &mut editor);
    let drawer = editor.page_drawer().unwrap();
    drawer.draw_apart(&card);
    let (page, mut images) = preview();
    let made = drawer.preview_of(&page, &mut images, 600).unwrap().unwrap();
    assert_eq!(made.get_pixel(300, 300).0, [200, 30, 30, 255]);
    assert!(
        drawer.apart().unwrap().device().is_some(),
        "it was drawn with the window's page renderer"
    );
}

/// A preview the window's page renderer has no room for leaves that alone, and the next one is drawn
/// with what the first was.
#[test]
fn a_preview_without_room_is_drawn_on_another_device() {
    let Some((mut editor, card)) = editor() else { return };
    let ctx = Context::default();
    // Each with a page renderer that has no pictures yet.
    let mut start = || {
        editor.attach_gpu(&card).unwrap();
        frame(&ctx, &mut editor);
        let drawer = editor.page_drawer().unwrap();
        drawer.draw_apart(&card);
        drawer
    };
    let device = |drawer: &PageDrawer| drawer.apart().unwrap().device();
    let drawer = start();
    // Only a narrow strip is left beside this one.
    assert!(drawer.has_room(&pictures(1, 8000)));
    let before = drawer.renderers();
    longest_frame(&ctx, &mut editor);
    let apart = device(&drawer).expect("it was drawn with the window's page renderer");
    assert_eq!(drawer.renderers(), before, "the window's page renderer was replaced");
    assert!(drawer.has_room(&pictures(1, 100)), "the strip is not to be used any more");
    // OpenGL may have no other.
    if card.adapter.get_info().backend != wgpu::Backend::Gl {
        assert!(apart != card.device);
    }
    longest_frame(&ctx, &mut editor);
    assert!(device(&drawer) == Some(apart), "another one was made");
}

/// After a preview without room the graphics card still has the page's pictures: were they to be sent
/// again, the first step of the next drag would hold the window up.
#[test]
fn a_preview_without_room_leaves_the_card_the_pictures_of_the_page() {
    let Some((mut editor, _)) = editor() else { return };
    let blue = image::RgbaImage::from_pixel(300, 300, image::Rgba([30, 30, 200, 255]));
    editor.images.picture_added("blue.png", None, page_render::picture_from_rgba(blue));
    let kind = ItemKind::Photo { source: "blue.png".into() };
    editor.page.add(kind, Placement::new(1.0, 1.0, 4.0, 4.0));
    let ctx = Context::default();
    let drawer = editor.page_drawer().unwrap();
    for _ in 0..5 {
        frame(&ctx, &mut editor);
    }
    assert!(drawer.holds_page());
    fill(&drawer);
    let before = drawer.renderers();
    // The second comes before the window has the next page renderer.
    for _ in 0..2 {
        let (page, mut images) = preview();
        let picture = drawer.picture_of(&page, &mut images, 600).unwrap().unwrap();
        assert_eq!(picture.get_pixel(300, 300).0, [200, 30, 30, 255]);
        assert!(drawer.holds_page(), "the page's pictures must be sent again");
    }
    let began = Instant::now();
    while drawer.renderers() == before {
        assert!(began.elapsed() < Duration::from_secs(60), "the next page renderer does not come");
        frame(&ctx, &mut editor);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(drawer.holds_page());
    assert!(drawer.has_room(&pictures(1, 100)), "it is still full");
}
