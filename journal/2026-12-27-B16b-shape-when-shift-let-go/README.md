# B16b: a resize keeps the shape it had when Shift was let go

When Shift is let go in the middle of a resize, a photo's corner keeps the aspect it had at that moment. Journal text's right side keeps the height it had then. Before, both went back to the shape at the start of the drag.

## What

- Code: `src/editor/input.rs`. The drag remembers whether Shift was held last frame. When Shift is let go, the resize goes on from the item's shape now.
- Code: a small rule `shape_when_shift_let_go` in `src/editor/geometry.rs`.
- Notes: `research/snapping.md`, under "openscrap".
- Tests in `tests/editor_resize_rules.rs`. They drive the real app in a headless window with pointer and key events:
  - `a_photos_corner_keeps_the_aspect_it_had_when_shift_was_let_go`: the measured 600x400 drag, plus the top left corner.
  - `a_side_keeps_the_other_measure_it_had_when_shift_was_let_go`: the right, left and top sides of journal text and a photo.
- Both tests also check that one Undo takes it all back.
- All 21 tests in `tests/editor_resize_rules.rs` pass after the fix.

## Before the fix

- On main's code, reproduced: yes.
- Both new tests failed on main.
- The photo came out 837x558, not 837x479 as measured.
- Journal text, 4 x 2 in, right side dragged 1 in with Shift let go halfway. It came out 5 x 2, not 5 x 2.25.
- The side test stopped at that first case. The left, top and photo side cases were not seen failing separately.

## Decisions

- Where the research was silent, these follow the same rule:
  - Journal text's other sides.
  - A photo's sides.
  - Embellishments and papers.
- Unchanged:
  - Captions.
  - Ribbon text.
  - Groups.
- A caption's side, with Shift pressed only after the button, still goes back to its starting height.

## Not verified

- The original was not run (clean-room rule). The numbers come from `research/snapping.md`.
- The measured journal text drag (200 to 223.2) was not repeated with its exact numbers. Its width and drag distance are not in the notes, so a 4 x 2 in box was used.
- Bottom side, turned items, embellishments and papers have no Shift-let-go test of their own. They use the same code path.
- Not tried by hand in a real window.
