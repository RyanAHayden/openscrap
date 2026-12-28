# B19: openscrap starts on a PC with no graphics card

## What changed

- openscrap no longer crashes at start on Windows with no graphics card.
- The App window opens. The Page renderer is refused, and the Page editor shows stand-ins.
- The status bar says "Pictures cannot be drawn with this computer's graphics" (the B12 message).
- Code: `check_adapter` in `src/page_render/gpu.rs`. `Gpu::new` returns an error for a DirectX 12 software adapter, unless `dxcompiler.dll` is loaded in the program.
- `Cargo.toml`: one more feature of the `windows` crate (`Win32_System_LibraryLoader`).
- `src/app/window.rs` needed no change.
- The test `a_page_is_drawn_or_refused_without_a_graphics_card` (`tests/page_render_gpu_limits.rs`) is new.
- `a_device_with_the_default_limits_works` now lets the software renderer be refused.

## Cause

- With no graphics card, Windows uses its software renderer, WARP.
- Making the Page renderer (vello 0.12.1, wgpu 30.0.2) on WARP works.
- The crash comes when it draws, even an empty page: exit 0xC0000005 in `d3d10warp.dll`.
- It happens with shaders made by the old shader compiler FXC (`d3dcompiler_47.dll`), which wgpu falls back to.
- Debug and optimised builds both crash.

## Why B12's check missed it

- B12's check gave `Gpu::new` a device with too few storage buffers, and looked for an error.
- WARP has all the limits vello needs. `Gpu::new` succeeds on it.
- The crash comes later, at the first drawing. B12's check never drew.
- It never ran on Windows.

## Before the fix

The new test FAILED on main's code, in the Windows VM.

- The test program ended with exit code -1073741819 (0xC0000005) at that test.
- The real app (optimised build, `--editor`, started in the console session with `ui.py`) ended with 0xc0000005 and no window.

## After the fix

- The new test passes. The software renderer is refused with an error.
- The App window comes up. It is still running after about 25 s, not hung.
- The sample page shows the stand-ins `beach.jpg` and `picnic.jpg`. The status bar message shows. A screenshot was looked at.
- Same result with nothing forced (no `WGPU_BACKEND`).
- With the DXC files beside the program:
  - The test draws and reads back the right colours.
  - The app shows the sample page drawn by the Page renderer, with "Press F1 for Help" in the status bar.
  - The sample page's photo files do not exist, so it shows named stand-ins there too.
  - A real picture was drawn only by a throwaway probe program. It is not in git.
- After the spec review, the new test was pinned to Windows' own renderer (DirectX 12) on Windows, where it no longer skips. Run again in the VM without DXC, nothing forced: all 6 tests passed, the page refused on "Microsoft Basic Render Driver". The run with DXC was not repeated.
- Linux: all 6 tests in `tests/page_render_gpu_limits.rs` pass.

## Tried and rejected

- DXC is the fix. Microsoft's newer shader compiler, `dxcompiler.dll` and `dxil.dll` (release v1.10.2611, x64), beside the program.
  - The Page renderer then draws on WARP.
  - 256x256: first picture 1.8 s, then about 0.05 s.
  - 1024x1024: first picture 2.0 s, then about 0.3 s.
  - wgpu's default ("Auto") loads `dxcompiler.dll` by itself if found. No setting is needed.
- vello's `use_cpu` option (all but the last stage on the processor).
  - With FXC it does not crash, and the picture is right.
  - But every draw takes about 8 to 11 s, at any size from 64x64 to 1024x1024. Also in an optimised build.
  - With DXC present it took about 10 s as well.
  - Why is not known. Unusable.
- wgpu's `static-dxc` feature (DXC built into the program).
  - It is for msvc builds only. It brings a third-party prebuilt library.
  - The checks here are gnu builds.

## Decisions

- Refuse the software adapter unless DXC is loaded. The editor then opens with stand-ins, and says why.
- Do not bundle DXC in this change. It belongs to the Windows package. Follow-up: F82.
- Do not use `use_cpu`.
- Do not use `static-dxc`.

## What misled

- Another task (B22) had Mesa's software Vulkan driver registered in the VM. The first probe ran on that, not on WARP.
  - `WGPU_BACKEND=dx12` forces WARP. Use it for any re-check.
- The first `docker start` of the VM timed out on a busy machine. The second worked.

## VM state

- `C:\b19` and the scheduled task `b19` are removed.
- openscrap left no settings or documents folders.
- The container is stopped.
- `ui.py` in this folder is the VM driver.

## Not verified

- A Windows 10 or 11 desktop.
- A PC with a real graphics card on Windows. The refusal is for software adapters only. A unit test covers it.
- A real photo in the app itself, with DXC.
- WARP from NuGet.
- Why FXC's shaders crash WARP.
- Using the app for a long time on WARP with DXC.
