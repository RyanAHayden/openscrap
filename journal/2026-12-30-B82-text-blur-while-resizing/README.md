# B82: a journal text's and a ribbon text's shadow keeps its blur width while the text is resized or bent

Result: while journal text or ribbon text is resized or bent, its small shadow is blurred as wide as the sharp one. It no longer narrows when the mouse stops.

## Reproduced before the fix

- New rows in `a_blur_keeps_its_width_while_a_caption_is_resized` in tests/editor_reshaped_shadows.rs: journal text and ribbon text, dragged to twice the size. Blur: 50 pixels at 200 per inch.
- The limit for all rows is now 5 of 255 (it was 12).
- It FAILED on main's drawing code, before the fix:
  - Journal text: 12.
  - Ribbon text: 11.
- After the fix: 2 and 2. Captions unchanged: 2, 2, 2, 3, 2.
- Bending a ribbon text: mean difference 0.14 -> 0.02.
- The task said 14 for journal text. The words and size used there are not known.
- Logs: target/b82-before.log, target/b82-after.log.

## Cause

- The small shadow of re-set letters was made with a 3 pixel blur.
- A blur over so few pixels is relatively wider. It ends one pixel further out.

## Fix

- Changed: src/page_render/shadow.rs. The small shadow for text now uses the same small size as photos.
- It falls back to the old, smaller shadow when:
  - the blur is too narrow for so few pixels, or
  - enough small shadows were already made for this drawing.
- The limit for small shadows of one drawing is shared by all the texts, so a group of texts resized together stays quick.
- The limit is now its own function in src/page_render/follow.rs. That file was not on the task's list.
- Comments changed in src/page_render/reshaped.rs.

## Speed

- `cargo test --release --test speed -- --ignored --nocapture resizing`: two new rows at Fit All.
  - Resize journal text.
  - Bend ribbon text.
  - Both with a strong blur.
- Slowest frame, old code vs new, in ms:
  - Journal text: 5.4 vs 4.6 and 4.7.
  - Ribbon text: 5.1 vs 5.7 and 4.4.
- Load was 7 to 10.
- The final code passed the whole `resizing` test: 4.3 ms for both. Log: target/b82-speed-final.log.
- The "old code" here is this branch with the new size switched off.

## Tried and taken out

- The same two rows at 300 %. They failed the 16 ms limit on the old code too, so they were taken out.
- Journal text, best of three: 25.7 ms old; 24.3 and 26.0 ms new.
- Ribbon text: 71.3 ms old; 87.3 ms new.
- Making the shadows took at most 1.2 ms of a slowest frame. Most of the time went to fitting pictures and to the graphics card.
- The ribbon row sometimes never comes to rest. The test's rest loop waits on page loading for ever.
  - Seen once in the new code.
  - Seen in 2 of 2 runs of the old code, when four copies ran at once.
  - Two runs of the new code beside them ended.
  - So this fix does not cause it.
- Filed as follow-ups: B83 (the page that keeps loading) and B84 (the frame times at 300 %).

## Also passed

- Lib tests.
- editor_bend, editor_drag_drawing, editor_groups, editor_resize_rules, editor_zoom_shadows, page_render_journal, page_render_ribbon.
- Clippy and fmt.

## Spec review

- Skipped. The change is under 200 changed lines.

## Not verified

- The real App window with a mouse. Checked in the editor's window, on no screen, drawn by the real graphics card.
- Outlined, turned or many journal or ribbon texts at once.
- Other graphics cards, Windows and Mac.
- The whole test suite. Left to the merge gate.
- Why the 300 % rows are slow or hang.
