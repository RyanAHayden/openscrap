# DONE — the archive (`agent-runner plan tick <ID>` puts them here)

### Next
- [x] **T1** (follow-up, critical) Scaffold the Cargo crate so the gate passes: Cargo.toml (package openscrap, edition 2024), src/main.rs, src/lib.rs, one smoke test in tests/smoke.rs. The gate `cargo test --workspace` fails on main now because there is no Cargo.toml; every other task waits on this one. Check: cargo test --workspace passes. | files: Cargo.toml, Cargo.lock, src/main.rs, src/lib.rs, tests/smoke.rs
- [x] **F1** Page model in Rust: Page (size, background paper) with layers of Photo, Paper, Embellishment and Text items (position, size, rotation, z-order), add/remove/reorder/move ops. Pure data, no GUI. Check: tests/model.rs covers reorder and move. | files: src/model.rs, src/lib.rs, tests/model.rs | after: T1

### Follow-ups
- [x] **T2** (follow-up, low) GitHub Actions CI: cargo fmt --check, cargo clippy -D warnings, cargo test --workspace on push and PR. Check: workflow passes on a push. | files: .github/workflows/ci.yml | after: T1
