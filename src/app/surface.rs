//! Setting the App window up on the graphics card: at the start, and each time its size changes. egui
//! does that, and wgpu fails when another thread hands the card work at that moment, as the page
//! renderer does. By itself that error ends the app. Here it does not: the window is set up again
//! before it is drawn, and has the card alone meanwhile. See `research/gui-stack.md`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use eframe::Frame;
use eframe::egui_wgpu::{SurfaceConfig, WgpuConfiguration};
use eframe::wgpu::wgc::present::ConfigureSurfaceError;
use eframe::wgpu::{CurrentSurfaceTexture, Device, Error};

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
    /// Have egui tell of a window the system took away.
    pub fn listen(&self, configuration: &mut WgpuConfiguration) {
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
    pub fn outlive(&self, device: &Device, ctx: &egui::Context) {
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
    pub fn begin_frame(&self) {
        share_card();
    }

    /// All of the frame but egui's part is drawn. When the window must be set up again, egui does so
    /// before it draws. Returns whether it must.
    pub fn end_frame(&self, ctx: &egui::Context, frame: &mut Frame) -> bool {
        let failed = self.failed.swap(false, Ordering::SeqCst);
        let lost = self.lost.swap(false, Ordering::SeqCst);
        if failed && let Some(config) = frame.wgpu_surface_config() {
            frame.set_wgpu_surface_config(same_again(config));
        }
        if failed || lost {
            have_card_alone(LONGEST);
            // The others go on with the next frame.
            ctx.request_repaint();
        }
        failed || lost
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
