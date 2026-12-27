# Agent notes

openscrap: a Rust remake of Scrapbook MAX! 2 (Windows digital scrapbooking app by Bluegrass Publishing),
reverse engineered from the original and then improved. Same features and file formats first, then better.

## Non-negotiable

- **The original's files never enter git.** Installer, installed program, its content (papers,
  embellishments, fonts, templates), decompiles, dumps and screenshots of it live in git-ignored `context/`.
  About to `git add` something under `context/`? Stop. Where openscrap needs the original's content, it reads
  it at runtime from the user's own install.
- **No decompiled code in the source.** Read the decompile, understand it, write our own Rust. No `FUN_…`,
  `DAT_…` or bare addresses in shipped code: those go in `research/` notes only.
- **Product key and logins are never written down** (not in git, notes, journals or task text). A task that
  needs the licensed app asks for it through the runner's Needs you.
- **Say what you did not verify.** Every journal entry ends with `## Not verified`: each thing not checked
  against the original, and why, or `none`.

## The original

- Installer: `context/installer/scrapbook-max-trial.exe` (2.0 trial, Setup Factory 8.0, 32-bit; sha256
  `91b56e5a…54b7b6`). The full version unlocks with the user's product key.
- Full installer: `context/installer/full/install-scrapbook-max.exe` (Setup Factory 8, 2.0.7.0, from the user's
  2012 backup); the user's key (likely a serial and an activation code) is in `context/installer/full/Key.txt` (read it
  there; never copy it out). Installed under Wine in `context/wine-full` (`wine install-scrapbook-max.exe /S`); layout and the
  headless-Wine recipe are in `research/install-layout.md`. Activation is not done yet.
- The run lives on rycs (omarchy-corsairai) since 2026-12-26. Wine 11.23 is `~/.local/bin/wine` there (a copy in
  `~/.local/opt/wine`, no system package); no `windows-vm` there. Ghidra is `/usr/bin/ghidra`. Plain
  `cargo fmt` and `cargo clippy` fail there (rustup's default has neither): run `~/.cargo/bin/cargo +stable fmt` or `clippy`.
- Findings go in `research/<topic>.md`: file formats, UI inventory, behaviour notes. Compare against the
  real app: same input project, same output (saved file, exported image).

## Build and layout

- One Cargo crate: `cargo build`, `cargo test --workspace`. Code in `src/`, tests in `tests/`,
  findings in `research/<topic>.md`.
- The gate (`test` in `runner.toml`) is the tests, then CI's format and clippy checks on rustup's stable
  toolchain. Set up or refresh it as `docs/SETUP.md` says; never pin a version, so it moves with CI.
- `context/` is a symlink in task worktrees, shared by all of them: put dumps there, never in git.

## Extras (features beyond the original)

- Anything Scrapbook MAX! 2 never had is an extra: add it to `Extra` in `src/features.rs` (name, short
  description). All are off by default; the user turns one on in the settings file (`extras = a, b`) or with
  `OPENSCRAP_FEATURES=a,b` for testing.
- Every UI element an extra adds is shown only when `Extras::highlight(extra)` returns `Some`, and is drawn
  with that `Highlight` (accent outline and badge), so the user can tell new behaviour from parity. Never pick
  the look yourself.

## How to write replies

- Answer first, in a sentence or two. Short sentences, plain words, bullets over paragraphs.
- Use names the user knows (the task id, the file, the feature as the app's UI calls it).

Tasks: this repo is worked by agent-runner. Use the agent-runner skill (or run `agent-runner guide`): queue work with `agent-runner plan add`, never edit the plan's TODO.md by hand, never merge task/* or wip/* branches. Asked to do something now? Use `agent-runner take "what" --kind K` (a worktree of your own; `--here` brings edits already made along); never edit the main checkout.
