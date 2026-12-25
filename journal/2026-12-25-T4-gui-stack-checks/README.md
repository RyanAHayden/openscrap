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
- `done` refused to leave "real mouse in a real window" to a person, so I ran it myself. I added a window
  mode to the editor (eframe) and wrote `vpointer`, a virtual mouse using the wlroots
  zwlr_virtual_pointer_v1 protocol. In the headless sway, real compositor input moved, rotated, resized,
  deselected and reselected the photo. Undo then brought back the start page, three times with the Undo
  button and once with Ctrl+Z typed by `wtype`.
- Timed a 3600x3600 page: 26 ms to render and read back.

## What I tried that failed
- Registering an `Rgba8UnormSrgb` view of the vello texture with egui: the page came out too dark
  (mean diff 28 of 255). The plain `Rgba8Unorm` view matches exactly. Kept as `PAGE_VIEW=srgb`.
- An sRGB view with the texture's STORAGE usage: wgpu rejects it; the view needs `usage: TEXTURE_BINDING`.
- egui_kittest panicked with no fonts until egui's `default_fonts` feature was on.
- The first scripted drags missed: the canvas sits 8 px inside the panel margin. The script now reads
  the canvas origin from the editor. A text corner handle below the canvas got no events; I moved the text
  up first.
- `swaymsg seat seat0 cursor press`: does nothing, because the headless seat has no pointer device. `wlrctl`
  can only click, not drag, which is why I wrote vpointer.
- `wtype` Ctrl+Z right away was lost: the virtual keyboard was gone before winit bound it. With
  `wtype -s 800 …` it works.
- In eframe the canvas is at (0,0), not (8,8) as in egui_kittest. The first window script missed the
  rotate handle until I fixed the offsets.
- `SLINT_BACKEND=winit-skia-vulkan` is not a renderer name winit knows (it fell back to femtovg).

## Not verified
- The feel with a physical mouse or touchpad, and HiDPI: the window run used a virtual mouse in a headless
  sway at scale 1, and nobody watched it live.
- Interaction in iced or slint: only egui (the pick) was driven.
- Text beyond one Latin font with no wrapping (RTL, emoji, the original's fonts, editing).
- PDF in viewers other than poppler; no ICC or print settings.
- Large-page memory use; speed was measured once on a fast desktop GPU.
- slint skia-vulkan, and which GL driver the headless sway gave slint.
- Windows/Wine: Linux only.
