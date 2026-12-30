# F106c: snap while resizing

Task: F106c. Resizing an object now snaps, as moving does since F106a.

Result: a resize snaps its dragged edge or corner to other objects and the page, with guide lines.

## What changed

- `src/editor/snap.rs`: new `ResizeSnapping`, for a resize.
- `src/editor/input.rs`: the resize drag uses it.
- `src/editor/geometry.rs`: one method made visible to the editor.
- New `tests/editor_resize_snapping.rs`, with 14 tests.
- `tests/editor_resize_rules.rs`: the old test that said resizing does not snap now says it does.
- Rules: `research/snapping.md`, section "Snapping while resizing". Terms: `GLOSSARY.md` (Snapping, Guide line).

## Choices

- Texts snap by the frame the handles are on, not by their letters.
- Several objects snap too, by the upright box round them.
- Ties: with the shape kept, the across line wins.
- A line that would make the object smaller than the smallest a resize allows does not snap.

## Failed on the way

- The first tests grabbed a side within 16 points of its middle, which turns the object instead of resizing it.

## Checks

- The new tests, tests/editor_resize_rules.rs and tests/editor_snapping.rs pass.
- So do the library's tests and every `editor_*` and `app_*` test file. One test in tests/editor_groups.rs failed at first: it checks a size measured in the original, and that drag now snaps. Snapping is switched off in it, as F106a did in others.
- Clippy passes on the library and the changed resize tests. The whole suite is left to the merge.
- The review before `done` found nothing missing or wrong.
- The test the_window_shows_the_guide_line_of_a_resize makes a screenshot of a resize with its guide line: `target/tmp/resize-snap-guide.png`.

## Not verified

- How it feels by hand, with a real mouse.
- How the guide line looks on a high pixel density screen.
