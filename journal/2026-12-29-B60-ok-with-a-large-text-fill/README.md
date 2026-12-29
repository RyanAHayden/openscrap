# B60: OK with a large picture as the letters' fill no longer freezes the window

Reported: OK in Text Properties froze the window when a large picture was just picked as the letters' fill. Found by reading the code in B53, not timed then.

## Reproduced first

- Run on main's code, before the fix. Only the new test was added.
- Test: ok_with_a_large_fill_does_not_hold_the_window_up in tests/app_text_properties.rs.
- Release build, real graphics card, best of 5 tries.
- A 6000 x 4000 JPEG with a little noise.
- It times each frame from OK until the page shows the letters filled. There are two cases:
  - OK once the preview shows the picture ("shown").
  - OK in the first frames while the picture is still being read ("at once").
- Longest frame, shown / at once:
  - New caption: 549 / 600 ms.
  - Caption already on the page: 408 / 424 ms.
  - New journal text: 418 / 424 ms.
- Reading the file alone took 698 ms.
- Limit: 16 ms.
- It failed on main.

## Tried, not enough

- The first version of the test looked for strong green only.
- It never saw that green in the small 12-point journal letters on the page.
- So it stopped after the captions. Those also failed:
  - New caption: 353 / 458 ms.
  - Caption: 382 / 598 ms.
- The colour check was loosened. Main's code was run again, and the numbers above are from that run.

## Cause

- OK read the picture's file a second time, on the window's thread.

## Fix

- The file is read once, when it is picked, on a thread of its own.
  - Small ones are read at once: at most 640 x 480 pixels in all.
- New file: src/app/picture_properties/preview/fill.rs.
- OK gives the page that picture, with its halves already made.
- The preview keeps the whole picture, not a smaller copy as for photos.
  - The picture's own pixels decide how large it is in the letters.
- If the file is still being read at OK, the window waits as it was, with a busy pointer.
  - Cancel and Escape work while it waits.
- A file whose length or time changed is read again beside the window.
- A file that is gone, or broken, is told at OK. The window stays.
- A broken picture small enough to be read at once is now refused when it is picked, not at OK.
- The preview draws nothing new while the window waits.

## After the fix

- Same test, release build. It passes. Shown / at once:
  - New caption: 9.0 / 3.0 ms.
  - Caption: 7.5 / 2.4 ms.
  - New journal text: 8.0 / 3.1 ms.
- No single one of those 30 tries went over 14.3 ms.
- In a debug build the same test takes at most 10.5 ms (best of two). Main's code takes 321 to 334 ms there, and fails.

## Some single tries still stall, for another reason

- On the final code, 6 of 30 tries took 0.36 to 1.56 s. The test still passed, as it takes the best of five.
- So the frames were looked at: 19 more runs of 30 tries. Temporary prints and stacks were used, and removed.
- In every slow frame the window's own thread worked at most 10.3 ms. The rest it waited. The picture was not read.
- 15 stacks were taken in frames of over 80 ms. In 13 the graphics driver was locking or writing its saved shader files on disk, at the page's first upload of a picture. One waited for graphics memory, one was drawing text.
- With a shader folder of its own the test had 4 stalls of over 40 ms in 300 tries. So sharing the folder with other programs is part of it, not all.
- The test makes a new graphics device for each try, so it meets this each time. The app should meet it about once per start, which was not measured.
- Filed as a task of its own, see Follow-ups.

## Tests

- New test a_large_broken_fill_is_told_at_ok.
- New test a_fill_that_changed_is_read_again_at_ok. It covers:
  - Waiting at OK.
  - Escape while waiting.
  - A changed file.
  - Unix only: a named pipe stands in for a slow file.

## Spec review

- The debug limit raced the graphics driver, as T58 found for the photo test. Fixed: the test measures as T58's does.
- B53's test for a large shape has the same race. Filed as T61.
- Found by reading: a picture the scrapbook already has is compared in full on the window's thread at OK. Filed as B62.

## Follow-ups

- T61: the large shape test's debug limit.
- B62: OK with a large picture the scrapbook already has.
- B63: the driver's wait at the first picture drawn.

## Not verified

- Ribbon text was not timed. It is the same code as the other two.
- Not tried by hand in the real window.
- Not on Windows or a Mac.
- The 16 ms limit is only checked in release. The merge gate runs debug, where the limit is a quarter of the reading time.
- The test takes the best of five tries, so a slow frame now and then is not caught (see the stalls above).
- Copying the file into the scrapbook is still on the window's thread. It is not timed on a slow or network drive.
- Moving a large fill picture with the mouse in the preview was not timed.
- The busy pointer was not looked at.
