# DONE — the archive (`agent-runner plan tick <ID>` puts them here)

### Next
- [x] **T1** (follow-up, critical) Scaffold the Cargo crate so the gate passes: Cargo.toml (package openscrap, edition 2024), src/main.rs, src/lib.rs, one smoke test in tests/smoke.rs. The gate `cargo test --workspace` fails on main now because there is no Cargo.toml; every other task waits on this one. Check: cargo test --workspace passes. | files: Cargo.toml, Cargo.lock, src/main.rs, src/lib.rs, tests/smoke.rs
