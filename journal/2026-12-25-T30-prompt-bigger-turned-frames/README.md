# T30: the empty-frame prompt in bigger and turned frames

T27 checked the prompt in frames smaller than the template's, and in wide and tall frames. This entry checks bigger frames and turned frames against the running original, and fixes the code to match.

## What I did
- Measured in the running original, under Wine. Prefix copy `context/wine-t30` (from `context/wine-t26`). Files in `C:\t30\frames`:
  - `big.sbm` and `turned.sbm`: only the two empty frames' corner points changed.
  - `bigbare.sbm` and `turnedbare.sbm`: the same, with every other object on page 1 removed. The template's mats and diamond borders hide parts of the bigger and turned prompts.
  - Screenshots in `context/screenshots/t30/` (git-ignored).
  - After the spec review: checked that removing the other objects does not move the prompt. `craftybare.sbm` (template unchanged, others removed) gives T27's numbers plus 1 px, same 457 px width.
- Kept the drop refit although T27's drop passed at 3 px: the bigger frame's top row was exactly 3 px off, at the check's edge.
- Bigger frames: the 4:3 box rule holds above full size.
  - 1500 x 1500 frame: scale 1.446 (rule 1.445).
  - 1400 x 900 frame: scale 1.151 (rule 1.156, set by the height).
- Turned frames: 30 degrees clockwise about each frame's centre.
  - The prompt turns with its frame.
  - Measured by turning the screenshot back 30 degrees about each centre. The results match the unturned frames' numbers within 1-2 px.
  - A turned frame scales its prompt by its own sides (0.665 and 1.0), not by the box around it (1.115 and 1.366 would be wrong).
- Drop below centre: six frames, scales 0.50 to 1.446. A straight line, 0.29 em less 2.8 page px (0.014 in), fits all six within 0.6 px. The plain 0.24 em from T27 was out by 2.3 px at 1.446.
- Code, `src/page_render/frames.rs`:
  - `draw_prompt` takes the frame's turn and turns the prompt about the frame's centre.
  - `EMPTY_FRAME_PROMPT_DROP` changed from 0.24 to 0.29. New `EMPTY_FRAME_PROMPT_DROP_LESS` (0.014 in).
  - `empty_frame_prompt_scale` is unchanged. Its doc now names the bigger and turned frames.
- `src/page_render.rs`: one line, passes the frame's rotation to `draw_prompt`. This file is outside the task's list, but the turn needs it.
- Tests, `tests/page_render_frames.rs`:
  - `SizedFrame` gains `turn`.
  - The T27 test body became `check_sized_frames(pairs, bare, name)`.
  - New test `the_prompt_in_bigger_and_turned_frames_matches_the_original`. It renders page 1 with only its two frames, resized and turned. Our render is turned back to the frame's axes by bilinear sampling, then checked within 3 px.
  - All 5 tests in the file pass. The new frames come out within 1 px.
  - Checked that the turned case fails with a level prompt.
  - Compared our turned page with the original's screenshot by eye: the same.

## What failed along the way
- The frames sat under the template's mats and borders, which hid the prompt. Used stripped copies (`bigbare.sbm`, `turnedbare.sbm`).
- Ctrl + wheel could not reach exactly 100% from 30%. The steps skip it (97%, 102%). Used View > Zoom Level from the keyboard instead.
- A 1280x900 screen could not show a big frame's edge and its prompt at once at 100%. Used a 2800x2700 headless output.

## Not verified
- Why 4:3, and why the drop has a 2.8 px constant. No rule was found in the program. Both were fitted from six frames of one template.
- Whether the 2.8 px constant is a fixed distance on the page or on the screen. Only 100% zoom was measured.
- Turn angles other than 30 degrees. Only one angle was tried, though both turned frames agree.
- Frames scaled bigger than 1.446. None were tried.
- Real Windows was not used. Wine ran the check.
- The original's drawing of turned frames past the page edge was seen, but not compared. Our renderer clips to the page. That is out of this task's scope.
