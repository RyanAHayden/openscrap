# T2 GitHub Actions CI

## What I did

- Added `.github/workflows/ci.yml`: on every push and pull request, one Ubuntu job runs
  `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and
  `cargo test --workspace` (stable toolchain, `Swatinem/rust-cache`, read-only token, older runs on the
  same ref are cancelled).
- `cargo fmt --check` failed on main: F1's code was written in rustfmt's `use_small_heuristics = "Max"`
  style (13 diffs with the default). Added `rustfmt.toml` with that one setting, which matches the code
  as written; only one call in `tests/model.rs` then needed `cargo fmt` (2+/4- lines). Chose this over
  reformatting all of F1's code to the default, to keep the diff small.
- Spec review: dropped a job-wide `RUSTFLAGS=-D warnings` (it made the tests fail on warnings too,
  which was not asked). Kept `rustfmt.toml` and the one-line reformat: without them `cargo fmt --check`
  fails and the workflow cannot pass.
- Ran all three commands locally: all pass. Parsed the workflow YAML: valid.

## What failed

- `git push` of the branch to watch the run before `done` is refused by the runner's git fence;
  `done` pushes `task/T2`, which triggers the workflow.

## Not verified

- The workflow passing on GitHub: it first runs when `done` pushes `task/T2`. I watch it with
  `gh run watch` after `done`; the result is in the task's finish line. No `actionlint`/`act` on this
  machine to check it offline.
