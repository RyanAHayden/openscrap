//! A graphics device for previews alone. A graphics driver can make the window wait for its turn while
//! another thread draws on the same device, most of all where the processor draws. Previews are read
//! back anyway, so they need not be on the window's.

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
    /// A page renderer on another device of the same graphics card, or on the window's where there is
    /// no other.
    fn another(&self) -> Result<Gpu, String> {
        // All devices of OpenGL take turns.
        if self.adapter.get_info().backend != wgpu::Backend::Gl {
            let wanted = wgpu::DeviceDescriptor {
                label: Some("openscrap previews"),
                required_features: self.device.features(),
                required_limits: self.device.limits(),
                ..Default::default()
            };
            match pollster::block_on(self.adapter.request_device(&wanted)) {
                Ok((device, queue)) => return Gpu::new(device, queue),
                Err(why) => eprintln!("previews are drawn on the window's graphics device: {why}"),
            }
        }
        Gpu::new(self.device.clone(), self.queue.clone())
    }
}
