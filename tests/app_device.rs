//! Which graphics adapters are asked for their own limits, so the page renderer can draw pictures
//! on them (F85). The rest get egui's default, and stand-ins on OpenGL. And which adapters have
//! Windows draw with DirectX 12 (B78).

use openscrap::app::device::{prefers_directx, wants_own_limits};
use vello::wgpu::{AdapterInfo, Backend, DeviceType, Limits};

fn adapter(backend: Backend, device_type: DeviceType, driver_info: &str) -> AdapterInfo {
    AdapterInfo { driver_info: driver_info.into(), ..AdapterInfo::new(device_type, backend) }
}

fn opengl(version: &str) -> bool {
    wants_own_limits(&adapter(Backend::Gl, DeviceType::Other, version))
}

#[test]
fn opengl_4_3_and_newer_is_asked_for_its_own_limits() {
    assert!(opengl("4.6 (Core Profile) Mesa 26.3.1-arch1.1"));
    assert!(opengl("4.3 (Core Profile) Mesa 26.3.1-arch1.1"));
    assert!(opengl("4.6.0 NVIDIA 580.95.05"));
    assert!(opengl("4.30"));
    assert!(opengl("5.0"));
}

/// 4.2 with extensions reports enough limits, then the page renderer's shaders fail (R22).
#[test]
fn older_opengl_keeps_the_default() {
    assert!(!opengl("4.2 (Core Profile) Mesa 26.3.1-arch1.1"));
    assert!(!opengl("4.1 Metal - 89.3"));
    assert!(!opengl("3.3.0 - Build 31.0.101.2115"));
}

#[test]
fn opengl_es_needs_3_1() {
    assert!(opengl("OpenGL ES 3.2 Mesa 26.3.1"));
    assert!(opengl("OpenGL ES 3.1 v1.r26p0"));
    assert!(!opengl("OpenGL ES 3.0 Mesa 26.3.1"));
}

#[test]
fn a_version_that_cannot_be_read_keeps_the_default() {
    for version in ["", "Mesa", "4", "WebGL 2.0", "OpenGL ES", "OpenGL ES-CM 1.1"] {
        assert!(!opengl(version), "{version:?}");
    }
}

#[test]
fn other_backends_keep_the_default() {
    for backend in [Backend::Vulkan, Backend::Dx12, Backend::Metal] {
        let info = adapter(backend, DeviceType::DiscreteGpu, "4.6 (Core Profile) Mesa 26.3.1");
        assert!(!wants_own_limits(&info), "{backend:?}");
    }
}

/// Its window would be black for about 8 s on a first start.
#[test]
fn software_opengl_keeps_the_default() {
    let info = adapter(Backend::Gl, DeviceType::Cpu, "4.5 (Core Profile) Mesa 26.3.1");
    assert!(!wants_own_limits(&info));
}

#[test]
fn windows_draws_with_directx_12_on_a_card_that_has_it() {
    for device_type in [DeviceType::IntegratedGpu, DeviceType::DiscreteGpu] {
        let info = adapter(Backend::Dx12, device_type, "31.0.101.2145");
        assert!(prefers_directx(&info, &Limits::default()), "{device_type:?}");
    }
}

/// A computer with only these must still open the window, so wgpu chooses there as before.
#[test]
fn without_such_a_card_the_choice_stays_open() {
    let software = adapter(Backend::Dx12, DeviceType::Cpu, "10.0.26100.32230");
    assert!(!prefers_directx(&software, &Limits::default()));
    let small = adapter(Backend::Dx12, DeviceType::IntegratedGpu, "20.19.15.4531");
    assert!(!prefers_directx(&small, &Limits::downlevel_defaults()));
    let vulkan = adapter(Backend::Vulkan, DeviceType::IntegratedGpu, "31.0.101.2145");
    assert!(!prefers_directx(&vulkan, &Limits::default()));
}
