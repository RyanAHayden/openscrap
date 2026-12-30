# B84: text at 300 % is smooth when its shadow is resized or bent

Result: resizing journal text and bending ribbon text with a strong blur at 300 % keeps every frame under 16 ms, on the heavy page.

## Reproduced before the fix

- Main's code, plus two new rows in `resizing_and_turning_with_a_shadow_is_smooth` in tests/speed.rs, release:
  - "object resize", journal, at 300 %.
  - "bend text", soft_ribbon, at 300 %.
  - Both with a strong blur.
- FAILED on main. Best of three tries, slowest frame:
  - Journal: 34.5 ms. The other tries were 35.5 to 39.2 ms.
  - Ribbon: 36.2 ms. The other tries were 36.9 to 46.6 ms.
- The caption row with a strong blur at 300 % had 52.9 ms on its first try there. It passed on its second.
- Log: target/b84-before.log.

## Cause

- Cause 1, the graphics card (24 to 37 ms):
  - When a page has too much picture for the card, its pictures are drawn from smaller copies. Each copy has at most some longest side.
  - That longest side goes up and down as a text's shadow changes size. Seen: 2070, then 2447.
  - Going up, a copy of a picture that now needed none was let go. But the full card had only that copy of the picture.
  - So nothing on the card could be drawn for it. A whole new page renderer started inside the frame, and every picture was sent again.
- Cause 2, fitting pictures (14 to 18 ms):
  - Halves are the smaller copies of a large shadow.
  - A new sharp shadow came without its halves. The first half of a 2827 x 1062 shadow was made inside the frame.
  - The same happened after an Undo. The old shadow's halves had been let go. This shows in the debug log, outside the timed frames.

## Tried

- First guess: the card's room had to grow and be sent again.
- Logging showed the room was already at its largest, 8192. So that was not it.

## Fix

- src/page_render/copies.rs: keeps every copy the card has. src/page_render/follow.rs says which ones.
- src/page_render/loading.rs: makes a shadow's halves beside the window, together with the shadow.
- src/page_render/halves.rs and src/page_render/recolour.rs: keep the halves of every shadow that is kept.
- Not changed: src/page_render/fit.rs. The task named it, but it is about text Properties.
- copies.rs, halves.rs, loading.rs and recolour.rs were not in the task's list. The faults were there.

## Speed

- Same test after the fix: passed in 3 of 3 runs. Every row passed on its first try.
- Journal, slowest frame: 7.8, 8.4 and 8.2 ms.
- Ribbon, slowest frame: 10.9, 11.1 and 11.4 ms.
- Load was about 8.
- Logs: target/b84-after.log, target/b84-after-1.log, target/b84-after-2.log.

## Other timing tests

- 100 frames each. All passed. Log: target/b84-speed-others.log.
- Opening: slowest frame 12.1 ms. The whole page was done after about 2.9 s.
- Dragging: slowest frame 3.5 ms.
- Zooming: slowest frame 4.3 ms. Getting sharp after the zoom: 11.7 ms.
- First drag after double-clicks: slowest frame 5.0 ms.
- `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`, 60 frames: drags at most 6.2 ms, double-clicks at most 11.4 ms. Log: target/b84-speed-zoomed.log.

## Unit tests

- `a_copy_the_graphics_card_has_is_kept_when_the_page_needs_it_no_more`, in src/page_render/copies.rs.
- `a_shadow_made_beside_the_window_has_its_halves_and_keeps_them`, in src/page_render/halves.rs.
- Each FAILED with its part of the fix switched off. Passes with the fix on.
- Logs: target/b84-unit-before.log, target/b84-unit-before2.log.

## Also passed

- Page renderer lib tests.
- editor_reshaped_shadows, editor_zoom_shadows, editor_zoomed_pictures, editor_picture_loading, page_render_gpu_first_upload, editor_bend.
- Clippy and fmt.

## Cost

- The halves of a kept shadow take about a third more memory than the shadow.
- At most as many copies are held back as the card has pictures.

## Spec review

- Skipped. The change is under 200 changed lines.

## Not verified

- The real App window with a mouse. Checked in the App on no screen, on the real graphics card.
- Other graphics cards, Windows and Mac.
- Memory use. It was reasoned, not measured.
- The opening time. Not compared with main.
- `the_speed_of_a_heavy_page`. Not run.
- The whole test suite. Left to the merge gate.
