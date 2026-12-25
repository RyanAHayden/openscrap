# T27: the empty-frame prompt checked in frames of other sizes

F24 checked the prompt only in the crafty template's own frame. This entry checks frames of other sizes against the running original, and fixes the prompt's scale and position to match.

## What I did
- Used the same Wine session as T26 (prefix copy `context/wine-t26`). Headless sway, rootful Xwayland on `:47`.
- Made copies of the Crafty Charm template in `C:\t26\sizes`. Only the two empty frames' corner points changed in the `.sbm`:
  - Square frames of 0.7 and 0.5 of the template's 1038 px.
  - A frame 1038 px wide x 519 px tall, and one 519 px wide x 1038 px tall.
- Opened each copy in the original. Zoomed to 100% with Ctrl + wheel. Read page coordinates from the status bar. Measured the prompt's grey ink. Screenshots in `context/screenshots/t26/` (`sizes-*`, `wide-*`, `tall-*`, `crafty-upper-100.png`; git-ignored).
- Findings are in `research/empty-frame-prompt.md`:
  - The prompt scales with its frame, like a 4:3 picture fitted inside it. Scale = smaller of (width / 1038.4 px) and (height / 778.8 px).
  - Measured scales: 0.700 and 0.501 (squares), 0.665 (wide), 0.501 (tall). The line spacing and place scale too.
  - F24's rows were 27 px too high. Re-measured the template's frame as a resized frame, with the same background, so the offset is the same. Checked the offset against a frame's straight grey edge. It agrees within 2 px.
  - Correct full-size rows: line 1 at 544 to 595 (baseline), line 2 baseline at 662. Columns are as F24 had them.
  - The midpoint of the two baselines sits about 0.24 em below the frame's centre. F24 had it 0.134 em above.
- `src/page_render.rs`:
  - New constant `EMPTY_FRAME_PROMPT_BOX` (5.192 x 3.894 in).
  - New `pub fn empty_frame_prompt_scale(w, h)`.
  - `draw_prompt` scales the prompt by it.
  - `EMPTY_FRAME_PROMPT_RAISE` (0.134 em above) is replaced by `EMPTY_FRAME_PROMPT_DROP` (0.24 em below).
- `tests/page_render_frames.rs`:
  - F24's full-size constants are corrected to rows 544, 595 and 662. Its search box starts at row 520.
  - New test `the_prompt_in_frames_of_other_sizes_matches_the_original`. It resizes the crafty page's two frames to the four sizes. It checks both lines' ends, the top, and both baselines against the original, within 3 px. They come out within 2 px.
  - All 4 tests in the file pass.

## What failed along the way
- F24's status-bar reading was off by 27 px. The fix above is the correction.

## Not verified
- Why 4:3, and why the prompt sits below the centre. No rule was found in the program. Only five frames of one template were measured.
- Turned frames. Not known whether a turned frame scales the prompt by its own sides.
- Frames much bigger than the template's. None were tried. Every measured frame is the template's size or smaller, so a scale above 1 is extrapolated.
- Real Windows was not used. Wine ran the check.
- The scale's box height of 778.8 px comes from one wide frame (0.665 ± 0.003).
