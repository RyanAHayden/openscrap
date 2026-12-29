# T61: The large shape test measures only the window's own work

Result: the test passes in debug here. The fix is in the tests only. Not yet run on CI.

## Found

- `ok_with_a_large_shape_does_not_hold_the_window_up` in `tests/app_picture_properties.rs` came from B53.
- It compared a frame's real time with a quarter of the reading time, in debug.
- It has the same race as the one that turned CI red in T58.
- A frame can wait for the graphics driver.
- It was not seen failing on CI. It was found in B60's review.

## Fix

Tests only. No product code changed.

- The reading and each frame are now measured with `time_of`, the same helper as in `tests/app_adjust_to_fit.rs`.
- In debug, it counts only the window thread's own work, from `/proc/thread-self/schedstat`.
- The limit is still a quarter of the reading time.
- Release still measures real time, against 16 ms.
- Without `/proc/thread-self/schedstat` (Mac, Windows), real time is used, as before.
- The helper is copied into this test file. `tests/app_text_properties.rs` already does this. It was not moved to a shared module, to keep the change local while other tasks run.

## Checked

- The debug run passes.
- Longest frames, best of 2 tries: 4.8 to 9.8 ms over the six cases.
- The reading took 517 ms, so the limit is about 129 ms.
- Still catches the bug: OK was temporarily made to read the shape file again on the window's thread, in `take_in_shape` in `src/editor/picture_properties.rs`. Then undone.
- The test failed in all six cases: 406 to 606 ms, against a limit of 127 ms.

## With slow software graphics

- Same driver as T58 (lavapipe, Mesa 26.3.1), unpacked outside git, not installed. Two processor cores. The Vulkan loader's log shows it was used.
- The old test, two runs, each with no saved shaders: both pass. Longest frames, best of 2 tries: 6.6 to 9.9 ms.
- The new test, two runs the same way: both pass. Longest frames, best of 2 tries: 3.9 to 8.0 ms.
- The limit was 101 to 111 ms.

## Not verified

- The race was not seen in this test: the old version passed on the slow driver too. The change is a precaution, for the same reason as T58.
- This branch's CI run. `done` pushes the branch, so CI runs only after that.
- The release build of the test was not run. Its measure is unchanged: real time.
- Mac and Windows were not run.
- In debug, a frame that only waits for the reading thread, without reading the shape itself, is no longer caught by this test. Release's 16 ms limit still would.
