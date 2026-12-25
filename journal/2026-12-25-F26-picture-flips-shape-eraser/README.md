# F26: the page renders a picture's flips, shape and eraser

T18 found openscrap drew the whole photo, unflipped. This entry makes the page renderer apply the picture look as the original draws it. It also checks the result against the original.

## What I did
- Glossary term "Picture look" added to GLOSSARY.md: how a picture is shown in its frame, with its flips, shape and eraser.
- `src/model.rs` (not on the task's file list, but the editor renders the page model, so it needs this too):
  - New `PictureLook` (flip_x, flip_y, shape, eraser) and `Mask` (source, invert).
  - `Item` gets a `look` field. It is plain by default.
  - New `Page::set_look`.
- `src/project_model.rs`: new `picture_look()` reads the picture look when a project loads.
  - Flips come from ImageTransforms FlipX and FlipY.
  - Shape comes from ApplyShape, InvertShape and ShapeFile.
  - Eraser comes from ApplyEraser, InvertEraser and EraserFile.
  - A shape or eraser that is not applied, or has no file, is left out.
  - Saving is unchanged. The object as read is written back.
- `src/page_render.rs`:
  - `Images::mask` reads a mask file as an opaque grey picture. Brightness times opacity. If inverted, 255 minus that. Cached.
  - `draw_with_look` mirrors the picture by its flips, inside vello layers.
  - It then cuts the eraser as a luminance mask. The eraser is mirrored with the picture.
  - It then cuts the shape as a luminance mask. The shape is stretched over the frame and not mirrored.
  - Used for photos, embellishments and tiled paper scraps.
  - A mask file that is not found cuts nothing.
  - Module doc fixed. Ribbon text now starts at its curve's start, which T26 had left stale.
- `tests/page_render_masks.rs` (new). Five tests on pictures the test writes, a photo with four coloured quarters and masks:
  - plain
  - flips
  - shape and inverted shape
  - a grey mask shows half
  - eraser flips with the picture, shape does not
  - inverted eraser
- Sixth test is T18's skipped check. It loads T18's save `5-flipxy.sbm` from `context/dumps/t18`. That save has both flips, an inverted shape (`photoshape-arrow23`), one eraser stroke, on brick paper.
  - It compares with the original's 145% screenshot, `context/screenshots/t18/15-crop.png`. The photo corner is at (40, 28), found from the selected outline.
  - Ours keeps and cuts the photo where the original does. That is 99.6% of 101009 classified pixels. The original keeps 35334 and cuts 65675.
  - Side by side, they look the same.
  - It skips where the context files are missing.
- `research/gallery.md` and `research/project-format.md` now say openscrap draws the picture look.

## Not verified
- InvertEraser in the original. I found no switch for it in the Eraser dialog. Ours inverts the eraser the way the shape is inverted.
- The grey-to-alpha curve. Ours is linear in brightness. The original was judged by eye only.
- Whether the original uses brightness, red or alpha of a colour mask. Ours uses brightness times alpha.
- Shapes on paper scraps and embellishments, compared with the original. Only the photo was compared. T7 saw a shaped paper scrap.
- A missing mask file. Ours cuts nothing. The original's behaviour is unknown. Missing mask files are not listed among a page's missing pictures.
- The original draws the shape's edge with hard steps at 145%. Ours is smooth. I saw this in the screenshot. I did not match it.
- Flips after a turn.
- A flipped paper scrap: ours mirrors its tiling inside the frame. Not compared with the original.
- An inverted mask with see-through parts: ours keeps the picture there (see-through counts as black). No such mask was tried in the original.
- Flips are read from the `FlipX`/`FlipY` flags, not the Preadjust matrix. Every save seen has the two agree (R12, R15, T18).
- Real Windows was not used.
