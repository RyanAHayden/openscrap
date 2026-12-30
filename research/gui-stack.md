# GUI stack for the page editor (R5)

Question: which Rust GUI stack for the page editor? The editor is a canvas of layered photos, papers,
embellishments and rotated text, with drag / resize / rotate, undo, and export to PNG, JPEG and PDF.

**Recommendation (pick made in T15): egui (eframe) for the app shell, with vello for the page renderer
still to come, drawn into a texture that egui shows.** The page renderer is one module that turns a `Page` into
pixels. The canvas and the export both call it, so the export matches the screen. egui does the panels,
toolbars, dialogs, hit-testing and handles. Details and the alternatives are below.

## The pick (T15)

- egui 0.38 / eframe with the wgpu backend is now a dependency of the openscrap crate.
- The editor starts in `src/editor.rs`, with egui's painter drawing the canvas. This is the fallback this note
  names. vello comes in when the page renderer loads real images.
- Headless screenshots use egui_kittest's wgpu renderer (`tests/editor.rs`). Trap: one RenderState serves
  only one harness.

## What was built

One tiny prototype per finalist, in `research/gui-stack/<name>/`. Each is a standalone crate (its own
`[workspace]`, not part of the openscrap crate, not in the test gate). Each draws a 160x100 procedural
checkerboard image rotated 30 degrees about its centre on a paper-coloured 400x280 page, offscreen, and
writes a PNG. Run with `cargo run` inside the folder (needs a Vulkan GPU; the runs here used the AMD GPU via
Mesa radv). No window or display was needed.

| Stack | Version | Builds | Draws a rotated image | Evidence |
|---|---|---|---|---|
| egui | 0.38.1 (+ egui_kittest wgpu) | yes | **yes**, clean | `egui/out.png` |
| vello | 0.12.1 (wgpu) | yes | **yes**, clean, anti-aliased | `vello/out.png` |
| iced | 0.14.0 (+ iced_test) | yes | **partly**: rotated, but clipped to the unrotated box with `Rotation::Floating`; squashed into the rotated bounding box with `Rotation::Solid` | not kept (2048x1536 file) |
| slint | 1.19.1, software renderer | yes | **no**: the image draws, the 30 degrees is ignored | `slint/out.png` |

Differences: iced renders a 1024x768 viewport at 2x scale (2048x1536) and writes `snapshots/out-wgpu.png`, not a
400x280 `out.png`. The task's check ("each prototype builds and draws a rotated image") is met by egui and vello,
and not met by iced (clipped or squashed) or slint (not rotated); that is a finding, not a skipped check.

The `out.png` files are the proof for the task's check, except for iced and slint, where it fails as shown.

