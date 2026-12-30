# T86: the cancel test waits for the copy before it presses Escape

The test cancel_while_a_large_photo_is_copied_leaves_nothing failed under load in T49's merge gate and passed alone. Only the test changed. No product code changed.

## Failure

- tests/app_same_picture_twice.rs, line 297: the last check that no file is in the scrapbook's pictures folder.
- Message: left 1, right 0. A copy was there at the end.

## Cause

- After Escape, the test waited until the folder had no copy.
- That is also true before the copying thread has started.
- On a busy machine the thread started late. The wait ended at once. The copy began in the test's last frames.
- The app was right. A copy goes when the copying ends, and Cancel removes it.
- With a 300 ms late start, the old test passed without checking anything.

## Fix

- After OK, the test now waits until the copy is in the pictures folder. Then it presses Escape.
- It draws no frame while it waits: a frame could put the photo on the page once the copy is done.
- From then on, the copy can only go by Cancel. So "no copy" is final.
- The 60 s limit is only there so a broken app does not hang the test.
- No existing time limit was made longer.

## Tried and failed

- First guess: the photo reached the page within the OK step. A trace showed OK is taken in one frame, with one ask.
- A coarse range of delays (0, 2, 5, 10 ... 300 ms) did not show the failure.

## Reproduced

- A temporary late start for the copying thread. Delays from 0.25 to 10 ms, in steps of 0.25 ms. 3 runs each, 8 at a time, debug build.
- Old test: failed 5 of 120, all at line 297.
- New test: failed 0 of 120.
- New test with delays from 0 to 300 ms: passed 27 of 27.
- The new test still finds the bug it is for. With the removal of the copy taken out temporarily, it failed with "never: the copy is gone".
- All temporary changes were undone.

## Not verified

- Windows and macOS were not run. The change uses nothing particular to a system.
- A release build was not run.
