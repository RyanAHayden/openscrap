# DONE — the archive (`agent-runner plan tick <ID>` puts them here)

### Next
- [x] **T1** (follow-up, critical) Scaffold the Cargo crate so the gate passes: Cargo.toml (package openscrap, edition 2024), src/main.rs, src/lib.rs, one smoke test in tests/smoke.rs. The gate `cargo test --workspace` fails on main now because there is no Cargo.toml; every other task waits on this one. Check: cargo test --workspace passes. | files: Cargo.toml, Cargo.lock, src/main.rs, src/lib.rs, tests/smoke.rs
- [x] **F1** Page model in Rust: Page (size, background paper) with layers of Photo, Paper, Embellishment and Text items (position, size, rotation, z-order), add/remove/reorder/move ops. Pure data, no GUI. Check: tests/model.rs covers reorder and move. | files: src/model.rs, src/lib.rs, tests/model.rs | after: T1
- [x] **R5** Pick the Rust GUI stack for a page editor (canvas with layered photos, papers, embellishments and rotated text; drag, resize, rotate; undo; export to PNG/JPEG/PDF): compare egui, iced, slint, and a wgpu/vello canvas, with a tiny prototype per finalist. Write research/gui-stack.md with a recommendation; it needs the person's pick. Check: each prototype builds and draws a rotated image. | files: research/gui-stack.md | after: T1

### Follow-ups
- [x] **T4** (follow-up, low) Run the check R5 (Pick the Rust GUI stack for a page editor: compare egui, iced, slint, and a wgpu/vello canvas, with a tiny prototype per finalist) skipped: interaction, text, PDF export, egui+vello texture, slint GPU renderers not prototyped. Check: interaction, text, PDF export, egui+vello texture, slint GPU renderers not prototyped | files: research/gui-stack.md | after: R5
