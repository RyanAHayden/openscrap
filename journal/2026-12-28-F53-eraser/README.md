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

## Second session: the tick, and two fixes

- F53's work landed on main on 2026-12-28 at 04:20 (commit d2d5bf1, plus its merge).
- The task stayed open, recorded as "merged, part". The first session did F53 and F54 together, and no tick for F53 was in what landed.
- Why the tick was missed is not known.
- This session read the window, the brush, `write_look` and the tests against the task and `research/ui-inventory.md`, section 5. No asked-for part was missing.
- Its pictures `preview.png` and `page.png` were looked at again. They are right.
- Timed on a made 8000 x 6000 photo (48 megapixels), release build, headless, with a temporary test that is not committed.
  - A move of the brush took 68 ms at 50 px and 76 ms at 500 px: the mask and the stroke were copied whole for every frame.
  - Fixed in `src/app/eraser.rs`: the stroke is shared and the kept copy of the window goes before drawing. Now 1.2 ms and 9 ms.
  - Opening takes about 0.4 s.
- Driven in the real window (release build, private headless sway, GTK file window, set up as in the T51 journal, mouse by `research/gui-stack/vpointer`).
  - Save opened in Pictures with eraser.png and wrote an 8000 x 6000 8-bit grey PNG.
  - After Reset, Load brought the same stroke back.
- Bug seen there: when the last move and the button going up came in one frame, the end of the stroke was lost.
  - By the code, a click that went down and up in one frame would have erased nothing (not tried before the fix).
  - Fixed, and the same stroke and a click were looked at again in the real window.
  - New test in `tests/app_eraser.rs`: `a_quick_stroke_goes_to_its_end_and_a_quick_click_erases`. It was not run against the old code.
- `cargo test --test app_eraser`: 8 of 8 pass.
- Failed on the way: `done` first refused, as the large photo and the file window were given as skipped checks. Trying them found both faults.
  - The file fence refuses files written to the scratch folder, so the setup was in `target/tmp/real`.

## Not verified

- Brush feel, ranges and Preview against the original. This is clean-room, so they are not known.
- A scrapbook with our eraser was not opened in the original.
- The KDE, Windows and macOS file windows were not opened.
- No person has drawn with it by hand.
- Cancel and overwriting in the real file window were not tried for the Eraser (the test covers Cancel with a stand-in).
- Windows and Mac not run.
