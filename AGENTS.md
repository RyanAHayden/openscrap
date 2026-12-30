# Agent notes

openscrap: an open-source digital scrapbooking app, written from scratch in Rust. It is a standalone, clean-room
take on an older Windows program, called "the original". It keeps the original's features (except Movie and
Slideshow publishing) and file formats, then makes them better.

## Non-negotiable

- **Do not name the original program or its maker** in README, docs, app text, release notes, commit messages or
  pull requests. Say "the original", or name the file types (`.sbm`, `.sm2t`). The one exception is a real folder
  or file value that people or the code need, such as where old scrapbooks are.
- **The original's files never enter git.** Installer, installed program, its content (papers,
  embellishments, fonts, templates), decompiles, dumps and screenshots of it live in git-ignored `context/`.
  About to `git add` something under `context/`? Stop. openscrap needs no install. Bundled content under `assets/`
  is made by us, or is CC0, public domain or OFL-style licensed, with its provenance and license recorded. It is
  never copied or traced from the original.
- **No decompiled code in the source.** Write our own Rust from the specs. No `FUN_…`,
  `DAT_…` or bare addresses in shipped code: those go in `research/` notes only.
- **Product key and logins are never written down** (not in git, notes, journals or task text).
- **Say what you did not verify.** Every journal entry ends with `## Not verified`: each thing not checked
  against the spec or by running it, and why, or `none`. No comparison with the original is expected or needed.

## Clean-room

- Build from the specs in `research/<topic>.md`.
- Do not run the original (under Wine or in a Windows VM). Do not decompile it. Do not read the old dumps in `context/`.
- Where `research/` is silent, decide, and write the decision down in `research/`. New findings go there too.
- Older `research/` notes that mention Wine or the install are history, not a requirement.

## Build and layout

- One Cargo crate: `cargo build`, `cargo test --workspace`. Code in `src/`, tests in `tests/`,
  findings in `research/<topic>.md`.
- The gate (`test` in `runner.toml`) is the tests, then CI's format and clippy checks on rustup's stable
  toolchain. Set up or refresh it as `docs/SETUP.md` says; never pin a version, so it moves with CI.
- `context/` is a symlink in task worktrees, shared by all of them: put dumps there, never in git.
- Plain `cargo fmt` and `cargo clippy` fail on the run machine rycs (rustup's default has neither): run
  `~/.cargo/bin/cargo +stable fmt` or `clippy`.
- A release: `docs/RELEASING.md`. A pushed tag `vX.Y.Z` builds and publishes the downloads.

## The desktop's windows-vm

- lumen uses the same VM as its Apollo test host, so either project could stop it under the other. A task that uses
  it (over ssh to omarchy-desktop) takes the shared lock first.
- The lock name is `openscrap-<task id>` (`openscrap-D10` for task D10), never plain `openscrap`. `take` succeeds
  again for the name that already holds the lock, so two openscrap tasks sharing a name would both get the VM.
  With no task id, make up a name of your own that starts `openscrap-`.
- Before `docker start windows-vm`, run on the desktop:
  `~/repos/lumen/scripts/apollo-host/vm-lock.sh take openscrap-<task id>`.
- Exit 75 means busy, and line 1 of the output says who holds it (maybe another openscrap task): do not start,
  stop or use the VM then. On any other failure, leave the VM alone too.
- If your `take` succeeded, run `docker stop windows-vm` when done, then
  `~/repos/lumen/scripts/apollo-host/vm-lock.sh release openscrap-<task id>`. Do both also when the task fails.

## Extras (features beyond the original)

- Anything the original never had is an extra: add it to `Extra` in `src/features.rs` (name, short
  description). All are off by default; the user turns one on in the settings file (`extras = a, b`) or with
  `OPENSCRAP_FEATURES=a,b` for testing.
- Every UI element an extra adds is shown only when `Extras::highlight(extra)` returns `Some`, and is drawn
  with that `Highlight` (accent outline and badge), so the user can tell new behaviour from parity. Never pick
  the look yourself.
- The bundled starter content and the built-in clipart and stock photo search are part of the standard app, not
  extras.

## How to write replies

- Answer first, in a sentence or two. Short sentences, plain words, bullets over paragraphs.
- Use names the user knows (the task id, the file, the feature as the app's UI calls it).

Tasks: this repo is worked by agent-runner. Use the agent-runner skill (or run `agent-runner guide`): queue work with `agent-runner plan add`, never edit the plan's TODO.md by hand, never merge task/* or wip/* branches. Asked to do something now? Use `agent-runner take "what" --kind K` (a worktree of your own; `--here` brings edits already made along); never edit the main checkout.
