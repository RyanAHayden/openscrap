# F12: Page editor resize and rotate handles, undo and redo

Result: done. `cargo test --test editor_handles` passes (12 tests). `tests/editor` (8) still passes,
including the headless screenshot.

- Handles on the selected item in `src/editor.rs`:
  - 8 resize handles: 4 corners and 4 side middles.
  - A rotate handle: a white circle 18 points out from the top-right corner, along the diagonal, joined to
    the corner by a line.
- Resizing works in the item's own turned frame.
  - A corner handle resizes from the opposite corner. A side handle resizes from the opposite side.
  - So a turned item keeps its turn and its fixed corner.
  - The smallest side is 0.05 inch.
- Aspect rule (`keeps_aspect`), from `research/ui-inventory.md` section 6 (the original's help):
  - Corner handles keep the aspect for photos, embellishments and papers.
  - Side handles do not.
  - Text keeps the aspect on neither.
  - Shift flips the rule.
- Rotate handle (`rotated`): turns the item about its centre by the angle the pointer sweeps round it.
- Undo and redo:
  - Ctrl+Z undoes. Ctrl+Y or Ctrl+Shift+Z redoes, as in the original's Edit menu.
  - History is whole-page snapshots, one per finished drag that changed the page. A click with no change adds
    nothing.
  - At most 10 levels (`UNDO_LEVELS`), the original's default per `research/ui-inventory.md`.
  - A new change clears Redo.
  - Public API: `Editor::undo`, `redo`, `can_undo`, `can_redo`, `remember`, `place`, `handles`, `handle_at`.
- Test `tests/editor_handles`: drives the handles through egui_kittest and undoes back to the start page.
- What failed first:
  - "a click without a drag leaves nothing to undo" failed. A zero-length drag on a turned photo's corner
    handle changed the placement by rounding.
  - Grabbing a handle a few points off its centre made the item jump to the pointer.
  - Fixed: the handle follows the pointer by the grab offset. A pointer back at its start point puts the item
    back exactly as it was.
  - Added a test for the off-centre grab.
- Looked at `target/tmp/editor-shots/extra-beside-selected.png`: 8 square handles and the rotate circle round
  the selected photo. The extra's badge is clear of them.

## Not verified

- The rotate handle's place and look. The original's help says only "curved arrow on a corner circle". Not
  compared with the original's screen, because the original under Wine is not running yet and this task did
  not run it.
- Handle sizes, hit reach and cursor shapes against the original. Same reason: not compared.
- Whether the original's undo also covers selection changes, and its exact level count from Preferences. Taken
  from `research/ui-inventory.md` (R1), not rechecked.
- Snapping to the page edge while resizing. Not done; not in the task.
- Undo by menu or toolbar button. No menu exists in the editor yet, so it is keyboard only.
