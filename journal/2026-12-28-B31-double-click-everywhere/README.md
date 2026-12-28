# B31: a quick double-click works everywhere it opens something

B22's fix now covers four more places. A quick double-click also counts when the computer draws slowly:

- themes in Create a New Scrapbook (src/app/new_scrapbook.rs),
- pages in Import Pages (src/app/import_pages.rs),
- pictures in the Picture picker (src/app/picture_picker.rs),
- an Empty photo frame on the page (src/editor/pictures.rs). The same double-click opens Properties of a filled picture.

## The fix

- All four now use `double_clicked` from src/app/open.rs. It is shared inside the crate.
- One addition: the two clicks must also be near each other.
  - egui's own `max_click_dist` is used, 6 points.
  - Why: the whole page is one widget. With a slow frame, a click on one frame and a click on the next could count as a double-click.
- It is asked in every frame, not only in frames with a click.
  - After a click it keeps the window drawing for 0.3 s. So a rest is not taken for a slow frame.
  - Trade-off: a single click on the page now draws for 0.3 s more.

## New tests

- tests/app_double_click.rs. For each of the four places:
  - A 0.4 s frame between two clicks opens it.
  - Two clicks 0.5 s apart, with 1/60 s frames, do not open it.
  - Clicks on two different frames are not a double-click.
- Checked that all four tests fail with the old rule put back.

## Not verified

- Not tried by hand on a slow computer.
- Only run in the headless test harness, with a set clock.
