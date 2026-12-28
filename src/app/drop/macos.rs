//! Where the pointer is on macOS. winit gives no place with dropped files, and hears nothing of the pointer
//! while they are dragged, so its last known place can be an old one: macOS is asked instead.

use eframe::egui_wgpu::wgpu::rwh::{HasWindowHandle, RawWindowHandle};
use objc2::rc::Retained;
use objc2_app_kit::NSView;

/// The window's content, to ask for the pointer in it.
#[derive(Debug)]
pub(super) struct Pointer(Retained<NSView>);

impl Pointer {
    pub(super) fn of(frame: &eframe::Frame) -> Option<Pointer> {
        let RawWindowHandle::AppKit(handle) = frame.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: the handle is the view of the open window `frame` is of, and it is kept from here on.
        unsafe { Retained::retain(handle.ns_view.as_ptr().cast::<NSView>()) }.map(Pointer)
    }

    /// Where the pointer is now, in points.
    pub(super) fn now(&self, ctx: &egui::Context) -> Option<egui::Pos2> {
        let at = self.0.window()?.mouseLocationOutsideOfEventStream();
        // From the window's bottom-left corner to the view's own: winit's view has it at the top left.
        let at = self.0.convertPoint_fromView(at, None);
        Some(egui::pos2(at.x as f32, at.y as f32) / ctx.zoom_factor())
    }
}
