# F22: Ribbon Text drawn along its curve

The page renderer now draws Ribbon Text along its curve, not as one straight line in its box.

## What I did
- The page model kept only the ribbon's box (the bounds of its curve), so the renderer could not tell an arch from a smile.
  - The crafty template's ribbon is a smile (middle control point lowest), so guessing an arch from the box was wrong.
  - Added `curve` to `TextItem` (`src/model.rs`): the control points as fractions of the box. Empty means the default arch (bottom-left, top middle, bottom-right), the shape the original gives new ribbon text.
  - `src/project_model.rs` fills it when loading. Saving was already right: it moves the saved points with the box.
  - These two files were not on the task's file list. The change is one field and one small function.
- `src/page_render.rs`: `ribbon_path` makes the smooth curve through the control points (a Catmull-Rom spline, for the original's smoothness 1). Each glyph stands on the curve, turned with it at its middle. The words are centred along the curve.
- `tests/page_render_ribbon.rs`: the default arch's shape; text on an arch has its ends lower than its middle; text on a smile the other way; the crafty template's ribbon keeps its smile when loaded.
- Compared our crafty page 1 with the original's `_pgImage_0.jpg` (136 px). "Ribbon Text" follows the same smile in the same place.
  - A test measures the purple ink. Both start at column 83, and the mean row is 113.7 for the original and 113.0 for ours. Both dip in the middle.
  - So putting the baseline on the curve matches the original, within a pixel at this size.
  - Our words end 4 px further right, because they are in sans-serif, not kawoszeh.
- The spec review found that a zero-length last piece made glyphs past the end jump to the start. Fixed in `point_along`.
- `cargo fmt` also reformatted three files I did not change (`src/sbm.rs`, `tests/features.rs`, `tests/sbm_read.rs`). I put them back.

## Not verified
- How the original places the words along the curve: centred, from the start, or stretched to fit. The only images of it are 136 px page images, where centred matched. The running app at full size was not used.
- `DistBelowPath` (-3 in every file) is not used: the baseline sits on the curve. A 3 px offset at 200 dpi is too small to see in a 136 px image.
- The original's smoothing for Smoothness other than 1 is not modelled. Every file seen has 1 or 0.5. The spline always passes through the control points.
- The font: the crafty ribbon is in kawoszeh, which F23 handles. Until then it is drawn in the default sans-serif.
