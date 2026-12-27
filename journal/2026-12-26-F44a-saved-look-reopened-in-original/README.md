# F44a: a saved project with a changed picture look opens and draws right in the original

The original 2.0.7.0 opens a project file that openscrap saved with a changed picture look. It draws the page the same as ours. The one mismatch is the journal text, which is a little off in letter spacing. No product change was needed for the look. The text drift is filed as B15.

## What I did

- Wrote a project file with the test `a_look_is_saved_in_the_originals_numbers_and_read_back` in `tests/page_render_picture_look.rs`. It has:
  - one 8 x 8 inch page at 200 per inch;
  - one 400 x 300 photo, cropped to half width and half height, from 0.25 and 0.5;
  - flip left-right;
  - transparency 30;
  - its own shadow: angle 90, distance 20, blur 4, half see-through black;
  - Adjust color: hue +20 degrees, saturation +0.1, lightness +0.05;
  - a journal text "words", 12 pt, no typeface named.
- Ran the original in a private Wine prefix, `context/wine-f44a`, on a private headless sway at 1600 x 1000 and Xwayland :144. The project was copied to `C:\f44a` and opened from the command line. It opened with no message.
- Exported the page with Save As Image, Full Size, PNG. The image is 1600 x 1600.
- Compared the export with ours.
- In the original, pressed File > Save and compared the saved file with ours.
- Added a test, `a_project_we_saved_looks_the_same_in_the_original`. It checks two things:
  - openscrap still writes exactly the file the original opened;
  - the page matches the export, with the text box left out.
  - It skips when `context/dumps/f44a` is missing.
  - The pixel loop moved into a helper. `pages_match_the_originals_own_export` uses the same helper.
  - All 15 tests in the file pass.

## Difference from the original

Mean difference is out of 255. The second column is the share of pixels more than 16 off.

| Area | Mean difference | Pixels more than 16 off |
| --- | --- | --- |
| Whole page | 0.056 | 0.025% |
| Whole page, without the text box | 0.032 | 0.000% |
| Text box, 800,800 to 1200,1000 | 0.76 | not measured |
| Box round the photo, 440 x 340 px | 0.54 | not measured |

- The largest single difference without the text is 19. It is on the hard edge inside the enlarged photo. That is the known sharpening of enlarged pictures, and it is not matched.
- The picture look has no mismatch.

## The text mismatch

- The original and ours use the same size and the same amount of ink.
- The original's word is 89 px wide. Ours is 88 px wide.
- The letters drift. By the "s" they are up to about 0.7 px to the right.
- Likely cause, not checked: the original puts each letter on a whole pixel, with rounded advances. Ours uses fractions.
- Filed as B15. It is low priority, after F46.

## What the original changed on saving

Every look number we wrote came back unchanged. Three things changed:

- The page's Thumbnail path was filled in.
- FlipX went from 1 to 0 beside the mirrored matrix. F44 saw the same.
- The text's empty Typeface became "Arial".

## Files

- Git-ignored, in `context/dumps/f44a`:
  - `save.sbm`: our file.
  - `save-by-original.sbm`: the file the original saved.
  - `p1.png`: the original's export of the page.
  - `ours-theirs-difference.png`: the strip of ours and theirs with the difference.
  - `Resources`.
- Git-ignored, the Wine prefix: `context/wine-f44a`.
- Changed in git: `tests/page_render_picture_look.rs`.

## Follow-up

- B15: the journal text letters drift from the original's. Find out if the original rounds each letter's advance to whole pixels, and do the same.

## Not verified

- Real Windows. All runs were under Wine 11.
- The cause of the text drift.
- Other look combinations that we save, reopened in the original: vertical flip, absolute hue and saturation, global shadow, eraser, shape, paper scraps, and embellishments.
- The re-saved file was compared as text only. It was not exported again.
