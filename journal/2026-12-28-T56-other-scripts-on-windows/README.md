# T56: Sunflower field titles on Windows

Result: Windows passes. Japanese titles show letters, not boxes. macOS is not run yet; it waits for T57. No product code changed. No bug found.

## What I did

- Ran the unchanged debug build (x86_64-pc-windows-gnu, commit 2899047) in the windows-vm. The symbols were stripped only to make the upload smaller.
- The VM is Windows Server 2025, English (en-US), with no graphics card.
- Drove the real window with mouse and keys:
  - Add a Photo, then the Stock Photos tab.
  - Typed `sunflower field`, then Enter.
  - The search ran against the real internet. Wikimedia Commons answered.
- Result: 20 pictures found.
  - The tenth is `ひまわりの里-01`. That is six Japanese letters and `-01`. It matches the six boxes and `-01` in the bug report (B42).
  - All the letters are drawn, in the caption and in the hover text: `ひまわりの里-01 / Photo by Captain76 / Public domain / From Wikimedia Commons`.
- Screenshots were looked at, not kept.
- The rest of the 20, below the visible rows, were not scrolled to.
- The page behind shows stand-ins ("Pictures cannot be drawn with this computer's graphics"). This is known since B19. It does not touch the Stock Photos tab.
- Driver: B20's `ui.py`, with its folder changed to `C:\t56` and the two `os.environ` lines removed. Not copied here.

## What failed or misled

- The VM was already running when I came.
- The V1 release check, run by another agent, had the same VM.
  - Its PowerShell window came over openscrap during my first search.
  - So my click, the typed words and Enter may have gone to its window.
- I closed my app and driver at once. Then I waited until V1 had finished and stopped the VM.
- I started the VM again and redid the whole check.
- My copy of openscrap ran beside V1's for under a minute.
- A direct query to Commons with curl from here got "Search is currently too busy". The app got its answer.
- Lesson for later: before using the VM, look for another task's folder in `C:\` and for its scheduled task.

## macOS

- The MacBook is off limits to agents, per the desktop's ACCESS.md. It was not contacted.
- The iOS Simulator on the desktop is not macOS.
- The other ssh hosts were not tried. Earlier journals found Linux or no answer.
- GitHub's Mac runners are possible now, because the repo is public. T50 to T55 ruled them out while it was private.
  - A branch may not be pushed before `done`.
  - A by-hand workflow has to be on main first. That is why the follow-up is T57.

## VM state

- Removed:
  - `C:\t56`.
  - The scheduled task `t56`.
- openscrap left no settings folder.
- The `AppData\Local\openscrap` content folder was there before. It was left.
- The container was stopped.
- On the desktop, `~/.cache/t56` was removed.

## Not verified

- macOS, for the reasons above.
- A Windows 10 or 11 desktop.
- A Windows without Japanese fonts installed. This one has Yu Gothic and MS Gothic.
- Chinese, Korean, Arabic and Thai titles on Windows.
- Clipart Search on Windows. It uses the same code, and was not opened.