Rough dependency counts (`cargo tree`, unique crates, includes each prototype's test/headless helper):
vello 127, egui 178, slint 279 (software renderer only), iced 407.

## The checks R5 skipped (T4)

Two more prototypes, run on 2026-12-25 on the same machine (AMD RX 9070 XT, Mesa radv, native Linux):

- `research/gui-stack/editor/`: the recommended stack end to end. One page model (a photo and a two-line
  text item), one vello renderer for it, drawn into a wgpu texture that egui shows, and the same model
  exported to PNG, JPEG and PDF. A scripted egui_kittest session drives it headless. `cargo run --release`
  prints PASS/FAIL per check and writes `shots/*.png`, `export.png`, `export.jpg`, `export.pdf`.
  `cargo run --release -- window` opens the same editor in a real window and prints the page state after
  each change.
- `research/gui-stack/vpointer/`: a virtual mouse for wlroots compositors and the script that drives the
  window (`drive-editor.txt`), with the headless sway config (`sway-headless.conf`). How to run it:
  start `WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 sway -c sway-headless.conf` with `WAYLAND_DISPLAY`
  unset, then run `proto-editor window` with `WAYLAND_DISPLAY` set to the new socket, then
  `vpointer 800 600 < drive-editor.txt`.
- `research/gui-stack/slint-gpu/`: the R5 slint page (plus a rotated text) in a real window with each
  GPU renderer, read back with `Window::take_snapshot`. It ran inside a private headless sway
  (`WLR_BACKENDS=headless sway -c <config>`, its own `wayland-N` socket), so no window opened on the desktop.

| Check | Result | Evidence |
|---|---|---|
| egui shows a vello texture | **yes**. egui 0.38.1 and vello 0.12.1 both use wgpu 30.0.2, so one device serves both: vello renders into an `Rgba8Unorm` storage texture, egui gets it through `egui_wgpu::Renderer::register_native_texture`. Screen pixels equal a readback of the same texture (mean diff 0.000 of 255). Catch: register the plain `Rgba8Unorm` view. An `Rgba8UnormSrgb` view darkens the page (paper 240,235,220 shows as 222,212,182; mean diff 28.4) | `editor/shots/0-initial.png`; `PAGE_VIEW=srgb cargo run --release` shows the failure |
| Interaction | **yes**. Drag the photo body (moves to the pixel), drag the rotate handle (60.02 deg, asked for 60), drag the corner handle of the rotated photo (200x140 in its own frame), click empty paper (deselects), click near a corner of the rotated photo outside its unrotated box (selects it), drag, rotate (20.00 deg) and resize the text (font 22 to 28.6). Hit-testing and handles use the item's rotated frame. Undo: 6 steps recorded, 3 undone with Ctrl+Z and 3 with the Undo button. The page then equals the start, and the frame matches the first one (mean diff 0.065) | `editor/shots/1-moved.png` to `5-undone.png` |
| Interaction in a real window | **yes**. `proto-editor window` opens the same editor in an eframe window (wgpu, surface `Bgra8Unorm`) inside the headless sway. `research/gui-stack/vpointer/` is a virtual mouse (the wlroots `zwlr_virtual_pointer_v1` protocol) that plays `drive-editor.txt` through the compositor's real input path. Results: photo moved to (190,120), rotated to 59.89 deg (the handle was dragged to whole pixels), resized to 201.0x139.7, deselected by a click on paper, and selected again by a click outside its unrotated box. Three clicks on Undo, and then Ctrl+Z typed with `wtype`, each brought back the start page. Paper colour on screen is exact (240,235,220), so the Unorm view is right on a real surface too | `editor/shots/window-edited.png`, `editor/shots/window-undone.png` |
| Rotated text | **yes**, three ways. vello draws parley 0.12 glyph runs (Noto Sans, two centred lines, -12 deg, then 20 deg) cleanly. egui's own `TextShape::with_angle` draws rotated text in the side panel. slint's GPU renderers rotate a `Text` too (below) | `editor/shots/4-text-edited.png`, `slint-gpu/out-*.png` |
| PDF export | **yes**, with krilla 0.8.2. It uses the same model and the same parley layout, with the glyph ids and positions handed to krilla. The PDF is vector, with the photo as an image and real text: Noto Sans is embedded as a subset with a ToUnicode map (`pdffonts`). poppler at 72 dpi matches `export.png` within a mean diff of 1.5 of 255 | `editor/export.pdf`, `editor/shots/pdf-216dpi.png` |
| PNG and JPEG export | **yes**. A readback of the vello texture, then the `image` crate | `editor/export.png`, `editor/export.jpg` |
| Large page | 12x12 in at 300 dpi (3600x3600): vello render plus readback took 26 ms (25 ms warm), and the PNG encode 12 ms | printed by the run |
| slint GPU renderers | **all rotate**. femtovg (OpenGL), femtovg-wgpu and skia-opengl each draw the rotated picture and the rotated text, with both `rotation-angle` and `transform-rotation`. The software renderer ignores both, for the picture and for the text. So R5's slint result was not a setup mistake: rotation needs a GPU renderer. skia-vulkan (T17) rotates too: see "slint skia-vulkan" below | `slint-gpu/out-<renderer>-<property>.png` |

### slint skia-vulkan (T17)

- **The name.** slint 1.19 has no renderer called `skia-vulkan`, so `SLINT_BACKEND=winit-skia-vulkan` prints
  "unrecognized renderer" and falls back to femtovg (what T4 saw). The winit backend knows `femtovg`,
  `femtovg-wgpu`, `skia`, `skia-opengl`, `skia-wgpu`, `skia-software`, `software` and `vello`
  (`create_renderer` in i-slint-backend-winit 1.19.1). Vulkan is the `skia` renderer plus a graphics-API
  request: `slint::BackendSelector::new().backend_name("winit").renderer_name("skia").require_vulkan().select()`.
  Skia then draws through wgpu, which may pick only a Vulkan adapter. The cargo feature is
  `renderer-skia-vulkan` (on Linux any skia GPU feature already turns Vulkan on).
- **How to run it.** In `slint-gpu/`, `SLINT_BACKEND=winit-skia-vulkan` now takes that selector path (the
  name is the prototype's own, not slint's). Run inside the headless sway as above.
- **Result: it rotates.** `slint-gpu/out-winit-skia-vulkan-rotation-angle.png` and
  `slint-gpu/out-winit-skia-vulkan-transform-rotation.png` (400x280) show the picture at 30 deg and the text
  at -12 deg. Against skia-opengl, about 5 of 112,000 pixels differ (ImageMagick `compare -metric AE`).
- **Proof it was Vulkan.** After the snapshot the prototype prints the driver libraries mapped into the
  process. skia-vulkan: `libvulkan.so.1` and `libvulkan_radeon.so` (RADV, AMD RX 9070 XT), and no EGL or GL
  library. femtovg on the same sway: `libEGL_mesa` and `libgallium` (Mesa GL), and no Vulkan.

What this changes:

- The recommendation stands. The parts it relied on but had not tried now work together: the shared wgpu
  device, the texture in egui, the handles over it, and the PDF from the same layout.
- A design point for the editor: run text through parley once and feed the same glyph runs to vello (screen,
  PNG, JPEG) and krilla (PDF). Then the PDF text matches the screen text, and it is real, selectable text.
- slint is a real option only with a GPU renderer. Then it has no headless software path for the export,
  and the licence question remains.
- In slint 1.19 `rotation-angle` is deprecated; use `transform-rotation`.

## Findings per stack

**egui.** `Image::rotate(angle, origin)` and `paint_at` draw a rotated textured quad with correct edges.
Immediate mode suits a page editor: each frame we paint the page and read the pointer, so drag, resize and
rotate handles are plain code over our own `Page` model, and undo is a command stack we own. The UI chrome
(panels, menus, colour pickers, dialogs) comes free. Weak spots: text layout is egui's own (rotated text works
through `TextShape::with_angle`, tried in T4), no built-in PDF, and the look is "tool" rather than
"consumer app" unless we style it.

