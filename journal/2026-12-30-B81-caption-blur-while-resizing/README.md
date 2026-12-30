# B81: a caption's shadow keeps its blur width while the caption is resized

Result: while a caption is resized, its shadow's blur keeps its width. No jump when the mouse stops.

- Why B44c's check missed it: it timed moving objects (frame under 16 ms). It compared frames during a move, resize and turn, and the page after, with a full drawing, but only of a photo: no caption was resized.
- Back then each frame of a resize waited for a sharp shadow. So there was no stretched blur to see.
- Stretching came later, with B51. B77 fixed it for photos, and its check had only photos.

## Reproduced before the fix

- New check: `a_blur_keeps_its_width_while_a_caption_is_resized` in tests/editor_reshaped_shadows.rs.
- It FAILED on main's drawing code. Blur: 50 pixels at 200 per inch. Limit: 12 of 255.
- Largest difference before -> after:
  - Twice the size: 51 -> 2.
  - Half the size: 54 -> 2.
  - Turned 20 degrees and twice the size: 54 -> 2.
  - Outlined, twice the size: 75 -> 3.
  - Side handle dragged to twice as wide: 30 -> 2.
- Logs: target/b81-before.log, target/b81-after.log.

## Cause

- The last shadow was drawn stretched with the caption, blur included.

## Fix

- Changed: src/page_render/shadow.rs. A comment in reshaped.rs.
- A caption now gets the same small shadow made at once as a photo (B77's small_size and small shadows, same limits).
- When the blur is too narrow for so few pixels, while zooming, or with no room on the graphics card, it is stretched as before.

## Tests

- The drag steps were moved into one function. The photo check and the caption check share it.
- Photo numbers are unchanged: 1, 1, 5, 1, 2.

## Speed

- `cargo test --release --test speed -- --ignored --nocapture resizing` passed 3 of 3, at load 7 to 9.
- No frame of 16 ms or more.
- Two new rows: a caption with a 50 pixel blur, at Fit All and at 300 %.
- Slowest frame per run, in ms:
  - Caption at 100 %: 5.7, 6.2, 6.4.
  - Strong blur at Fit All: 5.3, 4.8, 5.3.
  - Strong blur at 300 %: 9.0, 5.4, 4.9.
- Logs: target/b81-speed-1.log to target/b81-speed-3.log.
- Run once more after the spec review's fix: passed. The same three rows: 6.6, 4.9, 5.6 ms. Log: target/b81-speed-4.log.
- The speed before the fix was not measured.

## Also passed

- Lib page_render tests.
- editor_drag_drawing, editor_groups, editor_resize_rules, editor_zoom_shadows.
- Clippy and fmt.

## Found

- Journal and ribbon text have a small jump of their own: 14 and 11 steps. Measured with temporary rows in the test, removed again.
- Filed as B82.

## Spec review

- Fixed: a wide, low caption was counted as if it were square, so with several captions resized at once some would have stayed stretched sooner than needed.
- Fixed: this journal did not say that B44c's test only resized a photo.
- Kept: the extra cases in the new test and the two new speed rows. They check this fix.

## Not verified

- The real App window with a mouse. Checked in the editor's window, on no screen, drawn by the real graphics card.
- A bent caption.
- Many captions resized at once.
- Other graphics cards, Windows and Mac.
- The whole test suite. Left to the merge gate.
