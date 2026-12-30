# How fast a heavy page draws (B44a, B44c, B44d, B57)

- Two tables: before B44c (B44a, a short run of 5 frames) and after B44c (200 frames). Times are from a busy machine. The newest, a 200-frame run in release (B44a1), is at the end of this page.
- Opening a page no longer freezes the window (B44d). The numbers are in "Opening a page, before and after B44d".
- Fast now at Fit All: drag, resize and turn of an object without a shadow. Nothing happening, scrolling at 100 %, selecting, and opening Properties.
- Zoom: done in B46. Middle about 6 ms, slowest about 10 ms. One open point, see "Zoom, before and after B46".
- Resizing or turning a photo with a shadow no longer hitches (B51).
- Zoomed-in pages with many large photos: done in F96. Only pictures in view count now.
- B44b and B44c are done. B44d: opening is done. B44a1's full run and debug comparison are done: see "The full run in release, 200 frames (B44a1)" and "Debug builds: what was picked (B44a1)".

## What is measured

- The test is `tests/speed.rs`. It makes a scrapbook with one page:
  - 11 x 8.5 inch page at 400 pixels per inch.
  - 60 objects, 40 of them photos of 6000 x 4000.
  - A window of 3840 x 2160 pixels.
- It drags, resizes, turns, zooms, scrolls, selects, opens the page and opens Properties, as a person does with the mouse.
- It prints how long each frame took and what the time went to.
- The "Open the page" row of tests/speed.rs now times every frame until the page is whole. The older tables timed one frame that did it all.
- The page is at Fit All, except in the scroll rows.
- The zoom rows zoom with the wheel from Fit All: 20 notches in and 20 out, and so on.
- The files were in the system's file cache when opened.
- Nothing is shown on a real screen. The frames are drawn into a texture.
- Frames are not held to a screen's refresh rate.

## How to run it

- Full run, 200 frames:

  ```text
  cargo test --release --test speed -- --ignored --nocapture --test-threads=1
  ```

  - One test at a time, because the tests share page files. Two at once can fail for no real reason.

- The drag check, which fails when a frame takes 16 ms or more:

  ```text
  cargo test --release --test speed -- --ignored --nocapture dragging
  ```

  - The test is `dragging_on_a_heavy_page_is_smooth`.
  - It counts the press and the first moves too: 205 frames.
- The zoom check, which fails when a Zoom frame takes 16 ms or more:

  ```text
  cargo test --release --test speed -- --ignored --nocapture zooming
  ```

  - The test is `zooming_on_a_heavy_page_is_smooth`.
  - It also prints Get sharp after a zoom and Scroll at 300%. It does not check those.
- The zoomed-in and shadow check, with double-clicks (B57):

  ```text
  cargo test --release --test speed -- --ignored --nocapture zoomed_in
  ```

  - The test is `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`.
  - It needs a graphics card. Each drag may be tried 3 times. Of 20 double-clicks at most two may have a frame of 16 ms or more.
- The first drag after double-clicks (B76), which fails when a frame takes 16 ms or more:

  ```text
  cargo test --release --test speed -- --ignored --nocapture first_drag
  ```

  - The test is `the_first_drag_after_double_clicks_is_smooth`. It runs 3 rounds.
  - It needs a graphics card.
- The opening check (B44d1). Up to 3 tries of 5 openings each. It passes when one try has no frame of 16 ms or more:

  ```text
  cargo test --release --test speed -- --ignored --nocapture opening
  ```

  - The test is `opening_a_heavy_page_is_smooth`.
  - It needs a graphics card.
- Fewer frames, for a slow build: set `OPENSCRAP_SPEED_FRAMES`, for example `OPENSCRAP_SPEED_FRAMES=20`.
- The photos (some 300 MB) are made once and kept in `target/tmp/speed`.

## How to run the opening check

- Editor check for photos that load while a page opens:

  ```text
  cargo test --release --test editor_picture_loading -- --ignored --nocapture
  ```

  - The test is `no_frame_is_long_while_big_photos_load`. It fails when a frame takes 16 ms or more.
  - It is ignored by default and needs a graphics card.
  - It draws the editor, not the app's menus and toolbars.
  - It uses 20 photos of 6000 x 4000: 7 with a shadow, 5 cut by a shape. The window is 3840 x 2160.
  - Coming back at 300 % is checked too.

## What the columns mean

- **what**: the action.
- **frames**: how many frames were run for the action.
- **which**: `middle` is the middle frame. `slowest` is the slowest frame.
- **whole ms**: the time of that one frame. It is the sum of the columns after it.
- **scene**: the page's papers, pictures and texts are put together.
- **shadows**: shadows are worked out.
- **reading**: picture and mask files are read and shrunk.
- **fitting**: work out if the pictures fit the graphics card, and make scaled-down copies.
- **card**: the work given to the graphics card, plus waiting for it.
- **window**: everything else. Menus, toolbars, outlines, the editor's own work, and egui.
- **Turn one object** and **Resize one object** use a photo with no shadow.
- **Double-click to Properties** counts from letting go of the second click until the frame that draws the window's title.

## Machine and run

- Release build.
- AMD Radeon 8060S graphics, driver RADV, 130477976 kB of memory.
- Processor: AMD Ryzen AI Max+ 395, 16 cores, 32 threads. Linux.
- Before B44c (B44a): the load before the run was 60.70, 53.90 and 49.13 (over 1, 5 and 15 minutes) on 32 threads.
- After B44c: the load before the run was 74.37, 61.22 and 56.60.
- So the times are too high by an unknown amount.
- Debug builds: see "Debug builds: what was picked (B44a1)" below. `Cargo.toml` sets a build profile for them.

## Debug builds: what was picked (B44a1)

- Picked, in `Cargo.toml`: libraries at level 3, and our own code at level 1.
- Why:
  - A heavy page opens in 6 s, not 61 s.
  - Running all tests takes about 90 s, not about 520 s. That is more than the slower builds below cost.
  - A rebuild of the app takes about 3 s, not 5 s. One of three took 15.4 s.
