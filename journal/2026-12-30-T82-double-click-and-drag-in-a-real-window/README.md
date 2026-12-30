# T82: Double-clicks and drags in a real window

Result: no lag in the real app, in a real window, on the 40-photo test page. The person's own full scrapbook was not tried. None is on the machines looked at.

- The check was B57's skipped one: "On your own full scrapbook, double-click photos and drag objects: no lag (only an off-screen window was tried)".
- Not tried: the person's own full scrapbook.
  - Run machine: none of the person's own.
  - Desktop: only a nearly empty openscrap scrapbook, about 5 KB of auto-save. Listed by name and size only, not opened.
  - The rest there are small test scrapbooks or the original's templates.
- One lag was seen: a first drag after many double-clicks held one frame up for about 39 ms. Filed as B76.

## Setup

- Code: main at 6393967, release build. No product code changed.
- Machine: AMD Radeon 8060S, load 6 to 8.
- Page: Heavy.sbm, from the ignored test `the_heavy_page_is_saved` in `tests/speed.rs`. 60 objects, 40 photos of 6000 x 4000.
- How it ran:
  - `openscrap --editor Heavy.sbm` in a private headless sway.
  - Output 3840 x 2160 at 60 Hz, with a settings folder of its own.
  - Virtual mouse: a scratch copy of `research/gui-stack/vpointer` without its 30 ms pause per line, moving every 8 ms.
  - `WAYLAND_DEBUG=1` on the app logs each mouse event it gets and each frame it hands over (wl_surface commit), with times.
  - Measured: the longest gap between frames while the mouse moves, and the time from a mouse move to the next frame.
  - A picture was taken after each step with grim.

## Results

- Double-clicks, round 1 and round 2: 20 each, on 20 different photos.
  - Longest gap between frames in the 0.8 s after each: 18.4 ms and 20.7 ms.
  - A frame at 60 Hz is 16.7 ms.
  - No gap over 25 ms.
  - Round 1's pictures were looked at: Photo Properties with the right preview opened all 20 times.
  - Round 2's pictures were not looked at.
- Drags, 5 per round: caption with shadow, photo cut by a shape, fern embellishment, photo, turned photo with shadow. Each moved for 1.7 s.
  - Usual gap: 16 ms.
  - Round 1: 39.2 ms on the first drag (2 ms after the press), and 52.0 ms on the photo (1.7 s in).
  - Round 2: 38.5 ms on the first drag (2 ms after the press).
- Drags with no double-clicks before:
  - 12 more, in a fresh start: 4 objects, 3 times.
  - None over 18.6 ms.
- The 52 ms frame was not seen again in 4 more drags of that photo. Cause unknown.

## Control

- The app was frozen on purpose for 150 ms in a drag. It showed as 161 ms and 153 ms. So the method sees a lag.

## B57's speed checks, run again

- `a_heavy_page_is_smooth_with_shadows_and_zoomed_in`: passed.
  - 0 of 20 double-clicks held a frame up. Slowest 7.6 ms.
  - Slowest drag frame 8.1 ms, at Fit All to 400 %.
- `dragging_on_a_heavy_page_is_smooth`: passed. Slowest 4.9 ms.

## What misled

- A first drag ended where it began, so the picture could not show a move. Later drags end to the side. The pictures show each object moved.
- Each mouse event is in the log twice, because there are two pointer objects. Count clicks once.
- Gaps of about 215 ms after the click on Cancel are the window resting with no mouse movement. They are not lag.

## Follow-up

- B76: the 39 ms first-drag frame after double-clicks.
  - Its check: a test in `tests/speed.rs` does 20 double-clicks, then a drag. No frame takes 16 ms or more.
  - If that does not show it off screen, time it in a real window, as `research/performance.md` says under T82.

## State left behind

- None.

## Not verified

- The person's own full scrapbook.
- A physical screen and mouse, seen by a person.
- Dragging several objects, or zoomed in, within the real window. Only off screen, in the speed checks.
- The cause of the 39 ms and 52 ms frames.
- Windows and Mac.