**vello.** Not a GUI toolkit: a GPU 2D renderer (scene of paths, images, layers, blend modes, glyph runs). It
gave the cleanest rotated image and is the best fit for a scene with layers, opacity, clipping masks and
rotated text, which is what a scrapbook page is. It renders to any wgpu texture, so it works headless
(export) and on screen. It needs a GPU (or its CPU path, which is slower and a separate crate); it is
pre-1.0 and its API moves (we had to match peniko 0.6 / wgpu 30 types). It has no widgets, so it pairs with a
shell toolkit.

**iced.** Elm-style retained UI, nice looking, headless testing (`iced_test`) works. But the stock `Image`
widget cannot do what we need: `Floating` rotation clips the picture to its unrotated layout box, `Solid`
rotation distorts it. A page canvas would need a custom widget or shader, so we would write the canvas ourselves
anyway and get less from the toolkit. It is the largest dependency tree and its API changes between releases.

**slint.** Declarative `.slint` UI, good for forms, and it has `rotation-angle`. But the software renderer
(the one that can run headless) ignored rotation in this prototype. T4 ruled out a setup mistake: `transform-rotation`, the 1.19 name,
is ignored too. Rotation needs the femtovg, skia or
vello renderers, which need a window and GL/Vulkan context. T4 ran femtovg, femtovg-wgpu and skia-opengl, and T17 skia on Vulkan,
in a headless sway: all four rotate, and the software renderer does not, with either property name (see
above). Its licensing (GPL, royalty-free or commercial) is also a cost for a project that may be shared
as source; check before choosing it.

