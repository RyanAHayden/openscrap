# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next
- [ ] **R1** Install the Scrapbook MAX! 2 trial (context/installer/scrapbook-max-trial.exe) under Wine and map what it installs: program files, content folders (papers, embellishments, fonts, templates, layouts), file extensions and counts, registry keys, where it saves projects. Write research/install-layout.md; file follow-up tasks. Check: the trial starts under Wine and a new project can be saved. | files: research/install-layout.md | after: T1
- [ ] **T1** (follow-up, critical) Scaffold the Cargo crate so the gate passes: Cargo.toml (package openscrap, edition 2024), src/main.rs, src/lib.rs, one smoke test in tests/smoke.rs. The gate `cargo test --workspace` fails on main now because there is no Cargo.toml; every other task waits on this one. Check: cargo test --workspace passes. | files: Cargo.toml, Cargo.lock, src/main.rs, src/lib.rs, tests/smoke.rs
