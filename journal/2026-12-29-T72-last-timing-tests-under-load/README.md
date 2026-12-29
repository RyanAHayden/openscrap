# T72: Three more timing tests compare frames with the slow work, not with 16 ms

Result: three more test files with a fixed 16 ms real-time limit in a release build now compare frames with the slow work, measured on the same machine. They pass under load. The fix is in the tests only. No product code changed.
- `tests/app_paste_large_picture.rs:254` still has the limit, filed as T77.

## Found

- Old tests, release, under load:
  - `app_add_pictures` failed: best frames 18.2 to 25.4 ms in 4 of 8 cases.
  - `app_double_click` failed for the text: 17.0 ms. It stopped there, before the empty photo frame.
  - `app_double_click` large photo (2.3 / 3.3 ms) and `app_same_picture_twice` (1.3 / 6.0 ms) passed. Single tries went to 20.8 and 34.8 ms.
- The load was: release, each test tied to two cores of its own, shared with 8 busy loops, all at once. Host has 32 CPUs, load about 35.

## Fix

Tests only. No product code changed.

- `tests/app_add_pictures.rs`: uses T63's `Took` and `holds_up` limits. Its own timing helpers are removed.
- `tests/app_adjust_to_fit.rs`: its own copy of `Took` is removed. It uses `tests/took/mod.rs`. Limits are the same.
- `tests/app_double_click.rs`: a window must take less than half of shrinking a large photo (4096 x 2731) for its preview, by own work and by real time.
  - Same in debug. The text and empty frames had a fixed 960 ms before.
  - The text and empty frames have no slow work of their own, so the shrinking is their measure too.
  - The shrinking is measured three times and the longest counts. A single measure let through on a busy machine would put the real-time limit back near 16 ms.
- `tests/app_same_picture_twice.rs`: `holds_up` for both picks.
  - The second pick is also compared with reading and comparing the two files.
  - Less than half of that by own work. By real time (all of it) only where own work is not known.
  - Release only. A debug frame takes longer than comparing.
- Tried first, and failed: `holds_up` alone for the second pick. Comparing is about 10 to 12 ms of own work. A 50th of reading is about 12 ms, so the bug put back was missed.
- Tried second, and dropped: also real time under all of the comparing. Too noisy for so short a work.
  - Comparing measured 32 to 103 ms under load.
  - A good frame measured 4 to 13 ms. A frame that waits measured 35 ms at best.
  - It missed a waiting window. A lucky short measure could fail good code.

## Checked

Release, same load.

- All six timing tests in the four files pass.
  - Own work of good frames: 0.6 to 7.0 ms.
  - Limits: about 10 to 12 ms (reading), 16 ms (half of shrinking), 5 ms (half of comparing). Frames there took 2.5 to 2.9 ms.
- Final same-picture test, repeated: 4 of 4 pass. With comparing back on the window's thread, 3 of 3 fail.
- Still catches the bug. Temporary product edits, switched by an environment variable, then undone.
  - With the slow work on the window's thread: all six fail.
  - For the text and empty frames, an artificial shrinking in every frame was used. The test stops at the text, so the empty frame's own failure was not seen.
  - `app_adjust_to_fit` ("OK with a large photo") needed a switch of its own: reading again at OK. Moving only the preview's reading passes it, as that happens before OK.
  - With the window waiting for the thread that does the work, and one shrinking measure: all fail but `app_same_picture_twice`. There, a window that waits and adds the photo in the same frame is meant to be caught by the check that the OK frame does not add it.
  - With the longest of three shrinking measures, under load:
    - As they are: both `app_double_click` tests (large photo and text) pass 3 of 3 each.
    - With the work on the window's thread: both fail 3 of 3 each.
    - With the window waiting: the large photo failed 1 of 3, the text 2 of 3.
    - On two free cores, the waiting window failed 3 of 3 for both.
- Debug build: all 37 tests of the four files pass.
- `fmt` and `clippy` clean, for these four test files.
- After the three-measure change: `app_double_click`'s 8 debug tests and clippy ran again, clean.
- Other 16 ms limits, in `tests/speed.rs` and `tests/editor_picture_loading.rs`, are in ignored measurements run by hand. Left as they are.

## Not verified

- Windows and Mac: not run.
  - Own work is not known there, so only real time counts.
- `app_same_picture_twice` does not catch a window that waits for the comparing over a frame and adds the photo in a later one.
  - The same-frame case was not run here. B62 saw that check fail on the old code.
- Debug build with the bug put back: not run.
- Software graphics (lavapipe) in release: not run.
- The final same-picture limit was run under load. The other three files' tests were not repeated after it, as they did not change.
- A window that only waits for the shrinking can be missed on a busy machine in `app_double_click`.
