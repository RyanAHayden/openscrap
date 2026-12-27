# B12: openscrap starts on OpenGL-only graphics

openscrap now opens where the graphics card has only OpenGL. Before, it crashed at start.

- The status bar says "Pictures cannot be drawn with this computer's graphics."
- Photos show as plain stand-ins.

## Cause

- On OpenGL, egui asks for a device with no storage buffers and no compute shaders. This is wgpu's `downlevel_webgl2_defaults`.
- The Page renderer (vello) needs up to 8 storage buffers per shader.
- vello does not check this. It panics in its shader threads.

## Before the fix (main's code)

- `cargo test --test page_render_gpu_limits` failed.
- `a_device_with_no_storage_buffers_is_an_error_not_a_panic` panicked with "Too many bindings of type StorageBuffers in Stage ShaderStages(COMPUTE), limit is 0, count was 6".
- The variant with 7 storage buffers panicked with "limit is 7, count was 8".
- The real app crashed at start too. Run: `WGPU_BACKEND=gl openscrap --editor` in a private headless sway. Same panic. The main thread said "a scoped thread panicked".

## After the fix

- Those tests pass.
- The same app run opens. It shows the sample page, with stand-ins named beach.jpg and picnic.jpg, and the status bar message. A grim screenshot was checked.
- It prints "the page renderer cannot start, pictures are not shown: the graphics device allows 0 storage buffers in a shader, and drawing needs 8".
- The run used Wayland with OpenGL forced by `WGPU_BACKEND=gl`, on this machine's Radeon.

## What was built

- Files:
  - `src/page_render/gpu.rs`: checks the device's limits before starting vello. Storage buffers 8, storage textures 1, compute threads 256. If one is short, it returns an error.
  - `src/app.rs`: keeps `no_pictures`.
  - `src/app/status_bar.rs`: shows the message in place of "Press F1 for Help" when no command is under the pointer.
  - `tests/page_render_gpu_limits.rs`: 4 tests.

## Decisions

- Limits are checked up front. They are not caught with a wgpu error scope. Scopes work per thread, and vello builds shaders in several threads.
- The message goes in the status bar, not in a window. A window would come back at each start.
- `src/app.rs` and `src/app/status_bar.rs` were not on the task's list. They were needed. Stderr alone is not seen by a person who starts the app from a menu.

## Not verified

- The app inside Xwayland.
- A real old machine with no Vulkan. OpenGL was forced instead.
- macOS and Windows.
- If the status bar is hidden, only stderr says it.
- A comparison with the original does not apply. The original has no such renderer.
