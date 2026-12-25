# C1: split src/editor.rs by area

Moved the page editor's code into four files under `src/editor/`, with no behaviour change:

- `geometry.rs`: turned frames, hit test, `Handle`, `resized`, `rotated`, `keeps_aspect`, and their constants.
- `pages.rs`: the open project, page switching and the page tabs.
- `render.rs`: the page renderer on the GPU (`PageView`, `attach_gpu`, `paint_page_texture`).
- `input.rs`: keys, pointer and the drag in progress (`Gesture`).

`src/editor.rs` keeps the `Editor` struct, undo and redo, outlines, `ui`, drawing helpers and `run`. The
public names are re-exported from `editor`, so tests and `main.rs` are unchanged. The file has no inline tests;
its tests are in `tests/editor*.rs`.

Narrowed the open tasks' files with `plan edit`: F18 (input.rs, add.rs, tests/editor.rs), F17 (render.rs and
editor.rs), T21 (geometry.rs, input.rs, editor.rs), T22 (pages.rs, main.rs).

Tried: `cargo fmt` also reformatted three unrelated files; I restored them.

## Not verified

- The window itself (drawing, dragging) was not run: no display check. Only the build and the test gate show nothing changed.
