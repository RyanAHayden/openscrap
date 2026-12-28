# B44a: speed of a heavy page

Measured, not fixed. The lag is shown on main before any fix: dragging one object took 2862 ms a frame in the middle, against a wanted 16 ms. Double-click to Properties took 66 ms. Opening the page took 37.6 s. Numbers and columns are in [research/performance.md](../../research/performance.md).

## What I did

- Added timers in `src/page_render/steps.rs`. They are always on.
- Added `tests/speed.rs`. It is ignored by default and runs in release.
- Filed tasks:
  - B44a1: the 200-frame run and the debug build comparison.
  - B46: zooming with many shadows is slow.
  - Notes on B44c (picture copies made again on each frame) and B44d (opening a page with big photos).
- Wrote `research/performance.md` with the short run: 5 frames per action.

## Reproduced

- Drawing code is main's, plus the timers.
- Dragging one object: 2862 ms a frame in the middle, against a wanted 16 ms.
- Double-click to Properties: 66 ms in the middle.
- Opening the page: 37.6 s in the middle.
- The slowest frame of a drag was 2939 ms. One frame of turning a photo with a shadow took 5914 ms.
- No fix is made in this task. It only measures. B44b, B44c and B44d fix.

## What failed or misled

- The first version opened Properties too early. The test's select step ended on the same photo, so the double-click row read 3 ms. Fixed by waiting first.
- An early run of 10 frames an action was cut off by its time limit.
- The debug build comparison was started and stopped, as the session was too long. It is in B44a1.

## Not verified

- 200 frames.
- Debug builds.
- Times on an idle machine. The load was about 61 on 32 threads.
- A real window on a screen. The frames are drawn into a texture of the same size.
- Other graphics cards.
- The cause of the one 5.9 s frame.
