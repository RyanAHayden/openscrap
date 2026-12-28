# F95a: the Windows download has an installer

The packaging script now also makes `openscrap-0.1.0-windows-x64-setup.exe`, an NSIS installer. A silent install,
upgrade, and uninstall were checked in the Windows Server 2025 VM, also as a user without admin rights.

## What changed

- `tools/package_windows.py` makes the setup.exe beside the zip. Both hold the same files.
- New `tools/windows_installer.nsi`, the NSIS script. It installs for the current user only.
- `tools/package_windows.py --list` prints the packaged names, so the test needs no build.
- `tests/windows_installer.rs` checks the two file lists in the .nsi against the package.
- The terms text (`LICENSE-MS.txt`) is written with a byte order mark, so NSIS shows its curly quotes right.
- `docs/SETUP.md` ("The Windows download") and `README.md` ("Make the Windows download") are updated.
- Nothing was published. No app code changed.

## Decisions

- Explicit file lists, not wildcards. The uninstaller deletes only the files it put there, so it never deletes user
  files.
- No folder page. NSIS's own `/D=` switch should still set one (not tried).
- An update overwrites the files. It does not run the old uninstaller first.
- Unpacked built-in content is left on uninstall. The task names only the documents and the settings as kept. The
  content in `%LOCALAPPDATA%\openscrap` is the F82-era content cache, about 38 MB, as in the repo's assets.
- Terms text gets a byte order mark for NSIS, so its curly quotes show right.
- The script fails before the build when `makensis` is missing, so the missing tool shows at once.

## The check

Run in the Windows VM: Windows Server 2025, build 26100, no graphics card.

- Silent install of a setup.exe stamped 0.0.9. The program files are the same as 0.1.0, so this is not a really
  older program.
  - All files are there.
  - The app list has an entry.
  - The Start menu entry points at the program.
  - `openscrap.exe --version` prints "openscrap 0.1.0".
- Install over while openscrap is open: exit code 2. The app list still says 0.0.9.
- Install over after openscrap is closed: exit code 0. Version is 0.1.0.
- Silent uninstall, through the app list's quiet command:
  - The program files, the Start menu entry and the app list entry are gone.
  - The documents folder (with a stand-in file), the settings file, and a file the user put in the program folder
    are all still there.
- The VM's own user has admin rights. So install, `--version` and uninstall were repeated as a temporary new user
  without admin rights (medium integrity). All passed.
  - `uninstall.exe` stayed in the folder. The driver used NSIS's `_?=` switch to wait, and that switch keeps the
    uninstaller in place.
- Clicked through by a driver (`ui.py`), and its pictures looked at:
  - The terms page.
  - The "openscrap is open" question.
  - The uninstall pages.
  - The finish page. This was seen with an installer without Microsoft's DLLs. That one shows no terms page and
    installs just `openscrap.exe`.
  - The saved `ui.py` is the second run, with `setup` only. The first run had `nodxc-setup` in its list too.
- Sizes: setup.exe 55 MB, zip 68 MB.
- Misled: the first UI run did not find the installer window, because NSIS's window title ends in a space.
- Not tried: Retry in the installer after closing openscrap. It was clicked in the uninstaller, and it worked.

## Noticed

- When started from Explorer, the Start menu, or the installer's last page, openscrap opens a console window beside
  its own window. Follow-up filed as plan task B49.

## VM state

- The VM was running at the start. Someone else stopped it meanwhile. It was started for these checks and stopped
  again at the end.
- Removed: all test files, the temporary user, the settings, and the documents stand-ins.
- Left: the older openscrap content folder in `AppData\Local`.
- The drivers in this folder are `start.ps1` (it runs one of the others as a scheduled task in the VM), `check.ps1`,
  `plain.ps1` and `ui.py`.

## Not verified

- Windows 10 or 11 desktop.
- The Start menu entry, clicked by hand.
- Windows' Settings > Apps page. Only its registry entry was read.
- SmartScreen on a downloaded file.
- A really older program version.
- An installer with a OneDrive-moved Documents folder.
- Windows on ARM. The package is x64 only.
- A CI build of the installer (F95b).
- Whether Microsoft's terms are met. A person should read them, as `docs/SETUP.md` says.
