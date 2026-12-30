# B83: a page at 300 % no longer loads for ever after an object with a shadow is changed

Result: the page always comes to rest, and shadows get sharp.

## Reproduced before the fix

- Main's code, plus the row ("Bend a ribbon text, strong blur", soft_ribbon, "bend text", Some(300.0)) and debug output.
- `resizing_and_turning_with_a_shadow_is_smooth` in tests/speed.rs, release, four copies at once: FAILED, never came to rest.
  - 1 of 4 copies hung, then 2 of 4, then 4 of 4.
  - It is not only ribbon text. In the first round it hung at the row "Resize a caption, strong blur" at 300 %.
  - With the ribbon row alone, 4 of 4 copies ended. The earlier rows are needed.
- Log: target/b83-before.log.
- New unit test in src/page_render/halves.rs, `a_shadow_on_the_page_keeps_its_halves_while_it_is_drawn_whole`: FAILED before the fix, passes after.
- Log: target/b83-unit-before.log.

## Cause

- A large shadow has smaller copies, called halves.
- The halves were let go of whenever a scene drew the shadow itself, or its scaled-down copy, rather than a half.
  - Only 8 unused ones are kept, in no fixed order.
- When the graphics card was full, a small half was made anew at every drawing.
  - To the card that is a new picture, so it had no room.
  - The page renderer started anew, and the next renderer came too late and was thrown away.
- This repeated until the limit of 8 fills (MOST_FILLS).
  - After that nothing was left to make the page sharp. It stayed rough, and Editor::page_loads stayed true.
- Correction to the task text: by then the App window no longer asked for more frames. The shadow stayed stretched until the next change.

## Fix

- Changed: src/page_render/halves.rs. `shadow_sized` keeps a shadow's halves for as long as the shadow is on the page, as is done for pictures already.
- Not changed: src/page_render/follow.rs and src/page_render/loading.rs. The task named them, but the fault was in halves.rs.

## Speed

- `cargo test --release --test speed` with the row: ten runs, five at once twice. All ten ended, in 63 to 72 s.
- In four traced runs, a page needed at most 2 fills, not 8.
- Log: target/b83-after.log.
- The ten runs still report FAILED. The cause is frames at 300 % over 16 ms (32 to 65 ms in the first five runs, the ribbon row). That is B84, already filed, which adds the row. So the row is not committed here.
- tests/speed.rs: waiting for the page to come to rest now fails after 60 s with "the page loads for ever", in place of hanging.

- The test as committed (without the 300 % ribbon row), run alone: passed. Load was 10 to 11.
- Slowest frame of the best try of each row: 4.2 to 11.4 ms (limit 16).
- One row needed a second try: resizing a caption with a strong blur at 300 %, 53.6 ms, then 7.4 ms.
- Log: target/b83-speed-final.log.

## Tried

- Nothing that failed.
- The first debug guard missed the wait loop in Window::gesture, which cost one 400 s round.

## Also passed

- Lib tests.
- editor_reshaped_shadows, editor_zoom_shadows, editor_zoomed_pictures, editor_picture_loading, page_render_gpu_first_upload.
- Clippy and fmt.

## Spec review

- Skipped. The change is under 200 changed lines.

## Not verified

- The real App window with a mouse. Checked in the App on no screen, on the real graphics card.
- Other graphics cards, Windows and Mac.
- The whole test suite. Left to the merge gate.
- Whether a page can still reach the 8 fills some other way. The limit itself is unchanged.
