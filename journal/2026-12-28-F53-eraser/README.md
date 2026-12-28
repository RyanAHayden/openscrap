# F53: Eraser

Effects > Eraser (E), the window that hides parts of a photo or embellishment. Rules are in `research/effects.md`, section 10.

## What

- Works on the selected photo or embellishment, as the rest of Effects does.
- Drag over the picture to erase. Un-Erase brings back. Round brush and Square brush set the shape.
- Preview ticked shows the erased part gone, with checkers through it. Not ticked shows it under red.
- Brush: Size (1-500 px of the picture, default 50), Softness (0-100 %, default 40), Transparency (0-100 %, default 0). They go back to the defaults each time the window opens.
- Save writes the eraser to a grey PNG. Load takes one from a picture file. Reset brings the whole picture back.
- OK gives a new eraser file, with one Edit > Undo. Cancel changes nothing. The picture file itself is never changed.
- `write_look` now writes a changed eraser when a scrapbook is saved.
- Help topic `## Eraser` in `docs/help.md`.

## Code

- `src/app/eraser.rs`: the Eraser window.
- `src/app/eraser/brush.rs`: the brush and the strokes.
- `src/editor/picture_effects.rs`: `eraser_file`, `use_eraser` and `grey_png`.
- `src/project_model.rs`: `write_look` writes a changed eraser.
- `src/app/picture_view.rs`: where the picture is on the screen, for the Preview.
- `tests/app_eraser.rs`: the tests of the window.

## Touched files

- `src/app/icons.rs`: three icons, for Un-Erase, Round brush and Square brush. Erase has the Eraser command's.
- `src/app/publish_images.rs`: one helper opened, for the eraser window.
- `src/app/image_effects.rs`: the preview picture split off, for the eraser window.
- `src/app.rs`, `src/app/save.rs` and `src/app/effects.rs`: hooks.
- `src/editor.rs`: hook.
- Docs: `docs/help.md`, `research/effects.md`, `research/ui-inventory.md`, `research/right-click-menus.md` and `research/picture-look.md`.

## Decisions

- The look and defaults are from `research/ui-inventory.md`, section 5. The file format is from `research/project-format.md` (T18, R13) and `research/picture-look.md`.
- The rest is ours, as the original's rules are not known. See `research/effects.md`, section 10.

## What failed

- "Processing image..." showed under the box that waits for the system's file window. It no longer does.

## The look check

- Headless pictures of the window, with and without Preview, and of the page after OK were written to `target/tmp/eraser-shots` and looked at.

## Not verified

- Brush feel, ranges and Preview against the original. This is clean-room, so they are not known.
- A scrapbook with our eraser was not opened in the original.
- The system file window for Save and Load was not opened. The tests answer in its place.
- Not tried by hand in a real window, nor its speed on a very large photo.
- Windows and Mac not run.
