# B44d1: no long frame while a heavy page opens

Reported: the 60-object page is not under 16 ms a frame while it opens. B44d left single hitches.

## Reproduced before the fix

- New check: `opening_a_heavy_page_is_smooth` in tests/speed.rs. It fails at 16 ms or more.
- It FAILED on main's app code, with only the new check added. Release, 5 openings, load about 26 falling to 20.
  - "the slowest frame took too long: 39.3 ms".
- Two more runs, with temporary tracing in:
  - One failed at 57.8 ms.
  - One had a frame of 63.2 ms.
  - The load was about 11 to 14 then. So a busy machine is not the cause.
- `no_frame_is_long_while_big_photos_load` (tests/editor_picture_loading.rs), one run, load about 28:
  - Come back at 300 %: slowest 18.8 ms. It was printed, not checked, so the test passed.
  - The other rows were already 4.4 to 5.7 ms.

## Cause

Found with temporary tracing of what the App window's thread waits for. Two causes:

- Memory. While another thread gives back a large photo's memory, Linux lets no thread of the program get or return memory. The graphics driver waits too.
  - The App window's thread waited 8 to 35 ms, with only 3 to 4 ms of its own work.
- Room for pictures.
  - When the card's room was full, a new page renderer was made on the App window's thread: 8 to 53 ms.
  - When the room had to grow, all pictures were sent again in one frame. That is about 56 MB, with frames of 31 to 35 ms.

## Fix

- Memory: src/memory.rs.
  - The program's allocator gives back the pages of blocks of 1 MB or more.
  - It does this in parts of 2 MB, with madvise(DONTNEED). Then it frees the block.
  - On current Linux kernels this does not hold the lock the other threads need.
  - Linux only. Elsewhere memory is given back as before.
  - No new dependency. Only the `mm` feature of rustix is turned on.
- Room: src/page_render/room.rs.
  - It estimates how many bytes of pictures the page shown needs.
  - If that is more than 8 MB, and the card lacks the room, a page renderer is made beside the App window (src/page_render/next_card.rs). It has the widest room: 8192 x 8192, 256 MB on the card.
  - The page's pictures keep their stand-ins until it is there.
  - The same happens if the room runs out in the middle of opening.
  - Code in src/editor/render/scene.rs and src/page_render/loading.rs.

## Review fixes

A review of the diff found four things. All four are fixed on this branch.

- The page's last picture had no room. A page renderer could still be made on the App window's thread. Fixed.
- A duplicated page looks the same as the page before it. So a new page renderer could start at every frame. Fixed. Test: src/editor/render/screen.rs.
- Quick page turns made one page renderer for each page. Now the one on its way is used. Fixed. Test: src/page_render/next_card.rs.
- A plain paper with a shadow turned grey while it waited for room. Now it keeps its colour, and only its shadow waits.

## Tried and dropped

- Giving memory back by making the block shorter bit by bit (realloc).
- Opening still had frames of 20.5, 20.8 and 28.3 ms. Up to 8 photo threads queued for the same lock as the App window.

## After the fix

Final code. These are the numbers to use.

- The check: 3 runs, load 18 to 22. All passed on the first try.
  - Open the page, slowest: 12.8, 10.9 and 15.2 ms.
- Come back at 300 %: 2 runs, both passed. Slowest 7.4 and 5.8 ms.
- What is left in the slowest frames (9 to 11 ms) is mostly the window waiting while the new page renderer, with its large room, is made beside it.

- The other speed checks, repeated on the final code, load 13 to 18, all passed:
  - Dragging: slowest 3.5 ms.
  - Zooming: slowest 4.6 ms. Get sharp 14.6 ms. Scroll at 300 % 4.6 ms.
  - Resizing and turning with a shadow: slowest 9.8 ms.
  - `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`: 0 of 20 double-clicks held a frame up.

Before the review fixes. Kept for comparison.

- The check: 3 runs at load 9 to 13, all passed. Every run was under 16 ms.
  - Open the page, slowest: 11.1, 12.2 and 10.8 ms. Middle about 1.9 ms.
  - Come back at 300 %, slowest: 6.6, 6.1 and 6.1 ms.
- The page was whole after about 3.0 to 3.2 s, in runs of the same fix before the tracing was removed.
  - Before the fix, the first run took 3.2 to 3.5 s.
- Also run, 60 frames each, all passed:
  - Dragging: slowest 6.4 ms.
  - Zooming: slowest 6.0 ms. Get sharp 12.1 ms. Scroll at 300 % 10.3 ms.
  - Resizing and turning with a shadow: slowest 8.7 ms.
- `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`: 20 frames, load 20 to 23, passed. Slowest drag 9.0 ms. 0 of 20 double-clicks held a frame up.

With only review fix 1 in place:

- Two runs at load 17 to 18: 14.0 ms (passed) and 16.3 ms (failed, one frame).
- In the 16.3 ms frame, 8.0 ms went to putting the scene together. That normally takes 1 to 3 ms. The cause was not looked into.

## Tests

- New regular tests: memory.rs, room.rs, atlas.rs, and loading.rs (a picture waits for room on the graphics card).
- Lib tests now 97 passed.
- Passed on the final code: editor_picture_loading, editor_zoom_shadows, page_render_gpu_atlas and clippy. app_double_click passed before the review fixes.
- The opening check follows the same rule as the other speed checks. One of 3 tries (each 5 openings) must be smooth. Other programs can hold up a frame now and then. On main's code, no run of 5 openings was under 39 ms.
- The whole suite is left to the merge gate.

## Not verified

- The loads differ. The untraced before-run was at about 26 falling to 20. The final runs were at 18 to 22, close to that. The runs before the review fixes were at 9 to 13.
- Only one untraced before-run of each check.
- Older Linux kernels (before the lock-free madvise), Windows and macOS. Other graphics cards. This machine has only this one card.
- The full speed table was not run again.
- The out-of-room-in-the-middle-of-opening path is covered by a unit test of its pieces. No run was seen to hit it.
