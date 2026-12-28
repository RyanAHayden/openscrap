# T42: drop a picture on the page, on Windows

Dropping a picture file from Explorer onto the page works on real Windows, in the unchanged build. Two small flaws filed (B24, B25). No product code changed. macOS was not run.

## What I did

- Ran the unchanged debug build (x86_64-pc-windows-gnu) in the windows-vm, on Windows Server 2025 (build 26100). The screen is 1280x800 at 100%.
- The machine has no graphics card. The build drew on Mesa's software Vulkan driver (lavapipe) instead. B19 is still open.
- Dropped files from a real Explorer window beside openscrap. A simulated mouse did the drags. `ui.py` in this folder sent the mouse and keys, run by a scheduled task in the console session.
- Results and the setup are in `research/adding-pictures.md`, under "Drops on Windows [seen T42]".

## Filed

- B24: after a drop, moving the mouse on right puts the new item 40 px and 92 screen px off from where it was let go.
- B25: after a drop, the keyboard stays with Explorer. Enter opened notes.txt in Notepad. Mouse answers work.

## What failed or misled

- The VM stalled while the desktop was very busy (load over 50). Several ssh calls timed out.
- `tar` over nested ssh sent nothing. scp worked.
- `schtasks /create` seemed to hang. PowerShell Register-ScheduledTask worked.
- The first round of cases was covered by the driver's own console window, so it was redone.
- Three drags began on empty list space, so Explorer started no drag. They were redone from a file row.

## Machines not used

- The MacBook is off limits to agents (the desktop's ACCESS.md). It was not contacted.
- The work laptop (Windows) did not answer; Tailscale last saw it 4 days ago.
- The Steam Deck timed out and the T490's name did not resolve. Both run Linux.
- The NAS was not tried: it is Linux too.
- An iOS simulator on the desktop is not macOS.
- GitHub's macOS runners were not started. The git fence refuses pushing a branch before `done` (see T2's journal). A drag there also needs screen-control permission, which was not tried.

## VM state

- The test files, the scheduled task, the registry key for the driver and openscrap's settings folder were removed.
- The container was stopped again, as it was found.
- `~/.cache/t42` on the desktop was removed.

## Not verified

- macOS drop. This needs a person at a Mac. By reading the code, winit gives no position there, so the place may be wrong with a still mouse (see B24).
- The unchanged build with a real graphics card.
- Background (stretched), Paper Scrap and "Don't ask me this anymore" on Windows. They use the same code the tests cover.
- A Windows 10 or 11 desktop, and a physical mouse.
- A screen scale other than 100%.
- Two screens.
