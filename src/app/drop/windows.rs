//! Files dropped on the window on Windows. winit tells of them but not where they were let go, though
//! Windows says it: a drop target of our own on the window, in place of winit's.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui_wgpu::wgpu::rwh::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT, POINTL};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL};
use windows::Win32::System::Ole::{
    CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl,
    RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use windows::core::{Ref, Result, implement};

use super::Drop as Files;

/// Take the drops on the window over from winit. The files dropped are put in `told`. Windows keeps the
/// target until winit takes it off the window, as the window closes.
pub(super) fn listen(
    frame: &eframe::Frame,
    ctx: &egui::Context,
    told: Arc<Mutex<VecDeque<Files>>>,
) {
    let Ok(RawWindowHandle::Win32(handle)) = frame.window_handle().map(|handle| handle.as_raw())
    else {
        return;
    };
    let window = HWND(handle.hwnd.get() as *mut _);
    let target: IDropTarget =
        Target { window, ctx: ctx.clone(), told, files: Mutex::default() }.into();
    // SAFETY: `window` is the open window `frame` is of, and this is its thread, on which winit has
    // started OLE to register its own target.
    let registered =
        unsafe { RevokeDragDrop(window).and_then(|()| RegisterDragDrop(window, &target)) };
    if let Err(why) = registered {
        eprintln!("where files are dropped on the window is not heard of: {why}");
    }
}

#[implement(IDropTarget)]
struct Target {
    window: HWND,
    ctx: egui::Context,
    told: Arc<Mutex<VecDeque<Files>>>,
    /// Whether what is dragged over the window is files.
    files: Mutex<bool>,
}

impl Target {
    /// What to tell the other program: files are copied, all else is refused.
    fn effect(&self) -> DROPEFFECT {
        let files = self.files.lock().is_ok_and(|files| *files);
        if files { DROPEFFECT_COPY } else { DROPEFFECT_NONE }
    }

    /// A place on the screen as one in the window, in points.
    fn place(&self, at: &POINTL) -> Option<egui::Pos2> {
        let mut at = POINT { x: at.x, y: at.y };
        // SAFETY: the window is open while things are dropped on it.
        let known = unsafe { ScreenToClient(self.window, &mut at) }.as_bool();
        known.then(|| egui::pos2(at.x as f32, at.y as f32) / self.ctx.pixels_per_point())
    }
}

#[allow(non_snake_case)]
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(
        &self,
        data: Ref<'_, IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        let any = data.as_ref().is_some_and(|data| !files_in(data).is_empty());
        if let Ok(mut files) = self.files.lock() {
            *files = any;
        }
        // SAFETY: OLE gives a place to write the answer to.
        unsafe { *effect = self.effect() };
        Ok(())
    }

    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        // SAFETY: as in `DragEnter`.
        unsafe { *effect = self.effect() };
        Ok(())
    }

    fn DragLeave(&self) -> Result<()> {
        Ok(())
    }

    fn Drop(
        &self,
        data: Ref<'_, IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        at: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        let files = data.as_ref().map(files_in).unwrap_or_default();
        // SAFETY: as in `DragEnter`.
        unsafe { *effect = if files.is_empty() { DROPEFFECT_NONE } else { DROPEFFECT_COPY } };
        if !files.is_empty()
            && let Ok(mut told) = self.told.lock()
        {
            told.push_back(Files { files, at: self.place(at) });
            // The keyboard is the other program's until then, and Enter would not answer the question
            // about the files. Windows may refuse; the mouse still answers.
            // SAFETY: as in `place`.
            let _ = unsafe { SetForegroundWindow(self.window) };
        }
        self.ctx.request_repaint();
        Ok(())
    }
}

/// The files in what is dragged; none when it is something else.
fn files_in(data: &IDataObject) -> Vec<PathBuf> {
    let form = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    // SAFETY: a list of files (CF_HDROP) in global memory is what was asked for, so that is what the
    // medium holds. It is read before it is released, once.
    unsafe {
        let Ok(mut medium) = data.GetData(&form) else { return Vec::new() };
        let list = HDROP(medium.u.hGlobal.0);
        let count = DragQueryFileW(list, u32::MAX, None);
        let files = (0..count)
            .map(|index| {
                // The length is without the closing zero, which is written too.
                let mut name = vec![0; DragQueryFileW(list, index, None) as usize + 1];
                let length = DragQueryFileW(list, index, Some(&mut name)) as usize;
                PathBuf::from(OsString::from_wide(&name[..length]))
            })
            .collect();
        ReleaseStgMedium(&mut medium);
        files
    }
}
