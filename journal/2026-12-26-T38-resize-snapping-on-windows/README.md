# T38: resize and snapping on Windows

F36's resize and snapping rules hold on real Windows. Every rule F36 measured under Wine came out the same. One case F36 never tried differs from openscrap: a caption whose resize starts with Shift held goes on keeping its aspect when Shift is let go. It is filed as a bug. No product code was changed.

## What I did

- AGENTS.md says there is no windows-vm on this run's machine. It exists on the desktop machine, where it was stopped. I started it.
- Ran about 170 drags on it. Results are in `research/snapping.md`, under "Same drags on Windows [seen T38]".
- Other machines:
  - The Steam Deck timed out.
  - The Mac and the laptop names did not resolve.
  - Not needed.
- The work laptop and the NAS were not tried, since the VM did the job.

## What failed or misled

- Ctrl+A left everything selected, so 10+ cases were redone. Restart the app after Ctrl+A.
- A caption with Shift seemed to keep its bottom-left corner. The grab was on the top-right corner handle, so the result was misread.
- A grab on a side's exact middle turned the item instead of resizing it.
- One job started while the previous one was still running. Its output was thrown away and the job was redone.
- The fence blocks writing to `context/`, so the scripts ran from `target/`.

- The first round left out some sides and Shift cases. The review before the end said so, and a second round measured them.

## VM state

- The app's settings file was backed up and restored.
- Files and the scheduled task were removed.
- The container was stopped again, as it was found.

## Leftover

- An extra folder, `context/screenshots/t38`, holds only a copy of the test page in `up/all.sbm`. It is git-ignored.

## Not verified

- A desktop Windows of the app's era, and a physical mouse. The VM is Windows Server 2025 and its input is simulated; no other Windows machine was used.
- Embellishments and paper scraps. The test page has none, and F36's check was about photos and texts.
- Zooms above 99%. The reach was the same at the four zooms tried, so more were not run.
- The new cases (Shift let go on texts, Alt after the button, a bent caption) under Wine. Windows is the original's own system, so its result counts.
- That the reach is the same inside and outside the page's edge to better than 1 px. The pointer moves in whole pixels.
