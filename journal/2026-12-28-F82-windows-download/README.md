# F82: the Windows download draws pages without a graphics card

## What changed

- New `tools/package_windows.py` makes `target/package/openscrap-0.1.0-windows-x64.zip` (66 MB).
- The zip holds:
  - `openscrap.exe` (101 MB, release build, `x86_64-pc-windows-gnu`).
  - `dxcompiler.dll` and `dxil.dll` (Microsoft DXC v1.10.2611, x64).
  - The license files.
- The script downloads DXC from Microsoft's GitHub release and checks SHA-256.
- The DXC files are never put in git.
- `docs/SETUP.md`, `README.md` and `research/gui-stack.md` are updated.
- No app code changed.
- Nothing was published.

## Decisions

- A local script, not a release workflow. The task asks for the files in the package. Publishing is a release task's choice.
- A zip, not an installer. It is the simplest way to keep the files together.
- The gnu build. It is what this machine builds, and every Windows check so far ran it.
- DXC version and checksums are pinned in the script, so the DLLs are the ones that were checked.
  - The never-pin rule in AGENTS.md is about the Rust toolchain.
- All license files ship. Microsoft's zip does not say which license covers which DLL.
  - `LICENSE-MS.txt` names a list of distributable files. That list is not in the zip.
  - A person should read it before the first public release.

## The check

Run in the Windows VM: Windows Server 2025, build 26100, no graphics card, only virtual display adapters.

- The zip was unpacked with `Expand-Archive`. Each run started in the console session. Screenshots were looked at.
- DirectX 12 forced, as it is:
  - Status bar: "Press F1 for Help".
  - `dxcompiler.dll` loaded.
  - The page is drawn by the Page renderer.
- Nothing forced, as it is: same result.
- Started with no arguments and nothing forced, as a double-click does (added after the spec review):
  - The welcome screen opens. Status bar: "Press F1 for Help". `dxcompiler.dll` loaded.
- Control, with only `openscrap.exe` and no DLLs, DirectX 12 forced:
  - Status bar: "Pictures cannot be drawn with this computer's graphics".
- `tests/fixtures/project/embel.sbm`, with three of our built-in pictures as its picture files:
  - Background, photo and embellishment are really drawn.
  - Status bar: "Press F1 for Help".
  - This closes B19's "A real photo in the app itself, with DXC".

## Noticed

- `dxil.dll` was not in the loaded modules list while openscrap ran.
  - The list was checked once per run, about 30 s after start.
  - It is shipped anyway, as the task asks.
  - Whether it is needed was not tested.
- `/usr/bin/cargo` has no Windows target. The script prefers `~/.cargo/bin/cargo`.
- The Windows release build warns of an unneeded `mut` in `src/app/page_dialogs/theme_page.rs:35`.
  - Not from this task. Left alone.

## VM state

- `C:\f82` and the scheduled task `f82` are removed.
- openscrap's settings folder, made by these runs, is removed. Its built-in content folder (`AppData\Local\openscrap`) was there before, and was left.
- The container is stopped, as it was found.
- `ui.py`, `run.ps1`, `run-pictures.ps1` and `run-welcome.ps1` in this folder are the drivers.

## Not verified

- A Windows 10 or 11 desktop.
- A PC with a real graphics card.
- Double-clicking the zip's exe as downloaded from the internet. The SmartScreen warning is expected, because the program is not signed. Not tried.
- Whether shipping without `dxil.dll` works.
- Whether Microsoft's terms are met. A person needs to check.
- Windows on ARM. The package is x64 only.
- The script on Windows or macOS.
