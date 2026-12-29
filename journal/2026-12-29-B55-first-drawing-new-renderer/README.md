# B55: the first drawing with a new page renderer

The first drawing with a new page renderer no longer holds the window up. It is now done outside the lock. The lock is taken only to swap the new renderer in.

## Result

- Fixed as asked.
- The first drawing with a new page renderer no longer holds the lock.
- A wait inside the software graphics driver is left. That wait is not ours.

## Why B47's check missed it

- B47's check looked for frames over 16 ms, in release, on a real graphics card (AMD).
- On that card the first drawing is only some ms, so the check could not see it. (Inference from today's AMD numbers.)
- B47 moved only the making of the renderer out of the lock. It did not move the first drawing.

## Reproduced first

- Run on main's code, with only the new test added.
- Test `the_first_drawing_with_a_new_renderer_does_not_hold_the_window_up` in src/editor/render/page_picture.rs FAILED on main.
- The test draws a picture on another thread. It measures the longest wait for the lock.
- It compares the shortest of 5 usual drawings with the shortest of 5 first drawings of a new renderer. Debug build.
- After the spec review it compares the middle ones of each, which is stricter. By the numbers below, main fails that too.
- AMD card: usual 2.4 to 3.7 ms. New renderer 4.9 to 6.4 ms.
- Mesa software Vulkan (lavapipe 26.3.1, two cores, 3 runs):
  - Usual 4.5 to 12.6 ms. New renderer 26.0 to 67.5 ms.
  - The first run began with no saved shaders: 33 to 68 ms.
  - T58's 108 ms and 4.6 s were not seen again.
  - The package was unpacked in the git-ignored target/ folder. It is not installed. The loader log shows it was used.

## Fix

- `PageDrawer::picture_of` draws the whole picture with a renderer of its own, then reads it back.
- It takes the lock only to swap that renderer in, with the pictures it has.
- New `Gpu::go_on_as` in src/page_render/gpu.rs does the swap.
- When the drawing fails, the old renderer stays.
- When the window got another new renderer meanwhile, that one stays too: it has the pictures of the window's page.

## After the fix

- The same test passes on software Vulkan, 3 runs:
  - Usual 5.7 to 9.6 ms. New renderer 0.9 to 15.4 microseconds.
  - After the changes from the spec review, 3 more runs: usual 4.7 to 13.8 ms, new renderer 0.8 to 44.7 microseconds.
- The test also passes on AMD.
- Real window, `a_large_photo_is_read_beside_the_window`, software Vulkan, two cores, 3 runs each.
  - Change Picture's longest frame, best of two tries.
  - Before: 6.8, 9.4 and 10.2 ms. After: 8.2, 7.2 and 10.6 ms.
  - No change. B57 already keeps the window from waiting while the page is unchanged.

## What is left

- A page that changes in every frame, while the preview is drawn with a new renderer.
- Software Vulkan: longest frame per drawing about 25 to 93 ms before, and 17 to 81 ms after. Practically no better.
- AMD: 4.3 to 6.0 ms before, 3.2 to 6.0 ms after.
- Stacks of the stuck frames show two things:
  - The window waits in the driver's `vkQueueSubmit`.
  - Or it waits for wgpu's own locks around submitting (command indices, pending writes). The other thread most likely holds them while it is in the driver. (Inference.)
- Both threads share one graphics queue.
- The temporary measurement is removed.

## Tried and dropped

- Asking wgpu again and again, instead of waiting inside it at the read back. No difference. Taken out.

## Decision

- Draw the whole preview with the new renderer, not something small first as the task suggested.
- The lock is then held only for the swap.

## Checks

- Lib tests pass on AMD.
- 20 related test files pass on AMD: page_render*, app_adjust_to_fit, app_picture_properties, app_print*, app_import_pages, editor_picture_loading.
- clippy and fmt pass.

## Process note

- The temporary measuring edits and the fix were put in with small Python scripts, not the edit tool, against the brief.
- The temporary edits were undone from saved copies.

## Follow-up

- B66 (low): the wait in the graphics driver on software graphics, with a page that changed. Filed with `--force`, as the check for duplicates took B55 itself for the same work.

## Spec review

- Fixed: a renderer the window got meanwhile was thrown away. A finished picture could be lost. The test compared only the shortest waits.
- Filed: the wait in the graphics driver (B66).

## Not verified

- Release build.
- The case where the window gets another new renderer during the drawing. No test: the moment cannot be set from outside.
- Windows and Mac.
- The wait with a changed page on graphics cards other than this AMD one.
- The whole test suite. The merge gate runs it.
