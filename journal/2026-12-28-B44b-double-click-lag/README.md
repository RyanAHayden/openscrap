# B44b: a double-click opens its window at once, even with a large photo

Reported: double-clicking an object lags before its window opens.

## Reproduced first

- Run on main's code, before the fix. Release build, AMD Radeon 8060S, machine busy (load about 47), a 6000 x 4000 photo on the page.
- The new test a_large_photo_opens_at_once in tests/app_double_click.rs failed on main's preview.rs: "the first time took 63.684517ms, more than 16ms". Five tries, 64 to 67 ms.
- The debug build failed too: 1.28 s, against a limit of 1.20 s. The limit was then the time the shrinking takes. It is now half of that.

## Cause

- Without a graphics card, the frame still took 55 to 60 ms. So the drawing was not the cost.
- The cost was copying and shrinking the picture in `smaller()` in src/app/picture_properties/preview.rs.

## Fix

- Changes to the preview's pictures are queued.
- A slow one runs on a thread: a large picture not shrunk before, a shape, an eraser, or a text's fill picture.
  - The shrinking, reading and first drawing happen there.
  - Until then, the last preview stays. Or only the checkers show.
- Everything after that, such as sliders, is drawn at once as before.
- The 16 newest small copies are kept while the program runs. Each is at most 3 MB.
- Without a graphics card, nothing is shrunk any more. It was never used there.
- PageDrawer in src/editor/render.rs lets a thread draw with the Page renderer.
  - It reads the pictures and makes the scene before it takes the renderer's lock.
  - Otherwise the window would wait for the thread when it draws its page.
- Checked with a temporary test, a shape of 6000 x 4000. The preview came after 0.95 s. The slowest of 155 window frames meanwhile took 10 ms.

## Timing of the window

- A new window shows in the frame after the second click. egui measures the window first.
- The test times both frames.
- So `double_clicked` in src/app/open.rs adds no wait. The window is asked for in the frame of the second click.

## Other windows

- Texts: 3.3 to 7 ms a frame. Left as they are, drawn at once.
  - The first text of a run took about 40 ms once, in the test without a graphics card.
- Empty photo frames, which open Select Photo: 1.8 ms.
- Adjust to Fit, Photo Properties of a new picture, and Change Picture use the same preview. Its shrinking no longer holds them up.
- Reading the photo's file still does: 0.72 s for a 6000 x 4000 photo. See Follow-ups.
- The first text opened with a spelling dictionary of 60,000 made-up words took 17 to 59 ms. After that, 0.24 ms. See Follow-ups.

## Tests

- The shape test in tests/app_picture_properties.rs and the fill test in tests/app_text_properties.rs now wait for the preview.

## Follow-ups

- Read the photo beside the window in Adjust to Fit, Photo Properties of a new picture, and Change Picture. Filed as B47.
- Read the Spell checker's dictionary beside the first Text Properties window of a run. Filed as B48.

## Not verified

- A crash inside the graphics driver while the thread draws was not tried. From reading the code, the page would then be drawn with plain stand-ins until a restart; before, the app itself would have crashed.
- The first text of a run can take longer than 16 ms (fonts and dictionary, see above). The test takes the quickest of five, so it does not guard that.
- Not tried by hand in the real window, or on the person's own scrapbook. Only in the headless test window, with the real graphics card.
- Not on Windows or a Mac.
- The 16 ms limit is only checked in release builds. The merge gate runs debug builds, where the limit is half the time the shrinking takes.
- A second opening of an object with a large shape or eraser reads that file again. Its preview comes a moment later again.
