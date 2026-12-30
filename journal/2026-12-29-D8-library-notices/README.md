# D8: the downloads carry the licence notices of the Rust libraries

## What changed

- `tools/library_notices.py` writes `LIBRARY-LICENSES.txt` from `cargo metadata` and `Cargo.lock`. It covers the libraries for `x86_64-pc-windows-gnu` and `x86_64-unknown-linux-gnu`.
  - Normal dependencies only. Build dependencies, dev dependencies and proc macros are left out.
  - About 300 libraries, about 700 KB. A list comes first, then each licence text once.
  - The script fails when a library has no licence text.
- Fifteen or more crates are published without licence files: the egui family, accesskit, clipboard-win, profiling, spirv and svg_fmt. Their texts come from the crate's repository, at the commit in `.cargo_vcs_info.json`. They are kept in `tools/library_licences/<repository name>/`.
- `tools/package_windows.py` and `tools/package_linux.py` put `LIBRARY-LICENSES.txt` in the downloads.
- `tools/package_linux.py` has a new `--list` option. It prints the names of the packaged files.
- `tools/windows_installer.nsi` installs the file and removes it.
- `README.md` has a Licence section that covers the notices.
- The MPL sources (spellbook and option-ext) are linked from the README and from the file, at the exact version used.
- `.gitignore` now ignores `__pycache__/`.

## Size

- The first try put every text under every library in the file. It was 2.9 MB.
- Now each text is written once, so the file is about 700 KB.

## Checks

- `tests/library_notices.rs` has 3 tests. They pass.
- The windows_installer and release_workflow tests pass.

## Not verified

- Whether the texts meet each licence's terms. No lawyer has read them.
- The setup.exe was not installed on a real Windows machine.
- The Rust standard library and the MinGW runtime, which are linked into the programs, are not in the file. Filed as D11.
- The package script runs are being checked by the main agent, who will add their result.
