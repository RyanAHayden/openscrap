# R22: can the Page renderer run on OpenGL with the adapter's own limits?

## Answer

- Yes, on this machine. Asking for the adapter's own limits lets the Page renderer draw real pictures on OpenGL.
- Asking blindly is not safe. Some OpenGL versions start with a black or crashing window.
- Rule: ask for the adapter's own limits only on OpenGL 4.3 or newer (or OpenGL ES 3.1 or newer). Keep egui's default everywhere else.

## Background

- B12 made openscrap show plain stand-ins on OpenGL.
- Cause: egui asks the graphics device for wgpu's `downlevel_webgl2_defaults`. That set has no storage buffers and no compute, so the Page renderer cannot start.
- Question: can openscrap ask for the adapter's own limits instead?

## What was tried

- The probe is `probe.patch` in this folder. It is not product code.
- The probe asks for `adapter.limits()` in the device descriptor (`eframe::NativeOptions.wgpu_options`, `WgpuSetup::CreateNew`).
- The probe also prints the adapter and its limits.
- Driver script: `run.py`. Usage: `python3 run.py EXE NAME [KEY=VALUE ...] [FILE.sbm]`.
- `R22_WAIT` sets the seconds to wait before the screenshot (default 8).
- Test project: a copy of `tests/fixtures/project/photo.sbm`, with `AutoPlay/Images/red-check.jpg` (from `assets/Gallery/Images/Paper Scraps/Gingham/Red Gingham.jpg`) and `AutoPlay/Images/beach day.jpg` (from `assets/Gallery/Images/Backgrounds/Watercolor Washes/Ocean Wash.jpg`) beside it.
- All runs used `WGPU_BACKEND=gl` in a private headless sway.

## Results

| Setup | Unchanged app | With the probe |
|---|---|---|
| OpenGL 4.6, AMD Radeon, Mesa 26.3.1 (hardware) | Stand-ins, and the status bar says "Pictures cannot be drawn with this computer's graphics" | **Real pictures**. Same on screen as on Vulkan |
| OpenGL 4.3 (faked), the sample page (`--editor`) | (not run) | Page renderer starts, no status bar message (`gl43.png`) |
| OpenGL 3.3, compute and storage extensions removed | Stand-ins | Stand-ins. Adapter limits are 0, so the Page renderer's limit check refuses |
| OpenGL 4.2, `-GL_ARB_compute_shader` | (not run) | Stand-ins. 0 compute threads |
| OpenGL 4.2, extensions left on | Stand-ins | **Crash**. Vello shader threads panic: "extension `ARB_arrays_of_arrays' unsupported in compute shader" |
| OpenGL 3.3, extensions left on | "cannot open the window: WGPU error: Parent device is lost" | Same error |
| Software OpenGL (`LIBGL_ALWAYS_SOFTWARE=1`, llvmpipe, device type Cpu) | Stand-ins within 8 s | Black window at 8 s. Real pictures by 15 s. A 45 s run was also fine |

Notes on the table:

- Older cards were faked with `MESA_GL_VERSION_OVERRIDE` and `MESA_GLSL_VERSION_OVERRIDE`. Extensions were removed with `MESA_EXTENSION_OVERRIDE`.
- The 3.3 "Parent device is lost" error is probably a fake artefact. It goes away when the compute and storage extensions are removed. It was not checked on a real 3.3 card.
- Mesa's shader cache was not controlled. A first start may differ.

## What this means

- Limits alone do not show that the Page renderer will run. The 4.2 crash had the limits and still failed.
- The version check is the safe gate. Only ask for the limits on OpenGL 4.3 or newer.
- On software OpenGL the window is black for a few seconds. If the first picture takes over about 5 s, keep egui's default there too.

## Decision

- Ask for the adapter's own limits only when the backend is GL and the version is OpenGL 4.3+ (or OpenGL ES 3.1+). Read the version from the adapter's `driver_info`.
- Otherwise keep egui's default device descriptor.
- Other backends stay unchanged.
- On software OpenGL (device type Cpu), measure the black-window time. If it is over about 5 s, keep egui's default there too.
- The product change is follow-up F85. Nothing in the product changed in R22.

## Files in this folder

- `README.md`: this note.
- `probe.patch`: the probe. Not product code.
- `run.py`: the headless driver.
- `before-gl.png`: the unchanged app on OpenGL 4.6. Stand-ins and the status bar message.
- `gl-pictures.png`: the probe on OpenGL 4.6. Real pictures.

## Not verified

- Real old cards, and a real OpenGL 4.3 card. Only faked with Mesa overrides.
- The version rule itself. It is not written as code yet (F85).
- OpenGL ES devices, such as Raspberry Pi. wgpu chose desktop GL here.
- Windows and macOS OpenGL.
- NVIDIA and Intel drivers.
- Interaction after start on GL (drag, resize, zoom). Only the first screen was looked at.
- The sample page (`openscrap --editor` with no file). It has no picture files, so its boxes are labelled stand-ins even when the Page renderer works.
- Xwayland.
