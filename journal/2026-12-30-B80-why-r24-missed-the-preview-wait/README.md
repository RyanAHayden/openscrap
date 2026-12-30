# B80: Why R24's check missed the preview that holds the App window up.

Result: B79 already fixed it on main (commit be5ee69). No product code changed here. This task only says why R24 missed it, and checks that B79's test catches the old behaviour.

## Why R24's check missed it

- R24's check asked only that its journal names the slow step with its time, and the time before and after a small photo was drawn first.
  - It was a research task.
  - The check was met, but nothing in it asked for the wait to be gone, or for other moments of pressing OK.
- R24 did see this very wait: the frame waited for the page renderer, held by the Adjust to Fit preview until it was read back.
  - It put it all down to the window's first drawing, since that made the first preview 1.9 to 2.8 s long.
  - That was only half: the first drawing made the hold long, but the shared page renderer is what made the App window wait.
- Its test, `tests/app_same_picture_twice.rs`, pressed OK about 0.7 s after the preview started.
  - With the first drawing waited for, a preview took 0.23 to 0.4 s, so it was over before OK and the test passed (20 ms).
- R24's journal records no busy run.
  - In T85, with 12 busy loops, the preview held the page renderer 0.80 to 1.72 s.
  - That test case presses OK at once, while the photo is still being read. So OK fell inside the hold: 739 ms at best of 5.
  - Alone, the same case passed in T85.
- R24 tried letting go of the lock before the read back. That did not help (one shared queue), and no product fix was filed.
  - A graphics device of its own was not tried.
- Lesson: when a wait is on something shared, check it with the other side holding it on purpose, not by timing.
  - B79's unit test checks which device drew the preview, so it does not depend on speed.

## Before the fix (main before B79)

- From the T85 journal, Windows without a graphics card, 12 busy loops on 6 processors.
- `ok_with_a_large_photo_does_not_hold_the_window_up` FAILED: Adjust to Fit with OK at once 739 ms at best of 5.
- Here, on Linux, with B79's fix taken out of `preview_of` for a moment (put back since):
  `a_preview_with_room_is_drawn_on_another_device` FAILED, "it was drawn with the window's page renderer".
  - `a_preview_without_room_is_drawn_on_another_device` failed too ("the strip is not to be used any more"). The
    code I put in left out a second check for room that the old code had, so that failure says nothing about B80.

## After the fix

- From the B79 journal, same set-up: passes, 2.3 ms at best of 5.
- `cargo test --lib editor::render::preview_frames` on this branch, Linux: 3 passed, 1 ignored (a measurement).
- `cargo test --test app_adjust_to_fit` on this branch, Linux, AMD card: 8 of 8 pass.

## Not verified

- The Windows run was not repeated here. The numbers are B79's, on its final code.
- A real graphics card on Windows.
- Windows 10 and 11.
- That R24's runs were on a quiet machine. Its journal says nothing of load.
