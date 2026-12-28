# B50: OK with a large photo no longer freezes the window

Reported: pressing OK froze the window with a large photo. This happened in Adjust to Fit, and in Photo Properties of a new or changed picture.

## Why the earlier checks missed it

- B44b timed only the frames that open Properties for a photo already on the page.
- It never pressed OK and picked no new file.
- B47 timed from picking the photo until the window showed it.
- B47 stopped its clock before OK, and filed this task.

## Reproduced first

- Run on main's code, before the fix. Only the new test was added.
- Release build, real graphics card, best of 5 tries.
- A 6000 x 4000 JPEG with some noise, so the file is as long as a real photo.
- The new test ok_with_a_large_photo_does_not_hold_the_window_up in tests/app_adjust_to_fit.rs failed on main.
- It times each frame from OK until the photo is on the page. There are two cases:
  - OK once the photo is shown.
  - OK at once, while the photo is still being read.
- Longest frame, shown / at once:
  - Adjust to Fit: 698 / 804 ms.
  - New photo: 775 / 783 ms.
  - Change Picture: 726 / 761 ms.
- Reading the file alone took 808 ms.

## Cause

- OK read the whole file a second time, on the window's thread.

## Fix

- The preview keeps the whole picture it read. OK gives that picture to the page.
- If the photo is still being read, the window waits as it did at OK. It shows a busy pointer.
- Cancel and Escape still work while it waits.
- The file's length and time of change are noted before reading.
- If they differ at OK, the file is read again beside the window.
- A file that is gone is reported at once.
- A broken file is reported once it is read. The window stays.
- A file broken from the start still brings Select Photo back. It is now reported once, even when OK was pressed early.
- Pictures of up to 640 x 480 pixels in all are still read at once on picking.

## After the fix

- Same test, release build, longest frame in each of five tries. It passes:
  - Adjust to Fit: 9.8 / 12.7 ms.
  - New photo: 9.7 / 11.3 ms.
  - Change Picture: 9.4 / 9.4 ms.
- Across the 30 tries, a few single frames went over 16 ms:
  - 25.2, 17.0 and 16.5 ms, in Adjust to Fit at once.
  - 23.8 ms, in new photo shown.
- The machine was busy, with a load of about 47. The cause was not looked for.

- Run again after the last code change, release, shown / at once. It passes:
  - Adjust to Fit: 12.5 / 11.0 ms. Single tries went up to 34.1 ms.
  - New photo: 11.1 / 11.0 ms. Single tries went up to 16.3 ms.
  - Change Picture: 10.1 / 9.3 ms. No try went over 12.5 ms.

## Tests

- The whole debug suite was run before the last code change. One test failed: a_clicked_photo_fills_the_empty_photo_frame in tests/stock_photo_search.rs, for the reason below.
- After the last code change, only the test files of these windows and of the two searches were run again, with the format and clippy checks.
- My first wait in tests/clipart_search.rs was wrong: it waited for no tabs at all, but a saved scrapbook has a page tab. It now waits for the Properties window to go.
- The pipe in the new test could be closed before the test wrote to it. The test now allows that.
- New test a_photo_that_changed_is_read_again_at_ok. It is Unix only, because a named pipe stands in for a slow file.
- It covers, in all three windows:
  - Waiting.
  - Cancel while waiting.
  - A changed file that is broken, then a good one.
- a_large_broken_photo_is_told now also presses OK early.
- one_of_each_is_added_saved_and_there_again in tests/app_add_pictures.rs failed after the fix.
  - It looked for its 640 x 512 photo at the same moment as OK.
  - It now waits for the photo.
- The tests in tests/clipart_search.rs and tests/stock_photo_search.rs could fail the same way. They now wait too.

## Spec review

- Found by reading: a photo whose reading failed in the very frame OK was handled could be told twice. Fixed: the next frame tells it, once.
- Noted: the test takes the best of five tries, so the few frames over 16 ms above do not fail it.

## Follow-ups

- A large picture just picked as the Custom shape is still read on the window's thread at OK. Filed as B53.

## Not verified

- Not tried by hand in the real window.
- Not on Windows or a Mac.
- The 16 ms limit is only checked in release. The merge gate runs debug, where the limit is a quarter of the reading time.
- The test takes the best of five tries, so a rare slow frame is not caught.
- Only the window's own frame is timed, not the final drawing to the screen.
- Copying the file into the scrapbook is still on the window's thread. It is not timed on a slow or network drive.
- A file changed without its length or time changing is not noticed. The page then shows the old picture until the scrapbook is opened again.
- The changed-file test does not run on Windows.
- The busy pointer was not looked at.
