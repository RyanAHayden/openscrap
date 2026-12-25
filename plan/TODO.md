# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next

### Follow-ups

- [ ] **B5** (follow-up, normal) Journal text on the crafty template's page 1 is drawn about 22 page pixels (200 ppi) lower than the running original draws it (T26 found it comparing a 100% screenshot, context/screenshots/t26/ribbon-100.png, page pixel = screenshot pixel + (823, 1061)); columns match. Find the original's first-baseline rule and fix the page renderer. Check: cargo test --test page_render_journal renders the crafty page at 200 ppi and finds the journal text's black ink within 3 px of the screenshot's. | files: src/page_render/text.rs, tests/page_render_journal.rs
- [ ] **T28** (follow-up, low) Run the check B3 (Paper scrap drawn stretched instead of tiled: the original tiles a paper scrap's picture at its own pixel size across the scrap (T18: a 100x100 brick-001.jpg on an about 800x800 scrap shows about 16…) skipped: Tiles compared side by side with the original's paper scrap on a turned scrap. Check: Tiles compared side by side with the original's paper scrap on a turned scrap | files: src/page_render/pictures.rs, tests/page_render_tiles.rs | after: B3
- [ ] **B4** (follow-up, low) Ribbon text starts at the path's first point in the original (crafty ribbon ink at page x 1446, path starts 1439); ours centres the words on the path (1482). Start at the first point; check on crafty at 200 ppi vs context/screenshots/f24/crafty-48.png (ink 1446-2194). See research/project-format.md 'What Font Height means' — also check what R20 skipped: Save As Image of the original at full size | files: src/page_render/ribbon.rs, tests/page_render_text.rs
- [ ] **T30** (follow-up, low) Measure the empty-frame prompt in the running original in a frame bigger than the crafty template's (e.g. 1500 px square) and in a turned frame, as T27 did for smaller frames (copy the crafty .sbm with only the frame corner points changed, open under Wine, 100% zoom; recipe in research/empty-frame-prompt.md). T27's rule is a 4:3 box fitted in the frame, so a bigger frame gives a bigger prompt: confirm or fix empty_frame_prompt_scale. Check: cargo test --test page_render_frames compares our prompt with the measured ink boxes for the new frames within 3 px. | files: src/page_render/frames.rs, tests/page_render_frames.rs
- [ ] **T31** (follow-up, low) Run the check F26 (Page renderer applies a picture's flips, shape and eraser, as the original draws them (T18 found openscrap draws the whole unflipped photo)) skipped: A shaped paper scrap and a shaped embellishment compared with the original. Check: A shaped paper scrap and a shaped embellishment compared with the original | files: src/page_render/pictures.rs, tests/page_render_masks.rs | after: F26
### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
