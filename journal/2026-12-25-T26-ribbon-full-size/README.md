# T26: the ribbon text checked against the running original at full size

F22 compared the ribbon text only in the 136 px page images. This entry runs the check at full size against the original, and moves the ribbon text to match it.

## What I did
- Ran Scrapbook MAX! 2.0.7 under Wine with a copy of the prefix (`context/wine-t26`). Headless sway, rootful Xwayland on `:47`, Wine desktop at 1600x1300. Input went through XTEST, from a python-xlib helper kept in the session scratchpad (not committed).
- Opened the Crafty Charm template from `C:\t26\crafty`. Not from Documents, because Wine links that folder to the real home folder.
- Zoomed to 100% with Ctrl + wheel. Screenshot in `context/screenshots/t26/ribbon-100.png` (git-ignored). Page coordinates came from the status bar at two points: screenshot pixel + (823, 1061).
- Rendered openscrap's crafty page 1 at 200 ppi with the install's fonts (kawoszeh). Compared the purple ribbon ink pixel by pixel, over shifts up to 30 px.
- Findings are in `research/ribbon-text.md` (new):
  - The original starts the words at the start of the curve. It does not centre them. Centred (as F22 had it), ours lay 24 px right and 9 px above.
  - The baseline sits about 15 px (0.09 em) below the curve. On the curve, ours was 12 px high.
  - Spreading the letters to fill the curve made it worse: 0.41 covered, against 0.58 without it.
  - The original's strokes are a little heavier, and it draws a drop shadow. So at best 0.58 of its ink can be covered.
- `src/page_render.rs`, `draw_on_path`:
  - Words start at the path's start.
  - New constant `RIBBON_BASELINE_BELOW = 0.09` em.
  - Now, in place, ours covers 0.52 of the original's ribbon ink. The best is 0.58, when moved (4, -2) px.
- `tests/page_render_ribbon.rs`:
  - New test `the_crafty_templates_ribbon_matches_the_original_at_full_size`. It skips where the `context/` files are missing.
  - The two arch and smile tests now use 30 pt text, so the words run the curve's whole length. They start at the start now.
  - The 136 px page-image test still passes.
- Also found: the journal text on the same page is drawn about 22 px lower than the original's. Filed as B5.

## What failed along the way
- I first appended the exploratory test with a shell heredoc. That broke the rule for this work. I then rewrote the test with the edit tool.

## Not verified
- What `DistBelowPath` (-3) and `Spacing` (1) mean. They were not varied in the app.
- Whether the 15 px drop is a share of the font size, or kawoszeh's line gap (0.09 em too). Only one font and one size were measured.
- Curves shorter than the words, and other alignments. No sample was checked.
- The original's heavier strokes and its shadow. Openscrap does not draw them.
- Why the first letters lean a little more in the original. Not explained.
- Real Windows was not used. Wine ran the check.
