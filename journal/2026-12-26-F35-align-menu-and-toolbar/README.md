# F35: align menu and toolbar

The Align menu and the Align toolbar now work. Eleven commands align, distribute and make objects the same size, going by the dominant object or the page. To Page is a switch that makes them go by the page. The rules the original follows are in `research/align.md`.

## What was built

- Files:
  - `src/editor/align.rs`: align, distribute, make same, and `Editor::align_to_page` (new file).
  - `src/page_render/ink.rs`: `text_ink`, the box round a text's letters. It is read back from the same drawing the page uses.
  - `src/app/align.rs`: the align commands are lit when they should be.
  - `src/app/menus.rs` and `src/app/toolbars.rs`: a ticked command with an icon shows the icon in the blue box. A switch button stays boxed.
  - `src/project_model.rs`: a ribbon curve whose shape changed is now saved. Before, only its box was saved.
- Tests:
  - `tests/editor_align.rs` (14 tests).
  - "To Page" added to the lit list in `tests/app_menus.rs`.
- `GLOSSARY.md`: "To Page".

## Decisions

- A distribute that moves nothing makes no Undo step. The original makes an empty one.
- The vertical oddity in the original is not copied. Gaps come out even.
- Make Same Width and Height never shrink an object under the editor's smallest side.
- Aligning goes by the letters our renderer draws, so what you see lines up.
- Group members are still separate items in the editor. So each member is aligned alone, and a group's layout can break. The original aligns the group's box. Left to F33.
- The editor has no pins yet, so a pinned object from a project is moved and resized. The original leaves it. Left to F33.

## How it was measured

See `research/align.md`. The original's results came from saved `.sbm` files, read at 0.01 page pixel.

## What failed

- One batch had every object selected. The deselecting click landed on the status bar. The dominant object was then the first one clicked, not the last. The numbers are kept and read that way.
- The machine's Rust has no rustfmt. B8's private toolchain in `target/rustup` was used.

## Not verified

- Windows. Only Wine was used.
- Real pictures, papers and embellishments. Only empty frames were measured.
- Objects with a shadow or an outline.
- Locked objects.
- Pinned objects in Distribute and in To Page.
- Whether To Page survives switching pages, or opening another project.
- Ties in the sort order.
- The toolbar button's chevron.
- Our real window. Only egui_kittest drove it.
- A project saved by openscrap after an align was not reopened in the original.
