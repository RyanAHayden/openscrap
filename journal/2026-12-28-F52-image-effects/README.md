# F52: Effects menu and the Image Effects window

The Effects menu, and the Image Effects window that Effects > Advanced... opens. Rules are in `research/effects.md`, section 8 for what we decided.

## What

- Effects works on the selected photo or embellishment. When several are selected, it works on the last one selected.
- Greyed for a text, a paper scrap, an empty photo frame and a locked object.
- Flip Horizontal and Flip Vertical mirror the picture.
- Adjust Color opens Properties on its Advanced tab. Grayscale and Sepia are color settings.
- Remove Scratches, Blur, Sharpen, Crackle, Emboss, Gauze, Mosaic, Oil Painting, Solarize and Watercolor each make a new picture file. The original file stays.
- Advanced... opens Image Effects: 31 effects, Apply, Undo, Default, OK and Cancel. OK is one Undo step.
- Settings are remembered on Apply, in a file `effects` beside the settings file.
- Red Eye Removal and Eraser are not built.

## Code

- `src/app/image_effects.rs`: the Image Effects window, and the menu's one-effect commands.
- `src/app/image_effects/table.rs`: the 31 effects, with their settings, limits and defaults.
- `src/app/image_effects/job.rs`: work done on a thread of its own, so the window never waits.
- `src/app/image_effects/kept.rs`: the settings kept from one use to the next.
- `src/editor/picture_effects.rs`: the flips, Grayscale and Sepia, and the new picture file an effect makes.
- `tests/app_effects.rs`: the tests of the menu and the window.

## Touched files

- `src/app/effects.rs`: the Effects menu's commands.
- `src/app.rs`, `src/app/save.rs`, `src/app/picture_properties.rs`, `src/app/shadow_settings.rs`, `src/editor.rs` and `src/editor/pictures.rs`: hooks and shared helpers.
- Docs: `docs/help.md`, `research/effects.md`, `research/ui-inventory.md` and `research/right-click-menus.md`.

## What failed

- Test rows out of the list's view had to be scrolled to first.
- A start error's message was not drawn until the next event. Fixed with a repaint.
- The resize corner moved twice as far, because a frame can be laid out twice. Fixed by going by the pointer's place.
- Sepia's hue as 37/360 was one rounding step off the original's written value. The value is written out as the original has it.

## The look check

- Headless pictures were written to `target/tmp/image-effects-shots` and looked at.
- They were not compared with the original (clean-room rule).

## Spec review

- Undo dropped the starting picture once the pictures took more than 512 MB. Fixed: the starting picture is always kept.
- Adjust color, and so the menu's Grayscale and Sepia, is worked out while the page is drawn, on the window's thread. The page renderer did that before this task. Filed as a follow-up.
- F1 opens one topic, not one per effect. Left so on purpose (`research/effects.md`, section 8).

## Not verified

- How the original combines a flip with a crop.
- What counts as see-through in the original.
- The layout against the original.
- Not tried by hand in a real window.
- How long the effects take on a large photo inside the app.
- Windows and Mac not run.
- Undo past the 512 MB limit: read, not run. No test makes pictures that large.
