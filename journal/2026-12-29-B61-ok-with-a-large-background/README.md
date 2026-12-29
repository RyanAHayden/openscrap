# B61: OK in Page Settings no longer freezes the window for a large background

Reported: pressing OK in Page Settings froze the window when a large picture was just picked as the page's background.

## Reproduced first

- Run on main's code, before the fix. Only the new test was added.
- Test: ok_with_a_large_background_does_not_hold_the_window_up in tests/app_page_settings.rs. It FAILED on main.
- Release build, real graphics card, best of 5 tries.
- A 6000 x 4000 JPEG with a little noise, so the file is as long as a real photo.
- It times each frame from OK until the page shows the background. Longest frame in each case:
  - OK once the preview shows the picture: 437 ms.
  - OK at once, while the picture is still being read: 534 ms.
  - At once, with another page size, answering Yes to whether the objects are to fit it: 497 ms.
- Reading the file alone took 489 ms.

## Cause

- OK read the file on the window's thread, in set_page_settings.
- The page's first drawing then made its halves, also on the window's thread. This is from reading the code, not timed apart.

## Fix

- A picked background is read once, beside the window, by the same reader (Preview) that B50 made for photos. The halves are made there too.
- OK gives the page what was read.
- If the picture is still being read at OK, the window waits as it did before, with a busy pointer.
  - Cancel and Escape work while it waits.
  - The answer to the fit question is kept.
- A file whose length or time changed is read again beside the window.
- A file that is gone or broken is told at OK. The window stays.
- A picture of at most 640 x 480 pixels in all is still read at once when picked.
  - So a broken one that small is now refused when it is picked, not at OK.
- The small preview picture still comes from the loader of small pictures, as before.
  - So the file is read twice in all, both times beside the window.

## After the fix

- Same test, release build. It passes. The three cases above, in the same order:
  - 2.1 / 1.7 / 2.3 ms.
- None of the 15 tries went over 3.5 ms.
- Reading the file alone took 370 ms in that run.
- All 16 tests of tests/app_page_settings.rs pass in release.

## Tests

- New test a_background_that_changed_is_read_again_at_ok in tests/app_page_settings.rs. Unix only, because it uses a named pipe.
- It covers:
  - Waiting at OK.
  - Escape while waiting.
  - A broken file, which is told.
  - Then a good file, with a new page size and Yes, which is one undo step.
- Its first version hung. It wrote to the pipe before the app was sure to read it.
  - Now it waits for the reader.

## Merged with B60

- B60 changed the line beside this one in src/app/picture_picker.rs. Both are kept.
- As in B60, a debug build now counts only the window's own work in the timing test, not a wait for a slow graphics driver.
- Run again after the merge, release: 1.5 / 1.7 / 2.2 ms. No try went over 3.8 ms. B60's own timing test passes too.

## Not verified

- Not tried by hand in the real window.
- Not run on Windows or a Mac. The changed-file test does not run on Windows.
- The 16 ms limit is only checked in release. The gate runs debug, where the limit is a quarter of the reading time.
- Best of five tries, so a rare slow frame is not caught.
- Copying the file into the scrapbook is still on the window's thread. It is not timed on a slow drive.
- The busy pointer was not looked at.
- A tiled large background was not timed.

## Follow-ups

- A large picture dropped on the page, as a background or as an object, is read on the window's thread too.
  - src/app/drop.rs calls set_background_picture and add_picture.
  - Found by reading the code, not timed.
  - Filed as B64.
