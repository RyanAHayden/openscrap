# F70: Adjust to Fit for an Empty photo frame

The window that asks which part of a photo goes into an Empty photo frame. Rules are in `research/adding-pictures.md`.

## What

- A photo picked for an Empty photo frame (Folders tab or Stock Photos tab) opens Adjust to Fit first.
- The window shows the whole photo. A box on it keeps the frame's shape. Outside the box is darker.
- The box starts in the middle, as large as fits.
- Drag inside the box to move it. Drag a handle to resize it. Ctrl+drag moves it from anywhere. Ctrl+wheel makes it larger or smaller.
- The crop box is the same as in Photo Properties.
- OK (or Enter) puts the photo in the frame. It is one Undo step.
- Cancel (or Escape) closes the window. The frame stays empty. Nothing is copied into the scrapbook.
- The preview shows the frame's own flips and colour changes, as the page will.
- If the file is gone at OK, a notice says so. The window stays.

## Decisions

Research was silent on these. See the "Not verified" section.

- Cancel closes everything. It does not go back to Select Photo.
- The window also opens when the photo already has the frame's shape. The box is then the whole photo, and it can be made smaller.
- No Help button, as in the Picture picker.
- The crop box is reused from Photo Properties.

## Code

- `src/app/adjust_to_fit.rs`: the window.
- `src/app/picture_picker.rs`: opens the window after a pick for an Empty photo frame.
- `src/app/save.rs`: the window as a dialog.
- `src/editor/pictures.rs`: `fill_frame` takes the crop.
- `src/app/picture_properties/crop.rs` and `src/app/picture_properties/preview.rs`: shared with Photo Properties. Only their visibility changed.

## Tests

- `tests/app_adjust_to_fit.rs` (new):
  - The picked part is saved, and one Undo takes it back.
  - The first box, and Cancel, Escape and Enter.
  - A missing file.
  - A mirrored frame: the window and the page show the same part.
  - Pictures are written to `target/tmp/adjust-to-fit-shots`. They were looked at and are right.
- `tests/app_add_pictures.rs` and `tests/stock_photo_search.rs` now press OK in the new window.

## What failed

- Nothing.

## Same session

- B31 was done in the same session. It has its own journal: `journal/2026-12-28-B31-double-click-everywhere/README.md`.

## Not verified

- What the original does on Cancel.
- Whether the original skips the window for a photo of the frame's shape.
- Whether the original has a Help button.
- Not tried by hand in a real window. Only the headless test harness was used.
- A frame with colour changes was not tried in this window. A mirrored one was, in a test.
