# B68: OK with a large photo no longer holds the window up while it is copied

Reported in T71: on GitHub's Mac, a 418 MB photo that the scrapbook did not have yet held the window up for the first OK. The waits were 962 and 1018 ms.

## Reproduced first

- Run on main at e451baf, debug build, before the fix.
- ok_with_the_same_large_photo_twice_does_not_hold_the_window_up in tests/app_same_picture_twice.rs FAILED: "that frame copied the file itself, left: 1, right: 0". After the frame that takes the first OK, the photo was on the page already.
- cancel_while_a_large_photo_is_copied_leaves_nothing FAILED with the same message.
- a_large_photo_that_cannot_be_copied_is_told_and_can_be_tried_again passed before too. It guards what already worked.
- Why by structure, not time: on this machine (btrfs) a copy is near instant when the file is already on disk, so time does not show it here.

## Cause

- The copy ran on the window's thread, at OK. T71 had this right.

## Fix

- A file over 1 MB is copied beside the window at OK, to a `.openscrap-copy-*.part` file in the scrapbook's pictures folder.
- When the copy is done, adding the picture only renames it.
- New module: src/editor/pictures/copied.rs.
- src/app/picture_properties/preview/compare.rs starts it after the comparing.
- B65's temporary copy for Paste moved there and is shared.
- Every window that asks for the whole picture uses the same path:
  - Photo and Picture Properties
  - Adjust to Fit
  - Page Settings backgrounds
  - dropped pictures
  - text fills
  - shapes

## Behaviour

- While copying, the App window waits with the progress pointer and can be cancelled. Cancel removes the copy.
- Copying starts only at OK. Cancel before that writes nothing.
- A file changed during the copying is copied again.
- A failed copy leaves nothing and shows the same message as before. OK again tries again.
- Files up to 1 MB are still copied at once.

## Tried and failed

- The cancel test first clicked Cancel. A click takes several frames. The photo was on the page before the last one, so the test timed out.
- It presses Escape now, which the next frame has. 8 runs of 8 passed.

## Timing

Release build, 11.9 MB photo, best of 5 tries:

- First OK: longest frame 1.1 ms (tries 1.1 to 2.0).
- Second OK: longest frame 2.3 ms (tries 2.3 to 3.7).
- Reading the photo takes 374 ms.

## Tests

- All 3 tests pass in debug and in release.
- Also pass in debug:
  - the lib tests
  - tests/app_add_pictures.rs
  - tests/app_adjust_to_fit.rs
  - tests/app_page_settings.rs
  - tests/app_text_properties.rs
  - tests/app_picture_properties.rs
  - tests/app_paste_large_picture.rs
  - tests/editor_clipboard.rs
  - tests/editor_system_clipboard.rs
  - tests/editor_picture_loading.rs
- Clippy is clean.

## Not verified

- The Mac check of the same photo twice. It needs this change on main. Follow-up: T80.
- The real App window, by hand.
- A really slow or network disk.
- A 400 MB file on this machine.
- If the app is killed while copying, the `.part` file stays (as B65).
- A scrapbook never saved copies its pictures at the first Save, on the window's thread, unchanged.
- Shapes and fills over 1 MB were not tested with a copy of their own. They share the code.
