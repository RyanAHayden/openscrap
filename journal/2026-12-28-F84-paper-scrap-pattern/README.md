# F84: Move, turn and zoom a paper scrap's pattern in Paper Scrap Properties

In the preview of Paper Scrap Properties, the pattern can be moved, turned and zoomed. Rules are in `research/picture-properties.md`, section "A paper scrap's pattern (F84)".

## What

- In the preview: Ctrl + drag moves the pattern, Alt + drag turns it, and Ctrl + wheel zooms it. One wheel notch is 5 %.
- Works on both tabs, Settings and Advanced. Photos and embellishments have no pattern.
- Change Picture... starts the new pattern at the corner, in its own size. The crop is kept.

## Code

- `src/app/picture_properties/pattern.rs`: new. The pattern's place in the window.
- `src/app/picture_properties.rs`: the preview and its answers.
- `src/app/fill_picker.rs`: the mouse part, split off so text fills and paper scraps share it (`with_mouse`).
- `src/model.rs`: the new field `pattern`.
- `src/page_render/pictures.rs` and `src/page_render/shadow.rs`: draw the pattern on the page, and its shadow.
- `src/project_model.rs` and `src/project_model/pattern.rs`: new. Reads and writes the pattern's matrix.

## Tests

`tests/app_paper_scrap_pattern.rs` has six tests:

1. Drag, turn and zoom, then Cancel, OK, Undo, Redo, save and reload.
2. Zoom ends.
3. A photo has no pattern.
4. Mirrored and half-turned patterns are kept through a save.
5. Page pixels for a moved, turned and zoomed pattern, and its shadow.
6. The preview is drawn. Pictures are in `target/tmp/paper-scrap-pattern-shots`, and were looked at by eye.

## What failed

- The test's guess of the preview's middle was a point off, so its quarter turn came out 2 degrees wrong.
- One checked pixel lay under the drawn mouse pointer.

## Spec review

- Fixed: a fast scroll past a zoom end did nothing. It now stops at the end.
- Kept, and written down in the research file: the zoom ends, the fresh pattern after Change Picture..., and a preview with no pattern when there is no graphics card.

## Not verified

- The original did not open a saved file.
- How the original saves such a pattern.
- Not tried by hand in a real window with a real mouse. Only the headless harness on Linux was used.
