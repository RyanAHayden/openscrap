//! The system window the app is shown in, and its start: the renderer and what hangs on the window.

use super::App;
#[cfg(not(windows))]
use crate::publish::print::system::Cups as SystemPrinting;
#[cfg(windows)]
use crate::publish::print::system::windows_system::{Windows, WindowsPrinting};

#[cfg(windows)]
type SystemPrinting = WindowsPrinting<Windows>;

/// The text on the system's clipboard, if it can be read.
fn system_clipboard_text() -> Option<String> {
    arboard::Clipboard::new().ok()?.get_text().ok()
}

/// Open the app's window. Returns when it closes.
pub fn run(mut app: App) -> Result<(), String> {
    let surface = super::surface::Surface::default();
    let mut wgpu_options = super::device::configuration();
    surface.listen(&mut wgpu_options);
    let options = eframe::NativeOptions {
        wgpu_options,
        viewport: egui::ViewportBuilder::default()
            .with_title(crate::NAME)
            .with_inner_size([1000.0, 720.0]),
        ..Default::default()
    };
    app.editor.read_system_clipboard_with(system_clipboard_text);
    app.load_user();
    // Only here: an app without its window, as the tests have, never reaches a printer.
    app.printing.use_system(SystemPrinting::default());
    let mut tried_gpu = false;
    eframe::run_ui_native(crate::NAME, options, move |ui, frame| {
        surface.begin_frame();
        let first = !tried_gpu;
        if first {
            tried_gpu = true;
            match frame.wgpu_render_state() {
                Some(rs) => {
                    surface.outlive(&rs.device, ui.ctx());
                    if let Err(e) = app.editor.attach_gpu(rs) {
                        eprintln!("the page renderer cannot start, pictures are not shown: {e}");
                    }
                }
                None => eprintln!("no GPU renderer: pictures are not shown"),
            }
            app.no_pictures = !app.editor.on_gpu();
            app.drops.listen(frame, ui.ctx());
            app.own_file_windows(frame);
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| app.ui(ui));
        if first && let Some(rs) = frame.wgpu_render_state() {
            super::first_frame::wait_until_drawn(&rs.device);
        }
        surface.end_frame(ui.ctx(), frame);
    })
    .map_err(|e| e.to_string())
}
