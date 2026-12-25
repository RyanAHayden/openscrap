# F1: Page model

- `src/model.rs`: `Page` (size, background `Paper`, items bottom to top), `Item` (id, kind, `Placement`),
  `ItemKind` (Photo, Paper, Embellishment, Text), `Placement` (x, y, size, rotation).
- Each item is one layer; the order of `Page::items()` is the z-order (index 0 at the bottom).
- Ops: `add` (on top, new id), `remove`, `bring_forward`, `send_backward`, `bring_to_front`, `send_to_back`,
  `set_z_index`, `move_to`, `move_by`, `resize`, `rotate_to`, `rotate_by`. Unknown id gives
  `ModelError::NoSuchItem` and changes nothing.
- Choices the brief left open:
  - Lengths in inches (f64), top-left origin, rotation in degrees clockwise about the centre, kept in 0..360.
  - Ids are per page and never reused, so an undo or a selection never points at the wrong item.
  - Images (photos, embellishments, image papers) are named by path as a `String`; no file is read.
  - Moving off the page is allowed (items can bleed past the edge).
- `tests/model.rs`: 12 tests, covering reorder (one step, to front/back, exact layer, ends, unknown id) and
  move (to, by, off the page, unknown id), plus add/remove, resize and rotate.
- `cargo test --workspace` passes (13 model tests).
- Spec review found that a public `get_mut` let callers change an item's id (breaking unique ids) or set
  rotation without normalising it. Fixed: `get_mut` is private now; `kind_mut` edits only what an item shows.
- The review also flagged extras beyond "add/remove/reorder/move": `resize` and `rotate_*`, text font and
  colour, `Rgba`. Kept: the brief gives items a size and rotation, and text and solid papers need them.
- A NaN or infinite position or rotation is not rejected yet.

## Not verified

- Units, origin and rotation direction were not checked against the original: there are no research notes on
  its file format yet (no `research/` folder), so they may change when the save-file format is worked out.
- Whether the original keeps the background paper as a separate field or as the bottom layer: not checked, same
  reason.
