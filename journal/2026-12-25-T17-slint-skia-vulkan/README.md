# T17 slint skia-vulkan rotation check

T4 tried `SLINT_BACKEND=winit-skia-vulkan` and it fell back to femtovg. This run ran the R5 rotation test (picture rotated 30 deg, text -12 deg) on the Vulkan path.

## What I did
- Read `create_renderer` in i-slint-backend-winit 1.19.1.
  - There is no `skia-vulkan` renderer name.
  - Renderer names: femtovg (alias gl), femtovg-wgpu, skia, skia-opengl, skia-wgpu, skia-software, software (sw), vello.
- Vulkan is the renderer `skia` with a Vulkan-only adapter:
  - `slint::BackendSelector::new().backend_name("winit").renderer_name("skia").require_vulkan().select()`
  - Skia draws through wgpu, limited to a Vulkan adapter.
- Changed `research/gui-stack/slint-gpu/src/main.rs`.
  - `SLINT_BACKEND=winit-skia-vulkan` (the prototype's own name) takes the selector path.
  - After the snapshot, it prints the GPU driver libraries mapped in /proc/self/maps.
- Built in release (1m46s), with the target dir in the scratchpad.
- Ran in a private headless sway (`WLR_BACKENDS=headless`, `research/gui-stack/vpointer/sway-headless.conf`) on socket wayland-3.
  - Stopped sway by its pid afterwards.
- No failed starts beyond T4's fallback name.

## Result
- Both snapshots are 400x280 and show the rotation correctly:
  - `research/gui-stack/slint-gpu/out-winit-skia-vulkan-rotation-angle.png`
  - `research/gui-stack/slint-gpu/out-winit-skia-vulkan-transform-rotation.png`
- Against skia-opengl, ImageMagick `compare -metric AE` finds about 5 of 112,000 pixels different.
- Libraries loaded:
  - skia-vulkan: libvulkan.so.1 and libvulkan_radeon.so (RADV, AMD RX 9070 XT). No EGL or GL.
  - femtovg (control run): libEGL_mesa and libgallium. No Vulkan.
- RADV prints a "not a conformant Vulkan implementation" warning. It is harmless here.
- Recorded in `research/gui-stack.md`:
  - New section "slint skia-vulkan (T17)".
  - Table row, slint paragraph and "Not verified" updated.

## Not verified
- Only RADV on one AMD GPU. No other Vulkan driver, and no Windows or Wine.
- Which Mesa GL driver (radeonsi or llvmpipe) the GL renderers used. Both sit in libgallium, so the library list cannot tell.
- Nobody looked at a live window. Only snapshots from `Window::take_snapshot` in a headless sway.
- Nothing was compared against the original app. This is a GUI-toolkit check, not parity.