## Why this pick

- The hard part of this app is the canvas, not the widgets. Whatever we choose, we write the canvas. So
  choose the renderer for the canvas (vello) and the lightest shell that gets out of the way (egui).
- One renderer for screen and export means PNG and JPEG are a texture readback plus an encoder (the same
  readback was done in the vello prototype). PDF is a separate step: walk the same `Page` and emit a PDF
  with krilla, embedding images and the same parley glyph runs (prototyped in T4).
- Fallback if vello is too unstable: egui's own painter for the canvas, with a CPU export path (tiny-skia).
  The prototype shows egui draws rotated images correctly, so the editor can start on it without vello and swap the
  renderer behind the page-render module later.

## Windows without a graphics card (B19)

Measured 2026-12-28 in the Windows VM (Windows Server 2025, build 26100), with no graphics card. Windows then uses its
software renderer, WARP (10.0.26100.32230).

- **Cause.** The Page renderer (vello 0.12.1, wgpu 30.0.2) makes its device on WARP without error. It crashes when it
  draws, even an empty page: exit 0xC0000005 in `d3d10warp.dll`. This happens with shaders made by the old compiler FXC
  (`d3dcompiler_47.dll`), which wgpu falls back to. Debug and optimised builds both crash.
- **The fix: DXC beside the program.** With Microsoft's DXC (`dxcompiler.dll` and `dxil.dll`, release v1.10.2611,
  x64) next to the program, the same renderer draws on WARP.
  - 256x256: first picture 1.8 s, then about 0.05 s.
  - 1024x1024: first picture 2.0 s, then about 0.3 s.
  - wgpu's default ("Auto") loads `dxcompiler.dll` by itself if found. No setting is needed.
- **Tried: vello's `use_cpu`.** With FXC it does not crash and the picture is right, but every draw takes about 8 to 11 s,
  at any size from 64x64 to 1024x1024, also in an optimised build. With DXC present it took about 10 s. Not known why. Unusable.
- **Not chosen: wgpu's `static-dxc` feature.** It is for msvc builds only and brings a third-party prebuilt library. The
  checks here are gnu builds.
- **Decision.** `check_adapter` in `src/page_render/gpu.rs` makes `Gpu::new` return an error for a DirectX 12 software
  adapter unless `dxcompiler.dll` is loaded. The App window then opens with stand-ins, and the status bar says
  "Pictures cannot be drawn with this computer's graphics". The Windows download ships DXC (F82), see `docs/SETUP.md`.
  See `journal/2026-12-28-B19-start-without-graphics-card/README.md`.
- **How to re-check.** In the Windows VM, set `WGPU_BACKEND=dx12` to force WARP. Without it, Mesa's software Vulkan
  driver may be picked, if another task left it registered. Then start the app with and without the DXC files beside it.

## Not verified

R5's gaps that T4 closed: interaction, egui showing a vello texture, rotated text, PDF/JPEG export,
large-page speed, and slint's GPU renderers (see "The checks R5 skipped"). Still not tested:

- The feel of the editor with a physical mouse or touchpad: latency, cursor shapes, HiDPI scale above 1.
  The real-window run used a virtual mouse in a headless sway at scale 1, and nobody looked at it live.
- Keyboard: `wtype` sends Ctrl+Z only after an 800 ms pause. Without the pause the keys come before winit has
  set up the new keyboard and are lost. That is a quirk of a keyboard that only just appeared (headless
  sway has no input devices), not an egui finding.
