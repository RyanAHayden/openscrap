# B53: OK with a large shape no longer freezes the window

Reported: pressing OK froze the window when a large picture was just picked as the Custom shape. This happened in Photo Properties and Paper Scrap Properties.

## Reproduced first

- Run on main's code, before the fix. Only the new test was added.
- Test: ok_with_a_large_shape_does_not_hold_the_window_up in tests/app_picture_properties.rs.
- Release build, real graphics card, best of 5 tries.
- A 6000 x 4000 grey JPEG with a little noise, so the file is as long as a real photo.
- It times each frame from OK until the page shows the picture cut by the shape. There are two cases:
  - OK once the preview is cut by the shape ("shown").
  - OK at once, while the shape is still being read ("at once").
- Longest frame, shown / at once:
  - Photo Properties: 955 / 597 ms.
  - Paper Scrap Properties: 384 / 467 ms.
  - New photo: 371 / 395 ms.
- Reading the file alone took 972 ms.
- It failed on main.
- A second run on main's code, by accident. A script meant to write the fix failed, so the old code was measured again:
  - 401 / 437, 372 / 1099 and 451 / 381 ms.
  - One single try took 7.6 s.
  - It failed again.

## Cause

- OK read the shape's file as a picture on the window's thread.
- The page's first drawing read it again, as a mask, and made its halves. Those were also on the window's thread.

## Fix

- The shape's file is read once, when it is picked. It is read on a thread of its own.
- New file: src/app/picture_properties/preview/shape.rs.
- The reading makes:
  - The mask, and the mask inverted.
  - Their halves.
  - Small copies for the preview.
- OK gives the page that mask.
- Both the mask and the inverted mask are made. So ticking Invert shape needs no new reading.
- If the shape is still being read at OK, the window waits as it did before. B50 does the same for the photo.
- A file whose length or time changed is read again beside the window.
- A file that is gone, or broken, is told at OK. The window stays.
- A shape of at most 640 x 480 pixels in all is still read at once.
  - A broken one that small is now refused when it is picked, not at OK.
- The preview draws from the small copies of the mask.
- A photo on the page from the same file as the shape is not read again.

## Tried, not enough

- After the first version, the test passed. Its best times were 2 to 8 ms.
- Single tries at once still took 159, 70 and 28 ms.
- Suspected, not proven: the preview started one more drawing in the very frame that closed the window. The page then waited for the graphics card.
- Now the preview draws nothing new while the window waits after OK.

## After the fix

- Same test, release build. It passes. Shown / at once:
  - Photo Properties: 4.2 / 4.5 ms.
  - Paper Scrap Properties: 3.9 / 2.5 ms.
  - New photo: 3.2 / 1.9 ms.
- Of the 30 tries, two went over 16 ms. Both were Photo Properties at once: 22.1 ms and 17.9 ms.
- The machine was busy, with a load of about 50. The cause was not looked for.

- Run again on the final code, release, on a quieter machine. It passes, and no single one of the 30 tries went over 10 ms. The best were 1.9 to 3.8 ms.
- On the final code the whole debug suite and the format and clippy checks pass too.

## Tests

- New test a_large_broken_shape_is_told_at_ok in tests/app_picture_properties.rs.
- New test a_shape_that_changed_is_read_again_at_ok in tests/app_picture_properties.rs. It also covers a photo that is its own shape.

## Spec review

- Found by reading: a shape file changed in place and picked again, in a scrapbook with no folder yet, could keep its old shadow and its old inverted mask.
- Fixed: both are let go of when a shape of the same name is added again. New test a_mask_added_again_replaces_both_ways_round in tests/page_render_masks.rs covers the masks.

## Not verified

- The old shadow in that case has no test. It is cleared in the same place as the masks.
- A photo of a file that was changed in place, and then picked as a shape too, still shows as it was read until the scrapbook is opened again.

- Not tried by hand in the real window.
- Not on Windows or a Mac.
- The 16 ms limit is only checked in release. The merge gate runs debug, where the limit is a quarter of the reading time.
- The test takes the best of five tries, so a rare slow frame is not caught.
- Copying the file into the scrapbook is still on the window's thread. It is not timed on a slow or network drive.
- A picture with a shadow and a large shape was not timed. The shadow is made when the page is drawn.
- Escape while waiting for a shape has no test of its own. It is the same code as for a photo, which B50 tests.
- Picking a shape with no graphics card at large size is covered only by the broken-shape test.

## Follow-ups

- A large picture just picked as the letters' fill in Text Properties is read on the window's thread at OK. Filed as B60.
- A large picture just picked as the page's background in Page Settings is read on the window's thread at OK. Filed as B61.
