//! That the App window does not wait for a text's preview: another thread has the page renderer here
//! for as long as the window needs for its frames, so one that draws the preview itself never ends.

use egui::{Context, Pos2, RawInput};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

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
