# C2: split src/page_render.rs by area

Moved the 1027-line file into `src/page_render/` submodules, no behaviour change:

- `pictures.rs`: Images, reading, stretch/tile/flip/mask drawing (B3, F26 areas; T28, T31)
- `fonts.rs`: TextLayouts, font files and folders
- `text.rs`: drawing a text item, journal text (B5)
- `ribbon.rs`: ribbon curve and letters along it (B4)
- `frames.rs`: empty frame fill and prompt (T26/T27; T30)
- `gpu.rs`: Gpu, texture, readback
- `page_render.rs`: scene, scene_with, pixel_size, render_page; re-exports every public item, so paths
  like `openscrap::page_render::Images` are unchanged.

Tests were already split per area (`tests/page_render_*.rs`), so none moved.
Narrowed the open tasks' files with `plan edit`: B5, T28, B4, T30, T31.

Tried: `cargo fmt` also reformatted four unrelated files; reverted them.
`cargo build` has no warnings; `cargo test --workspace` passes.

## Not verified

none
