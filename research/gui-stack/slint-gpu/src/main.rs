//! slint GPU-renderer prototype (T4): the page of ../slint (a picture rotated 30 deg) plus a text rotated
//! -12 deg, shown in a real window with the renderer picked by SLINT_BACKEND (winit-software,
//! winit-femtovg, winit-femtovg-wgpu, winit-skia-opengl), then read back with `Window::take_snapshot` and
//! saved as out-<SLINT_BACKEND>-<property>.png. ROT=transform rotates both with `transform-rotation`,
//! otherwise both use the deprecated `rotation-angle`.
//!
//! skia-vulkan (T17): slint 1.19 has no renderer named `skia-vulkan`. Vulkan is the `skia` renderer with
//! the Vulkan graphics API asked for through `BackendSelector::require_vulkan()` (skia then draws through
//! wgpu on its Vulkan backend). `SLINT_BACKEND=winit-skia-vulkan` here does that, so the file is
//! out-winit-skia-vulkan-<property>.png. After the snapshot it prints the GPU driver libraries the
//! process has loaded, to show which API really drew.
//!
//! Needs a Wayland display. Run it inside a private headless sway (see research/gui-stack.md), not on the
//! desktop: `WAYLAND_DISPLAY=<headless socket> SLINT_BACKEND=winit-femtovg cargo run --release`.
use slint::{ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer};

slint::include_modules!();

fn test_image() -> Image {
    let (w, h) = (160u32, 100u32);
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
    let px = buf.make_mut_slice();
    for y in 0..h {
        for x in 0..w {
            let edge = x < 3 || y < 3 || x >= w - 3 || y >= h - 3;
            let c = if edge {
                (0, 0, 0)
            } else if ((x / 20) + (y / 20)) % 2 == 0 {
                (220, 60, 60)
            } else {
                (250, 230, 120)
            };
            px[(y * w + x) as usize] = Rgba8Pixel { r: c.0, g: c.1, b: c.2, a: 255 };
        }
    }
    Image::from_rgba8(buf)
}

/// Prints the Vulkan and GL driver libraries mapped into this process (Linux only).
fn print_gpu_libs() {
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
    let mut libs: Vec<&str> = maps
        .lines()
        .filter_map(|l| l.split_whitespace().nth(5))
        .filter(|p| {
            let f = p.rsplit('/').next().unwrap_or(p);
            f.starts_with("libvulkan") || f.starts_with("libEGL") || f.starts_with("libGL")
                || f.contains("radeonsi") || f.contains("llvmpipe") || f.contains("lvp")
                || f.contains("dri_gbm") || f.contains("libgallium") || f.contains("swrast")
        })
        .collect();
    libs.sort();
    libs.dedup();
    println!("gpu libs: {}", if libs.is_empty() { "none".into() } else { libs.join(" ") });
}

fn main() {
    let backend = std::env::var("SLINT_BACKEND").unwrap_or_else(|_| "default".into());
    // ROT=transform uses `transform-rotation`; anything else the deprecated `rotation-angle`
    let transform = std::env::var("ROT").is_ok_and(|v| v == "transform");
    if backend == "winit-skia-vulkan" {
        // set explicitly, so slint's own parse of SLINT_BACKEND (which would not know this name) is skipped
        slint::BackendSelector::new()
            .backend_name("winit".into())
            .renderer_name("skia".into())
            .require_vulkan()
            .select()
            .expect("skia with Vulkan");
    }
    let ui = Page::new().unwrap();
    ui.set_photo(test_image());
    ui.set_use_transform(transform);
    let weak = ui.as_weak();
    let name = format!("{backend}-{}", if transform { "transform-rotation" } else { "rotation-angle" });
    // give the compositor a moment to configure and the renderer to draw, then read back
    slint::Timer::single_shot(std::time::Duration::from_millis(1500), move || {
        let ui = weak.upgrade().unwrap();
        match ui.window().take_snapshot() {
            Ok(buf) => {
                let (w, h) = (buf.width(), buf.height());
                let bytes: Vec<u8> = buf.as_slice().iter().flat_map(|p| [p.r, p.g, p.b, p.a]).collect();
                let file = format!("out-{name}.png");
                image::RgbaImage::from_raw(w, h, bytes).unwrap().save(&file).unwrap();
                println!("wrote {file} {w}x{h}");
                print_gpu_libs();
            }
            Err(e) => println!("take_snapshot failed on {name}: {e}"),
        }
        slint::quit_event_loop().unwrap();
    });
    ui.run().unwrap();
}
