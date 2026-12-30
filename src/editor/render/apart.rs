//! A graphics device for previews alone, where the processor draws. The graphics driver makes the window
//! wait for its turn there while another thread draws on the same device. Previews are read back
//! anyway, so they need not be on the window's. With a graphics card there is no such wait.

use std::sync::{Arc, Mutex, PoisonError};

use eframe::egui_wgpu::{self, wgpu};

use crate::page_render::Gpu;

/// The page renderer previews are drawn with when the window's has no room for their pictures. It is
/// kept: a new one takes long.
#[derive(Clone)]
pub(super) struct Apart(Arc<Mutex<Option<Gpu>>>, Arc<Window>);

/// What the window draws on.
struct Window {
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Apart {
    /// One where it helps: not with a graphics card, nor with OpenGL, where all devices take turns.
    pub(super) fn where_it_helps(window: &egui_wgpu::RenderState) -> Option<Apart> {
        let info = window.adapter.get_info();
        let helps = info.device_type == wgpu::DeviceType::Cpu && info.backend != wgpu::Backend::Gl;
        helps.then(|| Apart::new(window))
    }

    /// None yet: it is made when the first preview needs it.
    pub(super) fn new(window: &egui_wgpu::RenderState) -> Apart {
        let window = Window {
            adapter: window.adapter.clone(),
            device: window.device.clone(),
            queue: window.queue.clone(),
        };
        Apart(Arc::default(), Arc::new(window))
    }

    /// Draw with it. After an error it is made anew the next time.
    pub(super) fn draw<T>(
        &self,
        draw: impl FnOnce(&mut Gpu) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // Taken out meanwhile, so that one that panicked is not used again.
        let mut gpu = match kept.take() {
            Some(gpu) => gpu,
            None => self.1.another()?,
        };
        let drawn = draw(&mut gpu)?;
        *kept = Some(gpu);
        Ok(drawn)
    }
}

#[cfg(test)]
impl Apart {
    /// Have it made anew the next time.
    pub(super) fn forget(&self) {
        *self.0.lock().unwrap() = None;
    }

    /// The device it draws on, once it is made.
    pub(super) fn device(&self) -> Option<wgpu::Device> {
        self.0.lock().unwrap().as_ref().map(|gpu| gpu.device.clone())
    }
}

impl Window {
    /// A page renderer on another device, or on the window's where there is no other.
    fn another(&self) -> Result<Gpu, String> {
        let wanted = wgpu::DeviceDescriptor {
            label: Some("openscrap previews"),
            required_features: self.device.features(),
            required_limits: self.device.limits(),
            ..Default::default()
        };
        match pollster::block_on(self.adapter.request_device(&wanted)) {
            Ok((device, queue)) => Gpu::new(device, queue),
            Err(why) => {
                eprintln!("previews are drawn on the window's graphics device: {why}");
                Gpu::new(self.device.clone(), self.queue.clone())
            }
        }
    }
}
