# B79: Every picture preview is drawn beside the App window

Result: every preview in Picture Properties, Adjust to Fit and the Drag and Drop Assistant is drawn beside the App window. Where the processor draws, each preview also gets a graphics device of its own. On Windows without a graphics card, a second Picture Properties opening for a large photo took 174 ms before and 0.68 ms after.

## Found

- Reproduced first, with only tests added on main's code:
  - `cargo test --lib preview::beside` FAILED, 3 of 3 new tests, all with "the App window waited for the page renderer":
    - `picture_properties_opens_again_while_the_page_renderer_is_busy`
    - `an_empty_photo_frames_properties_open_while_the_page_renderer_is_busy`
    - `a_photos_preview_follows_a_slider_beside_the_window`
  - The two B74 tests passed.
- Cause: when the small copy was already kept, `draw_object` drew and read back the preview on the App window's thread. See `src/app/picture_properties/preview.rs`.

## Fix

- `draw_object` always uses `draw_beside`.
- The `slow` flag that chose between the two ways is gone. It was also in `preview/fill.rs` and `preview/shape.rs`.
- The first version passed all 5 `preview::beside` tests.
- Second part, where the processor draws: a preview is always drawn on its own graphics device, never with the page renderer. Before this part, a preview got its own device only when there was no room for its pictures. `preview_of` in `src/editor/render/page_picture.rs` does this.
  - `has_place_for` in `src/page_render/gpu.rs` and `atlas.rs` was only used for that and is gone.
  - New test `a_preview_with_room_is_drawn_on_another_device` in `src/editor/render/preview_frames.rs`: failed before, passes after.
  - The assertion in the neighbouring test that a preview with room stays with the window's was removed, as that is no longer so.

## Tests changed

- The small copy check moved to its own test, `picture_properties_opened_again_draws_with_the_small_copy_that_was_kept`. It waits for the second window's preview, then checks it was drawn with the first one's small copy. The first check looked too early; the spec review found it.
- So `preview::beside` has 6 tests now, 4 of them new.
- `tests/app_double_click.rs` waits for the photo after the second opening instead.
- To find other tests that counted on an instant preview, drawing was delayed 400 ms and 22 window test files were run:
  - Three failed: `app_adjust_to_fit`, `app_picture_properties`, `app_paper_scrap_pattern`. They now wait.
  - Two dark mode tests, `app_dark_mode_last` and `app_dark_mode_windows`, passed. They could have compared checkers with a photo by chance. They now wait for the photo.
  - All six changed files passed with the delay. The delay was then removed.

## Slider

- A temporary measurement, on Linux with an AMD card, test build, 60 changes a second:
  - 119 previews for 119 frames, at most 1 frame behind.
  - Longest frame: 0.35 to 0.83 ms, in three runs.
- The measurement was removed again.

## Windows check

- Environment: a throwaway Windows Server 2025 evaluation container (dockurr/windows image).
  - 6 processors, 8 GB, no graphics card.
  - Release build for x86_64-pc-windows-gnu, stripped.
  - Microsoft's DXC v1.10.2611 DLLs beside it.
  - `OPENSCRAP_REQUIRE_GPU=1`.
  - `busy.ps1` from the T85 journal.
- Main's code, large photo only, alone, `app_double_click`: FAILED.
  - Second opening: 174 ms, best of 5 (174 to 206). The limit is half of 27.5 ms.
- First version of the fix, all 8 tests pass alone:
  - Second opening 0.59 ms. First 2.2 ms, text 2.1 ms, empty photo frame 2.5 ms.
  - Shrinking 29 ms.
- First version of the fix, all 8 tests pass with 12 busy loops, processors at 100 %:
  - Second opening 0.65 ms. First 2.3 ms, text 2.5 ms, empty photo frame 2.5 ms.
  - Shrinking 128 ms and 64 ms.
- First version of the fix, app_adjust_to_fit, large photo tests, alone: one of six cases failed.
  - `ok_with_a_large_photo_does_not_hold_the_window_up` FAILED, Change Picture with OK at once: 454 ms. Run again on a quiet machine: 423 ms.
  - Main's code on the same machine: 1.5 ms, passes. So the first version caused it.
  - Cause: a preview still being drawn held the window's page renderer, and the changed page waited for it. This is B80's cause. The second part of the fix removes it.
- Final code, alone:
  - app_double_click: all 8 pass. Second opening 0.68 ms, first 2.0 ms, text 2.2 ms, empty photo frame 2.1 ms. Shrinking 28 to 32 ms.
  - app_adjust_to_fit: both large photo tests pass. Longest frames at best of 5: 1.0 to 3.6 ms. Change Picture with OK at once: 1.4 ms.
- Final code, with 12 busy loops, processors at 100 %:
  - app_double_click: all 8 pass. Second opening 0.87 ms, first 2.4 ms, text 2.5 ms, empty photo frame 3.0 ms. Shrinking 68 to 82 ms.
  - app_adjust_to_fit, `ok_with_a_large_photo_does_not_hold_the_window_up`: passes, all six cases 1.9 to 2.9 ms at best of 5, no try over 4 ms. Reading 969 ms. B80's case, Adjust to Fit with OK at once: 2.3 ms (T85: 739 ms).

## Linux check

- Release build, AMD card, on 6 processors:
  - `app_double_click`, `app_adjust_to_fit` and `app_picture_properties` pass alone (8, 8 and 13 tests).
  - They also pass with 12 busy loops.
- Second opening: 0.33 ms alone, 0.39 ms with the busy loops.
- These runs are of the first version of the fix. The second part changes nothing where there is a graphics card.
- Final code: all 121 test programs of the workspace pass (debug, AMD card), and clippy and fmt are clean.

## Tried and failed

- The first Windows build used the system cargo. It has no Windows target. Rustup's cargo works.
- Unpacking a tar over ssh onto `C:\` failed until the target folder was made first.

## Decided

- Small pictures may show the checkers for a moment at the first opening. Every preview is drawn beside the window, as the task asks.
- Where the processor draws, each preview also gets a graphics device of its own. This is B80's part, done here. Without it, B79 would make pressing OK at once slower than before.
- Accepted: without a graphics card, the first preview after the app starts takes 1.0 to 1.2 s (0.37 s in a comparable run before this part). Later ones take 0.20 to 0.23 s. The App window never waits for either, so the slower first preview is accepted.

## Process note

- Some source and test edits were made with a small script and patch files, against the brief.

## State left behind

- None. The container, its disk and its ssh key are removed.
- The image was there before and stays.

## Not verified

- A real graphics card on Windows.
- Windows 10 and 11.
- A Mac.
- How a slider looks to the eye in the real app.
- The slider measurement on a machine without a graphics card. There a preview takes 0.23 to 0.29 s by T85, so it trails the slider. The App window no longer waits for it.
