# F44: the page draws a picture's crop, transparency, shadow and colour

The task added the rest of the picture look: crop, transparency, shadow and Adjust color. The page now draws them as the original does. Checked against the original's exports, the pages match closely, except a shaped embellishment (drawn whole, as on the original's screen) and our own missing-photo placeholder.

## What I did
- `src/model.rs`: `PictureLook` gets Crop, Shadow, ShadowStyle and AdjustColour. `Page::global_shadow` and `Page::set_shadow` are new.
- `src/project_model.rs`: reads the whole look. It now writes back a changed crop, flip, transparency, shadow and Adjust color, also for new objects. Before, look changes were not saved. A changed shape or eraser is still not saved (noted on F45 and F53). A changed global shadow is passed to text that uses it.
- `src/page_render/shadow.rs` (new): the shadow is made on the CPU and kept per picture. Moving a picture reuses it.
- `src/page_render/pictures.rs`:
  - Crop, opacity and colours are drawn.
  - Flipped paper tiles are fixed. They were mirrored across the whole scrap, which was wrong.
  - An eraser on a paper scrap covers its first tile.
  - Empty frames get the look.
- `src/page_render/gpu.rs`: on the task's list, but it needed no change.
- `tests/page_render_picture_look.rs` (new): 14 tests. The last one compares 7 pages with the original's exports. It skips when `context/` is missing.
- `tests/page_render_masks.rs`: one line to fill in the new fields.

## How the original was run
- Headless sway, Xwayland and a Wine desktop, driven with xdotool.
- A python generator made the test projects. It is not committed.

## Difference from the original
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

- The mixed page's gap is nearly all from the shaped embellishment. The original cuts the picture too, and we do not.
- The empty-frames gap is mostly our own missing-photo placeholder and the letter edges of the prompt.

## What failed
- f25's Ghidra project belongs to another account, so the program was imported afresh.
- My first test files had the eraser's mirror matrix wrong, and an eraser of the wrong size. Those pages were exported again.
- The review found that new items ignored a changed global shadow, and that new objects got the wrong shadow size on pages not at 200 per inch. Both are fixed and tested.
- An older test caught saved shadow and colour numbers with 17 digits. They are now cut to 16, as the original writes.
- The whole suite on the final code: 247 tests pass, 2 fail (`tests/editor.rs` new_ribbon_text_in_another_font..., `tests/text_metrics.rs` builder_marker_measures...). F44 does not touch the code they test; F29's session saw the same two on this machine and traced them to a missing fallback font. Filed as B11.
- After the "Publish Complete" box, the first click is swallowed. Click a tab twice.

## Not verified
- Whether the original gives new text the page's global shadow. We do.
- Real Windows. All runs were under Wine 11.
- Shadows of text and groups are not drawn. Text's shadow is only kept and passed on.
- Whether Global reaches groups or text in the original. We pass it to text by inference, not to groups.
- Whether enabling a first global shadow turns on the page's Enabled.
- Blur rounding at zooms other than 70% and 141%. We round to the nearest pixel. At 141% the original looked like 12 where rounding gives 11.
- How the original changes a crop when Change Picture is used. We keep the same share of the new picture.
- The crop shift of paper scraps beyond the three offsets measured.
- Erasers of another size than the picture.
- The sharpness of enlarged pictures is not matched.
- The look2 project was not re-saved by the original.
- Files we save with new looks were not reopened in the original (filed as F44a).
