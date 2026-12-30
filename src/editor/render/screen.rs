//! Painting the page in the window: the part of the stage in view, with the page and the objects on
//! and off it, rendered into the page texture.

use std::sync::TryLockError;
use std::time::Duration;

use eframe::egui_wgpu::wgpu;
use egui::{Color32, Pos2, Rangef, Rect, TextureId, pos2, vec2};
use vello::Scene;
use vello::kurbo::{Affine, Rect as KRect};
use vello::peniko::{Color, Fill};

use super::PageView;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;

impl Editor {
    /// Render the stage in view, of this colour, with the page and its objects into the page texture
    /// when it changed, and paint it. Returns false when there is no GPU, or the render failed (then
    /// egui's painter draws the page instead). Only what is in view is rendered: a whole page at
    /// 400% is bigger than a texture can be. Objects are drawn past the page's edge, the page is not.
    pub(in crate::editor) fn paint_page_texture(
        &mut self,
        painter: &egui::Painter,
        stage: Color32,
    ) -> bool {
        let Some(view) = self.view.clone() else { return false };
        // One texture pixel per screen pixel.
        let ppp = painter.pixels_per_point();
        let pixels_per_inch = f64::from(self.points_per_inch * ppp);
        let page = page_render::pixel_size(&self.page, pixels_per_inch);
        let clip = painter.clip_rect();
        let across = seen(self.origin.x, clip.x_range(), ppp);
        let down = seen(self.origin.y, clip.y_range(), ppp);
        // Squeezed out of view: nothing to draw.
        let (Some((x, width)), Some((y, height))) = (across, down) else { return true };
        let part = Part { pixels_per_inch, corner: (x, y), size: (width, height), stage };
        // A preview is drawn beside the window with the same renderer, which can take long. The
        // window does not wait for that while it shows the same page as before.
        let mut view = match view.try_lock() {
            Ok(view) => view,
            Err(TryLockError::Poisoned(_)) => return false,
            Err(TryLockError::WouldBlock) => {
                let same = |painted: &&Painted| painted.part == part && painted.page == self.page;
                if let Some(painted) = self.painted.as_ref().filter(same) {
                    painted.show(painter, self.origin);
                    // A picture may have come meanwhile.
                    painter.ctx().request_repaint_after(BUSY);
                    return true;
                }
                let Ok(view) = view.lock() else { return false };
                view
            }
        };
        let most = view.gpu.device.limits().max_texture_dimension_2d;
        let size = (width.min(most), height.min(most));
        let stale_size = view.texture.as_ref().is_none_or(|(t, _)| {
            let s = t.size();
            (s.width, s.height) != size
        });
        if stale_size {
            let texture = view.gpu.texture(size.0, size.1);
            let tex_view = texture.create_view(&Default::default());
            let device = view.gpu.device.clone();
            let filter = wgpu::FilterMode::Linear;
            let id = match view.texture.take() {
                Some((_, id)) => {
                    view.egui
                        .write()
                        .update_egui_texture_from_wgpu_texture(&device, &tex_view, filter, id);
                    id
                }
                None => view.egui.write().register_native_texture(&device, &tex_view, filter),
            };
            view.texture = Some((texture, id));
            view.shown = None;
        }
        let corner = (f64::from(x), f64::from(y));
        let in_view = KRect::from_origin_size(corner, (f64::from(size.0), f64::from(size.1)));
        self.refresh_scene(&mut view, painter.ctx(), pixels_per_inch, in_view);
        if view.shown.as_ref() != Some(&part) {
            let PageView { gpu, texture, scene, .. } = &mut *view;
            let (Some((texture, _)), Some(whole)) = (texture.as_ref(), scene.as_ref()) else {
                return false;
            };
            let mut drawing = Scene::new();
            let to_part = Affine::translate((-corner.0, -corner.1));
            // A see-through page is white below, as it is exported.
            let below = KRect::new(0.0, 0.0, f64::from(page.0), f64::from(page.1));
            drawing.fill(Fill::NonZero, to_part, Color::WHITE, None, &below);
            drawing.append(&whole.scene, Some(to_part));
            let [r, g, b, _] = stage.to_array();
            let drawn = gpu.render_over(&drawing, texture, Color::from_rgba8(r, g, b, 255));
            self.images.start_loading();
            if let Err(e) = drawn {
                eprintln!("page render: {e}");
                return false;
            }
            view.drawn_with = Some(view.gpu.renderers());
            view.shown = Some(part.clone());
        }
        let Some((_, id)) = view.texture.as_ref() else { return false };
        let page = match self.painted.take() {
            Some(painted) if painted.page == self.page => painted.page,
            _ => self.page.clone(),
        };
        let painted = Painted { texture: *id, page, part, size };
        painted.show(painter, self.origin);
        self.painted = Some(painted);
        true
    }

