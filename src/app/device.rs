//! What the window's graphics device is asked for. egui asks OpenGL for too little for the page
//! renderer: no storage buffers and no compute shaders. And on Windows it takes Vulkan, which crashes
//! on some Intel cards. See `research/gui-stack.md` (OpenGL device limits, DirectX 12 before Vulkan
//! on Windows).

use std::sync::Arc;

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};
use eframe::wgpu::{AdapterInfo, Backend, DeviceDescriptor, DeviceType, Limits};

/// The version in OpenGL's version text, and whether it is OpenGL ES: "4.6 (Core Profile) Mesa
/// 26.3.1" or "OpenGL ES 3.2 Mesa 26.3.1". `None` for a text without one.
fn opengl_version(text: &str) -> Option<(bool, u32, u32)> {
    let (es, text) = match text.strip_prefix("OpenGL ES ") {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let mut numbers = text.split(|c: char| !c.is_ascii_digit());
    Some((es, numbers.next()?.parse().ok()?, numbers.next()?.parse().ok()?))
}

/// Whether to ask this adapter for its own limits, so the page renderer can draw pictures on it.
/// If not, egui's default is asked for.
///
/// Limits alone do not tell: an older OpenGL can report enough through extensions, and then fail
/// on the page renderer's shaders. Software OpenGL could draw the pictures, but the window is
/// black for about 8 s on a first start while its shaders are made.
pub fn wants_own_limits(info: &AdapterInfo) -> bool {
    if info.backend != Backend::Gl || info.device_type == DeviceType::Cpu {
        return false;
    }
    match opengl_version(&info.driver_info) {
        Some((true, major, minor)) => (major, minor) >= (3, 1),
        Some((false, major, minor)) => (major, minor) >= (4, 3),
        None => false,
    }
}

/// Whether Windows is to draw with DirectX 12 alone when it has this adapter: a real graphics card,
/// large enough for what egui asks of it. Without one the choice is wgpu's, which takes Vulkan first.
///
/// Intel's Vulkan driver can crash the program before its window is seen (B78). A crash inside a
/// driver cannot be caught, so Vulkan is not even loaded then.
pub fn prefers_directx(info: &AdapterInfo, limits: &Limits) -> bool {
    info.backend == Backend::Dx12
        && info.device_type != DeviceType::Cpu
        && Limits::default().check_limits(limits)
}

/// Whether this computer has an adapter that [`prefers_directx`].
#[cfg(windows)]
fn has_directx_card() -> bool {
    use eframe::wgpu::{Backends, Instance, InstanceDescriptor};
    let mut wanted = InstanceDescriptor::new_without_display_handle_from_env();
    wanted.backends = Backends::DX12;
    let adapters = pollster::block_on(Instance::new(wanted).enumerate_adapters(Backends::DX12));
    adapters.iter().any(|adapter| prefers_directx(&adapter.get_info(), &adapter.limits()))
}

/// egui's default graphics setup, but with the adapter's own limits where [`wants_own_limits`]
/// says so, and on Windows with DirectX 12 alone where [`prefers_directx`] does and `WGPU_BACKEND`
/// is not set.
pub fn configuration() -> WgpuConfiguration {
    let mut configuration = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut configuration.wgpu_setup {
        #[cfg(windows)]
        if std::env::var_os("WGPU_BACKEND").is_none() && has_directx_card() {
            setup.instance_descriptor.backends = eframe::wgpu::Backends::DX12;
        }
        let default = Arc::clone(&setup.device_descriptor);
        setup.device_descriptor = Arc::new(move |adapter| {
            let descriptor = default(adapter);
            if wants_own_limits(&adapter.get_info()) {
                DeviceDescriptor { required_limits: adapter.limits(), ..descriptor }
            } else {
                descriptor
            }
        });
    }
    configuration
}