- Interaction in iced or slint. Only egui, the pick, was driven.
- Text: one font (Noto Sans), Latin only, no wrapping width, no editing or caret. Right-to-left, emoji,
  the original's bundled fonts and parley's text editing were not tried.
- PDF: opened only in poppler (`pdftoppm`, `pdffonts`, `pdftotext`), not in Acrobat or a browser. Rotated
  text extracts in a jumbled order in `pdftotext`. Colour is plain DeviceRGB, with no ICC profile or
  print settings. The photo is embedded without interpolation, so it is sharp in the PDF and smooth on screen.
- Large page: speed only, not memory. One run on a fast desktop GPU, with a scene of two items.
- slint skia-vulkan was run (T17), only on RADV. Which Mesa GL driver the GL renderers got (radeonsi or
  llvmpipe) is still open: both live in `libgallium`, so the loaded-library list cannot tell them apart.
- iced `Rotation::Floating` clipping might be avoidable with a layout trick; only the two stock modes were tried.
- Windows/Wine behaviour; all runs were native Linux with a Vulkan GPU.
- Dependency counts include test helpers and are only a rough size guide; build times were not measured cleanly.

## OpenGL device limits (R22)

Measured 2026-12-28 on AMD Radeon, Mesa 26.3.1, OpenGL 4.6, in a private headless sway. Details in
`journal/2026-12-28-R22-opengl-own-limits/README.md`.

- **Finding.** On OpenGL, egui asks for wgpu's `downlevel_webgl2_defaults`, which has no storage buffers and no compute. So the
  Page renderer cannot start, and openscrap shows stand-ins. Asking for the adapter's own limits instead (`adapter.limits()` in
  the device descriptor) lets the Page renderer draw real pictures on OpenGL 4.6.
- **Limits alone are not enough.** On OpenGL 4.2 with its extensions, the adapter's limits were accepted, then vello's
  shader threads panicked on `ARB_arrays_of_arrays`. With compute removed, the limits are 0 and the Page renderer refuses.
- **Rule.** Built (F85, `src/app/device.rs`). Ask for the adapter's own limits only when the backend is GL and the version is
  OpenGL 4.3+ (or OpenGL ES 3.1+), read from the adapter's `driver_info`. Otherwise keep egui's default device descriptor.
  Other backends are unchanged.
- **Software OpenGL.** On llvmpipe (device type Cpu) the window was black for 7.8 s on a first start with an empty shader cache
  (0.5 s with a filled one). That is over 5 s, so it keeps egui's default.
- **Not checked.** Real old cards (only faked with Mesa overrides), OpenGL ES, Windows and macOS OpenGL, NVIDIA and Intel.

## The wait as Adjust to Fit opens (R23)

Measured 2026-12-29. Details in `journal/2026-12-29-R23-adjust-to-fit-slow-frame/README.md`.

- **Answer.** The wait is Windows' software renderer, not openscrap's code. With a graphics card it does not happen.
- **What takes the time.** As Adjust to Fit opens, its preview is drawn on a thread of its own. On Windows without a
  graphics card, the software renderer (WARP) takes about 0.4 to 1.0 s to finish that drawing. The App window's own
  frame queued behind it on the same device, so the window did not answer meanwhile. Before B79.
- **With a graphics card** (AMD, Linux, RADV): the preview takes 7 to 34 ms on its thread. The longest frame while
  Adjust to Fit is up is 11.5 ms.
- **Since B79:** where the processor draws, a preview is always drawn on a graphics device of its own. Without a
  graphics card, the first preview after the app starts takes 1.0 to 1.2 s, later ones 0.20 to 0.23 s. The App window does not wait for either.
- **Not the cause:** reading the file, the upload to the device, or our code.
- **Fix:** B79 (see the bullet above), checked in the window tests, not in a real App window. With a graphics card the wait did not happen.

Parts of a slow frame:

- "ours": running the app and egui.
- "upload": egui's textures sent to the device.
- "drawing": tessellate, buffers, submit, and wait until the device is done. Tests that use `h.step` leave this part out.

