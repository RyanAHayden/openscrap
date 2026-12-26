# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next

### Follow-ups

- [ ] **B6** (follow-up, normal) Undo and Redo on the page shown should select the item they put back, as the original does (checked on Windows in T33: a frame moved, the stage clicked so nothing is selected, Ctrl+Z puts the frame back and selects it; Ctrl+Y after another deselect moves it again and selects it; see research/page-tabs.md, Selection across pages). openscrap now leaves the selection as it was on the page shown (note_restored in src/editor/pages.rs returns early for the current page). Check: a test in tests/editor_open.rs that moves an item, deselects, undoes and expects the item selected, and the same for redo; cargo test --workspace passes. (still broken after F19: first say why F19's check ("cargo test --test editor_open (a test that moves on page 1, switches to page 2, undoes, and finds page 1 restored and page 2 shown).") missed it) | files: src/editor/pages.rs, src/editor.rs, tests/editor_open.rs
### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
