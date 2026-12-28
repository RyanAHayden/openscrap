# How fast a heavy page draws (B44a)

- Short run: 5 frames per action, not 200. Times are from a busy machine.
- The slowest steps are opening the page, dragging, zooming and Properties.
- Fast enough already: nothing happening, scrolling at 100 %, selecting.
- No fix is made here. B44b, B44c, B44d and B46 are to fix them. B44a1 does the full run.

## What is measured

- The test is `tests/speed.rs`. It makes a scrapbook with one page:
  - 11 x 8.5 inch page at 400 pixels per inch.
  - 60 objects, 40 of them photos of 6000 x 4000.
  - A window of 3840 x 2160 pixels.
- It drags, resizes, turns, zooms, scrolls, selects, opens the page and opens Properties, as a person does with the mouse.
- It prints how long each frame took and what the time went to.
- The page is at Fit All, except in the scroll row.
- The files were in the system's file cache when opened.
- Nothing is shown on a real screen. The frames are drawn into a texture.
- Frames are not held to a screen's refresh rate.

## How to run it

- Full run, 200 frames:

  ```text
  cargo test --release --test speed -- --ignored --nocapture
  ```

- Fewer frames, for a slow build: set `OPENSCRAP_SPEED_FRAMES`, for example `OPENSCRAP_SPEED_FRAMES=20`.
- The photos (some 300 MB) are made once and kept in `target/tmp/speed`.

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
- Other work kept the machine busy. The load before the run was 60.70, 53.90 and 49.13 (over 1, 5 and 15 minutes) on 32 threads.
- So the times are too high by an unknown amount.
- No debug build was measured yet. `Cargo.toml` still sets no build profile.

## The table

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

## Slowest steps, first to last

1. **Opening the page, about 38 s.**
   - About 32 s goes to reading and shrinking 40 photos, one after another.
   - About 5.5 s goes to making copies.
   - About 0.4 s goes to shadows.
   - For B44d.
2. **Every frame of a drag, resize, turn or zoom, about 2.7 to 3.2 s.** Once 5.9 s. Nearly all of it is fitting.
   - Cause, seen with temporary log lines in `fitting_scene` in `src/page_render/copies.rs`:
     - The pictures do not fit whole. So copies are made with a longest side of 1130 pixels.
     - Those do not all fit either. So 1073 is used.
     - At the end, only the copies of the last size are kept, plus 8 at most of that same size that are unused.
     - So the next frame makes the 1130 set again. The 1073 set is reused.
   - The 5.9 s frame: a further size was likely tried too, not checked. A frame with sizes 1190, 1130 and 1073 was seen in the logged run.
   - For B44c.
3. **Zoom also makes all 16 shadows again at each notch of the wheel**, about 0.4 to 0.5 s.
   - It has its own task: B46.
4. **Double-click to Properties.** 66 ms in the middle. 174 ms at the slowest.
   - About 60 ms is in the window column. No timer splits it further.
   - Opening Properties also copies and shrinks the picture (`smaller()` in `src/app/picture_properties/preview.rs`).
     That has no timer, so it is in the window column too. Drawing a menu frame takes 1 to 2 ms, so the copy is the likely
     cause. This is not proven: B44b should time it.
   - The slowest one also read a mask file and made a shadow for the preview.
   - For B44b.

## Fast enough already

- Under 16 ms: nothing happening, scrolling at 100 %, selecting.
- The graphics card needs under 10 ms in the drags too.

## Timers

- The timers are in `src/page_render/steps.rs`.
- They are always on.
- Each step takes two clock readings.
- Each thread keeps its own times. A step inside another counts only for itself, so the columns add up to the whole.
