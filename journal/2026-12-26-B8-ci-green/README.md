# B8: CI goes green

CI on `main` was red. It had three separate problems, and each one hid the next. All three are fixed on `task/B8`. A fourth problem, a small clippy lint, is fixed too.

## What was wrong

- Runs 51899545294 (main, 5e1b9b71) and 51913360789 (F29, later on main) both stopped at `cargo fmt --check`.
  - Five files were not formatted: `src/page_render/text.rs`, `src/sbm.rs`, `tests/features.rs`, `tests/project_saved_by_app.rs`, `tests/sbm_read.rs`.
  - Clippy and the tests never ran, so their problems could not be seen.
- Clippy failed without fontconfig.
  - The old step order installed nothing before clippy.
  - The build of `yeslogic-fontconfig-sys` failed because pkg-config found no fontconfig.
- Clippy also failed on `arc` in `src/app/icons.rs`: `too_many_arguments` (8 of 7).
  - This came with the icons, after the failing run.
- `cargo test` crashed at random.
  - `tests/page_render.rs` died with SIGSEGV on software Vulkan.

## What I changed

- `cargo fmt` over the whole tree. Layout only.
- `.github/workflows/ci.yml`:
  - Installs `libfontconfig-dev`, `mesa-vulkan-drivers` and `libvulkan1` before clippy.
  - Sets `RUST_TEST_THREADS=1` for the test step, so one test runs at a time.
- `src/app/icons.rs`: `arc` takes its two angles as a pair. The drawings use the same numbers.
- Follow-up T37 makes the merge gate check formatting and clippy too.

## How I checked

- I repeated CI's steps in an `ubuntu:26.04` container, with Rust 1.101.0 and no `context/` folder.
  - `--cpus=8 --memory=16g --memory-swap=16g`.
- Before the fix (failing on main): GitHub's runs stop at `cargo fmt --check`, exit 1. In the container, clippy without
  fontconfig exits 101, and `cargo test` exits 101 with the SIGSEGV in `tests/page_render.rs`.
- After the fix:
  - `cargo fmt --check` passes with Rust 1.101.0.
  - Clippy passes in the container.
  - The test step passes with 282 tests ok (this branch combined with main at 185d3eb).
- I checked the combined tree (this branch with main at 185d3eb) with a scratch merge from `git merge-tree`. Nothing was merged.
  - An older main also passed the full suite 3 times out of 3, one test at a time, with 275 tests each run.
- The parallel crash did not happen on this machine: 0 of 40 runs.
  - The crash showed up in the container only, in 3 of 46 parallel runs.
  - One test at a time: 0 of 70 runs crashed.
  - The gdb backtrace put the crash inside `libvulkan.so.1` (the Vulkan loader), while vello builds its shaders.
  - My reading, not proven: the loader walks its list of instances while another test opens or closes one.

## Notes

- Two font tests fail on this machine: `tests/editor.rs` and `tests/text_metrics.rs` (the `*_when_present` ones). They are B9's and already fixed on main. They skip in CI.
- Rust 1.99.1 is this machine's default, and it has no `rustfmt` or `clippy`, though `AGENTS.md` says they are there (T37 corrects that line). I installed Rust 1.101.0 with both inside the worktree's git-ignored `target/rustup`. The machine's own Rust is unchanged.
- The merge gate (`cargo test --workspace`) does not run fmt or clippy. A later task can turn CI red again. That is follow-up T37.
- `gh` on this machine uses an account that cannot see the repo. I read the runs with the RyanAHayden login for single commands. The active account was not switched.
- Pushing the branch early to see real CI is not allowed from a task session. `done` pushes it.

## Not verified

- The real GitHub run for this change. It starts when the branch is pushed.
- That one test at a time removes the crash for good. The evidence is 0 of 70 repeats and the full runs, and the crash was rare.
- The Vulkan loader cause. It is my reading of the backtrace; I did not read the loader's source.
- The merge with main. It was only tried in a scratch merge (185d3eb), not merged.
