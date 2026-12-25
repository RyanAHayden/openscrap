# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next

### Follow-ups

- [ ] **T30** (follow-up, low) Measure the empty-frame prompt in the running original in a frame bigger than the crafty template's (e.g. 1500 px square) and in a turned frame, as T27 did for smaller frames (copy the crafty .sbm with only the frame corner points changed, open under Wine, 100% zoom; recipe in research/empty-frame-prompt.md). T27's rule is a 4:3 box fitted in the frame, so a bigger frame gives a bigger prompt: confirm or fix empty_frame_prompt_scale. Check: cargo test --test page_render_frames compares our prompt with the measured ink boxes for the new frames within 3 px. | files: src/page_render/frames.rs, tests/page_render_frames.rs
### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
