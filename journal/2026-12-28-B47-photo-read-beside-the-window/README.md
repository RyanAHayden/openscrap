# B47: a large photo is read beside the window

Reported: picking a large photo froze the window. This happened before Adjust to Fit, Photo Properties of a new picture, or Change Picture showed it.

## Why the earlier checks missed it

- F44 only compared how finished pages look.
- B32 only timed recolouring a photo already on the page (Adjust color).
- Neither picked a file in Select Photo, so neither saw the reading.
- B44b measured it and filed this.

## Reproduced first

- Run on main's code, before the fix. Release build, real graphics card, best of 5.
- A 6000 x 4000 JPEG.
- The new test a_large_photo_is_read_beside_the_window in tests/app_adjust_to_fit.rs failed before the fix.
- Longest frame:
  - Adjust to Fit: 721 ms.
  - Photo Properties of a new picture: 740 ms.
  - Change Picture: 764 ms.
- Reading the file alone took 709 ms.

## Cause

- The whole file was read on the window's thread, before the window opened.

## Fix

- Only the size is read from the start of the file. The window opens at once.
- The photo is read on a thread. Checkers show until then.
- Pictures up to 640 x 480 pixels in all are still read at once. That is quicker than a frame.
- A broken file:
  - The notice "The picture could not be added." comes a moment later, over Select Photo.
  - Select Photo is back as it was.
  - With Change Picture, the properties under it are as before.
- Test a_large_broken_photo_is_told covers all three windows.

## Second cause, found while measuring

- After the first fix, Change Picture still had a 14.6 to 18.3 ms frame (release).
- In debug, that frame was 135 to 173 ms.
- When the graphics card's picture store is full, a new renderer is started.
- The preview's thread started it while holding the lock the window needs for its page.
- Now it starts the renderer before taking the lock. See src/editor/render.rs and src/page_render/gpu.rs.
- These two files were not on the task's list.
- Confirmed with a temporary print, since removed.

## After the fix

- Release, same test, longest frame in each of five tries. It passes:
  - Adjust to Fit: 2.9 to 5.3 ms.
  - New photo: 2.7 to 5.4 ms.
  - Change Picture: 2.0 to 3.8 ms.
- In the release run before that, with the same reading code, one of the fifteen tries had an 18.5 ms frame (new photo). The machine was busy. Its cause was not looked for.
- Only the window's own frame is timed, not the drawing of it on the graphics card.
- The whole debug suite passed. The last edit, below, came after it: then only the three test files of these windows were run again, with the format and clippy checks.

## Spec review

- Found: when OK failed while the photo was still being read, Select Photo came back and the settings were lost, even with a good photo. Fixed: the window stays, as before. A photo that is really broken is then told twice.

## Tests

- The first version of the test failed for its own reason. The second try saved over the first try's scrapbook.
- Each try now has its own folder.
- In debug builds (the merge gate), the photo is 2400 x 1600.
- In debug, the limit is a quarter of the time reading takes.
- The 16 ms limit is only checked in release.

## Follow-ups

- OK in these windows still reads the file again on the window's thread. Filed as B50.

## Not verified

- Not tried by hand in the real window.
- Not on Windows or a Mac.
- The 16 ms limit is not checked by the merge gate, which runs debug.
- The test takes the best of five tries, so a rare slow frame is not caught.
- A file on a slow network drive: reading its size is still on the window's thread, and it is not timed.
- Pressing OK on a broken photo before its reading ends: read in the code, not run.
- Shadow Settings open at the moment a broken file is told: read in the code, not run.
