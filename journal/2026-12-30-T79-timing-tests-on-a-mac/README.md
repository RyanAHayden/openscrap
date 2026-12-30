# T79: The timing tests on a Mac: red, 10 of 11 pass

Result: the first Mac run of `timing-tests` is red. A double-click on a text holds the App window up 46 ms, limit 14 ms. The app's fault, not the test's. Filed the fix as B74 and a rerun as T87.

- Run: https://github.com/RyanAHayden/openscrap/actions/runs/52687215768
- From main at bff0594, 2026-12-30. Image macos-26-arm64 (20261215.0569.1), release build.
- About 19 minutes in all, the tests about 10 of those.
- Started with `gh workflow run mac-check.yml -f check=timing-tests --ref main`, with the owner's token for that one command.
- A Mac was free at once. No restart was needed.
- The person's MacBook was not used.

## Failed

- `tests/app_double_click.rs`, `a_text_and_an_empty_photo_frame_open_at_once`, at the text.
  - Best frame 46.5 ms (tries 59.8, 47.3, 46.5, 67.8, 69.2).
  - Limit is half of shrinking a photo, 27.8 ms, so 13.9 ms.
  - It stops there, so the empty photo frame was not timed.

## Passed on the Mac

- The five T67 tests all pass.
- "Best" is the longest frame of the best of 5 tries, as a range over the test's cases. Only real time counts on a Mac.
  - Page Settings: 4.7 to 6.8 ms. Reading 1069 ms.
  - Picture Properties: 2.5 to 3.6 ms. Reading 681 ms.
  - Text Properties, OK with a large fill: 1.6 to 11.8 ms. Reading 721 ms.
  - Spelling dictionary: 5.0 ms. Reading 79 ms.
  - First text window: first 6.5 to 10.7 ms, second 6.6 to 9.4 ms. Listing fonts 34 to 54 ms.
  - Large photo dropped in: 2.3 to 16.2 ms. Reading 604 ms.
  - Adjust to Fit: 1.4 to 4.8 ms. Reading 1013 ms.
  - Double-click on a large photo: first 1.9 ms, second 6.9 ms. Shrinking 19.8 ms.
  - Same large photo twice: 5.8 and 2.2 ms. Reading 645 ms, comparing 7.2 ms.
  - Paste a large photo: 1.4 to 2.0 ms. Reading 608 ms, comparing 6.2 ms.

## Cause

- A text's preview in Text Properties with no picture fill counts as quick. So it is drawn and read back from the graphics card on the App window's thread, which waits for the card.
  - `use_fill` passes slow = false in `src/app/text_properties.rs`.
  - `draw_object` in `src/app/picture_properties/preview.rs` then calls `state.draw`, not `draw_beside`.
- A photo's preview is drawn beside the window, so it does not wait.
- The B44b journal left the text's preview this way on purpose. On Linux it took 3.3 to 7 ms.

## Checked on Linux

Release build, AMD card. Temporary code, since taken out. The probe is kept as `probe.rs` in this folder (it was `tests/t79_probe.rs` while it ran).

- The first opening of the text's preview took 1.3 to 3.0 ms on the window's thread.
- The second click's frame:
  - As it is: 3.6 to 7.9 ms.
  - With the preview always drawn beside the window (6 openings): 1.6 to 1.9 ms.
  - With no graphics card attached: 1.6 to 1.8 ms.
- Second opening of the same text:
  - As it is: 1.7 to 3.7 ms.
  - Beside the window: 0.4 to 0.8 ms.
- Unchanged code, the failing test passes: text 3.0 ms, empty frame 1.4 ms, shrinking 19.5 ms.
- Waiting 1 s before the first click made no difference.

## Also seen

- Same test fails on Windows with the software renderer. T85: the text took 2.8 s alone. Probably the same cause. Noted on T85.
- A branch with timing lines could not be run on the Mac, because a session may not push.

## Filed

- B74: draw a text's preview beside the window, as a photo's is. Check on Linux, with a test that fails when the preview is drawn on the App window's thread. Limit not raised.
- T87: rerun `timing-tests` on the Mac from main once B74 is on main. Empty photo frame to be timed too.
- Note on T85: the likely cause of its 2.8 s, and B74.

## Not verified

- The Mac cause is inferred, not measured on the Mac. The test also does not wait for the page's first drawing before it clicks, so part of the 46 ms may be the card still busy with that.
- The empty photo frame on a Mac. It was not timed, because the test stopped at the text.
- The fix itself on any machine, beyond the temporary switch on Linux.
- That the tests fail on a Mac with the old bugs put back.
