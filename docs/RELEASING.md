# Making a release

A pushed tag `vX.Y.Z` makes a release. `.github/workflows/release.yml` builds the downloads and publishes them on
GitHub. Nobody uploads a file by hand.

## Steps

1. Raise `version` in `Cargo.toml`. Run `cargo check`, so that `Cargo.lock` has it too. Commit both. The first release
   keeps 0.1.0.
2. Get that commit on the main branch, with its tests passed.
3. Tag that commit. The first line is a title. The rest is the release notes: a few short lines, in plain words, on
   what is new for the people who use openscrap. Without notes nothing is published.

   ```
   git tag -a vX.Y.Z --cleanup=verbatim -F NOTES_FILE COMMIT
   ```

   `--cleanup=verbatim` keeps lines that start with `#`.

4. Push only the tag:

   ```
   git push origin vX.Y.Z
   ```

5. Wait for the workflow, about 15 to 30 minutes. Then look at
   https://github.com/RyanAHayden/openscrap/releases.

## What the release page must have

- `openscrap-X.Y.Z-windows-x64-setup.exe`, the Windows installer.
- `openscrap-X.Y.Z-windows-x64.zip`, the same files to unpack by hand.
- `openscrap-X.Y.Z-linux-x64.tar.gz`.
- `SHA256SUMS.txt`, with the SHA-256 of those three.

openscrap's updater relies on these four names (`src/update/download.rs`). Every copy already out there looks for its
update by exactly these names, so a changed name means older copies find no update. `tests/release_workflow.rs` fails
when the workflow and the updater stop matching.

The updater also needs `SHA256SUMS.txt`. It accepts a file only when the file's SHA-256 matches.

The packaging scripts set `OPENSCRAP_PACKAGED=1` while they build. A build without it counts as one from source, and it
never downloads an update.

## When it fails

- The tag must be `v` and the version in `Cargo.toml`. If not, the workflow stops before it builds.
- Nothing is published unless both the Windows and the Linux job pass.
- If a job failed by chance, run it again from its page.
- If the code was wrong, fix it on the main branch, raise the version and make a new tag. Do not move a tag that was
  released.

## Try it without publishing

- On GitHub: Actions > Release > Run workflow. It builds the downloads and keeps them on the run's page.
- Here: `python3 tools/package_windows.py` and `python3 tools/package_linux.py` write to `target/package/`. What the
  Windows one needs is in [`SETUP.md`](SETUP.md). The Linux one needs fontconfig's development files.

The workflow builds the Linux download on an older Ubuntu, so that it starts on older systems too. One built on a
newer system may not.
