# F85: real pictures on OpenGL 4.3+

## Answer

- openscrap now draws real pictures on OpenGL 4.3+ (or OpenGL ES 3.1+). Before, it showed stand-ins.
- Vulkan, DX12 and Metal are unchanged.
- Software OpenGL keeps egui's default. Its first start is too slow.

## What changed

- `wants_own_limits` in `src/app/device.rs` makes the choice. It is a pure function, so it can be tested.
- `configuration()` in the same file wraps egui's default device descriptor. It replaces the limits with the adapter's own only where the function says so.
- `src/app/window.rs` uses `configuration()`.
- `src/app.rs` has the one module line. It is not on the task's file list, but it is needed.
- A version text that cannot be read keeps the default.
- `tests/app_device.rs`: 6 tests, all pass.
- clippy passes.

## Decision on software OpenGL

- Software OpenGL (llvmpipe, device type Cpu) is black for 7.8 s on a first start with an empty shader cache. That is over the 5 s limit.
- With a filled cache it takes 0.5 s.
- A later start is quick, but openscrap cannot know which kind of start it is.
- So device type Cpu keeps egui's default.

## Measurements

Driver: `run.py`, in a private headless sway, with `WGPU_BACKEND=gl`, AMD Radeon, Mesa. Test project: the same `photo.sbm` as R22. The machine was busy (load about 50 on 32 threads).

Times run from app start to the first non-black screen. The screen was sampled about every 0.5 s, so the times include app start.

Release build, before the software rule was added:

- Hardware GL: 0.5 s, or 1.1 s with Mesa's shader cache off. Real pictures.
- Faked OpenGL 4.2 (`MESA_GL_VERSION_OVERRIDE=4.2 MESA_GLSL_VERSION_OVERRIDE=420`): stand-ins with the status bar message. Still running, no crash.
- Software GL (llvmpipe), shader cache off: 7.8 s black. Two runs.
- Software GL, shader cache filled: 0.5 s. Two runs.

Final debug build:

- Hardware GL: real pictures. The screenshot is identical to the release one.
- Faked OpenGL 4.2: stand-ins. Identical too.
- Software GL, shader cache off: stand-ins after 2.1 s.
- Vulkan: still draws the pictures.

## Files in this folder

- `README.md`: this note.
- `run.py`: the headless driver.
- `gl-pictures.png`: hardware GL, real pictures.
- `gl42-stand-ins.png`: faked OpenGL 4.2, stand-ins.

## Not verified

- Real old cards, and a real OpenGL 4.3 card. Only faked with Mesa overrides.
- OpenGL ES devices. Only the version rule is tested.
- Windows and macOS OpenGL.
- NVIDIA and Intel drivers.
- Editing after start on GL (drag, resize, zoom). Only the first screen was looked at.
- Software GL time on an idle or slower machine.
