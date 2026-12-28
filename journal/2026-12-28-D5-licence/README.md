# D5: openscrap's own code is under the GPL, version 3 only

## What changed

- `LICENSE`, the full text, as SPDX publishes it. `Cargo.toml` says `GPL-3.0-only`.
- `README.md` has a Licence section. It points to the licences of the fonts, the artwork, `src/cutout` and Microsoft's
  two DLLs.
- The Windows setup.exe and zip hold `LICENSE.txt`, as people who get the program must also get the licence. The Linux
  download takes `LICENSE` by itself (`tools/package_linux.py`, F95b).

## May it ship beside Microsoft's dxcompiler.dll and dxil.dll?

Yes, as I read the terms. This is not a lawyer's view.

- `LICENSE-MS.txt` lets an application pass the files on, in object form. It forbids putting the source of those files
  under a licence like the GPL. We ship them unchanged, with their own terms, and claim no licence over them.
- openscrap's own code has one author, who may hand it out in any combination.
- The libraries openscrap uses are MIT, Apache 2.0, BSD, ISC, Zlib, BSL, Unicode, CDLA-Permissive and MPL 2.0. None of
  them forbids shipping with the GPL.
- Someone else who passes on a changed openscrap with the two DLLs relies on them being separate works. The program
  loads them only if they are there, and runs without them. An extra permission in the licence would remove any doubt.
  That would change the licence the person picked, so it was not added.

## A correction to F95b's journal

It says `tools/package_windows.py` ran on this machine. That run was cut off while it made the installer, because the
worktree was removed for the merge. The program and the zip were made, the setup.exe was not finished. The script was
run again here, to the end, with the licence added.

## Checks

- `cargo metadata` shows `GPL-3.0-only`.
- `cargo test --test windows_installer` passes: the licence is installed and uninstalled.
- `python3 tools/package_windows.py` ran to the end. The zip holds `LICENSE.txt`.

## Not verified

- The new installer was not run on Windows.
- The notices of the Rust libraries are not in the downloads yet: filed as D8.
