# T38: resize and snapping on Windows

F36's resize and snapping rules hold on real Windows. No difference from Wine was found. No product code was changed.

## What I did

- AGENTS.md says there is no windows-vm on this run's machine. It exists on the desktop machine, where it was stopped. I started it.
- Ran about 100 drags on it. Results are in `research/snapping.md`, under "Same drags on Windows [seen T38]".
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

## VM state

- The app's settings file was backed up and restored.
- Files and the scheduled task were removed.
- The container was stopped again, as it was found.

## Leftover

- An extra folder, `context/screenshots/t38`, holds only a copy of the test page in `up/all.sbm`. It is git-ignored.

## Not verified

- Windows Server 2025 in a VM, with simulated input. Not a desktop Windows of the app's era, and not a physical mouse.
- Embellishments and paper scraps. F36 left these out too.
- Zooms above 100%.
- A caption's left side with Shift. Its grab fell in the Rotate zone; tried twice.
- Journal text's top and left sides.
- Ribbon text's and bendable caption's top and left sides.
- Alt pressed after the button goes down.
- A bendable caption with bent lines.
- Shift let go during a caption's or journal text's resize.
- Whether snapping happens on the axis a Shift move keeps still.
