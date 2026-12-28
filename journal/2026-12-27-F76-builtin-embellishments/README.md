# F76: built-in embellishments

openscrap now comes with 54 transparent PNG embellishments in 4 sets. The pictures total 7.2 MB. Each set has a 100 x 100 JPEG icon.

## What was built

- Files:
  - `assets/Gallery/Images/Embellishments/`: the 4 sets, 54 pictures and 4 icons (new).
  - `tools/make_embellishments.py`: draws every picture and icon (new).
  - `tests/builtin_embellishments.rs`: 5 tests on the built-in set (new).
  - `assets/LICENSES-embellishments.md`: where the pictures came from, their licence, and every name (new).

## Decisions

- Set names: Tape & Fasteners, Ribbons & Tags, Hearts & Stickers, Botanicals & Frames.
- The drawing script is in `tools/`, outside `assets/`. A release build carries all of `assets/` inside the program. F73 covers this, and its work is in progress.
- Sizes are at 200 pixels to the inch. One picture pixel is one page pixel (`research/adding-pictures.md`). So washi tape is about 5 in long.
- No drop shadow is baked in. A picture's Shadow setting in the app adds one.
- Licence: CC0.

## Checked

- Contact sheets of all pictures, on a blue-grey ground.
- Some pictures at full size, on white.
- Ran the script twice. The files came out byte-identical.
- `tests/builtin_embellishments.rs` checks:
  - the count and the sets;
  - the alpha channel and a clear edge;
  - frames open in the middle;
  - the icons;
  - the licence list.

## Fixed on the way

- Hearts were clipped at the pattern's edge on Washi Tape Hearts.
- A pushpin was cropped in its set icon.

## Not verified

- Not seen in the running app's Select Embellishment window. The code that finds the built-in assets (F73) is not on main yet.
- Redrawing on another machine may give slightly different bytes, with other versions of rsvg-convert or ImageMagick.
