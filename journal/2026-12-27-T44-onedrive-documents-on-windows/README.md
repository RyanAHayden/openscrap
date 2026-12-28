# T44: Documents moved to OneDrive, on Windows

With Documents moved to `C:\Users\<user>\OneDrive\Documents`, File > Open lists the project files kept there, on real Windows. The check passes. No product code changed, no flaws found, nothing filed.

## What I did

- Ran the unchanged debug build (x86_64-pc-windows-gnu) of this branch in the windows-vm, on Windows Server 2025 (build 26100).
- The VM has no graphics card. The build drew on Mesa's software Vulkan driver (lavapipe), as in T42. B19 is still open.
- Moved Documents with `prep.py`. It calls SHSetKnownFolderPath, Windows' own call for moving a known folder.
  - The registry value `Personal` then read `%USERPROFILE%\OneDrive\Documents`.
  - That OneDrive's folder backup uses this same call is general knowledge, not checked.
  - The OneDrive program was not used. It is not installed in the VM, and it needs a Microsoft account sign-in.
- Made four test project files:
  - Two in `OneDrive\Documents\openscrap\Projects`.
  - One in `OneDrive\Documents\Scrapbook MAX! 2.0\Projects`.
  - One in the old `Documents\openscrap\Projects`.
- Made the `.sbm` files online-only, with `prep.py`.
  - The OneDrive folder is registered as a cloud sync folder (Windows Cloud Files API).
  - Each `.sbm` has attributes 0x400020: no data on disk, recalled on data access.
- Ran openscrap with `ui.py` from T42, its folder changed to `C:\t44`. That file is not copied here.
- Results and the setup are in `research/opening.md`, under "Documents moved to OneDrive on Windows [seen T44]".

## What failed or misled

- Ctrl+O and the File menu do nothing while the Welcome screen is up. Its X asks to close the program.
- `cargo build --target x86_64-pc-windows-gnu` failed: `/usr/bin/cargo` has no Windows target. Putting `~/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin` first in PATH worked.
- B20 was using the VM at first. This waited until B20 stopped it.

## VM state

- The Documents setting was put back.
- Removed: the sync folder registration, the OneDrive folder, the test project files, the scheduled task, the Vulkan registry value, openscrap's settings folder and `C:\t44`.
- The container was stopped, as B20 left it.
- `~/.cache/t44` on the desktop was removed.

## Not verified

- The real OneDrive program, signed in, doing the move. This needs a Microsoft account.
- Opening an online-only project file while OneDrive runs and downloads it.
- Online-only folders whose contents OneDrive has not listed yet.
- Online-only pictures and thumbnails. Only `.sbm` files were made online-only.
- A Windows 10 or 11 desktop.
- A localised Documents name.
- A real graphics card.
