# F54: Red Eye Removal

Effects > Red Eye Removal..., the window that takes away the red that a flash gives eyes. Rules are in `research/effects.md`, section 9.

## What

- Works on the selected photo or embellishment, as the rest of Effects does.
- A dotted selection in the Preview is dragged over the eye, or moved by clicking elsewhere on the picture. A corner resizes it.
- Two settings: Saturation threshold (0-100 %, default 50) and Color range (0-60 degrees, default 15). They go back to the defaults each time the window opens.
- Apply takes the red away inside the selection. Undo takes back the last Apply. Default, OK and Cancel as in Image Effects.
- OK gives a new picture file. The original stays.

## Code

- `src/app/red_eye.rs`: the Red Eye Removal window.
- `src/effects/red_eye.rs`: the change to the picture, with its unit tests.
- `src/app/picture_view.rs`: where a picture is on the screen, for the Preview and the zoomed Selection.
- `tests/app_red_eye.rs`: the tests of the window.

## Touched files

- `src/app/image_effects.rs` and `src/app/image_effects/kept.rs`: some helpers opened to sibling windows.
- `src/app/save.rs`, `src/app.rs`, `src/effects.rs` and `src/app/effects.rs`: hooks.
- Docs: `docs/help.md`, `research/effects.md`, `research/ui-inventory.md` and `research/right-click-menus.md`.

## Decisions

- The rule, ranges and defaults are ours, as the original's are not known. See `research/effects.md`, section 9.

## Spec review

- A very small box could not be dragged from inside, because its corners took every press. Fixed, with a test.
- Stretching the box by its corners was not in the task. Kept: with one fixed size, the box would not fit eyes in small and large photos.

## Not verified

- The original's ranges, defaults and result. This is clean-room, so they are not known.
- Not tried by hand in a real window.
- Not tried on a real flash photo. The tests use a made face.
- Windows and Mac not run.