    /// Whether what [`Editor::paint_page_texture`] painted last covers all of the stage in view. A
    /// window larger than a texture can be is not covered.
    pub(in crate::editor) fn page_picture_covers_stage(&self) -> bool {
        self.painted.as_ref().is_some_and(|painted| painted.size == painted.part.size)
    }
}

/// How soon to look again whether the page renderer is free.
const BUSY: Duration = Duration::from_millis(10);

/// The part of the stage in view, in the pixels of a page this large, from the page's corner.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Part {
    pub(super) pixels_per_inch: f64,
    corner: (i32, i32),
    size: (u32, u32),
    /// The stage's colour.
    stage: Color32,
}

impl Part {
    /// Where in this part a page this large is, as far as it is in view: its left and top, and its
    /// width and height.
    pub(super) fn of_page(&self, page: (u32, u32)) -> (u32, u32, u32, u32) {
        let along = |corner: i32, size: u32, page: u32| {
            let from = i64::from(corner).clamp(0, i64::from(page));
            let to = (i64::from(corner) + i64::from(size)).clamp(from, i64::from(page));
            // Both are in the part, or nothing is.
            ((from - i64::from(corner)).max(0) as u32, (to - from) as u32)
        };
        let (x, width) = along(self.corner.0, self.size.0, page.0);
        let (y, height) = along(self.corner.1, self.size.1, page.1);
        (x, y, width, height)
    }
}

/// What the window shows of the page: a texture of egui's, and what is in it.
#[derive(Debug, Clone)]
pub(in crate::editor) struct Painted {
    texture: TextureId,
    page: Page,
    part: Part,
    /// The texture's size: the part's, or the most a texture can have.
    size: (u32, u32),
}

impl Painted {
    pub(super) fn texture(&self) -> TextureId {
        self.texture
    }

    /// Whether this page is what it shows.
    pub(super) fn is_of(&self, page: &Page) -> bool {
        self.page == *page
    }

    /// Where a point of the page (inches) is in the texture, which counts as 1 by 1.
    pub(super) fn place_in_texture(&self, (x, y): (f64, f64)) -> Pos2 {
        let along = |at: f64, corner: i32, size: u32| {
            ((at * self.part.pixels_per_inch - f64::from(corner)) / f64::from(size)) as f32
        };
        pos2(along(x, self.part.corner.0, self.size.0), along(y, self.part.corner.1, self.size.1))
    }

    /// Paint it, with the page's corner there.
    fn show(&self, painter: &egui::Painter, origin: Pos2) {
        let ppp = painter.pixels_per_point();
        let corner = vec2(self.part.corner.0 as f32, self.part.corner.1 as f32) / ppp;
        let size = vec2(self.size.0 as f32, self.size.1 as f32) / ppp;
        let rect = Rect::from_min_size(origin + corner, size);
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(self.texture, rect, uv, Color32::WHITE);
    }
}

/// The part of the stage in view along one axis: its first pixel, counted from the page's corner at
/// `origin` (points), and how many there are, or `None` when no pixel is.
fn seen(origin: f32, clip: Rangef, pixels_per_point: f32) -> Option<(i32, u32)> {
    let origin = (origin * pixels_per_point).round();
    let from = ((clip.min * pixels_per_point).floor() - origin) as i32;
    let to = ((clip.max * pixels_per_point).ceil() - origin) as i32;
    (from < to).then(|| (from, to.abs_diff(from)))
}

#[cfg(test)]
mod tests {
    use std::sync::{PoisonError, mpsc};
    use std::time::Instant;

    use egui::{Context, RawInput, Shape};

