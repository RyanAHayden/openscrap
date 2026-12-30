//! That the App window does not wait for a preview: another thread has the page renderer here
//! for as long as the window needs for its frames, so one that draws the preview itself never ends.

use egui::{Context, Pos2, RawInput};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::super::Properties;
use super::*;
use crate::app::{App, object};
use crate::features::Extras;
use crate::model::TextItem;

/// An editor on a graphics card, with a caption selected; `None` on a machine without one.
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
    let mut page = Page::new(Size::new(8.0, 8.0));
    let text = ItemKind::Text(TextItem::caption("Summer"));
    let text = page.add(text, Placement::new(1.0, 1.0, 6.0, 4.0));
    let mut editor = Editor::new(page, Extras::none());
    editor.attach_gpu(&made.ok()?).unwrap();
    editor.select(vec![text]);
    Some(editor)
}

/// A frame with this text's preview in it.
fn frame(ctx: &Context, editor: &Editor, preview: &Preview, words: &str) {
    let at = Rect::from_min_size(Pos2::ZERO, vec2(500.0, 150.0));
    let input = RawInput { screen_rect: Some(at), ..RawInput::default() };
    let mut output = ctx.run_ui(input, |ui| {
        let size = Size::new(4.0, 1.0);
        let object = Object {
            kind: ItemKind::Text(TextItem::caption(words)),
            look: PictureLook::default(),
            size,
            view: [(0.0, 0.0), (size.width, size.height)],
            resolution: Resolution::default(),
            editor,
        };
        assert!(preview.draw_object(ui, at, object).1, "{words}: the stand-in is shown");
    });
    // Nothing draws it.
    output.textures_delta.clear();
}

/// The words in the preview, and its picture.
fn shown(preview: &Preview) -> Option<(String, egui::TextureId)> {
    let state = preview.state();
    let ((page, ..), texture) = state.shown.as_ref()?;
    let item = page.get(*page.ids().last()?)?;
    let ItemKind::Text(text) = &item.kind else { return None };
    Some((text.text.clone(), texture.as_ref()?.id()))
}

/// Frames until the preview has these words.
fn wait(ctx: &Context, editor: &Editor, preview: &Preview, words: &str) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shown(preview).is_none_or(|(shown, _)| shown != words) {
        assert!(std::time::Instant::now() < until, "the preview never shows {words}");
        std::thread::sleep(std::time::Duration::from_millis(2));
        frame(ctx, editor, preview, words);
    }
}

#[test]
fn text_properties_opens_while_the_page_renderer_is_busy() {
    let Some(editor) = editor() else { return };
    let drawer = editor.page_drawer().unwrap();
    let mut app = App::new(editor);
    let app = std::cell::RefCell::new({
        app.settings = None;
        app
    });
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    assert!(object::PROPERTIES.run(&mut app.borrow_mut()));
    let ((), in_time) = drawer.while_busy(|| h.run_steps(3));
    assert!(h.query_by_label("Preview").is_some(), "no window");
    assert!(in_time, "the App window waited for the page renderer");
}

/// The last picture stays while the next is drawn, words typed meanwhile come at once after it, and
/// what is shown is not drawn again.
#[test]
fn a_texts_preview_follows_what_is_typed_beside_the_window() {
    let Some(editor) = editor() else { return };
    let drawer = editor.page_drawer().unwrap();
    let (ctx, preview) = (Context::default(), Preview::default());
    frame(&ctx, &editor, &preview, "S");
    wait(&ctx, &editor, &preview, "S");
    let first = shown(&preview);
    let (during, in_time) = drawer.while_busy(|| {
        for words in ["Su", "Sum", "Summ"] {
            frame(&ctx, &editor, &preview, words);
        }
        shown(&preview)
    });
    assert!(in_time, "the App window waited for the page renderer");
    assert_eq!(during, first, "the last picture is gone");
    wait(&ctx, &editor, &preview, "Summ");
    let last = shown(&preview);
    for _ in 0..3 {
        frame(&ctx, &editor, &preview, "Summ");
        assert!(!preview.state().busy, "it is drawn again");
    }
    assert_eq!(shown(&preview), last);
}

/// A picture larger than its preview, in one colour.
fn large_picture() -> Picture {
    picture_from_rgba(image::RgbaImage::from_pixel(1800, 1200, image::Rgba([200, 30, 30, 255])))
}

/// The app with an object of this kind selected, and with this picture as "photo".
fn app_with(kind: ItemKind, picture: &Picture) -> Option<App> {
    let mut editor = editor()?;
    let object = editor.page.add(kind, Placement::new(1.0, 1.0, 6.0, 4.0));
    editor.images.picture_added("photo", None, picture.clone());
    editor.select(vec![object]);
    let mut app = App::new(editor);
    app.settings = None;
    Some(app)
}

/// The small copy that is kept of this picture.
fn small_copy(picture: &Picture) -> Option<u64> {
    kept(picture).map(|small| small.data.data.id())
}

