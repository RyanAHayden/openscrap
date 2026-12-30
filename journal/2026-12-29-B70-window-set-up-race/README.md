# B70: setting the window's graphics surface up again

Result: fixed. The window sets its graphics surface up again when wgpu refuses the first try, and the page renderer's other threads wait while it does.

## What the bug was

- wgpu refuses to reconfigure the surface while another thread has sent work to the card.
- It gives `GpuWaitTimeout`. wgpu's default handler panics. Nothing timed out.
- It was first seen in T76, in the real app, on a Mac. The text is the same on Linux.
- It is not limited to Macs. Reproduced on Linux, Vulkan, AMD (radv).
- A failed configure leaves the old surface at the old size. The next paint then fails too. So the surface must be set up again before the next paint.

## Why R24's check missed it

- R24 looked for a slow frame after the first photo on Windows, with the software renderer. It did not look for this crash.
- Its check timed frames of a test harness that draws off screen. There is no window surface there, so nothing is set up on the card, and this error cannot come.

## Before the fix (fails on main)

- The first version of the test, without the new code, against main's code (a8ed830).
- Private headless sway, AMD Radeon 8060S, radv, debug build.
- 3 of 3 runs ended with exit 101 and: `wgpu error: Validation Error / Caused by: In Surface::configure / Failed to wait for GPU to come idle before reconfiguring the Surface`
- Same text as the Mac crash. This confirms the cause the task had called likely.

## After the fix

- The same test passes 3 of 3 runs.
  - Frames: 616, 615, 613.
  - Sizes: 308, 308, 307.
  - Set up again: 117, 108, 124 times in 10 s.
- Unit test in `src/page_render/turns.rs`:
  - The card was not idle after a wait in 55 of 200 tries.
  - With the card alone, 0 of 200.

## What was changed

- `src/app/surface.rs` (new): lets the one error through, and sets the surface up again before the next paint.
- `src/page_render/turns.rs` (new): the wait for the page renderer's other threads.
- Calls in `src/app/window.rs`, `src/page_render/gpu.rs` and `src/page_render/next_card.rs`.
- `tests/page_render_gpu_resize_race.rs` (new): the window test. It has `harness = false` in `Cargo.toml`, because a window can only be opened on a program's first thread.

## The review

- It said the window test made the set-up calls itself, so it did not cover those of the App window. Both now open
  their window with `Surface::run_window`. The runs above were before that change; after it the test passed again.
- The first version of the test, for main's code, was the same with eframe's own `run_ui_native`.
- The unit test prints how often the card is busy without protection, and does not demand it: that depends on the machine.

## The real app

- Release build with `Heavy.sbm` (40 photos of 6000 x 4000), in a private headless sway, the App window resized about
  70 times a second for 15 s from the start.
- With the fix: 3 of 3 starts still ran after 1128 to 1167 resizes. A picture taken after them was looked at.
- The build from before the fix also survived this, 3 of 3. So this run shows only that the fix breaks nothing. The
  proof that it cures the crash is the window test above, where the other thread draws without a pause.
- Loading is not slower. In those pictures more photos were still grey with the fix, 3 of 3, so it was timed alone, in
  turns, resized for the first 6 s: the picture last changed after 6.44, 6.50 and 6.53 s with the fix, and 6.47, 6.45
  and 6.41 s without. In the first runs both apps shared the card, and the old one was always started first.

## Not verified

- The Mac check `many-photos`, 5 times, with this fix. It needs the fix on main first. Filed as follow-up task R25.
- Windows.
- A surface the system really takes away (Lost). Read from the code only.
- A hidden window after the error.
