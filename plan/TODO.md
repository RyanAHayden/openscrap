# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next

### Follow-ups

- [ ] **T28** (follow-up, low) Run the check B3 (Paper scrap drawn stretched instead of tiled: the original tiles a paper scrap's picture at its own pixel size across the scrap (T18: a 100x100 brick-001.jpg on an about 800x800 scrap shows about 16…) skipped: Tiles compared side by side with the original's paper scrap on a turned scrap. Check: Tiles compared side by side with the original's paper scrap on a turned scrap | files: src/page_render/pictures.rs, tests/page_render_tiles.rs | after: B3
- [ ] **T30** (follow-up, low) Measure the empty-frame prompt in the running original in a frame bigger than the crafty template's (e.g. 1500 px square) and in a turned frame, as T27 did for smaller frames (copy the crafty .sbm with only the frame corner points changed, open under Wine, 100% zoom; recipe in research/empty-frame-prompt.md). T27's rule is a 4:3 box fitted in the frame, so a bigger frame gives a bigger prompt: confirm or fix empty_frame_prompt_scale. Check: cargo test --test page_render_frames compares our prompt with the measured ink boxes for the new frames within 3 px. | files: src/page_render/frames.rs, tests/page_render_frames.rs
- [ ] **T31** (follow-up, low) Run the check F26 (Page renderer applies a picture's flips, shape and eraser, as the original draws them (T18 found openscrap draws the whole unflipped photo)) skipped: A shaped paper scrap and a shaped embellishment compared with the original. Check: A shaped paper scrap and a shaped embellishment compared with the original | files: src/page_render/pictures.rs, tests/page_render_masks.rs | after: F26
- [ ] **T32** (follow-up, low) Run the check B4 (Ribbon text starts at the path's first point in the original (crafty ribbon ink at page x 1446, path starts 1439); ours centres the words on the path (1482)) skipped: Save As Image of the original at full size, to compare with our render (needs the original's export dialog driven under Wine; T26's 100% zoom screenshot stands in). Check: Save As Image of the original at full size, to compare with our render (needs the original's export dialog driven under Wine; T26's 100% zoom screenshot stands in) | files: src/page_render/ribbon.rs, tests/page_render_text.rs | after: B4
### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
