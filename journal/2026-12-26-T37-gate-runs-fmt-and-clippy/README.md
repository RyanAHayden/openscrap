# T37: the merge gate also checks formatting and clippy

The merge gate now runs the same fmt and clippy checks as CI, after the tests. A badly formatted line or a clippy warning now fails the gate.

## What I did

- Changed `test` in runner.toml to three steps:
  - `cargo test --workspace`
  - `~/.cargo/bin/cargo +stable fmt --all --check`
  - `~/.cargo/bin/cargo +stable clippy --workspace --all-targets --all-features -- -D warnings`
- Installed the `stable` toolchain (1.101.0, 2026-12-22) with rustfmt and clippy on the run machine. The default toolchain (1.99.1) is unchanged.
- Added docs/SETUP.md. It says how to install and refresh the stable toolchain.
- Corrected AGENTS.md. Plain `cargo fmt` and `cargo clippy` fail there. Cargo finds rustup's links in ~/.cargo/bin first, and rustup's default 1.99.1 has neither tool.

## How I checked

I ran the exact `test` string from runner.toml through the shell in the worktree.

- Clean tree: exit 0. 372 tests passed. fmt and clippy were clean.
- Badly formatted line in src/lib.rs, committed on a local scratch branch: exit 1 at the format check, after the tests passed.
- Needless `return` in src/lib.rs (clippy needless_return): failed at clippy, after tests and format passed. This was an uncommitted edit on task/T37.
- I undid both edits.

## What went wrong

- Switching the worktree from task/T37 to a scratch branch made the runner think T37 had finished. It merged commit 0f22742 to main at 04:56, ticked T37, and filed T37a, "the rest".
- That commit had passed the full gate on the clean tree. But it merged before my journal and clippy checks were done.
- I recreated task/T37 from main for the journal and the clippy check.
- T37a has nothing left to do.
- Rule: in a slot's worktree, never leave the task branch while it has commits. Try bad code as an uncommitted edit.

## Decisions

- Tests still run on the system's cargo (1.100.1), not `+stable`. The task asked only to add the two checks. `build` also uses the system's cargo. CI runs tests on stable.
- The gate does not run `rustup update`, so a merge never needs the network. Refreshing is a manual step in docs/SETUP.md.
- Clippy adds about 25 seconds the first time in a worktree. After that it takes under a second when nothing changed.

## Not verified

- The clippy failure on a scratch branch, as the task worded it. I did it as an uncommitted edit on task/T37, with the same command and the same result.
- The runner's own merge refusing a bad branch. I ran only its gate command, by hand.
- That a future `rustup update stable` keeps both components. Not run, since stable is already the newest.
