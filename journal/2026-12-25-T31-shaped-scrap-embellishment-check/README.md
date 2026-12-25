# T31: a shaped paper scrap and shaped embellishments, compared with the original

F26 skipped this check. It is the check on a shaped paper scrap and a shaped embellishment, next to the original.
I ran it live this time. The bug it found was in our code, and I fixed it.

## What I did
- Copied T18's prefix to `context/wine-t28` (a reflink copy). Ran the original (full install, Wine) in a private
  headless sway + rootful Xwayland + `wine explorer /desktop=` (R11 recipe).
- Opened the projects from the command line. Took screenshots with `import -window root`. No clicks were needed.
- Wrote two hand-made projects with a small python script. The script is in the session scratchpad and is not committed.
  - `context/dumps/t28/t28-check/`: 8x8 in page at 200 dpi. Holds:
    - a brick paper scrap turned 30 degrees;
    - a brick paper scrap with Objects > `photoshape-apple`;
    - `test-photo.jpg` as an embellishment (Image Type 2) with the apple shape;
    - Crafty Charm 012 as an embellishment with the apple shape inverted.
  - `context/dumps/t28/t28-extra/`: a flipped brick paper scrap with `photoshape-arrow23`; an embellishment with
    T18's eraser; Crafty Charm 020 (a cup) flipped and plain.
- Screenshots at 64% zoom: `context/screenshots/t28/01-open.png` and `02-extra.png`. Page crops are
  `01-page.png` and `02-page.png` (page at screen 286,120, 1024x1024).

## What I found
- The original cuts a shaped paper scrap to its shape.
- The original never cuts an embellishment by a shape. Plain or inverted, the embellishment is drawn whole.
  This matches R8's UI list: Embellishment Properties has no Custom shape.
- The original does draw an embellishment's eraser and Flip Horizontal.
- Our code cut embellishments by their shape. That was a bug.

## What I changed
- `src/page_render/pictures.rs`: new `embellishment_look` drops the shape. Embellishments are drawn with it.
- `src/page_render.rs`: one match arm split so embellishments use `embellishment_look`. This file was not on the
  task's list. I changed it because it is the caller.
- The shape stays in the page model. Saving writes it back as it was read.
- `tests/page_render_masks.rs`:
  - `an_embellishment_is_flipped_and_erased_but_never_shaped` always runs, on synthetic pictures.
  - `a_shaped_paper_scrap_and_shaped_embellishments_look_as_in_the_original` uses the context files. It is skipped
    where they are missing. White-or-not agrees with the original at 99.4%, 100% and 99.4% of each object's pixels.
- Looked at a side-by-side picture by eye. Everything matched except the shaped embellishments, before the fix.
- `research/gallery.md` updated with these findings.

## Left behind
- `context/wine-t28`, `context/dumps/t28`, `context/screenshots/t28` (all git-ignored).
- Wine, Xwayland and sway are stopped.

## Not verified
- Real Windows. Only Wine was used.
- The embellishment eraser was compared by eye only. There is no pixel test for it.
- Flip Vertical on an embellishment was not tried. Only Flip Horizontal was.
- InvertEraser was not tried.
- The grey-to-alpha curve of the shape was not measured.
- Whether the original's editor can give an embellishment a shape another way (for example by copying its look) was
  not tried. The file was hand-made.
- Image Type 2 with a JPEG photo is not something the UI makes. The original drew it anyway.
