# Picture look: crop, transparency, shadow and Adjust color

Findings from F44. The original is 2.0.7.0 under Wine 11. Facts are measured from Save As Image > Full Size > PNG
exports of two hand-made projects, unless a line says otherwise. Terms are in GLOSSARY.md: Picture look, Page model,
Project file.

## Adjust color

- Works in HSL, per pixel.
- Hue, relative: added, as a share of the colour circle. It wraps round.
- Hue, absolute: every pixel gets the hue.
- Saturation, relative: s + v(1 - s) when v > 0; s(1 + v) when v < 0.
- Saturation, absolute: replaced.
- Lightness: always relative, with the same rule as saturation.
- The result is cut down, not rounded.
- Check: 16 settings on a 360 x 360 colour chart. At most 1 of 255 off.
- Our own decision (B32): a large picture is recoloured beside the App window, on a thread of its own. Old colours show until the new ones are ready, and the window redraws by itself.
- Our own decision (B32): Publish and Thumbnails wait for the right colours, so exports never show old colours.

## Shadow

- Drawn under the picture.
- Its shape is the picture's own alpha x eraser x shape, in the shadow colour.
- Then it is multiplied by the picture's transparency. A see-through picture shows its own shadow through it.
- Offset = distance x (cos, sin) of the file's angle, with y pointing down.
- File angle = dialog angle + 90 degrees.
- Dialog angle: 0 is straight down, 90 left, 180 up, 270 right, 315 bottom right.
- Distance and blur are page pixels at any page resolution (checked at 100 and 200 per inch).
- Distance and blur scale with zoom on screen.
- Blur radius r is a triangle ("stack") blur. Weights are r + 1 at the middle, falling to 1 at the ends.
- It runs rows, then columns, on the page, even for a turned picture.
- A straight edge goes 1, 3, 6, 10, 15 ... out of (r + 1) squared. Exact match for r = 8.

## Global shadow

- The page drawing uses only the object's own shadow (`<Shadow>` in the Project file).
- An object with GlobalShadowEnabled="1" and its own Enabled="0" draws no shadow.
- Shadow Settings on such an object opens with the page's GlobalShadow values.
- OK copies the new values into the page's GlobalShadow.
- OK also copies them into every other object on the page with GlobalShadowEnabled="1". Each keeps its own Enabled.
- The page's Enabled was left as it was.
- One run, two photos, saved file compared.

## Crop

- The picture is mirrored first (Preadjust matrix).
- Then the region from (tx, ty), sized SourceWidth x sx by SourceHeight x sy, fills the frame.

## Flips

- Flips are drawn from the Preadjust matrix, not from FlipX and FlipY.
- FlipX="1" with an identity matrix is not mirrored.
- FlipX="0" with a mirrored matrix is mirrored.
- Opening and saving the hand-made file rewrote FlipX and FlipY as 0 beside mirrored matrices.
- The app-made file (T18) has both flags in step with the matrix.

## Eraser

- Laid over the picture's own pixels, so it follows the crop.
- Its mirror is its own matrix in EraserTransforms. The app keeps it in step with the picture's (T18).
- An eraser whose size is not the picture's was ignored in the export (one hand-made case).
- Ours stretches such an eraser over the picture.
- openscrap writes a changed eraser since F53: a new file on each OK (see `research/effects.md`, section 10).

## Shape

- Stretched over the frame. Not cropped, not mirrored.
- Grey is linear.

## Paper scraps

- A flip mirrors each tile about the picture's own width. It does not mirror the whole scrap.
- An eraser covers the first tile. Its edge pixels run on beyond it.
- A crop only shifts the tiles, with no scaling.
  - Right by tx / SourceWidth x frame width.
  - Down by ty / SourceHeight x frame height.
  - Three offsets measured.
- The app has no Crop for paper scraps.

## Embellishment with ApplyShape="1"

- The app's UI cannot make one.
- On screen the picture is whole, but its shadow is cut by the shape.
- The export cuts the picture too.
- openscrap draws what the screen shows (T31).

## Photo frames

- Empty photo frames take transparency, shape and shadow.
- The prompt is drawn over them unchanged.
- A missing photo shows "Error loading photo: <name>" in the grey frame, with its shadow.

## Enlarged pictures

- The original sharpens hard edges a little: an overshoot of about 20 of 255 beside the edge.
- openscrap's enlargement is plain smooth. Not matched.

## Comparison with the original's export

Mean difference is out of 255. The second column is the share of pixels more than 16 off.

| Page | Mean difference | Pixels more than 16 off |
|---|---|---|
| Adjust color | 0.066 | 0% |
| Crop and transparency | 0.167 | 0.64% |
| Shadow | 0.033 | 0% |
| Shadow on green, with a page global shadow | 0.023 | 0% |
| 100 per inch | 0.050 | 0.02% |
| Mixed, whole page | 0.955 | 1.30% |
| Empty frames, whole page | 1.016 | 4.29% |

- Mixed page: nearly all the difference is from the shaped embellishment above.
- Empty frames page: mostly our missing-photo placeholder and the letter edges of the prompt.

## A project saved by openscrap

- A project with crop, flip, transparency, shadow and Adjust color, saved by openscrap, opens and draws the same in the original.
- Whole page mean difference 0.056. Share of pixels more than 16 off: 0.025%.
- Without the text box, mean 0.032 and 0.000% off.
- The journal text is the one mismatch: the original's word is 89 px wide, ours 88. Filed as B15.
- The original's own File > Save changed three things:
  - Thumbnail path filled in.
  - FlipX went from 1 to 0 beside the mirrored matrix (as in F44).
  - Empty Typeface on the text became "Arial".
- Every look number we wrote came back unchanged.

## Files

- `context/dumps/f44/look` and `context/dumps/f44/look2`: the two projects, with exports `p1.png` to `p4.png`.
- `context/dumps/f44/look-saved.sbm`: the project as saved by the original.
- Wine prefix: `context/wine-f44`.
- `context/dumps/f44a`: the project saved by openscrap (`save.sbm`), the file the original saved (`save-by-original.sbm`), the export `p1.png`, and the strip `ours-theirs-difference.png`.
- Wine prefix: `context/wine-f44a`.
- All are git-ignored.
- Test: `a_project_we_saved_looks_the_same_in_the_original` in `tests/page_render_picture_look.rs`. Skips when `context/dumps/f44a` is missing.

## Not verified

- Real Windows. All runs were under Wine 11.
- Blur rounding at zooms other than 70% and 141%. At 141% the original looked like 12 where rounding gives 11.
- How the original changes a crop when Change Picture is used.
- The crop shift of paper scraps beyond the three offsets measured.
- Erasers of another size than the picture.
- The enlarging sharpness, which is not matched.
- The look2 project was not re-saved by the original.
- Look combinations we save, other than the crop, flip, transparency, shadow and Adjust color project, were not reopened in the original: vertical flip, absolute hue and saturation, global shadow, eraser, shape, paper scraps, and embellishments.
- Whether the original rounds each letter's advance to whole pixels (B15).

## A page with more picture than the graphics card's atlas holds

This is openscrap's own decision (B29), not a finding about the original.

- Limit: 8192 x 8192 pixels in total for one page's pictures, the atlas size.
- When a page is over the limit, its biggest pictures are drawn from scaled-down copies.
- The longest side is cut 5% at a time until all fit.
- Only for drawing. Saved files and the pictures themselves are never changed.
- Exports are drawn the same way.
- Code: `src/page_render/copies.rs`.
