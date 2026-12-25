# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next

### Follow-ups

- [ ] **B6** (follow-up, normal) Undo and Redo on the page shown should select the item they put back, as the original does (checked on Windows in T33: a frame moved, the stage clicked so nothing is selected, Ctrl+Z puts the frame back and selects it; Ctrl+Y after another deselect moves it again and selects it; see research/page-tabs.md, Selection across pages). openscrap now leaves the selection as it was on the page shown (note_restored in src/editor/pages.rs returns early for the current page). Check: a test in tests/editor_open.rs that moves an item, deselects, undoes and expects the item selected, and the same for redo; cargo test --workspace passes. (still broken after F19: first say why F19's check ("cargo test --test editor_open (a test that moves on page 1, switches to page 2, undoes, and finds page 1 restored and page 2 shown).") missed it) | files: src/editor/pages.rs, src/editor.rs, tests/editor_open.rs
- [ ] **B7** (follow-up, normal) On a turned item the original gives three of the four side-middle handles a rotate zone instead of a resize: a half disc about 16 screen px in radius on the outer side, covering the handle itself (on a 1038x519 frame turned 30 degrees clockwise: left, top and bottom middles; the right middle stays a resize, NW-SE). Seen at 25% and 50% zoom on Windows in T33; not seen on upright items (T21). openscrap's handle_under has no such zone. First find the rule that picks the three handles (try other turn angles, e.g. 10, 45, 60, 90, 120 degrees, on T30's turnedbare.sbm in the original under Wine or on the windows-vm container, scanning pointers as in context/screenshots/t33/drv.py), then match it. Details in research/ui-inventory.md, On a turned item, and at 25% and 50% [seen T33, Windows]. Check: a test in tests/editor_handles.rs for the measured cases; cargo test --workspace passes. | files: src/editor/geometry.rs, tests/editor_handles.rs
### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