Linux, longest of all frames while Adjust to Fit is up (about 1300-1500 frames over 4 s), in ms, first / second pick:

| Graphics card | 1200x800 | 6000x4000 |
|---|---|---|
| AMD Radeon RX 9070 XT (RADV, desktop) | 4.8 / 4.6 | 11.5 / 2.9 |
| AMD Radeon 8060S (in the processor, RADV, run machine) | 3.3 / 4.3 | 3.0 / 3.5 |

The parts of its first frames: ours 0.2-2.3, upload 0.0-0.1, drawing 0.1-2.1. The one longer frame anywhere was
22 ms, on the 9070 XT while the harness first started, before any photo was picked.

Windows, the slow frame, in ms:

| windows-vm (WARP) | Photo | Slow frame | ours | upload | drawing |
|---|---|---|---|---|---|
| first pick | 1200x800 | 438 | 0.7 | 0.0 | 437 |
| second pick | 1200x800 | 407 | 0.5 | 0.0 | 406 |
| first pick | 6000x4000 | 403 | 0.3 | 0.0 | 403 |
| second pick | 6000x4000 | 372 | 0.4 | 0.0 | 372 |

- Windows first pick, drawing split: tessellate 0.2, buffers 0.1, submit 0.3, waiting for the device 437.
- Other frames on WARP take 40-70 ms, nearly all drawing. The first frame of a start takes about 2 s, waiting for the device.

The preview's own times, on its thread:

- Linux RX 9070 XT, 1200x800: 14 ms first, 7 ms second.
- Linux 8060S, 1200x800: 18 ms. 6000x4000: 32-33 ms, of which the 900 px copy is 26-30 ms.
- windows-vm (WARP), 1200x800, 478x359 px preview: smaller copy 7 ms, scene 0.1 ms, vello work 24-53 ms, waiting
  for the drawn pixels to be read back 363-410 ms.

These came from temporary timing lines in the product code, removed again.

The real App window on Windows (same VM, instrumented build, `ui.py` from T59, window 1280x800, 1200x800 photo,
scrapbook with an empty photo frame):

- Longest wait: 950, 1017 and 1042 ms in three picks.
- Our code: under 1 ms each frame.
- Preview read-back: 943, 1011 and 1036 ms. This is longer than headless, because the window draws its own frames
  at the same time, about 190-330 ms apart (roughly 300 ms a frame).
- So the wait is the window's frame plus the preview drawing, on one software renderer.

B47's test on Windows (release):

- The test `a_large_photo_is_read_beside_the_window` measured 17.0 ms against 16 ms in the T59 run.
- Reruns passed twice: best Adjust to Fit 5.1 and 5.0 ms, New photo 7.0 and 5.9 ms, Change Picture under 1 ms.
- One run failed: Adjust to Fit 54.6 ms, New photo 96.7 ms. The host was at load about 19 on 16 cores, and Windows
  Defender was active in the VM.
- The slow step is always the first one after OK, the one that opens the window. Opening the picked file in that
  step took 0.3-44 ms.
- The test is wall-clock time and leaves out drawing. So the 17.0 ms was most likely a busy machine, not a freeze of
  its own. Which part of that step stretches under load was not split. Follow-up: T63.

**Not checked.**

- A graphics card on Windows, and Windows 10 or 11.
- NVIDIA and Intel graphics, and macOS.
- The real window's 950-1042 ms wait split into upload and drawing: only our code and the preview were timed there.
- The real App window with present on Linux. The timing tool (`journal/2026-12-29-R23-adjust-to-fit-slow-frame/zz_r23_timing.rs`) has no swapchain, present or vsync.
- Change Picture and New photo frames with this tool. Only picking for an empty photo frame was timed.
- Which part of B47's slow step stretches under load.

## The slow frame after the first large photo on Windows (R24)

Measured 2026-12-29. Details in `journal/2026-12-29-R24-first-large-photo-slow-frame/README.md`.

