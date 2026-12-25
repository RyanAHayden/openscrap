# B4: ribbon text starts at the path's first point

B4 was filed by R20: ours centred the crafty ribbon's words on the path (ink from page x 1482), the original starts them at the first point (ink from 1446, path from 1439). T26 landed the same change after B4 was filed (`draw_on_path` starts at 0, and the baseline sits 0.09 em below the curve). So on main the bug is already gone. This task adds the check B4 asked for and proves it both ways.

## What I did
- New test `the_crafty_ribbon_text_starts_at_its_paths_first_point` in `tests/page_render_text.rs`: crafty page 1 at 200 ppi with the install's kawoszeh, the first page column of the ribbon's purple ink must be within 8 px of 1446 (the original's, read from `context/screenshots/f24/crafty-48.png` by R20). It skips when the `context/` files are missing.
- On main's code: **passes**, ink from page x 1443 to 2206 (original 1446 to 2194).
- With T26's change undone by hand (words centred on the path again, as before T26): **fails**, `our ribbon ink starts at page x 1459, the original's at 1446`. (1459, not R20's 1482, because T26 also moved the baseline below the curve, which lengthens the arc the words sit on.) I put the code back after; `src/page_render/ribbon.rs` is unchanged in this commit.
- So the bug was real on the old code and is fixed on main by T26; no product change here.

## Why T26 did not tick B4
T26 was a separate check (full-size compare against the running original at 100% zoom) and did not name B4; its test checks the overlap of all ink, not the start column against the 48% screenshot. Both now agree.

## What failed along the way
- I appended the new test with a shell heredoc, against the rule to edit with the file tool. Its content is the same; later edits used the edit tool.

## Not verified
- Save As Image of the original at full size (what R20 skipped): not done. It needs driving the original's export dialog under Wine; T26's 100% zoom screenshot of the running original stands in for it, and this test uses R20's 48% screenshot reading.
- The ink's right end (ours 2206, original 2194, 12 px longer): not asserted; T26 puts the difference down to letter turning and heavier strokes, not explained.
- Curves shorter than the words, and other alignments: no sample.
