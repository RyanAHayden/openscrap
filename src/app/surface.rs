//! Setting the App window up on the graphics card: at the start, and each time its size changes. egui
//! does that, and wgpu fails when another thread hands the card work at that moment, as the page
//! renderer does. By itself that error ends the app. Here it does not: the window is set up again
//! before it is drawn, and has the card alone meanwhile. See `research/gui-stack.md`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use eframe::egui_wgpu::{SurfaceConfig, WgpuConfiguration};
use eframe::wgpu::wgc::present::ConfigureSurfaceError;
use eframe::wgpu::{CurrentSurfaceTexture, Device, Error};
use eframe::{Frame, NativeOptions};

use crate::page_render::{have_card_alone, share_card};

/// Others wait for the card no longer than this when the window is not drawn again, as one that is
/// hidden.
const LONGEST: Duration = Duration::from_secs(20);

/// Whether the App window must be set up again.
#[derive(Clone, Default)]
pub struct Surface {
    /// It was not, as another thread came between.
    failed: Arc<AtomicBool>,
    /// The system took it away: egui makes a new one before it draws the next frame.
    lost: Arc<AtomicBool>,
    /// How many times it was set up again.
    again: Arc<AtomicU32>,
}

/// Whether this is wgpu's error for work another thread handed the card meanwhile.
fn came_between(error: &Error) -> bool {
    let Error::Validation { source, .. } = error else { return false };
    let mut cause = source.source();
    while let Some(error) = cause {
        if let Some(error) = error.downcast_ref::<ConfigureSurfaceError>() {
            return matches!(error, ConfigureSurfaceError::GpuWaitTimeout);
        }
        cause = error.source();
    }
    false
}

/// The same settings, written another way: egui sets the window up again only for others. Two frames
/// is what wgpu takes when it is told no number.
fn same_again(config: SurfaceConfig) -> SurfaceConfig {
    let frames = match config.desired_maximum_frame_latency {
        None => Some(2),
        Some(_) => None,
    };
    SurfaceConfig { desired_maximum_frame_latency: frames, ..config }
}

impl Surface {
    /// Open a window that outlives that error, as eframe's `run_ui_native`. Returns when it closes.
    pub fn run_window(
        &self,
        name: &str,
        mut options: NativeOptions,
        mut ui_of_frame: impl FnMut(&mut egui::Ui, &mut Frame) + 'static,
    ) -> eframe::Result {
        self.listen(&mut options.wgpu_options);
        let surface = self.clone();
        let mut first = true;
        eframe::run_ui_native(name, options, move |ui, frame| {
            surface.begin_frame();
            // Before anything else gets to draw with this device.
            if std::mem::take(&mut first)
                && let Some(card) = frame.wgpu_render_state()
            {
                surface.outlive(&card.device, ui.ctx());
            }
            ui_of_frame(ui, frame);
            surface.end_frame(ui.ctx(), frame);
        })
    }

    /// How many times the window was set up again.
    pub fn times_again(&self) -> u32 {
        self.again.load(Ordering::SeqCst)
    }

    /// Have egui tell of a window the system took away.
    fn listen(&self, configuration: &mut WgpuConfiguration) {
        let before = Arc::clone(&configuration.on_surface_status);
        let lost = Arc::clone(&self.lost);
        configuration.on_surface_status = Arc::new(move |status| {
            if matches!(status, CurrentSurfaceTexture::Lost) {
                lost.store(true, Ordering::SeqCst);
            }
            before(status)
        });
    }

    /// Outlive that error on this device. Any other ends the app, as before.
    fn outlive(&self, device: &Device, ctx: &egui::Context) {
        let (failed, ctx) = (Arc::clone(&self.failed), ctx.clone());
        device.on_uncaptured_error(Arc::new(move |error| {
            if !came_between(&error) {
                panic!("wgpu error: {error}\n");
            }
            failed.store(true, Ordering::SeqCst);
            ctx.request_repaint();
        }));
    }

    /// The window's next frame begins: what the last one needed the card alone for is done.
    fn begin_frame(&self) {
        share_card();
    }

    /// All of the frame but egui's part is drawn. When the window must be set up again, egui does so
    /// before it draws.
    fn end_frame(&self, ctx: &egui::Context, frame: &mut Frame) {
        let failed = self.failed.swap(false, Ordering::SeqCst);
        let lost = self.lost.swap(false, Ordering::SeqCst);
        if failed && let Some(config) = frame.wgpu_surface_config() {
            frame.set_wgpu_surface_config(same_again(config));
        }
        if failed || lost {
            self.again.fetch_add(1, Ordering::SeqCst);
            have_card_alone(LONGEST);
            // The others go on with the next frame.
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_settings_are_others_to_egui_each_time() {
        // What the App window has.
        let first = super::super::device::configuration().surface;
        assert_eq!(first.desired_maximum_frame_latency, Some(2));
        let second = same_again(first);
        assert_ne!(first, second);
        assert_eq!(same_again(second), first);
    }
}
