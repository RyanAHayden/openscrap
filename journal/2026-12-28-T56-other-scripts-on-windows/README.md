# T56: Sunflower field titles on Windows and macOS

Result: Windows and macOS both pass. Japanese titles show letters, not boxes, on both. No product code changed. No bug found.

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

- Ran T57's `Mac check` workflow (`stock-photos`) on `main`: https://github.com/RyanAHayden/openscrap/actions/runs/52353589237
- It queued about 10 minutes. The job took 3m20s. Green, no fallback.
- Runner: `macos-26-arm64`, image version 20261215.0569.1. Debug build.
- macOS allowed the clicks. The real app was clicked and typed in. It searched the real internet and found 20 pictures.
- No permission question appeared.
- Both pictures were looked at. They are kept only in git-ignored `target/` and as the run's artifact.
- Between them they show all 20 titles.
  - The eleventh, `ひまわりの里-01`, is drawn in letters, no boxes. It is the only title in Japanese letters.
  - No title has boxes.
- The hover text seen was of another photo ("Sunflower at Himawari no sato"). So the Japanese hover text was not seen on macOS.
- The MacBook is off limits to agents, per the desktop's ACCESS.md. It was not contacted.
- The active `gh` account is not the repo owner's. The start command used GH_TOKEN from `gh auth token --user OWNER` for that one command. The account was not switched. Nothing was left behind.
- Seen on the way: CI is red on `main`. `a_large_photo_is_read_beside_the_window` in `tests/app_adjust_to_fit.rs` fails on GitHub in three of three failed runs looked at (52349340845, 52348115351, 52347091062). Not touched here. Filed as T58.

## VM state

- Removed:
  - `C:\t56`.
  - The scheduled task `t56`.
- openscrap left no settings folder.
- The `AppData\Local\openscrap` content folder was there before. It was left.
- The container was stopped.
- On the desktop, `~/.cache/t56` was removed.

## Not verified

- A Windows 10 or 11 desktop.
- A Windows without Japanese fonts installed. This one has Yu Gothic and MS Gothic.
- Chinese, Korean, Arabic and Thai titles on Windows.
- Clipart Search on Windows. It uses the same code, and was not opened.
- Japanese hover text on macOS.
- An Intel Mac or older macOS.
- Chinese, Korean, Arabic and Thai titles on macOS.
- Clipart Search on macOS.
