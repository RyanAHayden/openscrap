# T53: LibreOffice's dictionaries on Windows and macOS

On real Windows with LibreOffice installed, the Spell Checker page lists its dictionaries. Passes. The Mac was not run, but its LibreOffice installer keeps the dictionaries in the folder openscrap looks in. No product code changed. One bug found and filed: B37.

## What I did

Windows:

- Ran windows-vm, Windows Server 2025 (build 26100). No graphics card.
- Installed the LibreOffice 26.8.4 x86-64 MSI silently with its defaults, to `C:\Program Files\LibreOffice`.
- It puts 29 .dic/.aff pairs in `share\extensions`: dict-en 5, dict-es 23 and dict-fr 1. It also ships hyphenation files.
- Ran a debug build of this branch (commit 67b2c0c, x86_64-pc-windows-gnu, rustup's toolchain). Symbols were stripped for the upload.
- Drove the real window with mouse input: Edit > Preferences... > Spell Checker.
- Main Dictionaries had en_US. Its ScreenTip said `C:\Program Files\LibreOffice\share\extensions\dict-en\en_US.dic`.
- The Add list showed en_AU, en_CA, en_GB, en_ZA, es_AR, es_BO, es_CL, es_CO and more. The list scrolls, and its lower part was not looked at. No hyphenation file was in the part seen.
- Screenshots were looked at, not kept.
- Driver: B20's `ui.py` (`journal/2026-12-27-B20-file-window-belongs-to-app/ui.py`), with its folder changed to `C:\t53` and the two `os.environ` lines removed. Not copied here.

Mac:

- The only Mac is off limits to agents, so it was not contacted.
- Unpacked `LibreOffice_26.8.4_MacOS_aarch64.dmg` on Linux with 7-Zip 23.01.
- Its dictionaries are in `LibreOffice.app/Contents/Resources/extensions/` in `dict-en`, `dict-es` and `dict-fr`.
- `src/app/spelling/dictionaries.rs` looks in `/Applications/LibreOffice.app/Contents/Resources/extensions` and one level down.
- The ignored test `real_ones`, given that folder, found them with openscrap's own code. It read every one except es_UY.

All dictionaries:

- All 99 dictionaries of the LibreOffice/dictionaries repository were read the same way: 91 read, 8 failed.
- The 8 are named in B37, with their errors.

## What failed or misled

- `/usr/bin/cargo` has no Windows target. `~/.cargo/bin/cargo` has one.
- LibreOffice's uninstaller left three things behind: a service "LibreOffice Maintenance Service", a log folder under Program Files, and the registry key `HKLM\SOFTWARE\LibreOffice`. All three were removed by hand.

## VM state

- LibreOffice uninstalled.
- Test folder, scheduled task and leftovers removed.
- openscrap wrote no settings folder.
- Container stopped, as found.

## Not verified

- The page on a Mac. This needs a person with a Mac. Steps: install LibreOffice in Applications, start openscrap, open Preferences > Spell Checker. Expect the dictionary for the Mac's language in Main Dictionaries, and others under Add. What could still differ: LibreOffice installed somewhere else, or macOS refusing access.
- A LibreOffice installed for one user, or in another folder, on Windows.
- 32-bit LibreOffice.
- The lower part of the Add list on Windows.
- Spell checking text in the Windows window with these dictionaries.
- Windows 10 or 11 desktop.
