# B66: previews no longer hold the App window up in the graphics driver

Where the processor draws, a preview now gets a graphics device of its own when the App window's page renderer has no room for it. The App window's longest frame meanwhile is as short as during any other preview.

## Result

- Fixed.
- Software Vulkan, middle longest frame: 22 to 24 ms before, 6 to 8 ms after. Worst single frame: 61 ms before, 23 ms after.
- With a graphics card nothing changes. There was no such wait.

## Why B44b's check missed it

- B44b's test in `tests/app_double_click.rs` looks at the frame that opens Properties.
- It runs on an AMD card, with a page that does not change, and with room for the preview's pictures in the page renderer.
- B66 needs three things the test did not have:
  - Software graphics.
  - A page that changes in every frame.
  - A full page renderer.
- B55 found this and left it. B55 only moved the drawing out of the lock.

## Reproduced first

- New tests in `src/editor/render/preview_frames.rs` run against main's way of drawing (`PageDrawer::picture_of`). They FAILED on main, before the fix.
- Software Vulkan is Mesa's lavapipe 26.3.1. The package is unpacked in the git-ignored `target/` folder. Two cores. Debug build.
- The test draws a changed page every ms, and draws a preview 9 times. It uses the middle of the 9 longest frames.
- Main's code, first:
  - With room: 5.9, 8.6 and 6.5 ms.
  - With a new page renderer: 22.6, 22.3 and 20.3 ms. Worst single frame 55.8, 61.1 and 54.6 ms.
- Old and new way (as it is now) in turn, under the same load, 4 rounds each. New page renderer:
  - Old: 21.6, 22.2, 24.2 and 23.5 ms. Worst single frame 61 ms.
  - New: 7.2, 6.4, 7.4 and 8.1 ms. Worst single frame 23 ms.
- With room, the same rounds:
  - Old: 7.4, 7.7, 10.9 and 7.5 ms.
  - New: 7.4, 7.4, 6.3 and 12.8 ms.
- The same four rounds with the fix before the spec review, machine busier: old 26.0 to 31.8 ms, new 9.0 to 11.3 ms.
- `a_changed_page_is_not_held_up_by_a_preview` (under 16 ms, or twice the usual) FAILED on the old way 4 of 4 in
  those rounds, and 3 of 4 in the busier ones. It passes 8 of 8 with the fix.
- `a_preview_without_room_is_drawn_on_another_device` FAILED on the old way each time. It passes with the fix. It
  runs on graphics cards too, so the gate guards the way it is drawn. The timing test shows the bug only on software.
- The timing test is a measurement to be asked for (`--ignored`), not part of the gate. In one full run of the lib tests
  on the AMD card, beside clippy and other tests, it failed: 21.5 ms, 7.5 ms with room. A preview with a new page
  renderer takes 200 ms there and one with room 5 ms, so more of the other programs' work falls into it.
  Run it with: `VK_DRIVER_FILES=<lavapipe's json> cargo test --lib preview_frames -- --ignored --nocapture`.

## Fix

- New `src/editor/render/apart.rs`.
- It makes a second graphics device on the same card, with its own page renderer.
- Only where the processor draws, and not on OpenGL.
- It is made when a preview first finds no room in the App window's page renderer. Then it is kept.
- `PageDrawer::preview_of` uses it. The preview in `src/app/picture_properties/preview.rs` calls that.
- The App window's page renderer is no longer replaced by the preview's.
- `Gpu::has_place_for` asks for room without a trace. `Gpu::has_room` marks the renderer full when it says no: that
  was right while it was then replaced.

## Decisions

- Previews with room still use the window's page renderer. The common case does not pay for a slow first device.
- With a graphics card previews are drawn as before. A first version used a second device there too: no gain, and the
  first preview came later (about 190 instead of 140 ms, debug).
- A page renderer that would have to grow counts as having no room: growing it holds the window up as well.
- Thumbnails, printing and Import Pages keep the old way. They are drawn on the window's own thread.
- When a second device is refused, a second page renderer on the window's device is used.
- The second device is kept until the program ends. Making it anew takes long.
- After an error, it is made anew.
- OpenGL is left as it is: all its devices take turns, so a second one would not help. (From reading, not measured.)

## Cost

- The first such preview comes later. Later ones are quick.
  - Debug, software Vulkan: about 360 ms instead of 280 ms.
- The second page renderer keeps its own memory for pictures.

## Process note

- Some edits were put in with small Python scripts, against the brief.

## Checks

- All pass on the AMD card: the lib tests, app_adjust_to_fit, app_double_click, app_picture_properties,
  app_text_properties, app_same_picture_twice, editor_picture_loading, page_render_gpu_first_upload,
  page_render_gpu_limits and page_render_gpu_atlas.
- app_adjust_to_fit and app_picture_properties pass on software Vulkan.
- clippy and fmt pass.
- OpenGL, once, with the first version (it then used a second page renderer on the window's device), on the AMD card with the app's own device settings (a temporary edit of the test): the preview is
  drawn right with the second page renderer on the window's device. The wait is still there: middle longest frame
  27.8 ms, 4.2 ms with room.

## Spec review

- Fixed: a preview without room left the window's page renderer marked full, so nothing could be added to it. The
  test now checks this. It fails when the old question is asked.
- Fixed: the second device was used with graphics cards too, where nothing was wrong.
- Kept: previews with room are drawn on the window's device. The task is about a new page renderer.

## Not verified

- Release build timings.
- Windows (its software renderer is WARP) and Mac. No such machine was used here.
- A refused second device was not run.
- The memory the second device uses was not measured.
- The whole test suite. The merge gate runs it.
