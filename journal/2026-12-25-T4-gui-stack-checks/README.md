# T4 Run the checks R5 skipped (GUI stack)

All five skipped checks now pass, and the R5 pick (egui shell, vello page renderer) stands. Details and
evidence are in `research/gui-stack.md`, section "The checks R5 skipped (T4)".

## What I did
- `research/gui-stack/editor/`: a page model with a photo and a text item. It renders with vello into a
  wgpu texture, and egui shows that texture on the same wgpu 30 device. Drag, rotate and resize handles
  work in the item's rotated frame, with an undo stack. Text is laid out with parley; vello draws the
  glyph runs and krilla writes them to the PDF. PNG and JPEG come from a texture readback. A scripted
  egui_kittest session checks 13 things (all PASS) and writes screenshots and exports.
- `research/gui-stack/slint-gpu/`: the R5 slint page plus rotated text, in a real window, once per renderer.
  I ran it in a private headless sway (`WLR_BACKENDS=headless`, its own socket), so nothing opened on the
  desktop, and stopped that sway afterwards. femtovg, femtovg-wgpu and skia-opengl rotate. The software
  renderer does not, under either property name. A grim shot of the headless output matched the snapshot.
- Timed a 3600x3600 page: 26 ms to render and read back.

## What I tried that failed
- Registering an `Rgba8UnormSrgb` view of the vello texture with egui: the page came out too dark
  (mean diff 28 of 255). The plain `Rgba8Unorm` view matches exactly. Kept as `PAGE_VIEW=srgb`.
- An sRGB view with the texture's STORAGE usage: wgpu rejects it; the view needs `usage: TEXTURE_BINDING`.
- egui_kittest panicked with no fonts until egui's `default_fonts` feature was on.
- The first scripted drags missed: the canvas sits 8 px inside the panel margin. The script now reads
  the canvas origin from the editor. A text corner handle below the canvas got no events; I moved the text
  up first.
- `SLINT_BACKEND=winit-skia-vulkan` is not a renderer name winit knows (it fell back to femtovg).

## Not verified
- Real mouse in a real window: the interaction ran as synthetic events in egui_kittest, headless. It shows the
  logic, not the feel.
- egui and vello in an eframe window presenting to a surface: only the offscreen egui_wgpu renderer was used.
- Interaction in iced or slint: only egui (the pick) was driven.
- Text beyond one Latin font with no wrapping (RTL, emoji, the original's fonts, editing).
- PDF in viewers other than poppler; no ICC or print settings.
- Large-page memory use; speed was measured once on a fast desktop GPU.
- slint skia-vulkan, and which GL driver the headless sway gave slint.
- Windows/Wine: Linux only.
