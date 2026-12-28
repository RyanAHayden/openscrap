//! A graphics device too small for the page renderer (OpenGL only, as inside Xwayland or on an old
//! machine) is refused with an error, so the editor can open with its plain stand-ins (B12). So is
//! Windows' software renderer with the shader compiler whose shaders crash it (B19).

use egui::{Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::status_bar::{IDLE, NO_PICTURES};
use openscrap::features::Extras;
use openscrap::page_render::{Gpu, check_adapter};
use vello::kurbo::{Affine, Rect};
use vello::peniko::{Color, Fill};
use vello::{Scene, wgpu};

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

/// Without a graphics card, a page is drawn in software, or refused with an error. On Windows
/// drawing it could end the whole program (B19), which no test on another system can show.
#[test]
fn a_page_is_drawn_or_refused_without_a_graphics_card() {
    let mut wanted = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    if cfg!(windows) {
        // Windows' own, which every Windows has, not another one that is installed.
        wanted.backends = wgpu::Backends::DX12;
    }
    let instance = wgpu::Instance::new(wanted);
    let software =
        wgpu::RequestAdapterOptions { force_fallback_adapter: true, ..Default::default() };
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&software)) else {
        if cfg!(windows) {
            panic!("Windows has a software renderer");
        }
        eprintln!("skipped: no software renderer");
        return;
    };
    eprintln!("on {}", adapter.get_info().name);
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let mut gpu = match Gpu::new(device, queue) {
        Ok(gpu) => gpu,
        Err(e) => {
            eprintln!("refused: {e}");
            assert!(e.contains("software renderer"), "{e}");
            return;
        }
    };
    let mut scene = Scene::new();
    let red = Color::from_rgb8(255, 0, 0);
    scene.fill(Fill::NonZero, Affine::IDENTITY, red, None, &Rect::new(8.0, 8.0, 24.0, 24.0));
    let texture = gpu.texture(32, 32);
    gpu.render(&scene, &texture).unwrap();
    let drawn = gpu.read_back(&texture).unwrap();
    assert_eq!((drawn.get_pixel(16, 16).0, drawn.get_pixel(2, 2).0), ([255, 0, 0, 255], [255; 4]));
    eprintln!("drawn");
}

/// Only Windows' software renderer with the old shader compiler is refused: not a graphics card, and
/// not another system's software renderer.
#[test]
fn only_windows_software_renderer_needs_the_new_shader_compiler() {
    use wgpu::{AdapterInfo, Backend, DeviceType};
    let works = |device, backend, new_compiler| {
        check_adapter(&AdapterInfo::new(device, backend), new_compiler).is_ok()
    };
    assert!(!works(DeviceType::Cpu, Backend::Dx12, false));
    assert!(works(DeviceType::Cpu, Backend::Dx12, true));
    assert!(works(DeviceType::DiscreteGpu, Backend::Dx12, false));
    assert!(works(DeviceType::IntegratedGpu, Backend::Dx12, false));
    assert!(works(DeviceType::Cpu, Backend::Vulkan, false));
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

/// The usual limits are enough. (Windows' software renderer may be refused for another reason.)
#[test]
fn a_device_with_the_default_limits_works() {
    let Some((device, queue)) = device(wgpu::Limits::default()) else { return };
    if let Err(error) = Gpu::new(device, queue) {
        assert!(error.contains("software renderer"), "{error}");
    }
}
