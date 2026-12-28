# B44d: opening a page with big photos no longer freezes the window

Opening a page with big photos froze the window. Now the page fills in while the window stays live.

## Reproduced first

- Run on main's code, before the fix. Release build, AMD Radeon 8060S, AMD Ryzen AI Max+ 395 (32 threads).
- The machine was busy with other work (load 46 to 80).
- The new check `no_frame_is_long_while_big_photos_load` in tests/editor_picture_loading.rs failed on main's code. It fails when a frame takes 16 ms or more.
  - Opening the page: one frame of 18839.8 ms.
  - Changing to it: 18965.0 ms. Of that, 16341.7 ms went to reading the photos.
  - Coming back to it: 1650.6 ms.
  - Coming back at 300 %: 1737.6 ms.
  - That run was at 40 pixels per inch, not Fit All. The test did not set Fit All then. It does now.
- The other new test, `photos_appear_when_they_are_read_and_an_export_has_them_all_at_once`, also failed on main ("the frame waited for photos").
- The check draws the editor. It does not draw the app's menus and toolbars.
- The speed test (tests/speed.rs), 60 objects, on main: the opening was 38.2 s and 42.6 s in the middle. See research/performance.md, "Opening a page, before and after B44d".

## Cause

- Each photo and mask was read and shrunk on the window's own thread. This happened the first time it was drawn, one by one.
- Its halves and shadows were made there too.
- Coming back to a page made the halves again. They are let go when another page is shown.
- Opening a scrapbook over one with 20 big photos spent 132 ms freeing the old photos' memory on the window's thread.

## Fix

Fix in src/page_render/loading.rs.

- When a page is opened or changed to, its pictures, masks, halves, shadows and (zoomed in) scaled-down copies are made on threads.
  - Up to half the processor's threads are used, and 8 at most.
  - The threads start only after the page is given to the graphics card.
- Meanwhile the page shows:
  - a light grey stand-in for each picture not read yet;
  - the page's colour for the background;
  - a text filled with a picture shows its own colour.
- One finished thing is taken in per frame.
- A picture's shadow appears a moment after the picture.
- Once the page is whole, everything is as before.
  - A picture changed later is read when it is drawn. So an effect or the eraser does not flicker.
- Exports, prints, thumbnails and previews wait for every photo. They draw outside that path.
- A double-click on a photo not read yet opens its Properties once the photo is there.
- Closing a scrapbook frees its memory on a thread.

## Checks

- Editor check, final code, at Fit All, 13 runs:
  - `cargo test --release --test editor_picture_loading -- --ignored --nocapture`
  - 11 runs had every frame under 16 ms.
  - 2 runs had one longer frame: 17.7 ms when changing, and 20.4 ms when opening.
  - First frame: 3 to 7 ms. Slowest frame, typically: 5 to 12 ms.
  - All photos were there after:
    - 2.3 to 2.6 s when opening;
    - 3.4 to 3.9 s when changing, right after closing the other scrapbook;
    - about 0.35 s when coming back.
  - Coming back at 300 %: slowest frame 43 to 89 ms. It is printed, not part of the pass or fail.
- Opening a scrapbook over one with 20 big photos: freeing the old photos' memory took 3 to 5 ms. It was 132 ms.
- Speed test, 60-object page (`OPENSCRAP_SPEED_FRAMES=20`). See research/performance.md.
  - Whole page in 6.7 to 7.5 s, over 5 openings. About 12700 frames.
  - Middle frame 2.2 ms. Slowest frame 129.0 ms (card 86.6 ms, window 38.9 ms).
  - An earlier run, with the test suite going beside it, had one frame of 633 ms (card). It also had about 45 of 7000 frames over 12 ms. Some of them had no page work at all.
  - Single hitches remain. The freeze is gone.
- Zoom: 533 to 566 ms in the middle after the fix, 568 to 603 ms on main (20 frames). Still as slow as before.
  - One run had a zoom frame of 2.7 s, with 2.2 s on the card. The test suite was going beside it. Not seen again in 4 runs.
- Drag check (speed.rs, dragging):
  - One object: slowest frame 10.1 ms. Middle 7.0 ms, as before.
  - Ten objects: slowest frame 17.0 ms in one run. That run failed its 16 ms limit. 10.1 ms of that frame went to putting the scene together.
- `cargo test --workspace`, format and clippy all passed before the final commit.

## Tried / found on the way

- Starting the threads while the scene was made gave first frames of 5.6 to 31.8 ms. 3 of 6 runs failed.
  - The threads ask for so much memory at once that the graphics driver waits for its own.
  - Starting the threads after the scene is made gives 5 ms.
- Six existing or new tests assumed the photos were there in the first frame. They now wait for the page.
- A new vello renderer takes about 20 ms. It is made when the card's picture room is full.
  - At 300 % it was seen in the long frame, 19 of 49 ms. The rest is thought to be the pictures sent again; not measured.
  - Filed as B44d1, after B51.

## Spec review

- Fixed: when reading a photo failed badly (its thread crashed), the window was not told, so the stand-in could stay. A unit test covers it.
- Added: a check that a thumbnail made while photos load has them all.
- After these two, the tests they touch and clippy were run again. The timings were not.
- Left: a photo added while the page still loads is read when drawn, as before, so that frame can be long.

## Not verified

- Windows and macOS. No such machine here.
- A real screen. The frames are drawn into a texture.
- Machines with few processor threads or little memory. Each photo being read takes some 200 MB. That is an estimate, not measured.
- The 60-object page under 16 ms a frame. It is not. See Checks.
- A single photo so large on screen that it is drawn from its full 4096-pixel copy at Fit All. Not measured.