- **Answer.** The wait is the window's very first drawing on a new graphics device, in Windows' software renderer (WARP). It is not the photo.
- **What takes the time.** On a VM with no graphics card, that first drawing of an empty page takes 2.5 to 3.1 s. Before B79, the Adjust to Fit
  preview queued behind it, so the frame after the first OK waited 1.1 to 2.2 s.
- **Why the test saw it.** The test never waits for that first drawing. It times only `h.step`, not `h.render`.
- **Fix:** the test should wait for the first drawing before anything is timed. Filed as T78. Not changed in R24.
- **Not checked.** A graphics card on Windows, Windows 10 or 11, and the real App window. The cause of the 2.5 to 3.1 s is inferred, not measured.

## Setting the window up again (B70)

Details in `journal/2026-12-29-B70-window-set-up-race/README.md`.

- **When egui sets the surface up.** egui-wgpu calls wgpu's `Surface::configure`:
  - at the start,
  - on each size change,
  - on macOS also when a resize ends,
  - when the system says the surface is outdated or lost.
- **What can fail.** wgpu-core 30.0.2 (`Device::configure_surface`) waits for all work to finish, then checks that the queue is empty. If another thread submitted work meanwhile, it gives `ConfigureSurfaceError::GpuWaitTimeout` ("Failed to wait for GPU to come idle before reconfiguring the Surface"). Nothing timed out. wgpu's default handler panics.
- **Not only on Macs.** Reproduced on Linux, Vulkan, AMD (radv).
- **A failed configure.** The old surface stays as it was, at the old size. egui would then draw the new size into it, which is a further error. So it must be set up again before the next paint.
- **Decision.**
  - `src/app/surface.rs` lets only that error through. Any other error still ends the app, as before.
  - At the end of the App window's part of the next frame, it makes egui configure again before it paints. egui only does so for different settings, so the frame latency is switched between `Some(2)` and `None`, which wgpu takes as the same.
  - During that paint the window has the card alone. `src/page_render/turns.rs` makes the page renderer's other threads (page pictures, previews, publishing) wait before they hand over work. The wait ends when the next frame begins, or after 20 s at most. A hidden window is not drawn again, so the 20 s is what ends it there.
- **A lost surface.** egui makes a new one in the next paint. The window has the card alone for that too, because a surface that was never configured cannot be drawn to at all.
- **Not chosen.**
  - Keeping other threads off during every window event. The window would wait for a part of the pictures in each frame.
  - Wrapping eframe's event loop. Its errors at the start would be lost.
  - A patched copy of egui-wgpu.

## DirectX 12 before Vulkan on Windows (B78)

Details in `journal/2026-12-30-B78-crash-in-intels-vulkan-driver/README.md`.

- **Cause.** On Windows with an Intel UHD 620, Intel's Vulkan driver (`igvk64.dll`) crashes in
  `vkCreateDescriptorPool`, while the device is made at the start. The driver very likely reads its own
  uninitialised memory. Our code cannot avoid it.
- **Rule.** Built (B78, `src/app/device.rs`). On Windows, with `WGPU_BACKEND` not set: if a DirectX 12 adapter
  is a real card with wgpu's default limits, only DirectX 12 is allowed and Vulkan is not loaded. Otherwise wgpu
  chooses as before. `WGPU_BACKEND` still wins. It covers all cards, not only Intel.
- **Cost.** About 0.2 s or less on a later start, on one Intel card. The starts vary more than that. With no card,
  the software renderer opens after about 3.3 to 3.7 s.
- **Not used by the app.** `Gpu::headless` keeps wgpu's own choice (tests and the template maker). Tests that make
  their own instance need `WGPU_BACKEND=dx12` on such a card on Windows.
- **How to re-check.** In a Windows VM with a card slice (as in T84), start the release app 6 times with
  `WGPU_BACKEND` unset. Each start should open the App window, with the longest wait under 500 ms. Then run
  `tests/window_first_frame.rs` built for `x86_64-pc-windows-gnu`. With `WGPU_BACKEND=vulkan` it should still
  crash, which shows the setting still wins.