    use super::*;
    use crate::features::Extras;
    use crate::model::{ItemKind, Paper, Placement, Rgba, Size};

    /// How long another thread has the page renderer.
    const HELD: Duration = Duration::from_millis(400);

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
        let mut page = Page::new(Size::new(8.0, 8.0));
        let kind = ItemKind::Paper { paper: Paper::Solid(Rgba { r: 200, g: 30, b: 30, a: 255 }) };
        page.add(kind, Placement::new(1.0, 1.0, 3.0, 3.0));
        let mut editor = Editor::new(page, Extras::none());
        editor.attach_gpu(&made.ok()?).unwrap();
        Some(editor)
    }

    /// One frame of the window: how long it took, and where it shows which textures.
    fn frame(ctx: &Context, editor: &mut Editor) -> (Duration, Vec<Shape>) {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 500.0));
        let input = RawInput { screen_rect: Some(screen), ..RawInput::default() };
        let began = Instant::now();
        let mut output = ctx.run_ui(input, |ui| editor.ui(ui));
        let took = began.elapsed();
        // Nothing draws it.
        output.textures_delta.clear();
        let page = editor.painted.as_ref().map(|painted| painted.texture);
        let shapes = output.shapes.into_iter().map(|shape| shape.shape);
        (took, shapes.filter(|s| page.is_some() && Some(s.texture_id()) == page).collect())
    }

    /// Do this while another thread has the page renderer, as one that draws a preview does.
    fn while_busy<T>(editor: &mut Editor, act: impl FnOnce(&mut Editor) -> T) -> T {
        let view = editor.view.clone().unwrap();
        let (tell, held) = mpsc::channel();
        let other = std::thread::spawn(move || {
            let _held = view.lock().unwrap_or_else(PoisonError::into_inner);
            tell.send(()).unwrap();
            std::thread::sleep(HELD);
        });
        held.recv().unwrap();
        let done = act(editor);
        other.join().unwrap();
        done
    }

    /// The window does not stand still while a preview is drawn: it shows the page as it was.
    #[test]
    fn the_window_does_not_wait_for_a_busy_page_renderer() {
        let Some(mut editor) = editor() else { return };
        let ctx = Context::default();
        for _ in 0..3 {
            frame(&ctx, &mut editor);
        }
        let (_, before) = frame(&ctx, &mut editor);
        assert_eq!(before.len(), 1, "the page is not shown");
        let (took, during) = while_busy(&mut editor, |editor| frame(&ctx, editor));
        assert!(took < HELD / 2, "the frame took {took:?}");
        assert_eq!(during, before);
    }

    /// A duplicate looks the same as the page before: it is drawn as another page nevertheless, so that
    /// room for its pictures is seen to once and not at every frame.
    #[test]
    fn another_page_that_looks_the_same_is_drawn_anew() {
        let Some(mut editor) = editor() else { return };
        for at in 0..12 {
            let kind = ItemKind::Photo { source: format!("missing-{at}.jpg") };
            editor.page.add(kind, Placement::new(1.0, 1.0, 2.0, 2.0));
        }
        let ctx = Context::default();
        for _ in 0..3 {
            frame(&ctx, &mut editor);
        }
        editor.images.another_page();
        assert!(editor.images.is_new_page());
        frame(&ctx, &mut editor);
        assert!(!editor.images.is_new_page());
        let began = Instant::now();
        while editor.page_loads() {
            assert!(began.elapsed() < Duration::from_secs(60), "it waits for ever");
            frame(&ctx, &mut editor);
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// A page that was changed is never shown as it was before.
    #[test]
    fn a_changed_page_is_drawn_anew_after_the_wait() {
        let Some(mut editor) = editor() else { return };
        let ctx = Context::default();
        for _ in 0..3 {
            frame(&ctx, &mut editor);
        }
        let old = editor.page_on_screen().unwrap().unwrap();
        editor.page.background = Paper::Solid(Rgba { r: 20, g: 90, b: 200, a: 255 });
        while_busy(&mut editor, |editor| frame(&ctx, editor));
        assert!(editor.page_on_screen().unwrap().unwrap() != old);
        assert!(editor.painted.as_ref().is_some_and(|painted| painted.page == editor.page));
    }
}
