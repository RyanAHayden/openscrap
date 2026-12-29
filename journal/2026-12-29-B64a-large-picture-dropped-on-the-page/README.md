# B64a: OK with a large picture just dropped on the page no longer freezes the window

Reported: OK in the Drag and Drop Assistant with a large picture just dropped on the page freezes the window.

- Found by reading the code in B61, not timed then.
- B64's fix landed (commit 9c9c6b4), but its session ended before the spec review, journal, research notes and help were in.
- B64a does those, and checks the landed code again. This entry covers both.

## Reproduced first

- Run in B64, on a copy of main's code before the fix, with only the new tests added.
- New test: a_large_dropped_picture_does_not_hold_the_window_up in tests/app_add_pictures.rs.
- Release build, real graphics card, a 6000 x 4000 JPEG with a little noise, best of 5 tries.
- Timed: the longest frame from the answer (or from the drop, when nothing is asked) until the page shows the picture.
- It FAILED on main before the fix: every case took 604 to 728 ms, limit 16 ms.
- Reading the file alone took 686 ms (from B64's saved test log).

Table, in ms, main before the fix / after the fix:

- Photo, OK at once: 719 / 3.3
- Photo, OK once it is read: 619 / 3.9
- Embellishment: 617 / 3.6
- Paper Scrap: 629 / 11.5
- Background: 604 / 3.4
- Background, OK once read: 662 / 4.0
- Background (tile): 686 / 10.1
- Photo with "Don't ask me this anymore": 728 / 3.4

- After the fix, no single one of the 40 tries went over 14.2 ms.
- The "after" numbers are from B64's final run, where reading alone took 879 ms.

## Old tests

- a_dropped_picture_that_is_still_read_can_be_cancelled never ended on main's code: the window itself waited for the file (a named pipe).
  - It was reworked afterwards.
  - The final version was not run on the old code.
- large_pictures_are_added_in_turn_when_nothing_is_asked also failed on the old code.
  - It failed because of what it asks of a second drop. See the fix.

## Cause

- src/app/drop.rs read the whole file on the window's thread.

## Fix

- The picture is read beside the window from the moment the Assistant asks about it.
  - It uses the same reader as the other windows, with its halves.
  - OK gives the page that picture.
- If the picture is still being read at OK, the Assistant stays as it was, with the busy pointer.
  - Cancel and Escape skip that picture.
- Comparing the file with one the scrapbook has is also done beside the window (B62).
- Pictures of at most 640 x 480 pixels in all are read at once.
- A file changed since it was read is read again.
- A file that is gone or broken is told about at OK, then the next picture is asked about.
- With no question ("Don't ask me this anymore"):
  - A small box, "Processing image..." with Cancel, shows while a large picture is read. Looked at in a screenshot in B64.
  - Cancel or Escape skips that picture and goes on to the next.
  - Files are added in the order dropped.
  - A broken one is told about at the end.
  - Files dropped meanwhile are kept and added after them.

## Tried and failed (B64)

- First versions of the cancel test: once both ends of the pipe were open, the app saw at once that it was no picture. So the error could come before Cancel.
- Another version hung, because the app never opened the pipe.
- Now the other end is opened on a thread of its own, after Cancel.
- The older test a_background_that_changed_is_read_again_at_ok in tests/app_page_settings.rs had the same race and failed once.
  - It was fixed the same way. Then 8 of 8 runs passed.

## Checked again in B64a

- The timing test on today's main, release build, all 8 cases, counting only the window thread's own work (a temporary edit of the test, 2 tries each): 3.2 to 10.7 ms, no try over 10.9 ms. Reading alone took 773 ms.
  - Own work leaves out waiting, so a frame that waits for something would not show in it.
- Release build, on today's main: the other 18 tests of tests/app_add_pictures.rs pass.
- The timing test by the clock said nothing there:
  - The machine was overloaded by other work (load 134 on 32 processors).
  - Reading alone took 1.86 s.
  - The best frames of the 6 cases that ran were 10.0 to 19.1 ms, before the run was cut off at its time limit.

## Spec review

- It read B64's landed change, and found one bug that B64 brought in:
  - Several files dropped, "Don't ask me this anymore" ticked, OK, and the settings file cannot be written. That was no longer told when a later file was large, because "Processing image..." was open then.
  - New test: a_choice_that_could_not_be_kept_is_told_after_a_large_picture in tests/app_add_pictures.rs. It FAILED on main before the fix ("it is told").
  - Fix: it is told after the last picture is added. When a picture also failed, only that is told, as before.
- It also noted that the timing test passes on the best of 5 tries. That stays: other programs can hold a frame up.

- After that fix, in debug: all 20 tests of tests/app_add_pictures.rs and all 15 of tests/app_preferences.rs pass. Format and clippy pass. The release timing above was run before this small fix, which does not touch reading. The whole suite is left to the merge gate.

## Not verified

- No real file dragged from a file manager into the real window. The tests hand the app a drop.
- Not run on Windows or a Mac.
- The 16 ms limit is only checked in release.
  - In debug the limit is a quarter of the reading time, and only Photo, Background (tile) and no question are checked.
- The window's own frame is timed, not the drawing to the screen.
- Best of five, so a rare slow frame is not caught.
- Copying from a slow or network drive is not timed.
- The busy pointer was not looked at.
- Tests with a named pipe do not run on Windows.
- The clock timing was not repeated on a quiet machine on today's main.
