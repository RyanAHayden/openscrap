# F31: select several objects

The editor can now select several objects. The Select menu's five items work. Shift and Ctrl clicks, and a rubber band, add to the selection. Several selected objects move, resize and turn together.

## What was built

- Files:
  - `src/editor/selection.rs`: the selection and the ways to select (new file).
  - `src/editor/input.rs`: the drags.
  - `src/editor/geometry.rs`: distance, touches, `resized_together`, `turned_together`.
  - `src/editor.rs`: outlines, the rectangle, Undo steps keep the selection.
  - `src/editor/pages.rs`: each page keeps its whole selection.
  - `src/app/edit.rs`: the five Select commands.
  - `src/app/rulers.rs`: a band per selected object.
  - `src/app.rs`: Tab.
- Tests: `tests/editor_selection.rs` (17 tests). It also writes pictures to `target/tmp/selection-shots`, which were looked at by eye. The list of lit commands in `tests/app_menus.rs` was extended.

## Decisions

- `Editor::selected` stays the dominant object. Setting it to another object selects that one alone; `Editor::select` does so always. Other code and running tasks keep working.
- Tab is taken from egui before any widget is drawn. Not when a text field or an open dialog has focus.
- All, Inverse and Tab are greyed on an empty page. The original was not checked for this.
- The smallest object stops a shrink at the usual smallest side.
- Turning several was built, because the same handles turn several in the original.

## Not built

- Skipping locked objects. The page model has no lock yet.
- The maroon outline of pinned objects. The page model has no pin yet.
- Shift during a move, keeping it to one direction.
- The Edit menu name of an undo step ("Redo object move").

## How the original was measured

- Original 2.0.7 under Wine, at 35% zoom.
- Test page: one page of eight empty frames. One frame turned 30 degrees, one pinned, one locked.
- Each fact came from one or two tries. Screenshots were read by eye. Pointer pictures were read with XFixes.
- Git-ignored, in `context/screenshots/f31/`: `gen.py` makes the page, `do.sh` sends input, `cur.py` reads the pointer, `sel.sbm` is the page.
- Wine prefix copy: `context/wine-f31`.

## What failed

- python-xlib and rustfmt/clippy were not on the machine. Private copies under `target/` were used.
- The first scans had wrong handle coordinates. They were redone.

## Not verified

- The original on Windows. Only Wine was used.
- Whether the original greys All, Inverse and Tab on an empty page.
- Shift+click on a selected object that is not dominant. Only the dominant one was tried.
- Ctrl+drag of a rectangle with nothing selected. Assumed to work as Shift does.
- Text objects and groups in a multi-selection.
- The original's smallest size when shrinking several objects.
- How the box looks while turning several objects.
- The exact dash phase, and the original's slightly blurred two-pixel line.
- Our real window. Only egui_kittest drove it.
