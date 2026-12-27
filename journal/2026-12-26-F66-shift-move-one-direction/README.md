# F66: shift move keeps one direction

Holding Shift while moving keeps the move sideways or up and down. This works for one object and for several.

## What was built

- Files:
  - `src/editor/input.rs`: a move remembers its direction.
  - `tests/editor_move_line.rs`: 4 tests. One object. Several objects. The direction stays. Only the part with Shift is straight.

## Decisions

- The direction is picked by the first step with Shift held. It is kept until Shift is let go. The original does that, measured. The rules are in `research/ui-inventory.md`, "Selecting several objects". It is not re-picked from the total distance.
- Shift held before the button goes down on a single selected object moves it in openscrap. In the original it stayed put. The task asked for Shift drags of one object, and it is more useful.

## How the original was measured

- Original 2.0.7 under Wine. Positions were read from its saved file after each drag.
- Scripts are git-ignored in `context/screenshots/f32/`. The Wine prefix copy is `context/wine-f32`, shared with F32.

## What failed

- The first tries held Shift before the button went down. Nothing moved. That looked like a failed test.

## Not verified

- Several objects with Shift in the original were not measured again by F66. F31 saw it.
- The original on Windows.
- Our real window. Only egui_kittest drove it.
