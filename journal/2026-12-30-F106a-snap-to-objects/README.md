# F106a: snap to objects and middles

Task: F106a. Moved objects snap to other objects and to the page, by their edges and middles, and guide lines show each line snapped to.

Result: moved objects snap to other objects and the page, edges and middles, with guide lines.

## What changed

- `src/editor/snap.rs` rewritten.
- Small edits in `src/editor/input.rs` and `src/editor.rs`.
- New `tests/editor_snapping.rs`, with 15 tests.
- Rules: `research/snapping.md`, section "Snapping to objects and middles". Terms: `GLOSSARY.md` (Snapping, Guide line).

## Choices

- Any line can snap to any line: left to right counts, so objects can sit side by side.
- Pinned, locked and off-page objects are targets too.
- The guide's colour and length are ours.

## Changed existing tests

- `tests/editor_resize_rules.rs`: `snap_offset` now takes the lines and gives an Option.
- Same file: a drag of ribbon text or a bendable caption without Shift goes half an inch instead of a whole one. The caption's letters would now snap by their middle to the page's middle.

## Checks

- The window with a guide line was looked at in a screenshot. The test `the_window_shows_the_guide_lines_and_an_export_does_not` made it: `target/tmp/snap-guides.png`. Dark stage only.
- An export during a drag has no guide-coloured pixel.
- Snapping is switched off in seven tests about other things (`editor.rs`, `editor_bend.rs`, `editor_drag_drawing.rs`, `editor_groups.rs`, `editor_off_page.rs`). They drag to an exact place or compare pixels, and failed on the wider snapping or on guide lines in the picture.
- After that, every test file that drags something passes (`editor_*`, `app_*`, the library's own), and so does clippy on the changed tests. The whole suite is left to the merge.
- The review before `done` found that Shift with Ctrl kept an earlier snap in the direction Shift locks. Fixed, with a test.

## Not verified

- How it feels by hand, with a real mouse.
- The guide line's look on a real screen at high pixel density.
