# T78: the same-photo-twice test waits for the window's first drawing

Follow-up to R24 (journal/2026-12-29-R24-first-large-photo-slow-frame).

Result: the test draws once before it picks a photo. No product code changed, no limits changed.

## Change

- File: tests/app_same_picture_twice.rs
- Test: ok_with_the_same_large_photo_twice_does_not_hold_the_window_up
- It calls `h.render().unwrap()` right after the first `h.run()` of the harness with the graphics card.
- This runs in each try, before the first photo is picked and before any timed frame.
- A comment in the test says why.
- The other two tests in the file have no graphics card renderer and time no frames, so they are unchanged.

## Why

- R24 measured the first drawing on a new graphics device at 2.5 to 3.1 s on Windows without a graphics card (software renderer).
- The frame after the first OK waited for it: 1.1 to 2.2 s, and the test failed.
- With the wait, the frame takes 16 to 23 ms and the test passes.
- A real window has been drawn long before anyone picks a photo.

## Checked here

- Linux, debug build. A wgpu adapter was found, so the test was not skipped.
- All 3 tests in the file pass in 13.66 s.
- Longest frame, best of 2 tries: first OK 9.7 ms, second OK 7.0 ms. Reading the photo took 524 ms.
- Format check passes.
- Failures or surprises: none.

## Not verified

- This exact diff on Windows without a graphics card. R24 removed its VM. R24 measured the same wait there with a temporary switch.
- A release build. The photo is larger there, and the second OK is also checked against comparing the files. The debug build cannot tell that.
- Clippy and the whole suite. The merge gate runs them.
