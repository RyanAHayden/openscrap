# T29: page-limit checks of T24, run on Windows

Ran the T24 page-limit checks on Windows, not only in Wine.
Results are in `research/activation.md`, new section "Same checks on Windows (T29)".

- Checks: load a 251-page project. Page > Import at 250 pages (1 page). Page > Import at 249 pages (2 pages).
- Same result on Windows as in Wine for all three paths.

## Setup

- Windows VM: Docker container `windows-vm`, Windows Server 2025, 1280x800.
- Scrapbook MAX! 2.0.7 was already installed on the VM. Its exe has the same sha256 as the Wine install.
- Test projects copied over from `context/dumps/t24/`.
- The VM was stopped when I began. I started it, and stopped it again at the end.

## How I drove it

- SSH reaches session 0 only. So a scheduled task with `/IT` ran a Python script under `pythonw` in the console session.
- The script uses plain ctypes: `EnumWindows`, `GetWindowText`, `mouse_event`.
- It logs each message box's title and control texts. It takes screenshots with Pillow.
- Driver and screenshots are in `context/screenshots/t29/` (git-ignored).

## What got in the way

- pywinauto would not import. `win32ui` needs MFC DLLs that the VM does not have. I dropped it for ctypes.
- A `.bat` job opened a console window over the app. I switched to `pythonw`.
- The app's menu bar is custom, with no Win32 menu. So I clicked menus by position.
- `BM_CLICK` does nothing on the skinned OK button of the Import Page dialog. A real click works.
- Fast repeated clicks on the tab strip arrow did not scroll. Holding the mouse down does, at about 10 tabs a second.
- Toolbar Save did nothing. Save is greyed out after an import, so I used Save As.
- Someone else stopped the shared VM once mid-run (exit 143). I started it again.
- A careless `find -L` in the Wine prefix followed the z: drive across the disk. I let it run to the end by itself.

## Results

- Load of 251 pages: the load text is one string. There is no line break after "pages." (Wine's second line was word wrap.)
- Import 1 page at 250 pages:
  - Warning: "Warning the maximum number of pages has been reached".
  - Then: "An error occured when importing the page.".
- Import 2 pages at 249 pages:
  - Same warning first.
  - Then: "Warning, not all pages could be added to your scrapbook."
  - Saved project has 250 pages. The last one is named "two Page 1".
- Imported page name is "<source project name> <page name>".
  - Wine's "Copy of My Scrapbook Page 1" came from a source project named "Copy of My Scrapbook".
- Seen on Windows (not looked at in Wine): after an import, File > Save is greyed out, so the project is not marked changed. Undo is enabled.

## Left behind

- `pywinauto` and `pillow` pip packages stay installed in the VM's Python. They are harmless.
- Deleted from the VM: `C:\t29`, the scheduled task, and the test projects I added to its Projects folder.

## Not verified

- The last tab after loading 251 pages on Windows was not read. Duplicate's refusal shows 250 pages, but not which page was dropped.
- Whether Save stays greyed after an import under Wine was not checked.
- Only Windows Server 2025 was tested. No Windows 7 or 10 of the app's era.
- Still only one size per path: 251 on load, 1 page at 250, and 2 pages at 249.
