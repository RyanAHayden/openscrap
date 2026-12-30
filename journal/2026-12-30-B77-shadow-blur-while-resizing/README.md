# B77: a photo's shadow keeps its blur width while the photo is resized

Result: while a photo is resized, its shadow's blur keeps its width. No jump when the mouse stops.

- Reported in T83, in a real window.
- Left over from B51 (stretching). Not B58 or B44c coming back.

## Reproduced before the fix

- New check: `a_blur_keeps_its_width_while_a_photo_is_resized` in tests/editor_reshaped_shadows.rs.
- It FAILED on main's drawing code. Blur: 50 pixels at 200 per inch.
- Largest colour difference (of 255) between the picture during the drag and the sharp one after:
  - Twice the size: 46.
  - Half the size: 56.
  - Turned 20 degrees and twice the size: 52.
- T83 measured 48, 56 and 51 in a real window.
- Limit in the test: 12.
- Log: target/b77-before.log.

## Cause

- The last shadow is drawn stretched with the photo, blur included.

## Fix

- Changed: src/page_render/shadow.rs, reshaped.rs, follow.rs, and one field in pictures.rs.
- Once stretching would put the blur off by more than 1/32 of its width and more than 1 page pixel, a small shadow for the new size is made at once and drawn.
- The small shadow is at most 512 pixels long. Its blur is scaled so it is exactly as wide as the sharp one's.
- Up to 32 are kept until the sharp shadow is there. Going back and forth makes few new ones.
- One drawing reads at most 400,000 places of pictures for them. A photo cut by a shape, an eraser or its own see-through parts takes more reading, so its small shadow is shorter. When the blur is too narrow for so few pixels, none is made and the shadow is stretched. And with many photos resized at once, some wait a frame and are drawn stretched.
- Not made while zooming, or when the graphics card has no room. Then the shadow is stretched as before.
- Also applies to embellishments and paper scraps, which share the code.
- Also applies to size changes outside a drag, such as Undo, until the sharp shadow is there.

## After the fix

- The same check: 1, 1 and 5.
- Two cases added after the first run, and only run after the fix:
  - An oval custom shape: 1.
  - Side handle dragged to twice as wide: 2.
- Log: target/b77-after.log.
- What misled: a side handle pressed exactly on its middle turned the photo instead of resizing. The test presses 2 pixels inside.

## Speed

- `cargo test --release --test speed -- --ignored --nocapture resizing` passed 3 of 3, at load about 8.
- No frame of 16 ms or more.
- Slowest frame of any run: 13.1 ms (a photo cut by a shape, light blur, at 300 %).
- Slowest frame per run:
  - Resize a photo, Fit All: 5.1, 6.0, 5.3 ms.
  - Resize a photo at 300 %: 6.7, 6.8, 5.5 ms.
  - New rows, a photo cut by a custom shape with a 50 pixel blur, Fit All: 6.9, 6.1, 6.2 ms. At 300 %: 6.8, 7.5, 9.6 ms.
  - New rows, one cut with a 12 pixel blur, Fit All: 7.3, 8.1, 7.9 ms. At 300 %: 8.3, 13.1, 8.5 ms.
  - Making the small shadow took at most 5.0 ms of the slowest frames.
- Logs: target/b77-speed-after-1.log to target/b77-speed-after-3.log.
- Tried once, with a temporary change to that test: 14 shadowed photos grouped and resized at Fit All. Slowest frame 5.7 ms. This was before the limit for cut photos was made stricter.
- At 300 % that temporary run did not work (the test stopped), so nothing is known there.

## Also passed

- Lib page_render tests.
- editor_drag_drawing, editor_groups, editor_resize_rules, editor_zoom_shadows, editor_zoomed_pictures.
- Clippy and fmt.

## Follow-up

- A caption with a blurred shadow still stretches its blur while it is resized.
- Filed as B81.

## Spec review

- It found that one costly small shadow could pass the limit for a drawing: a cut photo with a light blur. Fixed: such a shadow is made shorter. The light blur rows in tests/speed.rs time it.
- When the graphics card has no room, the stretch and the jump are as before. Kept on purpose, as in B51: sending more would make a new renderer in the middle of a drag.

## Not verified

- The real App window with a mouse. Checked in the editor's window, which is on no screen and is drawn by the real graphics card.
- A PNG with see-through parts.
- The grouped resize at 300 %.
- Other graphics cards, Windows and Mac.
- The whole test suite. It is left to the merge gate.
