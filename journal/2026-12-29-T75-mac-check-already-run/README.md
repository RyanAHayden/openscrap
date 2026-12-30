# T75: the Mac check, already run

- Nothing is left to run. T71 ran the same-photo-twice check on GitHub's Mac. T75 only read that evidence again.
- The answer is red, not green. The second OK is fine. The first OK of the 418 MB photo holds the App window up for
  about 1 s. Filed as B68, still open.
- The code that adds a photo (files below) has not changed since. Other product code was not compared.

## Runs

- Workflow "Mac check", job same-photo-twice, both on GitHub.
- 52632042399: conclusion failure. Only its conclusion was read again.
- 52635521092: conclusion failure. On main 1f19ae6, image macos-26-arm64. Its log was read again.
- In that log: 418 MB photo first OK 1018.1 ms, second OK 36.8 ms. These match T71's table.
- Test `ok_with_the_same_large_photo_twice_does_not_hold_the_window_up` failed here: first 17.7 ms, second 1.3 ms.
  The 16 ms limit is from the older test version.

## Why not run again

- The code that adds a photo (src/editor/pictures.rs, src/editor/compared.rs, src/app/picture_properties) has no commit after
  1f19ae6.
- T72 (52cb2e5, 45f801a) touched only tests and a journal README. No product code.
- A new run would be expected to be red at the first OK again.

## Who runs it

- The check ran on GitHub's Mac. The person's MacBook was not used. No one needs to do anything by hand.
- The green run belongs to B68. Its Check already asks for the Mac check same-photo-twice after the fix lands.

## What failed or misled

- None in T75.

## State left behind

- None.

## Not verified

- The Mac check on main with T72's version of the test.
- That B68's fix turns it green.
- A Mac that is not GitHub's virtual one.
