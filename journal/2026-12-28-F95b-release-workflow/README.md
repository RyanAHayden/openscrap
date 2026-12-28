# F95b: a version tag publishes a release

A pushed tag `vX.Y.Z` now builds the Windows and Linux downloads and publishes them on GitHub.

## What changed

- New `.github/workflows/release.yml`. It checks the tag against `Cargo.toml`, builds the Windows setup.exe and zip and
  the Linux tar.gz, and publishes them with `SHA256SUMS.txt`. A manual run builds and does not publish.
- New `tools/package_linux.py`, which makes the Linux tar.gz.
- New `docs/RELEASING.md`. `AGENTS.md` and `docs/SETUP.md` point to it.
- `README.md` has a Download section. Its Status and content lists were already corrected by T35.
- New `tests/release_workflow.rs`, which reads the workflow.

## Decisions

- The release notes are the tag's own message, below its first line. So each release is described where it is made.
- The Linux download is built on Ubuntu 22.04, for systems with an older glibc.
- The Linux script reads the version with `cargo metadata`: Python there is 3.10 and has no `tomllib`.
- Only the publish job may write to the repository. It uses the workflow's own token.

## The check

- The workflow file parses as YAML, with its four jobs.
- `python3 tools/package_linux.py` ran on this machine. It also starts the program with `--version`.
- `python3 tools/package_windows.py` ran on this machine.
- `cargo test --test release_workflow` passes.

## Not verified

- The workflow on GitHub itself: it can only run once it is on the main branch. The first release does that.
- The Linux download on an older system.