/// The second time the small copy is there already, and only the drawing is left to wait for.
#[test]
fn picture_properties_opens_again_while_the_page_renderer_is_busy() {
    let picture = large_picture();
    let Some(app) = app_with(ItemKind::Photo { source: "photo".into() }, &picture) else { return };
    let drawer = app.editor.page_drawer().unwrap();
    let app = std::cell::RefCell::new(app);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    assert!(object::PROPERTIES.run(&mut app.borrow_mut()));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while small_copy(&picture).is_none() {
        assert!(std::time::Instant::now() < until, "no small copy is made");
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.query_by_label("Preview").is_none(), "the window is still open");
    assert!(object::PROPERTIES.run(&mut app.borrow_mut()));
    let ((), in_time) = drawer.while_busy(|| h.run_steps(3));
    assert!(h.query_by_label("Preview").is_some(), "no window");
    assert!(in_time, "the App window waited for the page renderer");
}

/// What the second window's preview was drawn with is the small copy made for the first.
#[test]
fn picture_properties_opened_again_draws_with_the_small_copy_that_was_kept() {
    let picture = large_picture();
    let Some(mut app) = app_with(ItemKind::Photo { source: "photo".into() }, &picture) else {
        return;
    };
    let id = app.editor.picture_selected().unwrap();
    let ctx = Context::default();
    let drawn_with = [(); 2].map(|()| {
        let mut properties = Properties::of_item(&mut app.editor, id).unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            let at = Rect::from_min_size(Pos2::ZERO, vec2(500.0, 150.0));
            let input = RawInput { screen_rect: Some(at), ..RawInput::default() };
            let mut output = ctx.run_ui(input, |ui| {
                super::super::preview(&app, ui, at, &mut properties);
            });
            // Nothing draws it.
            output.textures_delta.clear();
            let mut state = properties.preview.state();
            if matches!(state.shown, Some((_, Some(_)))) && !state.busy {
                break state.images.get(PICTURE).unwrap().data.data.id();
            }
            drop(state);
            assert!(std::time::Instant::now() < until, "the preview never shows the photo");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    });
    let small = small_copy(&picture);
    assert!(small.is_some_and(|small| small != picture.data.data.id()), "no small copy is kept");
    assert_eq!(drawn_with.map(Some), [small; 2], "the small copy was made again");
}

#[test]
fn an_empty_photo_frames_properties_open_while_the_page_renderer_is_busy() {
    let empty = ItemKind::Photo { source: String::new() };
    let Some(app) = app_with(empty, &large_picture()) else { return };
    let drawer = app.editor.page_drawer().unwrap();
    let app = std::cell::RefCell::new(app);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 720.0))
        .with_max_steps(200)
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    assert!(object::PROPERTIES.run(&mut app.borrow_mut()));
    let ((), in_time) = drawer.while_busy(|| h.run_steps(3));
    assert!(h.query_by_label("Preview").is_some(), "no window");
    assert!(in_time, "the App window waited for the page renderer");
}

/// The last picture stays while a slider is dragged, and the slider's last place is drawn next.
#[test]
fn a_photos_preview_follows_a_slider_beside_the_window() {
    let Some(editor) = editor() else { return };
    let drawer = editor.page_drawer().unwrap();
    let (ctx, preview) = (Context::default(), Preview::default());
    preview.use_picture(&large_picture(), None);
    let frame = |opacity: f64| {
        let at = Rect::from_min_size(Pos2::ZERO, vec2(500.0, 150.0));
        let input = RawInput { screen_rect: Some(at), ..RawInput::default() };
        let mut output = ctx.run_ui(input, |ui| {
            let object = Object {
                kind: ItemKind::Photo { source: PICTURE.into() },
                look: PictureLook { opacity, ..PictureLook::default() },
                size: Size::new(3.0, 2.0),
                view: [(0.0, 0.0), (3.0, 2.0)],
                resolution: Resolution::default(),
                editor: &editor,
            };
            assert!(preview.draw_object(ui, at, object).1, "the stand-in is shown");
        });
        // Nothing draws it.
        output.textures_delta.clear();
    };
    let shown = || {
        let state = preview.state();
        let ((page, ..), texture) = state.shown.as_ref()?;
        Some((page.items().last()?.look.opacity, texture.as_ref()?.id()))
    };
    let wait = |opacity: f64| {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while shown().is_none_or(|(shown, _)| shown != opacity) {
            assert!(std::time::Instant::now() < until, "the preview never shows {opacity}");
            frame(opacity);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    wait(1.0);
    let first = shown();
    let (during, in_time) = drawer.while_busy(|| {
        for opacity in [0.9, 0.8, 0.7] {
            frame(opacity);
        }
        shown()
    });
    assert!(in_time, "the App window waited for the page renderer");
    assert_eq!(during, first, "the last picture is gone");
    wait(0.7);
    let last = shown();
    for _ in 0..3 {
        frame(0.7);
        assert!(!preview.state().busy, "it is drawn again");
    }
    assert_eq!(shown(), last);
}
