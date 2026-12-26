//! A graphics device too small for the page renderer (OpenGL only, as inside Xwayland or on an old
//! machine) is refused with an error, so the editor can open with its plain stand-ins (B12).

use egui::{Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::status_bar::{IDLE, NO_PICTURES};
use openscrap::features::Extras;
use openscrap::page_render::Gpu;
use vello::wgpu;

/// A device with only these limits, or `None` when this machine has no GPU. Set
/// `OPENSCRAP_REQUIRE_GPU=1` to make that a failure instead of a skip.
fn device(limits: wgpu::Limits) -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()));
    let adapter = match adapter {
        Ok(adapter) => adapter,
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
            eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            return None;
        }
        Err(e) => panic!("{e}"),
    };
    let wanted = wgpu::DeviceDescriptor { required_limits: limits, ..Default::default() };
    Some(pollster::block_on(adapter.request_device(&wanted)).unwrap())
}

/// The limits egui asks for on OpenGL: no storage buffers, no compute shaders.
#[test]
fn a_device_with_no_storage_buffers_is_an_error_not_a_panic() {
    let Some((device, queue)) = device(wgpu::Limits::downlevel_webgl2_defaults()) else { return };
    let error = Gpu::new(device, queue).unwrap_err();
    assert!(error.contains("storage buffers"), "{error}");
}

#[test]
fn a_device_with_one_storage_buffer_too_few_is_an_error() {
    let limits =
        wgpu::Limits { max_storage_buffers_per_shader_stage: 7, ..wgpu::Limits::default() };
    let Some((device, queue)) = device(limits) else { return };
    let error = Gpu::new(device, queue).unwrap_err();
    assert!(error.contains("storage buffers"), "{error}");
}

/// Then the status bar says so, where it says how to get help otherwise.
#[test]
fn the_status_bar_says_when_pictures_cannot_be_drawn() {
    for no_pictures in [false, true] {
        let mut app = App::blank(Extras::none());
        app.no_pictures = no_pictures;
        let mut h = Harness::builder().with_size(vec2(900.0, 640.0)).build_ui(|ui| app.ui(ui));
        h.run();
        let says = |text| h.query_by_role_and_label(Role::Label, text).is_some();
        assert_eq!((says(NO_PICTURES), says(IDLE)), (no_pictures, !no_pictures));
    }
}

/// The usual limits are enough.
#[test]
fn a_device_with_the_default_limits_works() {
    let Some((device, queue)) = device(wgpu::Limits::default()) else { return };
    Gpu::new(device, queue).unwrap();
}
