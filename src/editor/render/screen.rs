//! Painting the page in the window: the part in view, rendered into the page texture.

use std::sync::TryLockError;
use std::time::Duration;

use eframe::egui_wgpu::wgpu;
use egui::{Color32, Pos2, Rangef, Rect, TextureId, pos2, vec2};
use vello::Scene;
use vello::kurbo::{Affine, Rect as KRect};

use super::PageView;
use crate::editor::Editor;
use crate::model::Page;
use crate::page_render;

impl Editor {
    /// Render the part of the page in view into the page texture when it changed, and paint it.
    /// Returns false when there is no GPU, or the render failed (then egui's painter draws the
    /// page instead). Only what is in view is rendered: a whole page at 400% is bigger than a
    /// texture can be.
    pub(in crate::editor) fn paint_page_texture(&mut self, painter: &egui::Painter) -> bool {
        let Some(view) = self.view.clone() else { return false };
        // One texture pixel per screen pixel.
        let ppp = painter.pixels_per_point();
        let pixels_per_inch = f64::from(self.points_per_inch * ppp);
        let page = page_render::pixel_size(&self.page, pixels_per_inch);
        let clip = painter.clip_rect();
        let across = seen(self.origin.x, page.0, clip.x_range(), ppp);
        let down = seen(self.origin.y, page.1, clip.y_range(), ppp);
        // Scrolled or squeezed out of view: nothing to draw.
        let (Some((x, width)), Some((y, height))) = (across, down) else { return true };
        let part = Part { pixels_per_inch, corner: (x, y), size: (width, height) };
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
        if view.shown != Some((x, y)) {
            let PageView { gpu, texture, scene, .. } = &mut *view;
            let (Some((texture, _)), Some(whole)) = (texture.as_ref(), scene.as_ref()) else {
                return false;
            };
            let mut part = Scene::new();
            let to_part = Affine::translate((-f64::from(x), -f64::from(y)));
            part.append(&whole.scene, Some(to_part));
            let drawn = gpu.render(&part, texture);
            self.images.start_loading();
            if let Err(e) = drawn {
                eprintln!("page render: {e}");
                return false;
            }
            view.drawn_with = Some(view.gpu.renderers());
            view.shown = Some((x, y));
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
}

/// How soon to look again whether the page renderer is free.
const BUSY: Duration = Duration::from_millis(10);

/// The part of the page in view, in the pixels of a page this large.
#[derive(Debug, Clone, PartialEq)]
struct Part {
    pixels_per_inch: f64,
    corner: (u32, u32),
    size: (u32, u32),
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
    /// Paint it, with the page's corner there.
    fn show(&self, painter: &egui::Painter, origin: Pos2) {
        let ppp = painter.pixels_per_point();
        let points = |(x, y): (u32, u32)| vec2(x as f32, y as f32) / ppp;
        let rect = Rect::from_min_size(origin + points(self.part.corner), points(self.size));
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(self.texture, rect, uv, Color32::WHITE);
    }
}

/// The part of the page in view along one axis: its first page pixel and how many there are, or
/// `None` when no pixel is. The page starts at `origin` (points) and is `page` pixels long.
fn seen(origin: f32, page: u32, clip: Rangef, pixels_per_point: f32) -> Option<(u32, u32)> {
    let origin = (origin * pixels_per_point).round();
    let from = ((clip.min * pixels_per_point).floor() - origin).max(0.0) as u32;
    let to = (((clip.max * pixels_per_point).ceil() - origin).max(0.0) as u32).min(page);
    (from < to).then(|| (from, to - from))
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