- Cost: a clean build is about 4 times slower. It happens once per target folder, and again when libraries change. CI keeps them in its cache.
- Cost, too: building all tests is slower. The first time 213.5 s, not 131.1 s. After a change of one line 127.9 s, not 109.9 s (78.8 s with only the libraries optimised).
- With only the libraries optimised, a change and a run of all tests is about 300 s. With the pick it is about 220 s. Plain, it is about 630 s.
- Our own code at level 1 matters beyond the libraries. Generic library code (image's resize) is built with our code. Opening went from 15 s to 6 s.
  - That generic code is the reason is inferred, not measured.

Times are wall seconds, with cpu seconds in brackets where given.

| what | plain | libraries at 3 | libraries at 3, ours at 1 |
|---|---|---|---|
| Clean build of the app (`cargo build`) | 150.1 (289.7) | 571.0 (1124.3) | 639.6 (1255.4) |
| Then building the speed test (its extra libraries too) | 28.5 | 99.6 | 155.3 |
| Rebuild of the app after a change of one line in `src/editor/zoom.rs`, 3 times | 5.4, 5.0, 4.4 | 3.4, 3.3, 3.2 | 15.4, 3.2, 3.2 |
| Building all tests the first time | 131.1 (468.9) | 127.1 (429.0) | 213.5 (709.1) |
| Building all tests after that one-line change | 109.9 (407.6) | 78.8 (333.0) | 127.9 (363.8) |
| Running all tests (`cargo test --workspace`), twice | 479.1, 562.3 | 217.6, 223.7 | 92.7, 88.7 |
| Page whole after opening | 61.3 and 60.7 s | 14.8 and 14.6 s | 6.0 and 6.7 s |
| Double-click to Properties | 25.2 and 25.9 ms | 5.8 and 5.8 ms | 4.5 and 3.7 ms |
| The speed test itself, whole | 73.0, 73.0 | 23.1, 23.3 | 11.4, 12.3 |
| Size of the target folder | 29 GB | 28 GB | 29 GB |

- The target folder size was taken after building the app, all tests and rebuilds.
- Load was 9 to 28 (1 minute) during these, on 32 threads.
- Cargo was limited to 10 jobs on this machine.
- Each kind had its own target folder.
- One clean build each, so the build times are rough.
- The 15.4 s rebuild was not explained.
- After the pick, the large-photo tests use the full 6000 x 4000 photo in debug builds too. See `journal/2026-12-29-B44a1-full-speed-run-and-debug-builds/README.md`.
- One run of all tests took 151 s, including rebuilding the speed test.

## The table before B44c (B44a)

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 5 | middle | 37581.9 | 5.8 | 355.9 | 31631.3 | 5527.2 | 57.6 | 4.1 |
| Open the page | 5 | slowest | 38073.0 | 3.6 | 360.2 | 31768.3 | 5749.7 | 160.5 | 30.7 |
| Nothing happens | 5 | middle | 3.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 0.9 |
| Nothing happens | 5 | slowest | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 1.5 |
| Drag one object | 5 | middle | 2862.3 | 2.2 | 17.9 | 0.0 | 2834.5 | 6.5 | 1.1 |
| Drag one object | 5 | slowest | 2939.4 | 2.1 | 14.9 | 0.0 | 2914.4 | 6.6 | 1.4 |
| Drag ten objects | 5 | middle | 2755.9 | 2.2 | 14.7 | 0.0 | 2730.1 | 6.9 | 2.0 |
| Drag ten objects | 5 | slowest | 2872.5 | 2.3 | 99.6 | 0.0 | 2763.1 | 5.9 | 1.6 |
| Resize one object | 5 | middle | 2703.8 | 2.3 | 23.0 | 0.0 | 2670.5 | 6.7 | 1.3 |
| Resize one object | 5 | slowest | 2899.0 | 2.1 | 22.8 | 0.0 | 2866.7 | 6.3 | 1.1 |
| Turn one object | 5 | middle | 2715.8 | 2.9 | 17.6 | 0.0 | 2687.8 | 6.3 | 1.2 |
| Turn one object | 5 | slowest | 2792.0 | 2.3 | 15.2 | 0.0 | 2766.7 | 6.5 | 1.3 |
| Resize a photo with a shadow | 5 | middle | 2733.0 | 2.1 | 24.1 | 0.0 | 2699.1 | 6.6 | 1.1 |
| Resize a photo with a shadow | 5 | slowest | 2807.2 | 2.2 | 27.1 | 0.0 | 2769.6 | 7.1 | 1.2 |
| Turn a photo with a shadow | 5 | middle | 2756.5 | 3.2 | 27.0 | 0.0 | 2718.1 | 6.9 | 1.3 |
| Turn a photo with a shadow | 5 | slowest | 5914.4 | 3.0 | 29.0 | 0.0 | 5874.3 | 6.7 | 1.4 |
| Zoom | 5 | middle | 3216.6 | 2.9 | 467.6 | 0.0 | 2735.0 | 9.7 | 1.5 |
| Zoom | 5 | slowest | 3230.2 | 2.8 | 400.6 | 0.0 | 2817.7 | 7.5 | 1.7 |
| Scroll at 100% | 5 | middle | 9.5 | 0.0 | 0.0 | 0.0 | 0.0 | 8.2 | 1.2 |
| Scroll at 100% | 5 | slowest | 10.9 | 0.0 | 0.0 | 0.0 | 0.0 | 8.9 | 2.0 |
| Select | 6 | middle | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.7 |
| Select | 6 | slowest | 3.6 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 2.3 |
| Double-click to Properties | 5 | middle | 66.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.3 | 60.6 |
| Double-click to Properties | 5 | slowest | 173.7 | 0.1 | 36.0 | 45.9 | 0.1 | 29.0 | 62.7 |

- All times are in milliseconds.
- The Select row ran 6 frames. Every other action ran 5.
- This is the table before B44b and B44c. The drag rows are the ones B44c fixes.

## The table after B44c

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 5 | middle | 36476.0 | 2.7 | 443.4 | 34546.9 | 1436.3 | 40.9 | 5.8 |
| Open the page | 5 | slowest | 37233.0 | 4.9 | 459.2 | 35109.9 | 1614.4 | 40.2 | 4.4 |
| Nothing happens | 200 | middle | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 0.6 |
| Nothing happens | 200 | slowest | 4.3 | 0.0 | 0.0 | 0.0 | 0.0 | 1.6 | 2.7 |
| Drag one object | 200 | middle | 6.9 | 0.7 | 0.1 | 0.0 | 0.1 | 4.8 | 1.2 |
| Drag one object | 200 | slowest | 14.7 | 0.7 | 0.1 | 0.0 | 0.1 | 5.3 | 8.5 |
| Drag ten objects | 200 | middle | 7.0 | 0.7 | 0.1 | 0.0 | 0.1 | 4.2 | 1.9 |
| Drag ten objects | 200 | slowest | 16.5 | 1.7 | 0.1 | 0.0 | 0.1 | 13.0 | 1.7 |
| Resize one object | 200 | middle | 7.0 | 0.7 | 0.1 | 0.0 | 0.1 | 5.0 | 1.1 |
| Resize one object | 200 | slowest | 12.1 | 0.7 | 0.1 | 0.0 | 0.1 | 9.6 | 1.6 |
| Turn one object | 200 | middle | 7.0 | 0.6 | 0.1 | 0.0 | 0.1 | 5.1 | 1.0 |
| Turn one object | 200 | slowest | 11.3 | 0.6 | 0.1 | 0.0 | 0.1 | 9.3 | 1.2 |
| Resize a photo with a shadow | 200 | middle | 14.3 | 0.7 | 7.2 | 0.0 | 0.1 | 5.0 | 1.2 |
| Resize a photo with a shadow | 200 | slowest | 60.0 | 0.8 | 11.6 | 0.0 | 0.1 | 44.2 | 3.4 |
| Turn a photo with a shadow | 200 | middle | 12.2 | 0.7 | 5.1 | 0.0 | 0.1 | 5.0 | 1.2 |
| Turn a photo with a shadow | 200 | slowest | 45.6 | 0.7 | 4.6 | 0.0 | 0.1 | 36.2 | 3.8 |
| Zoom | 200 | middle | 510.1 | 1.4 | 497.3 | 0.0 | 0.1 | 9.9 | 1.5 |
| Zoom | 200 | slowest | 1997.6 | 2.2 | 856.2 | 0.0 | 1059.9 | 71.6 | 7.7 |
| Scroll at 100% | 200 | middle | 9.8 | 0.0 | 0.0 | 0.0 | 0.0 | 8.5 | 1.3 |
| Scroll at 100% | 200 | slowest | 11.9 | 0.0 | 0.0 | 0.0 | 0.0 | 8.3 | 3.6 |
| Select | 200 | middle | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 1.0 |
| Select | 200 | slowest | 9.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 9.3 |
| Double-click to Properties | 20 | middle | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 1.5 |
| Double-click to Properties | 20 | slowest | 10.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.3 | 6.7 |

- All times are in milliseconds.
- Open the page ran 5 frames and Double-click to Properties 20. Every other action ran 200.
- The full run took 318 s, and the test ran with load 74 at its start.
- The full run was not repeated after the last small changes. Only the drag check was.

## Opening a page, before and after B44d

| what | before B44d (main) | after B44d |
|---|---|---|
| Whole page, 60 objects, 40 photos | 38.2 s and 42.6 s | 6.7 to 7.5 s |
| Frames | 1 per opening, the whole opening | about 12700, over 5 openings |
| Middle frame | 38.2 s and 42.6 s | 2.2 ms |
| Slowest frame | 38.2 s and 42.6 s, the same frame | 129.0 ms (card 86.6, window 38.9) |

- Run with `OPENSCRAP_SPEED_FRAMES=20`. The machine was busy, load 46 to 80.
- Before, each opening was timed as one frame.
- Single hitches remained after B44d. The freeze is gone. B44d1 fixed them: see "Opening a page, before and after B44d1".
- Opening a scrapbook over one with 20 big photos: freeing the old photos' memory took 132 ms on the window's thread. Now 3 to 5 ms.
- Zoom did not change much: 568 to 603 ms middle on main, 533 to 566 ms after, 20 frames.

## Opening a page, before and after B44d1

| what | before B44d1 (main) | after B44d1, before review fixes | after B44d1, final |
|---|---|---|---|
| Slowest frame, Open the page | 39.3 ms (check FAILED); 57.8 and 63.2 ms in two traced runs | 11.1, 12.2 and 10.8 ms | 12.8, 10.9 and 15.2 ms |
| Middle frame, Open the page | not recorded | about 1.9 ms | not recorded |
| Slowest frame, Come back at 300 % | 18.8 ms (one run, printed only) | 6.6, 6.1 and 6.1 ms | 7.4 and 5.8 ms |
| Whole page | 3.2 to 3.5 s (one run) | 3.0 to 3.2 s | not recorded |

- Before: 5 openings, load about 26 falling to 20. Traced runs at load 11 to 14.
- Before the review fixes: 3 runs of the check, all passed. Load 9 to 13.
- Final: 3 runs of the check, all passed at the first try. Load 18 to 22. Come back at 300 %: 2 runs, both passed.
- Loads differ between the columns, so compare with care.
- With only the first review fix in place, two runs gave 14.0 ms and 16.3 ms. The 16.3 ms run failed. In that frame, 8.0 ms went to putting the scene together, which normally takes 1 to 3 ms. The cause was not looked into.
- The review fixes are listed in journal/2026-12-29-B44d1-no-long-frame-while-opening/README.md.
- Cause and fix: journal/2026-12-29-B44d1-no-long-frame-while-opening/README.md.
- The memory give-back and the room for pictures are the fix. Other cards and systems are not measured.

## Drag check, before and after B44c

- Before, on main's code, 10 frames, load about 55:
  - Drag one object: middle 2940.2 ms, slowest 3065.9 ms.
  - Drag ten objects: slowest 2986.0 ms.
- After, load about 50, five runs of the final or nearly final code:
  - Drag one object: middle about 7.0 ms, slowest 10.5 to 13.4 ms.
  - Drag ten objects: middle about 7.0 ms, slowest 10.3 to 13.0 ms.
- In the full-table run (load 74, before the last small changes), drag ten objects had one frame of 16.5 ms. The check fails at 16 ms or more, so that run would have failed it.

## Zoom, before and after B46

| what | main, before B46 | after B46 |
|---|---|---|
| Zoom, middle | 303.3 ms (shadows 228.3, card 67.9) | 5.9 ms (check alone 5.6) |
| Zoom, slowest | 1426.0 ms (shadows 623.1, fitting 716.0) | 10.1 ms (check alone 9.0) |
| Scroll at 300%, slowest | 8.1 ms | 7.7 ms and 9.3 ms |
| Get sharp after a zoom, slowest | no main numbers | 15.5 ms and 15.7 ms |

- Main: one run of 200 frames, load about 32.
- After: the same checks, same machine, load 30 to 40. The full table and the check alone are two runs.
- The check alone, `zooming_on_a_heavy_page_is_smooth`, failed on main: "the slowest frame took too long: 1052.0 ms".
- After B46 it has no frame of 16 ms or more, and it passes.
- tests/editor_zoom_shadows.rs failed on main: "zoomed in: the shadows were not stretched". It passes after B46.

How it works now:

- While zooming, and until 0.15 s after the last step, shadows and photos are drawn from the sizes that are there, stretched. Code: src/page_render/follow.rs.
- Sharp shadows and copies are made beside the App window, not on its thread.
- When the graphics card has no room left, a second page renderer is filled beside the window, in parts, and swapped in. Code: src/page_render/next_card.rs.
  - It is swapped in only once the page is still and everything it needs is made.
  - At most 8 fills for a page that stays as it is.
- Each drawing sends the card at most 16 MB.
- Publishing, printing and thumbnails do not use this.

Open point:

- Filling the card can still make a late frame on a loaded machine. Earlier runs that day saw single frames of 90 to 600 ms, once 1300 ms. The last two runs did not. Not proven gone.
- Resizing and turning a photo with a shadow still made the shadow on the App window's thread. Done in B51.

## The table after B46

Whole frame times, in milliseconds. Run at load 30 to 40.

| what | middle | slowest |
|---|---|---|
| Open the page | 1.9 | 45.2 |
| Nothing happens | 1.7 | 2.5 |
| Drag one object | 6.0 | 8.2 |
| Drag ten objects | 5.9 | 8.5 |
| Resize one object | 5.5 | 8.7 |
| Turn one object | 6.1 | 8.1 |
| Resize a photo with a shadow | 10.0 | 59.8 |
| Turn a photo with a shadow | 8.5 | 48.0 |
| Zoom | 5.9 | 10.1 |
| Get sharp after a zoom | 1.8 | 15.5 |
| Scroll at 100% | 4.6 | 7.6 |
| Scroll at 300% | 5.3 | 7.7 |
| Select | 1.8 | 3.1 |
| Double-click to Properties | 2.8 | 5.6 |

## Double-clicks, and drags zoomed in or with shadows (B57)

- Before the fix, on main's code, 2026-12-29, load 25 to 35:
  - Drag check and `app_double_click` both passed. The lags as reported were gone.
  - After a double-click, the window's frame waited for the preview's page renderer: 7.2, 12.0 and 14.8 ms in 3 of 4 runs.
  - It waited as long as the renderer was held: 400 ms in a test that holds it for 400 ms.
- After the fix, 3 runs of 3, all passed:
  - Drag, zoomed in and with shadows: slowest frame 5.7 to 15.5 ms. Some first tries had one frame of 16 to 37 ms.
  - Double-click to Properties, 20 double-clicks: middle slowest frame 3.3 to 5.5 ms. Worst 25.1 ms and 40.9 ms, and once 5911 ms, not seen again in 5 more runs.
  - The machine was swapping (34 GB), load up to 50.
- Hitch at the 20th double-click: 37 to 60 ms in 3 of 5 runs, when the card's picture room is full and a new renderer is made (B59).
- Bending ribbon text with a shadow at 100 %: middle 12.6 ms, one frame of 210 ms on the card. Fixed in B51.
- Since B55, the first drawing with a new page renderer is done outside the lock. Its swap-in is the only part under the lock.
- On software Vulkan, a changed page's frame could wait 17 to 81 ms in the graphics driver, because the preview and the window shared one queue (B55). This was so until B66. Where the processor draws, previews without room now get a graphics device of their own (`src/editor/render/apart.rs`). Middle longest frame: 22 to 24 ms before, 6 to 8 ms after (debug, two cores). Since B79 all previews do there, with room or without.
- Zoom to 400 % and back to Fit All: 2.5 to 5.6 s (B58).

## Double-clicks and drags in a real window (T82)

- Method, to repeat it:
  - Release build, main at 6393967. Load 6 to 8, AMD Radeon 8060S.
  - Page: `Heavy.sbm` from the ignored test `the_heavy_page_is_saved` in `tests/speed.rs`. 60 objects, 40 photos of 6000 x 4000.
  - `openscrap --editor Heavy.sbm` in a private headless sway, output 3840 x 2160 at 60 Hz, with its own settings folder.
  - Virtual mouse: a scratch copy of `research/gui-stack/vpointer` without its 30 ms pause per line, moving every 8 ms.
  - `WAYLAND_DEBUG=1` on the app logs each mouse event and each frame handed over (wl_surface commit), with times.
  - Measure the longest gap between frames while the mouse moves, and the time from a mouse move to the next frame. Take a picture after each step with grim.
  - Count each mouse event once: the log has it twice, one per pointer object.
- Double-clicks: 20 per round, on 20 different photos, 2 rounds. Longest gap in the 0.8 s after each: 18.4 and 20.7 ms. No gap over 25 ms.
- Drags: 5 per round, 1.7 s of movement each. Usual gap 16 ms.
  - Long gaps: 39.2 ms on the first drag (2 ms after the press) and 52.0 ms on a photo (1.7 s in) in round 1; 38.5 ms on the first drag in round 2.
  - 12 drags with no double-clicks before, in a fresh start: none over 18.6 ms.
  - The 52 ms frame was not seen again in 4 more drags of that photo. Cause unknown.
- Control: the app frozen on purpose for 150 ms in a drag showed as 161 and 153 ms, so the method sees a lag.
- B57's speed checks, run again: both pass. Slowest frame after a double-click 7.6 ms; slowest drag frame 8.1 ms at Fit All to 400 %.
- Follow-up: B76, the 39 ms first-drag frame. Fixed; see "The first drag after double-clicks (B76)" below.
- Journal: `journal/2026-12-30-T82-double-click-and-drag-in-a-real-window/README.md`.

## The first drag after double-clicks (B76)

- Cause: each Photo Properties preview fills the card's room for pictures. When it is full, the App window took over a new page renderer (`src/editor/render/page_picture.rs`) holding only the preview's 3 pictures. Nothing redrew the page, so the first move of the next drag sent all 77 pictures again.
- Fix: the App window keeps its page renderer until one filled with the page's pictures is ready (`src/page_render/next_card.rs`). The preview's renderer is kept as a spare meanwhile.
- Check: `the_first_drag_after_double_clicks_is_smooth`, off screen. Slowest frame on main 33.6, 22.1 and 14.3 ms; after the fix 3.8, 3.3 and 4.6 ms.
- Real window: longest gap in the first drag 29 to 37 ms before, 17 to 19 ms after (a frame is 16.7 ms).
- Gate test: `a_preview_without_room_leaves_the_card_the_pictures_of_the_page` in `src/editor/render/preview_frames.rs`.
- Journal: `journal/2026-12-30-B76-first-drag-after-double-clicks/README.md`.

## The driver's first copies (B63)

- The graphics driver (Mesa, AMD) makes a shader the first time it needs one for a copy, clear or picture read back.
  - About 50 copy shaders, chosen by byte count, leftover of 16, and start within 256.
  - One read back shader for thumbnails and previews.
- Each one is made under a lock on its files, and the lock holds the whole graphics device.
- `src/page_render/first_copies.rs` makes each kind once in `Editor::attach_gpu`, before the App window is on screen.
- Not on another thread: the driver still holds one device lock, so egui's uploads waited 1.5 s anyway.
- Run the test: `cargo test --release --test page_render_gpu_first_upload -- --nocapture`.
- Test result on main, before the fix: a frame or a thumbnail waited 7.95 s for the driver.
- After the fix: longest frame 21 to 32 ms (a large photo), thumbnail 9 to 10 ms.
- Random checks after the list: 20,000 writes and 20,000 clears, 0 locks.
- Cost: start 113 to 135 ms longer the first time with an empty shader folder, 11 to 20 ms after that.
- Only checked on the AMD Radeon 8060S with Mesa 26.3.1. Other drivers and cards not checked.
- T73 on Intel UHD 620 (Mesa 26.3.1), real app, 60-object page with 40 photos: once the App window is seen, the longest stall is 9 to 28 ms. Also with the driver's files locked for 24 s.
- T73 on Windows with no graphics card (software renderer, VM): the App window stands still about 2.6 s after it is first visible, even with an empty scrapbook. With 40 photos it is 4.8 s, then 0.4 to 1.1 s for nearly every redraw while they come in. The cause was found in B67, see the next section.

## The first frame without a graphics card (B67)

- Cause: eframe shows the App window once the first frame is handed over, not when it is drawn. The software renderer (WARP) then still has the page renderer's first drawing to do, 2.2-2.9 s, most likely (inferred) because it makes its programs then. Each redraw of the App window's own part also painted the same area three times, 0.21-0.24 s.
- Fix: `src/app/first_frame.rs`, called from `src/app/window.rs`, waits until the first page is drawn (20 s at most) before the App window is shown. This covers all graphics cards. `src/editor.rs` and `src/editor/render/screen.rs` no longer paint the stage colour under the page's picture when that covers the stage.
- Cost: the window appears later, by about the time it used to stand still (about 1 s before, 3.4-4.3 s after on the software renderer).
- Before (check fails on main): Windows VM, empty scrapbook, 2583 and 2488 ms (limit 500). Throwaway VM: 3259 and 3102 ms.
- After (throwaway VM): empty scrapbook 360-413 ms, passes. Wait alone, without the stage change: 443-547 ms.
- Left: 40 photos of 6000 x 4000, first wait 7.8 and 5.8 s before, 2.75 and 2.70 s after. Then nearly every redraw is still about 1 s while large photos come in. Not changed.
- Details, machines and what was not verified: `journal/2026-12-29-B67-first-drawing-before-the-window/README.md`.

## Resize, turn and bend with a shadow, before and after B51

- Test: `resizing_and_turning_with_a_shadow_is_smooth` in tests/speed.rs. It fails when a frame takes 16 ms or more.
- Run it:

  ```text
  cargo test --release --test speed -- --ignored --nocapture resizing
  ```

- Speed tests must run one at a time. They share page files, so two at once can fail for no real reason.
- At a load of about 130 the check fails with this change too (20 to 108 ms). The drag check without a shadow fails too at that load (27 to 38 ms). The machine is what is late then.
- Slowest frame in ms. Before: best of three tries on main's drawing code. After: three runs at load 37 to 53, each passed.

| what | before, load 56 to 74 | before, load 25 | after, run 1 | after, run 2 | after, run 3 |
|---|---|---|---|---|---|
| Resize a photo with a shadow, Fit All | 89.4 | 54.6 | 9.0 | 7.9 | 9.7 |
| Turn a photo with a shadow, Fit All | 89.5 | 46.4 | 5.4 | 6.6 | 7.5 |
| Resize a photo with a shadow, 300 % | 277.4 | 180.1 | 11.7 | 9.9 | 10.7 |
| Turn a photo with a shadow, 300 % | 268.7 | 159.7 | 7.2 | 13.8 | 8.3 |
| Resize a caption with a shadow, 100 % | 108.8 | 56.9 | 5.8 | 9.4 | 7.3 |
| Turn a caption with a shadow, 100 % | 93.6 | 62.4 | 3.9 | 9.8 | 9.8 |
| Bend a ribbon text with a shadow, 100 % | 125.6 | 57.8 | 7.2 | 9.7 | 9.4 |

- Middle frame, photo at Fit All: 12 to 13 ms before. 5.0 ms (resize) and 4.4 ms (turn) after, in the table run.
- Logs: target/b51-before.log, target/b51-before-calm.log, target/b51-final-4.log to target/b51-final-6.log, target/b51-table.log.
- T83, in a real window: the stretched shadow is clean, but its blur is stretched with the photo. At twice the size it is about twice as wide, then it jumps to the right width about 0.2 s after the mouse stops. Filed as B77.
- Journal with the pictures and numbers: `journal/2026-12-30-T83-stretched-shadow-by-mouse/README.md`.
- B77 fixed it: a small shadow is made during the drag, at most 5 of 255 colour steps from the sharp one (was 56); slowest frame 13.1 ms.
- B84 fixed text at 300 % with a strong blur. Slowest frame before, best of three on main: 34.5 ms (journal resize) and 36.2 ms (ribbon bend). After: 7.8 to 8.4 ms and 10.9 to 11.4 ms, 3 of 3 runs passed. Cause: copies of pictures let go while the card still needed them, and a shadow's halves made inside the frame.
- Journal with the numbers: `journal/2026-12-30-B84-text-at-300-percent-is-smooth/README.md`.

## Slowest steps, first to last

1. **Opening the page: done in B44d. Single hitches fixed in B44d1. What is left:**
   - Single hitches. The 60-object run had a slowest frame of 129.0 ms, 86.6 ms of it on the card. An earlier run had one of 633 ms. Fixed in B44d1: slowest 12.8, 10.9 and 15.2 ms in 3 final runs, load 18 to 22.
   - Left in the slowest frames (9 to 11 ms): mostly the window waiting while a new page renderer, with its large room, is made beside it.
   - The 60-object page was not under 16 ms a frame. Done in B44d1, see "Opening a page, before and after B44d1". The check passes when one of 3 tries is smooth.
   - In the editor check, photos are still coming in for 2.3 to 2.6 s after the page opens.
2. **Zoom: done in B46, see "Zoom, before and after B46". Before, slowest 2.0 s, middle 510 ms.**
   - Shadows take 0.5 s in the middle frame and 0.86 s at the slowest. They were made again at each notch of the wheel.
     B46: stretched while zooming, sharp ones made beside the App window.
   - At the slowest frame, fitting takes 1.06 s. Pictures are copied again for the zoomed-in page.
     For F96: done. Only pictures in view count now.
   - One jump of the zoom to 400 % on the 60-object page, and back to Fit All, holds the window 2.5 to 5.6 s (B57). Nearly all of it is the window's own work. For B58.
3. **Done in B51: resize, turn and bend with a shadow. See "Resize, turn and bend with a shadow, before and after B51".**
   - Before: slowest 60.0 ms and 45.6 ms at Fit All. Middle frames 14.3 and 12.2 ms. The slow frames were mostly the card.
   - Before: cause not proven. The page renderer may have started anew when the shadows of earlier frames filled the graphics card's room.
   - Before, at 300 % (a temporary measurement, 60 frames): a resize had middle 166 ms, slowest 1518 ms, once, when a new copy size was first needed.

## Fast enough now

- Under 16 ms: nothing happening, scrolling at 100 %, selecting, and double-click to Properties (10 ms slowest, 20 frames).
- At Fit All, an object without a shadow: drag, resize and turn.
  - Middle frame about 7 ms.
  - Slowest 10 to 15 ms, in the table run and the drag check.
  - One frame of 16.5 ms once, ten objects dragged, in the table run.
- Zoom with the wheel, from Fit All (B46): middle about 6 ms, slowest about 10 ms. Open point in "Zoom, before and after B46".
- The graphics card takes about 5 ms of a middle frame in these moves.

## Timers

- The timers are in `src/page_render/steps.rs`.
- They are always on.
- Each step takes two clock readings.
- Each thread keeps its own times. A step inside another counts only for itself, so the columns add up to the whole.

## The full run in release, 200 frames (B44a1)

- Command: `cargo test --release --test speed -- --ignored --nocapture --test-threads=1`
- One test at a time, because the tests share files.
- 7 of 7 passed, in 107 s.
- Load 14 to 16.
- Every row was under 16 ms, except one frame of 24.0 ms while opening the page. 15.3 ms of it was the App window's own part. This is in the table run.
- The opening check itself had a slowest frame of 11.9 ms.
- The times are lower than the older tables. But the load was lower too, so do not credit the code alone.

### `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`

- Load before: 13.99 16.30 24.67 6/5323 3524342

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Drag a photo, Fit All | 205 | middle | 2.5 | 0.3 | 0.0 | 0.0 | 0.1 | 1.7 | 0.4 |
| Drag a photo, Fit All | 205 | slowest | 6.1 | 0.4 | 0.0 | 0.0 | 0.1 | 4.8 | 0.7 |
| Drag a photo with a shadow, Fit All | 205 | middle | 2.6 | 0.3 | 0.0 | 0.0 | 0.1 | 2.0 | 0.3 |
| Drag a photo with a shadow, Fit All | 205 | slowest | 4.3 | 0.7 | 0.1 | 0.0 | 0.1 | 2.9 | 0.5 |
| Drag a text with a shadow, Fit All | 205 | middle | 2.5 | 0.3 | 0.0 | 0.0 | 0.1 | 1.8 | 0.3 |
| Drag a text with a shadow, Fit All | 205 | slowest | 3.8 | 0.3 | 0.0 | 0.0 | 0.1 | 2.4 | 1.1 |
| Drag ten photos, Fit All | 205 | middle | 2.5 | 0.3 | 0.0 | 0.0 | 0.1 | 1.6 | 0.5 |
| Drag ten photos, Fit All | 205 | slowest | 3.5 | 0.3 | 0.0 | 0.0 | 0.1 | 2.6 | 0.5 |
| Drag a photo, 100 % | 205 | middle | 3.6 | 0.3 | 0.0 | 0.0 | 0.1 | 2.8 | 0.4 |
| Drag a photo, 100 % | 205 | slowest | 7.6 | 0.6 | 0.1 | 0.0 | 0.1 | 6.0 | 0.9 |
| Drag a photo with a shadow, 100 % | 205 | middle | 3.6 | 0.3 | 0.0 | 0.0 | 0.0 | 3.0 | 0.3 |
| Drag a photo with a shadow, 100 % | 205 | slowest | 7.1 | 0.8 | 0.1 | 0.0 | 0.1 | 5.1 | 1.0 |
| Drag a text with a shadow, 100 % | 205 | middle | 3.2 | 0.5 | 0.0 | 0.0 | 0.1 | 2.2 | 0.4 |
| Drag a text with a shadow, 100 % | 205 | slowest | 7.5 | 0.4 | 0.0 | 0.0 | 0.1 | 5.8 | 1.1 |
| Drag ten photos, 100 % | 205 | middle | 3.7 | 0.2 | 0.0 | 0.0 | 0.0 | 2.9 | 0.5 |
| Drag ten photos, 100 % | 205 | slowest | 6.9 | 0.3 | 0.0 | 0.0 | 0.1 | 5.8 | 0.7 |
| Drag a photo, 200 % | 205 | middle | 3.0 | 0.5 | 0.0 | 0.0 | 0.0 | 2.1 | 0.3 |
| Drag a photo, 200 % | 205 | slowest | 4.6 | 0.5 | 0.0 | 0.0 | 0.2 | 3.4 | 0.4 |
| Drag a photo with a shadow, 200 % | 205 | middle | 3.2 | 0.5 | 0.0 | 0.0 | 0.0 | 2.2 | 0.4 |
| Drag a photo with a shadow, 200 % | 205 | slowest | 6.3 | 1.2 | 0.1 | 0.0 | 0.1 | 3.9 | 0.9 |
| Drag a text with a shadow, 200 % | 205 | middle | 4.4 | 0.5 | 0.0 | 0.0 | 0.0 | 3.4 | 0.4 |
| Drag a text with a shadow, 200 % | 205 | slowest | 7.5 | 1.1 | 0.1 | 0.0 | 0.1 | 4.9 | 1.3 |
| Drag ten photos, 200 % | 205 | middle | 5.5 | 0.5 | 0.0 | 0.0 | 0.1 | 3.9 | 0.9 |
| Drag ten photos, 200 % | 205 | slowest | 9.7 | 1.6 | 1.1 | 0.0 | 0.1 | 4.8 | 2.1 |
| Drag a photo, 400 % | 205 | middle | 2.9 | 0.5 | 0.0 | 0.0 | 0.0 | 2.0 | 0.3 |
| Drag a photo, 400 % | 205 | slowest | 5.1 | 0.5 | 0.0 | 0.0 | 0.0 | 3.6 | 0.9 |
| Drag a photo with a shadow, 400 % | 205 | middle | 4.0 | 0.4 | 0.0 | 0.0 | 0.0 | 3.3 | 0.3 |
| Drag a photo with a shadow, 400 % | 205 | slowest | 6.4 | 1.1 | 0.1 | 0.0 | 0.1 | 4.3 | 0.8 |
| Drag a text with a shadow, 400 % | 205 | middle | 5.3 | 0.7 | 0.1 | 0.0 | 0.0 | 4.1 | 0.5 |
| Drag a text with a shadow, 400 % | 205 | slowest | 10.3 | 1.1 | 0.1 | 0.0 | 0.1 | 7.8 | 1.2 |
| Drag ten photos, 400 % | 205 | middle | 3.3 | 0.4 | 0.0 | 0.0 | 0.0 | 1.9 | 0.9 |
| Drag ten photos, 400 % | 205 | slowest | 6.9 | 0.5 | 0.0 | 0.0 | 0.0 | 4.3 | 2.0 |

- 0 of 20 double-clicks held a frame up

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| The slowest frame of each double-click | 20 | middle | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 2.2 | 0.9 |
| The slowest frame of each double-click | 20 | slowest | 8.5 | 0.0 | 0.0 | 0.0 | 0.0 | 7.5 | 1.0 |

- Load after: 13.54 15.97 24.29 4/5320 3537749

### `dragging_on_a_heavy_page_is_smooth`

- Load before: 13.65 15.95 24.24 10/5314 3539725

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Drag one object | 205 | middle | 4.7 | 0.3 | 0.0 | 0.0 | 0.1 | 3.9 | 0.4 |
| Drag one object | 205 | slowest | 7.6 | 0.7 | 0.1 | 0.0 | 0.1 | 4.9 | 1.9 |
| Drag ten objects | 205 | middle | 2.9 | 0.4 | 0.0 | 0.0 | 0.1 | 1.9 | 0.6 |
| Drag ten objects | 205 | slowest | 5.4 | 0.5 | 0.0 | 0.0 | 0.6 | 3.2 | 1.1 |

- Load after: 14.00 15.99 24.20 9/5309 3540405

### `opening_a_heavy_page_is_smooth`

- Load before: 14.00 15.99 24.20 9/5310 3540566
- The page was whole after 3299 ms
- The page was whole after 3469 ms
- The page was whole after 3355 ms
- The page was whole after 3157 ms
- The page was whole after 3332 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 9617 | middle | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.5 |
| Open the page | 9617 | slowest | 11.9 | 2.6 | 0.2 | 0.0 | 0.0 | 8.1 | 1.1 |

- Load after: 15.06 16.12 24.12 14/5334 3548036

### `resizing_and_turning_with_a_shadow_is_smooth`

- Load before: 16.26 16.35 24.15 6/5361 3550226
- Resize a photo with a shadow, Fit All: 0 frames of 16 ms or more
- Turn a photo with a shadow, Fit All: 0 frames of 16 ms or more
- Resize a photo with a shadow, 300 %: 0 frames of 16 ms or more
- Turn a photo with a shadow, 300 %: 0 frames of 16 ms or more
- Resize a caption with a shadow, 100 %: 0 frames of 16 ms or more
- Turn a caption with a shadow, 100 %: 0 frames of 16 ms or more
- Bend a ribbon text with a shadow, 100 %: 0 frames of 16 ms or more

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Resize a photo with a shadow, Fit All | 222 | middle | 3.8 | 0.2 | 0.0 | 0.0 | 0.1 | 3.1 | 0.3 |
| Resize a photo with a shadow, Fit All | 222 | slowest | 8.6 | 2.7 | 0.1 | 0.0 | 0.1 | 4.9 | 0.9 |
| Turn a photo with a shadow, Fit All | 222 | middle | 3.4 | 0.3 | 0.0 | 0.0 | 0.1 | 2.6 | 0.4 |
| Turn a photo with a shadow, Fit All | 222 | slowest | 6.8 | 0.5 | 0.0 | 0.0 | 0.1 | 5.1 | 1.0 |
| Resize a photo with a shadow, 300 % | 419 | middle | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.9 |
| Resize a photo with a shadow, 300 % | 419 | slowest | 8.5 | 0.3 | 0.0 | 0.0 | 0.0 | 7.7 | 0.4 |
| Turn a photo with a shadow, 300 % | 366 | middle | 2.6 | 0.2 | 0.0 | 0.0 | 0.0 | 2.0 | 0.3 |
| Turn a photo with a shadow, 300 % | 366 | slowest | 7.5 | 0.7 | 0.1 | 0.0 | 0.1 | 5.9 | 0.8 |
| Resize a caption with a shadow, 100 % | 222 | middle | 3.0 | 0.2 | 0.0 | 0.0 | 0.0 | 2.4 | 0.3 |
| Resize a caption with a shadow, 100 % | 222 | slowest | 4.3 | 0.3 | 0.0 | 0.0 | 0.0 | 3.4 | 0.5 |
| Turn a caption with a shadow, 100 % | 222 | middle | 3.0 | 0.3 | 0.1 | 0.0 | 0.1 | 2.2 | 0.4 |
| Turn a caption with a shadow, 100 % | 222 | slowest | 4.9 | 0.4 | 0.0 | 0.0 | 0.1 | 3.6 | 0.8 |
| Bend a ribbon text with a shadow, 100 % | 222 | middle | 4.6 | 0.3 | 0.3 | 0.0 | 0.0 | 3.7 | 0.3 |
| Bend a ribbon text with a shadow, 100 % | 222 | slowest | 8.5 | 0.8 | 0.8 | 0.0 | 0.1 | 5.9 | 0.9 |

- Load after: 15.76 16.24 24.07 3/5307 3553347

### `the_speed_of_a_heavy_page`

- release build, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, 130477976 kB, AMD Radeon 8060S Graphics (RADV STRIX_HALO) (Vulkan)
- Load before: 15.76 16.24 24.07 8/5307 3553443
- The page was whole after 3372 ms
- The page was whole after 3247 ms
- The page was whole after 3413 ms
- The page was whole after 3262 ms
- The page was whole after 3331 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 9534 | middle | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.5 |
| Open the page | 9534 | slowest | 24.0 | 3.8 | 0.0 | 0.0 | 0.0 | 4.8 | 15.3 |
| Nothing happens | 200 | middle | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.2 |
| Nothing happens | 200 | slowest | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.4 |
| Drag one object | 200 | middle | 2.5 | 0.3 | 0.0 | 0.0 | 0.1 | 1.8 | 0.4 |
| Drag one object | 200 | slowest | 4.0 | 0.6 | 0.0 | 0.0 | 0.2 | 2.7 | 0.5 |
| Drag ten objects | 200 | middle | 3.7 | 0.4 | 0.0 | 0.0 | 0.1 | 1.5 | 1.7 |
| Drag ten objects | 200 | slowest | 7.0 | 1.2 | 0.2 | 0.0 | 0.1 | 3.8 | 1.6 |
| Resize one object | 200 | middle | 2.7 | 0.3 | 0.0 | 0.0 | 0.1 | 1.9 | 0.4 |
| Resize one object | 200 | slowest | 6.1 | 0.7 | 0.1 | 0.0 | 0.1 | 4.5 | 0.7 |
| Turn one object | 200 | middle | 3.8 | 0.3 | 0.0 | 0.0 | 0.1 | 2.9 | 0.4 |
| Turn one object | 200 | slowest | 8.0 | 1.8 | 0.1 | 0.0 | 0.1 | 5.0 | 0.9 |
| Resize a photo with a shadow | 200 | middle | 2.5 | 0.3 | 0.0 | 0.0 | 0.1 | 1.7 | 0.4 |
| Resize a photo with a shadow | 200 | slowest | 5.0 | 0.8 | 0.1 | 0.0 | 0.2 | 2.7 | 1.3 |
| Turn a photo with a shadow | 200 | middle | 2.5 | 0.3 | 0.0 | 0.0 | 0.1 | 1.8 | 0.3 |
| Turn a photo with a shadow | 200 | slowest | 5.0 | 0.7 | 0.1 | 0.0 | 0.1 | 3.2 | 0.9 |
| Zoom | 200 | middle | 3.2 | 0.4 | 0.0 | 0.0 | 0.0 | 2.3 | 0.4 |
| Zoom | 200 | slowest | 5.5 | 0.4 | 0.0 | 0.0 | 0.0 | 4.2 | 0.9 |
| Get sharp after a zoom | 1535 | middle | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.3 |
| Get sharp after a zoom | 1535 | slowest | 14.6 | 2.0 | 0.1 | 0.0 | 0.1 | 10.7 | 1.7 |
| Scroll at 100% | 200 | middle | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 2.7 | 0.6 |
| Scroll at 100% | 200 | slowest | 5.2 | 0.0 | 0.0 | 0.0 | 0.0 | 4.2 | 1.1 |
| Scroll at 300% | 200 | middle | 4.3 | 0.0 | 0.0 | 0.0 | 0.0 | 4.0 | 0.3 |
| Scroll at 300% | 200 | slowest | 8.2 | 1.5 | 0.1 | 0.0 | 0.1 | 5.6 | 0.9 |
| Select | 200 | middle | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.3 |
| Select | 200 | slowest | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.1 |
| Double-click to Properties | 20 | middle | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.5 |
| Double-click to Properties | 20 | slowest | 6.6 | 0.0 | 0.0 | 0.0 | 0.0 | 2.6 | 4.0 |


### `zooming_on_a_heavy_page_is_smooth`

- Load before: 15.80 16.25 23.79 7/5310 3567599
- Zoom: 0 frames of 16 ms or more
- Get sharp after a zoom: 0 frames of 16 ms or more
- Scroll at 300%: 0 frames of 16 ms or more

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Zoom | 200 | middle | 3.3 | 0.3 | 0.0 | 0.0 | 0.0 | 2.6 | 0.4 |
| Zoom | 200 | slowest | 6.3 | 0.3 | 0.0 | 0.0 | 0.0 | 5.5 | 0.5 |
| Get sharp after a zoom | 1422 | middle | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.3 |
| Get sharp after a zoom | 1422 | slowest | 13.6 | 1.1 | 0.1 | 0.0 | 0.1 | 11.4 | 0.9 |
| Scroll at 300% | 200 | middle | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 2.7 | 0.6 |
| Scroll at 300% | 200 | slowest | 7.2 | 0.4 | 0.0 | 0.0 | 0.0 | 6.3 | 0.6 |

- Load after: 15.81 16.25 23.74 8/5359 3569527

## Debug builds compared (B44a1)

These are two runs each, with `OPENSCRAP_SPEED_FRAMES=1` and the `the_speed` test only. The other tests of the file are pass/fail checks meant for release.

### Plain, run 1

- debug build, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, 130477976 kB, AMD Radeon 8060S Graphics (RADV STRIX_HALO) (Vulkan)
- Load before: 25.65 19.62 17.99 8/5263 818941
- The page was whole after 61287 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 16045 | middle | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 2.7 |
| Open the page | 16045 | slowest | 27.4 | 6.5 | 0.0 | 0.0 | 0.0 | 2.3 | 18.5 |
| Nothing happens | 1 | middle | 2.4 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.4 |
| Nothing happens | 1 | slowest | 2.4 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.4 |
| Drag one object | 1 | middle | 8.5 | 1.4 | 0.1 | 0.0 | 0.3 | 4.6 | 2.1 |
| Drag one object | 1 | slowest | 8.5 | 1.4 | 0.1 | 0.0 | 0.3 | 4.6 | 2.1 |
| Drag ten objects | 1 | middle | 6.0 | 1.4 | 0.1 | 0.0 | 0.3 | 1.3 | 2.8 |
| Drag ten objects | 1 | slowest | 6.0 | 1.4 | 0.1 | 0.0 | 0.3 | 1.3 | 2.8 |
| Resize one object | 1 | middle | 5.7 | 1.4 | 0.1 | 0.0 | 0.3 | 2.1 | 1.8 |
| Resize one object | 1 | slowest | 5.7 | 1.4 | 0.1 | 0.0 | 0.3 | 2.1 | 1.8 |
| Turn one object | 1 | middle | 6.5 | 1.4 | 0.1 | 0.0 | 0.3 | 2.3 | 2.3 |
| Turn one object | 1 | slowest | 6.5 | 1.4 | 0.1 | 0.0 | 0.3 | 2.3 | 2.3 |
| Resize a photo with a shadow | 1 | middle | 6.8 | 1.4 | 0.1 | 0.0 | 0.3 | 3.0 | 1.9 |
| Resize a photo with a shadow | 1 | slowest | 6.8 | 1.4 | 0.1 | 0.0 | 0.3 | 3.0 | 1.9 |
| Turn a photo with a shadow | 1 | middle | 7.0 | 1.5 | 0.1 | 0.0 | 0.3 | 3.0 | 2.1 |
| Turn a photo with a shadow | 1 | slowest | 7.0 | 1.5 | 0.1 | 0.0 | 0.3 | 3.0 | 2.1 |
| Zoom | 1 | middle | 9.0 | 2.6 | 0.2 | 0.0 | 0.2 | 3.1 | 2.8 |
| Zoom | 1 | slowest | 9.0 | 2.6 | 0.2 | 0.0 | 0.2 | 3.1 | 2.8 |
| Get sharp after a zoom | 1365 | middle | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 2.0 |
| Get sharp after a zoom | 1365 | slowest | 26.4 | 8.8 | 0.5 | 0.0 | 0.9 | 10.1 | 6.2 |
| Scroll at 100% | 1 | middle | 14.3 | 1.8 | 0.1 | 0.0 | 0.3 | 8.3 | 3.8 |
| Scroll at 100% | 1 | slowest | 14.3 | 1.8 | 0.1 | 0.0 | 0.3 | 8.3 | 3.8 |
| Scroll at 300% | 1 | middle | 9.2 | 0.0 | 0.0 | 0.0 | 0.0 | 7.0 | 2.2 |
| Scroll at 300% | 1 | slowest | 9.2 | 0.0 | 0.0 | 0.0 | 0.0 | 7.0 | 2.2 |
| Select | 2 | middle | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 2.1 |
| Select | 2 | slowest | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 2.1 |
| Double-click to Properties | 1 | middle | 25.2 | 0.0 | 0.0 | 0.0 | 0.0 | 2.6 | 22.6 |
| Double-click to Properties | 1 | slowest | 25.2 | 0.0 | 0.0 | 0.0 | 0.0 | 2.6 | 22.6 |


### Plain, run 2

- debug build, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, 130477976 kB, AMD Radeon 8060S Graphics (RADV STRIX_HALO) (Vulkan)
- Load before: 19.81 19.29 18.00 4/5280 855410
- The page was whole after 60686 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 15736 | middle | 3.8 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 2.7 |
| Open the page | 15736 | slowest | 24.4 | 0.0 | 0.0 | 0.0 | 0.0 | 21.2 | 3.3 |
| Nothing happens | 1 | middle | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.5 |
| Nothing happens | 1 | slowest | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.5 |
| Drag one object | 1 | middle | 9.1 | 1.5 | 0.1 | 0.0 | 0.4 | 4.5 | 2.6 |
| Drag one object | 1 | slowest | 9.1 | 1.5 | 0.1 | 0.0 | 0.4 | 4.5 | 2.6 |
| Drag ten objects | 1 | middle | 6.0 | 1.4 | 0.1 | 0.0 | 0.3 | 1.4 | 2.8 |
| Drag ten objects | 1 | slowest | 6.0 | 1.4 | 0.1 | 0.0 | 0.3 | 1.4 | 2.8 |
| Resize one object | 1 | middle | 6.1 | 1.4 | 0.1 | 0.0 | 0.3 | 2.2 | 2.1 |
| Resize one object | 1 | slowest | 6.1 | 1.4 | 0.1 | 0.0 | 0.3 | 2.2 | 2.1 |
| Turn one object | 1 | middle | 6.0 | 1.4 | 0.1 | 0.0 | 0.3 | 1.9 | 2.3 |
| Turn one object | 1 | slowest | 6.0 | 1.4 | 0.1 | 0.0 | 0.3 | 1.9 | 2.3 |
| Resize a photo with a shadow | 1 | middle | 9.1 | 1.6 | 0.1 | 0.0 | 0.4 | 4.6 | 2.5 |
| Resize a photo with a shadow | 1 | slowest | 9.1 | 1.6 | 0.1 | 0.0 | 0.4 | 4.6 | 2.5 |
| Turn a photo with a shadow | 1 | middle | 6.1 | 1.4 | 0.1 | 0.0 | 0.3 | 2.5 | 1.8 |
| Turn a photo with a shadow | 1 | slowest | 6.1 | 1.4 | 0.1 | 0.0 | 0.3 | 2.5 | 1.8 |
| Zoom | 1 | middle | 6.1 | 1.5 | 0.1 | 0.0 | 0.2 | 2.2 | 2.1 |
| Zoom | 1 | slowest | 6.1 | 1.5 | 0.1 | 0.0 | 0.2 | 2.2 | 2.1 |
| Get sharp after a zoom | 1291 | middle | 3.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 2.9 |
| Get sharp after a zoom | 1291 | slowest | 25.3 | 10.6 | 0.7 | 0.0 | 1.0 | 7.2 | 5.8 |
| Scroll at 100% | 1 | middle | 14.4 | 1.8 | 0.1 | 0.0 | 0.3 | 8.4 | 3.7 |
| Scroll at 100% | 1 | slowest | 14.4 | 1.8 | 0.1 | 0.0 | 0.3 | 8.4 | 3.7 |
| Scroll at 300% | 1 | middle | 9.7 | 0.0 | 0.0 | 0.0 | 0.1 | 7.0 | 2.6 |
| Scroll at 300% | 1 | slowest | 9.7 | 0.0 | 0.0 | 0.0 | 0.1 | 7.0 | 2.6 |
| Select | 2 | middle | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 2.4 |
| Select | 2 | slowest | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 2.4 |
| Double-click to Properties | 1 | middle | 25.9 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 23.3 |
| Double-click to Properties | 1 | slowest | 25.9 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 23.3 |


### Libraries optimised, run 1

- debug build, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, 130477976 kB, AMD Radeon 8060S Graphics (RADV STRIX_HALO) (Vulkan)
- Load before: 18.01 18.83 17.94 7/5301 890228
- The page was whole after 14836 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 5839 | middle | 2.4 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.4 |
| Open the page | 5839 | slowest | 15.7 | 0.0 | 0.0 | 0.0 | 0.0 | 4.6 | 11.1 |
| Nothing happens | 1 | middle | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.7 |
| Nothing happens | 1 | slowest | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.7 |
| Drag one object | 1 | middle | 5.0 | 0.8 | 0.0 | 0.0 | 0.1 | 3.1 | 0.9 |
| Drag one object | 1 | slowest | 5.0 | 0.8 | 0.0 | 0.0 | 0.1 | 3.1 | 0.9 |
| Drag ten objects | 1 | middle | 7.3 | 0.9 | 0.0 | 0.0 | 0.2 | 4.2 | 2.0 |
| Drag ten objects | 1 | slowest | 7.3 | 0.9 | 0.0 | 0.0 | 0.2 | 4.2 | 2.0 |
| Resize one object | 1 | middle | 6.3 | 1.2 | 0.0 | 0.0 | 0.2 | 3.7 | 1.2 |
| Resize one object | 1 | slowest | 6.3 | 1.2 | 0.0 | 0.0 | 0.2 | 3.7 | 1.2 |
| Turn one object | 1 | middle | 4.1 | 0.8 | 0.0 | 0.0 | 0.1 | 2.2 | 0.9 |
| Turn one object | 1 | slowest | 4.1 | 0.8 | 0.0 | 0.0 | 0.1 | 2.2 | 0.9 |
| Resize a photo with a shadow | 1 | middle | 6.0 | 1.1 | 0.0 | 0.0 | 0.1 | 3.6 | 1.2 |
| Resize a photo with a shadow | 1 | slowest | 6.0 | 1.1 | 0.0 | 0.0 | 0.1 | 3.6 | 1.2 |
| Turn a photo with a shadow | 1 | middle | 4.8 | 0.8 | 0.0 | 0.0 | 0.1 | 3.0 | 0.8 |
| Turn a photo with a shadow | 1 | slowest | 4.8 | 0.8 | 0.0 | 0.0 | 0.1 | 3.0 | 0.8 |
| Zoom | 1 | middle | 6.0 | 1.0 | 0.1 | 0.0 | 0.1 | 3.9 | 1.0 |
| Zoom | 1 | slowest | 6.0 | 1.0 | 0.1 | 0.0 | 0.1 | 3.9 | 1.0 |
| Get sharp after a zoom | 1601 | middle | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.0 |
| Get sharp after a zoom | 1601 | slowest | 17.0 | 5.6 | 0.2 | 0.0 | 0.3 | 8.1 | 2.8 |
| Scroll at 100% | 1 | middle | 8.4 | 1.1 | 0.0 | 0.0 | 0.2 | 5.9 | 1.2 |
| Scroll at 100% | 1 | slowest | 8.4 | 1.1 | 0.0 | 0.0 | 0.2 | 5.9 | 1.2 |
| Scroll at 300% | 1 | middle | 5.4 | 0.0 | 0.0 | 0.0 | 0.0 | 4.3 | 1.1 |
| Scroll at 300% | 1 | slowest | 5.4 | 0.0 | 0.0 | 0.0 | 0.0 | 4.3 | 1.1 |
| Select | 2 | middle | 1.8 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.9 |
| Select | 2 | slowest | 1.8 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.9 |
| Double-click to Properties | 1 | middle | 5.8 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 3.4 |
| Double-click to Properties | 1 | slowest | 5.8 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 3.4 |


### Libraries optimised, run 2

- debug build, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, 130477976 kB, AMD Radeon 8060S Graphics (RADV STRIX_HALO) (Vulkan)
- Load before: 19.00 19.05 18.04 6/5286 900393
- The page was whole after 14643 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 5585 | middle | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.5 |
| Open the page | 5585 | slowest | 11.9 | 3.4 | 0.0 | 0.0 | 0.0 | 3.1 | 5.3 |
| Nothing happens | 1 | middle | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.7 |
| Nothing happens | 1 | slowest | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.7 |
| Drag one object | 1 | middle | 4.9 | 0.8 | 0.0 | 0.0 | 0.1 | 3.2 | 0.8 |
| Drag one object | 1 | slowest | 4.9 | 0.8 | 0.0 | 0.0 | 0.1 | 3.2 | 0.8 |
| Drag ten objects | 1 | middle | 6.4 | 0.8 | 0.0 | 0.0 | 0.1 | 3.9 | 1.5 |
| Drag ten objects | 1 | slowest | 6.4 | 0.8 | 0.0 | 0.0 | 0.1 | 3.9 | 1.5 |
| Resize one object | 1 | middle | 4.1 | 0.8 | 0.0 | 0.0 | 0.1 | 2.4 | 0.8 |
| Resize one object | 1 | slowest | 4.1 | 0.8 | 0.0 | 0.0 | 0.1 | 2.4 | 0.8 |
| Turn one object | 1 | middle | 5.3 | 0.9 | 0.0 | 0.0 | 0.2 | 3.0 | 1.2 |
| Turn one object | 1 | slowest | 5.3 | 0.9 | 0.0 | 0.0 | 0.2 | 3.0 | 1.2 |
| Resize a photo with a shadow | 1 | middle | 4.7 | 0.9 | 0.0 | 0.0 | 0.1 | 2.6 | 1.0 |
| Resize a photo with a shadow | 1 | slowest | 4.7 | 0.9 | 0.0 | 0.0 | 0.1 | 2.6 | 1.0 |
| Turn a photo with a shadow | 1 | middle | 4.7 | 0.8 | 0.0 | 0.0 | 0.1 | 2.9 | 0.8 |
| Turn a photo with a shadow | 1 | slowest | 4.7 | 0.8 | 0.0 | 0.0 | 0.1 | 2.9 | 0.8 |
| Zoom | 1 | middle | 7.0 | 1.0 | 0.0 | 0.0 | 0.1 | 4.9 | 1.0 |
| Zoom | 1 | slowest | 7.0 | 1.0 | 0.0 | 0.0 | 0.1 | 4.9 | 1.0 |
| Get sharp after a zoom | 1554 | middle | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 1.1 |
| Get sharp after a zoom | 1554 | slowest | 16.9 | 5.2 | 0.3 | 0.0 | 0.4 | 8.0 | 3.0 |
| Scroll at 100% | 1 | middle | 7.5 | 1.0 | 0.0 | 0.0 | 0.1 | 5.0 | 1.3 |
| Scroll at 100% | 1 | slowest | 7.5 | 1.0 | 0.0 | 0.0 | 0.1 | 5.0 | 1.3 |
| Scroll at 300% | 1 | middle | 8.1 | 0.0 | 0.0 | 0.0 | 0.0 | 7.2 | 1.0 |
| Scroll at 300% | 1 | slowest | 8.1 | 0.0 | 0.0 | 0.0 | 0.0 | 7.2 | 1.0 |
| Select | 2 | middle | 1.9 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.9 |
| Select | 2 | slowest | 1.9 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.9 |
| Double-click to Properties | 1 | middle | 5.8 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 3.3 |
| Double-click to Properties | 1 | slowest | 5.8 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 3.3 |


### Libraries optimised, our own code at level 1, run 1

- debug build, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, 130477976 kB, AMD Radeon 8060S Graphics (RADV STRIX_HALO) (Vulkan)
- Load before: 16.73 18.51 17.89 4/5283 911470
- The page was whole after 6033 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 3638 | middle | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.5 |
| Open the page | 3638 | slowest | 14.3 | 0.0 | 0.0 | 0.0 | 0.0 | 8.5 | 5.9 |
| Nothing happens | 1 | middle | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.2 |
| Nothing happens | 1 | slowest | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.2 |
| Drag one object | 1 | middle | 4.0 | 0.3 | 0.0 | 0.0 | 0.1 | 3.2 | 0.4 |
| Drag one object | 1 | slowest | 4.0 | 0.3 | 0.0 | 0.0 | 0.1 | 3.2 | 0.4 |
| Drag ten objects | 1 | middle | 4.5 | 0.4 | 0.0 | 0.0 | 0.1 | 3.3 | 0.8 |
| Drag ten objects | 1 | slowest | 4.5 | 0.4 | 0.0 | 0.0 | 0.1 | 3.3 | 0.8 |
| Resize one object | 1 | middle | 4.0 | 0.4 | 0.0 | 0.0 | 0.1 | 3.1 | 0.4 |
| Resize one object | 1 | slowest | 4.0 | 0.4 | 0.0 | 0.0 | 0.1 | 3.1 | 0.4 |
| Turn one object | 1 | middle | 5.8 | 0.4 | 0.0 | 0.0 | 0.1 | 4.2 | 1.0 |
| Turn one object | 1 | slowest | 5.8 | 0.4 | 0.0 | 0.0 | 0.1 | 4.2 | 1.0 |
| Resize a photo with a shadow | 1 | middle | 5.9 | 0.4 | 0.0 | 0.0 | 0.1 | 4.8 | 0.6 |
| Resize a photo with a shadow | 1 | slowest | 5.9 | 0.4 | 0.0 | 0.0 | 0.1 | 4.8 | 0.6 |
| Turn a photo with a shadow | 1 | middle | 4.5 | 0.3 | 0.0 | 0.0 | 0.1 | 3.6 | 0.5 |
| Turn a photo with a shadow | 1 | slowest | 4.5 | 0.3 | 0.0 | 0.0 | 0.1 | 3.6 | 0.5 |
| Zoom | 1 | middle | 4.1 | 0.4 | 0.0 | 0.0 | 0.0 | 3.2 | 0.5 |
| Zoom | 1 | slowest | 4.1 | 0.4 | 0.0 | 0.0 | 0.0 | 3.2 | 0.5 |
| Get sharp after a zoom | 1514 | middle | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.3 |
| Get sharp after a zoom | 1514 | slowest | 12.7 | 2.9 | 0.1 | 0.0 | 0.1 | 8.4 | 1.2 |
| Scroll at 100% | 1 | middle | 8.8 | 0.6 | 0.0 | 0.0 | 0.1 | 7.5 | 0.7 |
| Scroll at 100% | 1 | slowest | 8.8 | 0.6 | 0.0 | 0.0 | 0.1 | 7.5 | 0.7 |
| Scroll at 300% | 1 | middle | 7.8 | 0.0 | 0.0 | 0.0 | 0.0 | 7.0 | 0.8 |
| Scroll at 300% | 1 | slowest | 7.8 | 0.0 | 0.0 | 0.0 | 0.0 | 7.0 | 0.8 |
| Select | 2 | middle | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.4 |
| Select | 2 | slowest | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.4 |
| Double-click to Properties | 1 | middle | 4.5 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 2.4 |
| Double-click to Properties | 1 | slowest | 4.5 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 2.4 |


### Libraries optimised, our own code at level 1, run 2

- debug build, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, 130477976 kB, AMD Radeon 8060S Graphics (RADV STRIX_HALO) (Vulkan)
- Load before: 17.80 18.67 17.95 12/5312 916998
- The page was whole after 6653 ms

| what | frames | which | whole ms | scene | shadows | reading | fitting | card | window |
|---|---|---|---|---|---|---|---|---|---|
| Open the page | 4077 | middle | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.5 |
| Open the page | 4077 | slowest | 15.3 | 5.0 | 0.0 | 0.0 | 0.0 | 3.1 | 7.1 |
| Nothing happens | 1 | middle | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.2 |
| Nothing happens | 1 | slowest | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.2 |
| Drag one object | 1 | middle | 4.0 | 0.3 | 0.0 | 0.0 | 0.1 | 3.2 | 0.4 |
| Drag one object | 1 | slowest | 4.0 | 0.3 | 0.0 | 0.0 | 0.1 | 3.2 | 0.4 |
| Drag ten objects | 1 | middle | 5.2 | 0.4 | 0.0 | 0.0 | 0.1 | 3.8 | 0.9 |
| Drag ten objects | 1 | slowest | 5.2 | 0.4 | 0.0 | 0.0 | 0.1 | 3.8 | 0.9 |
| Resize one object | 1 | middle | 6.0 | 0.4 | 0.0 | 0.0 | 0.1 | 4.9 | 0.6 |
| Resize one object | 1 | slowest | 6.0 | 0.4 | 0.0 | 0.0 | 0.1 | 4.9 | 0.6 |
| Turn one object | 1 | middle | 5.5 | 0.3 | 0.0 | 0.0 | 0.1 | 4.6 | 0.5 |
| Turn one object | 1 | slowest | 5.5 | 0.3 | 0.0 | 0.0 | 0.1 | 4.6 | 0.5 |
| Resize a photo with a shadow | 1 | middle | 4.0 | 0.3 | 0.0 | 0.0 | 0.1 | 3.2 | 0.4 |
| Resize a photo with a shadow | 1 | slowest | 4.0 | 0.3 | 0.0 | 0.0 | 0.1 | 3.2 | 0.4 |
| Turn a photo with a shadow | 1 | middle | 4.8 | 0.3 | 0.0 | 0.0 | 0.1 | 4.0 | 0.4 |
| Turn a photo with a shadow | 1 | slowest | 4.8 | 0.3 | 0.0 | 0.0 | 0.1 | 4.0 | 0.4 |
| Zoom | 1 | middle | 4.2 | 0.4 | 0.0 | 0.0 | 0.0 | 3.2 | 0.5 |
| Zoom | 1 | slowest | 4.2 | 0.4 | 0.0 | 0.0 | 0.0 | 3.2 | 0.5 |
| Get sharp after a zoom | 1297 | middle | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.3 |
| Get sharp after a zoom | 1297 | slowest | 14.2 | 0.0 | 0.0 | 0.0 | 0.0 | 3.9 | 10.3 |
| Scroll at 100% | 1 | middle | 6.7 | 0.7 | 0.0 | 0.0 | 0.1 | 5.2 | 0.7 |
| Scroll at 100% | 1 | slowest | 6.7 | 0.7 | 0.0 | 0.0 | 0.1 | 5.2 | 0.7 |
| Scroll at 300% | 1 | middle | 3.2 | 0.0 | 0.0 | 0.0 | 0.0 | 2.8 | 0.4 |
| Scroll at 300% | 1 | slowest | 3.2 | 0.0 | 0.0 | 0.0 | 0.0 | 2.8 | 0.4 |
| Select | 2 | middle | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.3 |
| Select | 2 | slowest | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.3 |
| Double-click to Properties | 1 | middle | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 2.3 |
| Double-click to Properties | 1 | slowest | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 2.3 |

