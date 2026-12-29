# T65: The changed background test no longer races

Result: `a_background_that_changed_is_read_again_at_ok` is more robust. The fix is in the test only. No product code changed. No timeout was widened.

## Found

- B45's merge gate failed with "it is cancelled".
- The test opened the pipe's other end before Escape. So the app could tell the file was no picture before Escape came.
- B64 fixed that part, and it is on main.
- A repair session saw 4 of 12 runs fail before B64.
- With B64's change, the test as found passed 23 of 23 runs. Six ran at a time, load average about 145 on 32 processors.
- Two races were still in the test:
  - The app reads the picked file in more than one place: the reader that OK waits for, and the loader of small pictures for the preview.
  - The test opened the pipe's other end once and closed it. If another reader came first, that reader was let go. The reader OK waits for then waited for ever.
  - To swap the file, the test removed it and then made the pipe. In between there was no file. A read then failed, and could be told in place of waiting. Found by reading the code, not seen failing.

## Fix

Tests only.

- The picture or pipe is now made elsewhere in the test's folder and renamed into place. So there is always a whole file.
- A thread opens and closes the pipe's other end again and again, for as long as the file is a pipe. So every reader is let go, in any order.
- In the first part, this thread starts only after Escape.

## Checked

- Proof of the bad order: temporary delays were put in the app, then removed.
  - Loader of small pictures: 3 s. Reader of the background: 5 s.
  - Old test: failed 2 of 2, "it waits for ever".
  - New test: passed 2 of 2.
- Shorter delays (150 and 400 ms) were tried first. They did not bring the bad order about. Both tests passed 3 of 3.
- New test, no delays: 21 of 21 runs passed. Six ran at a time, on the same busy machine.

## Not verified

- The second race was not forced. It was found by reading only.
- Not run on a Mac. The test is Unix only, so it would run there. It does not run on Windows.
- The release build of the test was not run.
