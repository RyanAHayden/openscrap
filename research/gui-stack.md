# GUI stack for the page editor (R5)

Question: which Rust GUI stack for the page editor? The editor is a canvas of layered photos, papers,
embellishments and rotated text, with drag / resize / rotate, undo, and export to PNG, JPEG and PDF.

**Recommendation (needs the person's pick): egui (eframe) for the app shell, and our own page renderer on
vello, drawn into a texture that egui shows.** The page renderer is one module that turns a `Page` into
pixels. The canvas and the export both call it, so the export matches the screen. egui does the panels,
toolbars, dialogs, hit-testing and handles. Details and the alternatives are below.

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

## Findings per stack

**egui.** `Image::rotate(angle, origin)` and `paint_at` draw a rotated textured quad with correct edges.
Immediate mode suits a page editor: each frame we paint the page and read the pointer, so drag, resize and
rotate handles are plain code over our own `Page` model, and undo is a command stack we own. The UI chrome
(panels, menus, colour pickers, dialogs) comes free. Weak spots: text layout is egui's own (rotated text works
through `TextShape` with an angle, not prototyped), no built-in PDF, and the look is "tool" rather than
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
(the one that can run headless) ignored rotation in this prototype (a setup mistake on my side was not ruled out
beyond the minimal `Image` with `rotation-angle` directly under `Window`). Rotation needs the femtovg, skia or
vello renderers, which need a window and GL/Vulkan context; there is no display on this machine, so that
was not run. Its licensing (GPL, royalty-free or commercial) is also a cost for a project that may be shared
as source; check before choosing it.

## Why this pick

- The hard part of this app is the canvas, not the widgets. Whatever we choose, we write the canvas. So
  choose the renderer for the canvas (vello) and the lightest shell that gets out of the way (egui).
- One renderer for screen and export means PNG and JPEG are a texture readback plus an encoder (the same
  readback was done in the vello prototype). PDF is a separate step: walk the same `Page` and emit a PDF
  (e.g. a PDF crate), embedding images; that was not prototyped.
- Fallback if vello is too unstable: egui's own painter for the canvas, with a CPU export path (tiny-skia).
  The prototype shows egui draws rotated images correctly, so the editor can start on it without vello and swap the
  renderer behind the page-render module later.

## Not verified

Nothing below was tested; the prototypes cover only "build and draw one rotated image offscreen".

- Interaction (drag, resize, rotate handles, selection, undo) in any stack: no display here, so no window was opened.
- egui showing a vello texture live (via egui_wgpu): version pairing of egui's wgpu and vello's wgpu not checked.
- Rotated text quality and layout in any stack.
- PDF export, JPEG encoding, and large-page (e.g. 12x12 in at 300 dpi = 3600x3600) render speed and memory.
- Slint with a GPU renderer (femtovg/skia/vello): rotation is documented, not seen here.
- iced `Rotation::Floating` clipping might be avoidable with a layout trick; only the two stock modes were tried.
- Windows/Wine behaviour; all runs were native Linux with a Vulkan GPU.
- Dependency counts include test helpers and are only a rough size guide; build times were not measured cleanly.
