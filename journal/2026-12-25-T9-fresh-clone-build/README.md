# T9: build on a brand-new clone

D1 skipped this check. I ran it now, so the README's build and test steps are tested from a clean clone.

## What I did
- Cloned main (commit 11b122b) with `git clone --branch main` into a scratch folder.
  - No `context/` folder and no `target/` in the clone.
- Toolchain: rustc 1.99.0, cargo 1.99.0 (stable; the crate is edition 2024).
- `cargo build` from an empty target dir: succeeded, all dependencies compiled.
- `cargo test --workspace`: every test binary ok, 0 failed, 0 ignored (about 118 tests).
  - So the tests do not need `context/` or the original install.
- `cargo run -- --find-install` as the README gives it:
  - With no `OPENSCRAP_INSTALL`: prints "Scrapbook MAX! 2 not found; set OPENSCRAP_INSTALL to its folder", lists the folders it looked in, exits 1. Matches the README.
  - With `OPENSCRAP_INSTALL` set to the Wine prefix with the full install: finds the install folder and lists the content folders (Backgrounds 13, Embellishments 47, Paper Scraps 286, Shapes 120, Photos 10, Music 3, Templates 3 files).

## Result
- Every step in the README worked as written. No README change needed.
- Nothing failed along the way.

## Not verified
- Fetching dependencies from crates.io with an empty cargo cache. This machine's `~/.cargo` registry cache already held the crates, so only compiling from scratch was tested.
- Building on Windows or macOS. Only Linux here.
- Older Rust toolchains. The README says "recent stable"; no minimum version was tested.
