# T18: rotation, flips, shape, eraser and the selected outline, checked in the running original

Three checks were left by hand. The runner person added a fourth mid-run: the eraser. I ran all four live in the
original, then read the saved files with openscrap's project reader.

## What I did
- Copied the prefix to `context/wine-t18` and ran the original in a private headless sway, with a rootful
  Xwayland `:58` and `wine explorer /desktop=sb,1290x910` (R11 recipe). Input came from a python-xlib XTEST
  helper kept in the session scratchpad (not committed). Screenshots came from `import -window root`.
- Project: a copy of T21's `s-photo` (a brick paper scrap and a 300x200 photo). Saved with Ctrl+S after each
  step, as `context/dumps/t18/1-shape.sbm` to `6-rotated.sbm`.
- Shape (F5): Objects > `photoshape-arrow23` on the photo.
  - White keeps. With Invert, black keeps and the arrow becomes a hole.
  - The shape is stretched to the frame.
- Eraser: one drag over the photo. The saved project has `ApplyEraser=1`,
  `EraserFile=AutoPlay\Images\eraser_976f9e6f.png`, and `EraserTransforms` SourceWidth/Height 300/200.
  - The eraser file is a 300x200 8-bit grayscale PNG: white keeps, black is erased, the edge is soft.
  - The Eraser dialog shows the photo without the shape.
- Flips (T3): Flip Horizontal, then Flip Vertical.
  - The saved flags plus one Preadjust matrix: sx -1, sy -1, tx 300, ty 200.
  - The eraser flips with the photo. The shape does not.
  - The corner points do not change with flips.
- Turn (T3): clockwise. The saved turn is +38.84 degrees. The corners keep their unturned-frame order.
  openscrap's page model reads 38.84.
- Selected outline (T15): same colour in both, 152,176,192.
  - Original: a 1 px line with a faint blend, 8 round handles about 9 px across (fill 247,250,246), no rotate handle.
  - openscrap: a 2-point line, 8 square 7-point handles, and a rotate circle on a stalk.
- openscrap side:
  - New `tests/project_saved_by_app.rs`. The always-run test builds the last save from the hand-written photo
    fixture, using the original's numbers. It checks shape, eraser, flips, turn and write-back.
  - A second test reads the real saves when `OPENSCRAP_SAVED_BY_APP` names a folder. I pointed it at `context/dumps/t18`.
  - I opened the same project in `openscrap --editor` in a headless sway with the default renderer. The pixman
    renderer and Xwayland gave wgpu no usable adapter: vello panicked with "Too many bindings of type
    StorageBuffers ... limit is 0", and on X11 it said "No suitable graphics adapter found".
  - I clicked the photo with the repo's `research/gui-stack/vpointer` helper and took screenshots with grim.
- Findings written:
  - `research/project-format.md` (T18 findings)
  - `research/gallery.md` (A shape on a photo, compared with openscrap)
  - `research/ui-colours.md` (Selected-object outline on the page)

## Results in openscrap
- The turn draws right.
- No flips, no shape and no eraser are drawn.
- The 100x100 brick paper scrap is stretched over the whole scrap. The original tiles it at its own pixel size.

## What got in the way
- The first turn try, with the photo's corner on the page's top edge, did nothing. Moving the photo onto the page
  first worked.
- The Eraser dialog opened half off the 1290x910 desktop. I dragged its title bar back.

## Follow-ups
- Filed `F26`: page renderer applies a picture's flips, shape and eraser, as the original draws them.
- Filed `B3`: paper scrap drawn stretched instead of tiled.
- Noted on T21 that the original draws 8 round handles and no rotate handle. openscrap draws square handles and a
  rotate circle on a stalk. The outline colour matches.

## Left behind
- `context/wine-t18` (about 940 MB), `context/dumps/t18`, `context/screenshots/t18` (all git-ignored).
- Wine, Xwayland, sway and the editor are stopped.

## Not verified
- Each fact comes from one sample.
- InvertEraser was not found in the Eraser dialog and was not tried.
- A flip after the turn was not tried.
- Shapes on embellishments were not tried.
- The saved files were not reopened in the original.
- Colours were read under Wine's theme. Real Windows was not checked.
- openscrap has no shape renderer, so the shape comparison is against openscrap drawing no shape.
- The original's handle size was read at 48 % zoom only.
