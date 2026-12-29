# C14: split src/editor/render.rs by area

The split is on main, merged on 2026-12-29 as c8b2d96. This later session changed no code.

No behaviour change. Code moved, so open tasks stop waiting on one big file.

## What changed

- src/editor/render.rs keeps the renderer state (PageView), attach_gpu, on_gpu, graphics_device, draw_as, page_loads and forget_drawn_page.
- src/editor/render/page_picture.rs holds PageDrawer, page_picture, picture_of, page_drawer and page_on_screen.
- src/editor/render/scene.rs holds PageScene and the new method refresh_scene. refresh_scene was cut out of paint_page_texture unchanged.
- src/editor/render/screen.rs holds paint_page_texture and seen.
- paint_page_texture is now pub(in crate::editor). That is the same reach it had before.

## Plan fixes

- The earlier session's plan edits did not rewrite the old tasks.
- Main ended up with five copies that named the split files: B56 (copy of B45), B57 (copy of B44), B58 (copy of B46), B59 (copy of B44d1) and F101 (copy of F96).
- The originals still named src/editor/render.rs.
- This session ran `plan edit --files` on the originals and dropped the five copies.

## New file lists

Short names are under src/editor/render/.

- B45: screen.rs.
- B46: scene.rs.
- F96: scene.rs and screen.rs.
- B44: scene.rs and screen.rs.
- B44d1: render.rs, scene.rs and screen.rs.
- B55: page_picture.rs.
- Other non-render files on those tasks are unchanged.
- F96 and B45 both still touch screen.rs and src/page_render.rs, so those two still take turns.

## Tests

- src/editor/render.rs had no tests of its own, so no test moved.
- Nothing under research/ or docs mentions render.rs.
- The earlier session's `cargo test --workspace` result was not recorded. The tested merge c8b2d96 is what ran the gate.
- This session did not rerun tests, as it changed no code.

## Checks run

- `cargo +stable fmt --check` passed.
- `cargo clippy` with `-D warnings` passed.

## Not verified

- The app was not looked at by eye, because the code only moved.
- The five plan copies were matched to their originals by task text. There is no record of how they were made.
