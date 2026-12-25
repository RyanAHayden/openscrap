# R5 GUI stack research

Built one offscreen prototype each for egui, vello, iced and slint (`research/gui-stack/`), and wrote
`research/gui-stack.md` with the recommendation (egui shell + vello page renderer; needs the person's pick).

## What I tried that failed
- slint software renderer: ignores `rotation-angle` (image drawn unrotated). GPU renderers need a window; no display here.
- iced stock image widget: `Floating` rotation clips to the unrotated box, `Solid` squashes the image.
- egui_kittest / vello: first attempts failed on API names (0.38 / 0.12); fixed.

## Not verified
- Interaction (drag/resize/rotate/undo), rotated text, PDF/JPEG export, large-page speed: not prototyped.
- Slint with a GPU renderer: no display to run a window.
- egui showing a vello texture: not tried.
- Windows/Wine: Linux only.
