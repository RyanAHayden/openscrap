# B44c: dragging on a heavy page is smooth

Reported: dragging an object on a page with large photos stutters. Each frame takes seconds.

## Reproduced first

- Run on main's code, before the fix. Release build, AMD Radeon 8060S, machine busy (load about 55), 10 frames.
- The check `dragging_on_a_heavy_page_is_smooth` in tests/speed.rs failed on main's code, before the fix: "the slowest frame took too long: Drag one object: 3065.9 ms, Drag ten objects: 2986.0 ms".
- The middle frame of one object took 2940.2 ms.
- The check fails when a frame takes 16 ms or more. Since the spec review it counts the press and the first moves too: 205 frames.

## Cause

- Each frame made copies of the pictures at a longest side of 1130 pixels. Those did not all fit the graphics card, so 1073 was used.
- Only the copies of the last size were kept.
- So the next frame made the 1130 copies again. Every frame paid for it.
- Found by B44a. See research/performance.md, "Slowest steps".

## Fix

- On the screen, a picture shown at half its size or less is drawn from a copy halved once or more.
  - It never has fewer pixels than it shows at (src/page_render/halves.rs).
  - The choice depends only on the shown size. So the page is the same however it came to be drawn.
  - At Fit All, everything fits the graphics card. No more copies are made.
- Exports, prints, thumbnails and previews still use the pictures themselves.
- When a page still does not fit (zoomed in), the size found is used again while the pictures keep the same sizes.
  - Copies of the last 3 sizes tried are kept (src/page_render/copies.rs).
- Text shadows are kept between frames. They were made anew each frame, some 15 ms.
  - On the screen a shadow is made once for a whole pixel, and laid where it belongs. Moving never remakes it.
  - Exports make it for the exact place, as before.
- Whether a photo is see-through is remembered. It was a scan of the whole photo for each shadow.
- When the shadows pass 64, the ones not used for longest go first. Before, all went at once.
- The halves take about a third more memory per large photo. One kept at 4096 x 2731 takes some 15 MB.
- The halves are made at first drawing. Opening the 40 photos took about 1.4 s. It was 5.5 s.

## Checks

- Speed test after the fix: `cargo test --release --test speed -- --ignored --nocapture dragging`.
  - Five runs of the final or nearly final code, load about 50.
  - Drag one object: middle about 7.0 ms, slowest 10.5 to 13.4 ms.
  - Drag ten objects: middle about 7.0 ms, slowest 10.3 to 13.0 ms.
  - In the full-table run (load 74, before the last small changes), drag ten objects had one frame of 16.5 ms.
- tests/editor_drag_drawing.rs compares frames in a move, a resize and a turn. It checks the page after each one, and after undo.
  - The editor is compared with one that never drew the page. No colour value (0 to 255) may be more than 1 apart.
  - It is compared with the export. At most 8 apart; 4 seen.
- New unit tests in src/page_render/halves.rs and src/page_render/copies.rs.
- The recolour test now draws at a very large scale. Small pictures no longer need copies, so it had to draw big to test the copies.

## Tried / found on the way

- The first version still had 80 to 90 ms frames when ten objects were dragged. Shadows were made for each half pixel.
- The test must not look at the app's own handles and pointer. It compares only the page.

## Spec review

- Fixed: odd-sized halves drifted a part of a pixel.
- Fixed: the start of the drag was not timed.
- Fixed: the dragged object's shadow was hidden by the test's mask.
- Fixed: there was no test for the size used again.

## Decisions

- Halves for pictures shown at half size or less, on the screen only.
- Copies are chosen by shown size, not by what was drawn before.
- Text shadows are kept between frames. On the screen they are made for a whole pixel.
- Whether a photo is see-through is remembered.
- Shadows not used longest go first.
- Not done: keeping what is under and over the moving objects as ready-made pictures, which the task suggested. It is not needed. Each frame is a full drawing in 7 ms, so the layer order is right by itself.

## Follow-ups

- B51: resizing or turning a photo with a shadow hitches. At Fit All the slowest frame is 60 ms.
- F96: zoomed in, photos out of view still count against the graphics card's room. Photos in view are drawn from smaller copies than needed.
- B44d (opening the page) and B46 (zoom and its shadows) were already filed.

## Not verified

- Not seen on a real screen. The frames are drawn into a texture.
- Only this machine's AMD card. No Windows or Mac.
- Dragging a text with a shadow is not timed.
- The cause of the shadow resize hitch at Fit All is not proven.
- The full table was not run again after the last small changes, only the drag check.
