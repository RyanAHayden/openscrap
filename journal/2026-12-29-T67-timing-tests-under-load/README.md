# T67: The timing tests compare frames with the slow work, not with 16 ms

Result: five tests that asked for a frame under 16 ms of real time in a release build now compare frames with the slow work, measured on the same machine. They pass under load. The fix is in the tests only. No product code changed.

## Found

- Under load, in release, four of the five old tests failed:
  - `app_page_settings`: best frames 16.4 to 26.8 ms.
  - `app_picture_properties`: AtOnce cases 16.9 to 26.7 ms.
  - `app_text_properties`: AtOnce cases 18.1 to 33.8 ms.
  - `app_first_text_window`: 30.9 ms.
- `app_spelling` passed at 10.9 ms. Four of its other tries were 14.9 to 128 ms.
- The load was: release, each test tied to two cores of its own, shared with 8 busy loops, all five at once. Host load about 30 on 32 cores.
- A busy machine stretches real time, so a fixed 16 ms limit fails for reasons that are not the bug.

## Fix

Tests only. No product code changed.

- New shared `tests/took/mod.rs` holds T63's `Took` (own work and real time). Four copies are not needed.
- `tests/app_adjust_to_fit.rs` keeps its own copy. It is not in this task's files.
- Page settings, picture properties and text properties: T63's limits, unchanged.
  - Release: own work under a 50th of the reading's own work, and real time under a quarter of the reading's real time.
  - Debug: own work under a quarter of the reading's own work.
- Spelling: the best of five tries must be under an eighth of the time spent reading the dictionary, by own work and by real time. Debug: under all of it.
  - The release build's dictionary is now 300,000 words, not 60,000.
  - Tried first: 60,000 words and a half. A window that waits for the reader was only just caught (29 ms against 26 ms).
  - Then 300,000 words and a half: the wait was missed in 5 of 8 runs.
  - Then an eighth: caught in 8 of 8.
- First text window: measured in five new processes. What counts is how much longer the first window takes than a second one.
  - By own work, that must be under half of listing the fonts. Under 10 ms never counts (debug: 50 ms).
  - By real time, it must be under all of listing them. Under 50 ms never counts.
  - The test fails only if all five tries are over.

## Checked

- Release, same load: all five pass.
  - Own work of picture frames: 1.1 to 4.9 ms, against a limit of about 10 ms.
  - Real time: 5.8 to 39.5 ms, against about 540 to 625 ms.
  - First window own work was 1 to 2.5 ms more than the second, against 10 to 12 ms.
- Still catches the bug. Temporary product edits, switched by an environment variable, then undone.
  - Work done on the window's thread: all five fail.
  - Window waits for the thread that does the work: all five fail.
  - Shape and fill: the wait is caught only when OK is pressed at once. Otherwise the picture is already read.
  - The two short tests were repeated 8 times each, in three states:
    - Good: 8 of 8 pass.
    - Work on the window's thread: 8 of 8 fail.
    - Window waits: 8 of 8 fail.
- Whole test files, release (not tied to busy cores) and debug: all 60 tests pass (1, 16, 13, 15 and 15 in the five files).
- `fmt` and `clippy` clean.
- Found the same fixed 16 ms in three other files:
  - `tests/app_add_pictures.rs:850`
  - `tests/app_same_picture_twice.rs:141`
  - `tests/app_double_click.rs:188`
  - Filed as follow-up T72 (low priority, after T67).

## Process note

- Some early measuring files (copies of test programs and a small script) were written to the session's scratchpad folder, outside the worktree, before the write fence said no.
- The rest are in the git-ignored `target/t67`.

## Not verified

- Windows and Mac: not run.
  - Own work is not known there, so only the real-time limits count.
  - Font listing is fast on Windows (0.2 to 0.3 ms, T60). So the first-window test only catches a first window 50 ms slower than the second. Before, it caught 16 ms.
  - A machine with few fonts has the same limit by real time, and 10 ms by own work.
- Debug build with the bug put back: not run.
- Software graphics (lavapipe) in release: not run.
