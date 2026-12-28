# T48: File > New over a taken name, on Windows and macOS

On real Windows, File > New over a taken name passes. The old scrapbook goes to the Recycle Bin, and the new one is in place. macOS was not run and needs a person with a Mac. No product code changed, no flaws found, nothing filed.

## What I did

- Ran the unchanged debug build (x86_64-pc-windows-gnu, commit f0deb6a) in the windows-vm, on Windows Server 2025 (build 26100). The symbols were stripped only to make the upload smaller.
- The VM has no graphics card. Since B19 the app opens there without extra files. The page shows blank, and the status bar says "Pictures cannot be drawn with this computer's graphics".
- Seeded `Documents\openscrap\Projects\Zoo` with:
  - `Zoo.sbm`.
  - A second scrapbook, `Farm.sbm`.
  - `mine\cow.jpg`.
  - These are small text stand-ins, not real scrapbooks or photos.
  - The Recycle Bin was empty before.
- Drove the real window with mouse and keys:
  - Ctrl+N, then typed `Zoo`, then OK.
  - The question "A scrapbook called "Zoo" already exists." came up. At that point nothing had moved.
  - Yes.
- Result: the new Zoo is in place (`Zoo.sbm` and `Resources`) and open.
  - The Recycle Bin holds one folder, "Zoo (replaced)", from `Documents\openscrap\Projects`.
  - It has `Zoo.sbm`, `Farm.sbm` and `mine\cow.jpg`, unchanged.
  - PowerShell listed and read them through Windows' Shell.Application.
- Second round: New > Zoo > Yes again, while Zoo was the open scrapbook.
  - A second "Zoo (replaced)" is in the bin beside the first.
  - The first one is untouched.
- Driver: B20's `ui.py` (`journal/2026-12-27-B20-file-window-belongs-to-app/ui.py`), with its folder changed to `C:\t48` and the two `os.environ` lines (`VK_DRIVER_FILES`, `WGPU_BACKEND`) removed. Not copied here.

## What failed or misled

- With B20's `WGPU_BACKEND=vulkan` line left in, the app ended with "cannot open the window: WGPU error: Failed to create surface for any enabled backend". Mesa's driver files were not there. Removing the line fixed it.
- macOS was not tried, for these reasons:
  - The only Mac is off limits to agents, so it was not contacted.
  - The other ssh hosts are Linux or Windows.
  - The iOS simulator is not macOS and has no Finder or Trash.
  - GitHub macOS runners were not used. A branch may not be pushed before `done`, and CI runs on Ubuntu only.
- `cargo check --target aarch64-apple-darwin` stopped in the C and assembly code of the dependency aws-lc-sys. This machine's `cc` cannot build for macOS. So not even a type check of openscrap for macOS was done.
- From reading trash 5.4.2 only: it runs osascript to tell Finder to delete the folder. macOS may ask once to let openscrap control Finder.
  - If it is refused, the app should show the "could not be made" Notice and leave the old scrapbook in place.

## Steps for the person at a Mac

- Make a scrapbook.
- Put a photo in its folder, `Documents/openscrap/Projects/<name>`.
- File > New, the same name, then Yes.
- If macOS asks to control Finder, allow it.
- Expect a "<name> (replaced)" folder in the Trash, with the photo in it.

## VM state

- Removed:
  - The test scrapbooks.
  - The two items in the Recycle Bin.
  - The scheduled task.
  - openscrap's settings folder.
  - `C:\t48`.
- An openscrap `content` folder in AppData\Local, left over from an earlier run, was left as found.
- The container was stopped again, as found.

## Not verified

- macOS, for the reasons above.
- Windows' Restore of the replaced folder. T39 tried Restore for Delete, not this.
- A real project with real photos in the replaced folder.
- A scrapbook folder with a file held open by another program.
- A Windows 10 or 11 desktop.
- A real graphics card.
