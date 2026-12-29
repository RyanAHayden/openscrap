# B51: a shadow no longer hitches while its object is resized, turned or bent

Reported: resizing or turning a photo with a shadow hitches. Bending ribbon text with a shadow also hitches (210 ms once in B57).

## Reproduced before the fix

- New check: `resizing_and_turning_with_a_shadow_is_smooth` in tests/speed.rs.
- It FAILED on main's drawing code (release, load 56 to 74).
- Best of three tries, slowest frame of each row:
  - Photo resize, Fit All: 89.4 ms.
  - Photo turn, Fit All: 89.5 ms.
  - Photo resize, 300 %: 277.4 ms.
  - Photo turn, 300 %: 268.7 ms.
  - Caption resize, 100 %: 108.8 ms.
  - Caption turn, 100 %: 93.6 ms.
  - Ribbon bend, 100 %: 125.6 ms.
- Middle frames: 12 to 109 ms.
- Log: target/b51-before.log.
- Run again on main's drawing code at load 25, calmer than the runs after the fix. It FAILED too.
  - Best of three tries, in the order above: 54.6, 46.4, 180.1, 159.7, 56.9, 62.4, 57.8 ms.
  - Log: target/b51-before-calm.log.
- Also: tests/editor_reshaped_shadows.rs FAILED on main's drawing code before the fix, with "resize a photo: a sharp shadow was waited for".

## Cause

- A shadow was kept for its object's exact size and turn.
- So each step of a drag made a new sharp shadow on the App window's thread.
- Each one was sent to the graphics card. Together they filled the card's picture room.

## Fix

- New file: src/page_render/reshaped.rs.
- Changed: src/page_render/shadow.rs, follow.rs, halves.rs, src/page_render.rs (one module line), src/editor/render.rs and src/editor/render/scene.rs.
- While an object changes, its last shadow is drawn stretched and turned with it.
- The sharp shadow is made beside the App window:
  - 0.15 s after the last step, also when the object is held still.
  - Or on letting go.
- Bent text, and journal or ribbon text in a new box: the letters move. So a small, quick shadow of the new letters is made at once.
- When the card is full, the letters are drawn pale until the card starts anew.
- Exports and prints are unchanged.

## After the fix

- The same check passed 3 runs of 3, each drag on its first try. Load 37 to 53. Logs: target/b51-final-4.log to target/b51-final-6.log.
- Slowest frame of any run: 13.8 ms.
- Slowest frame per row, over the three runs:
  - Photo resize, Fit All: 9.0, 7.9, 9.7 ms.
  - Photo turn, Fit All: 5.4, 6.6, 7.5 ms.
  - Photo resize, 300 %: 11.7, 9.9, 10.7 ms.
  - Photo turn, 300 %: 7.2, 13.8, 8.3 ms.
  - Caption resize, 100 %: 5.8, 9.4, 7.3 ms.
  - Caption turn, 100 %: 3.9, 9.8, 9.8 ms.
  - Ribbon bend, 100 %: 7.2, 9.7, 9.4 ms.
- Task table rows (target/b51-table.log):
  - Resize a photo with a shadow: middle 5.0 ms, slowest 7.9 ms.
  - Turn a photo with a shadow: middle 4.4 ms, slowest 7.3 ms.
- Long drags, about 3000 frames each, 7 kinds (target/b51-long.log): no frame of 16 ms or more was counted as late. The slowest was a caption resize, printed as 16.0 ms.
- Zoom check passed, slowest 11.5 ms (target/b51-zoom.log).
- The B57 drag check passed.

## Load about 130

- At load about 130 the check fails, with a slowest frame of 20 to 108 ms. Three runs of three (target/b51-final-1.log to target/b51-final-3.log).
- The drag check without a shadow fails too at that load, at 27 to 38 ms. Two of two (target/b51-control-1.log and target/b51-control-2.log). This task does not touch that drag.
- So at that load the machine is late with any drag, and the check says nothing about the shadow.

## Tried and dropped

- Nine see-through copies of a bent text's letters, as a soft shadow. They looked like a hatch pattern in the picture.
- Replaced by the small shadow.

## Spec review

- Long bends filled the card. Then the App window made a new renderer on letting go. Fixed. Unit test: `a_bent_text_sends_nothing_to_a_full_card`.
- Changes outside a drag (typing, Undo, colour or blur) also show a rough shadow for a moment. Kept on purpose, so the App window does not wait there either.

## Tests

- tests/editor_drag_drawing.rs failed after the fix: 2 colour steps apart, 1 allowed, in the middle of a resize. This is expected, as the shadow is stretched then.
- The test now holds still until the page is at rest before it compares. The limit is unchanged.
- One zoom check run failed only because two speed tests ran at once. They write the same page file (Zoomed.sbm). Alone it passed.
- Debug tests, all passed:
  - On the final code: lib (88), editor_reshaped_shadows, editor_drag_drawing, app_context_menus, app_export_images, app_help, app_page_settings, app_paper_scrap_pattern, app_picture_properties, app_text_properties.
  - Before the full-card fix (target/b51-debug.log): app_double_click, editor_bend, editor_groups, editor_handles, editor_picture_loading, editor_resize_rules, editor_zoom_shadows, editor_zoomed_pictures, and the page_render tests.
- Clippy and fmt clean (target/b51-clippy.log for clippy).

## Not verified

- The whole test suite. It is left to the merge gate.
- Other graphics cards and systems.
- By hand, in the real App window, with a mouse.
- Big resizes of a blurred shadow look softer or uneven until held still. Only looked at in pictures.
