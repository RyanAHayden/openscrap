# F102a2: update download

Result: openscrap can now download the file of a newer release that fits its copy, and check it. Nothing in the app calls it yet.

## Change

- File: `src/update/download.rs` (new). Picks the file for this copy, downloads it, and checks its SHA-256.
- File: `src/update.rs`. The request code that the check and the download share is split out here.
- File: `Cargo.toml`. Two new libraries: `sha2` for the SHA-256, and `windows-registry` for the installer's entry on Windows. `Cargo.lock` follows.
- File: `tools/package_windows.py` and `tools/package_linux.py`. Both set `OPENSCRAP_PACKAGED=1` while they build. These are outside the task's file list, but nothing else can tell a download from a build from source.
- File: `tests/update_download.rs` (new). The tests use a local stand-in server.
- File: `tests/release_workflow.rs`. Two new tests: the updater knows every download by its name, and the downloads carry the mark.
- File: `docs/RELEASING.md`. The four names the updater relies on, and the mark.
- File: `research/updates.md`. A section on the download.

## Decisions

- Which file a copy gets is decided by the installer's entry on Windows, and by the build-time mark. A program's place alone cannot tell a download from a build from source.
- One file is kept at a time. A lock file keeps two openscraps from downloading at once.
- `SHA256SUMS.txt` is read first. The file gets its real name only when its SHA-256 is right.
- No limit on the whole download. 30 s without a new byte gives up as offline.
- When the first address is https, every redirect must be https too.
- The SHA-256 guards against damage, not against a changed release. The sums come from the same place as the file.

The reasons are in `research/updates.md`.

## Checked

- `tests/update_download.rs`, `tests/update_check.rs` and `tests/release_workflow.rs` pass on Linux. Clippy on the library and
  the two changed test files: no warnings.
- A throwaway test, not kept, downloaded all three files of the real release 0.1.0 from GitHub over https. Each matched
  its SHA-256.
- `tests/update_download.rs`, built for Windows with the mark, ran under Wine: 12 of 13 passed. The other one,
  `a_build_from_source_gets_no_file`, has to fail there, as it expects a build without the mark.
- Under Wine, a marked build took the setup file when `InstallLocation` was its own folder. It took the `.zip` with no
  entry, and with an entry for another folder.
- The first try of the Linux and Windows builds took 6 minutes, as the libraries were built anew for Windows.

## Not verified

- A real Windows. Wine stood in for it. F102b updates a real installed copy in the windows-vm.
- A whole run of the two packaging scripts with the mark. The tests read that they set it, and a build with it set was
  tried by hand. The next run of the release workflow makes the real ones.
- The full suite and clippy on the whole workspace. The merge gate runs them.
