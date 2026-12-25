# T33: the Try these by hand list, worked through by an agent

The by hand list had 9 checks from 8 tasks. An agent went through each one. Most were done already or ran here on the Windows VM. Two need a person. Two new follow-up tasks came out of the checks.

## The list
- Runner state: `.runner/outcome/by-hand.json` in the main checkout. Not in git.
- No runner command drops single checks. The file was edited directly, as T14 did. Backup is in the session scratchpad.
- The list now holds 2 checks.

## Dropped: already done by later tasks
- T27 "Prompt in frames bigger than the template's and in turned frames". T30 measured both in the original (1500 px, 1400x900 and 30-degree frames) and matched the code. See journal T30.
- B4, both checks (ribbon words start at the left end of their curve on the Crafty Charm template; is the bug gone).
  - B4's test passes on main. Ink starts at 1443 against the original's 1446.
  - T32 checked it against the original's full-size Save As Image. First ink column is 6 px apart, within 8 px.
  - Test: `the_crafty_ribbon_matches_the_originals_saved_image`.
- R10 "list a real .smb pack". Not a device check. R10 searched the home folder and `context/` and found no pack. Parked task R14 already asks the person for one. Dropped as a duplicate of R14.

## Run here, passed, dropped
- T26 "Ribbon text on real Windows instead of Wine".
  - Ran on the windows-vm container: Windows Server 2025, Scrapbook MAX! 2.0.7 installed.
  - Opened a copy of the Crafty Charm template (`C:\t26\crafty`). Page right-click > Save As Image, Full Size, PNG. Output 2400x2400.
  - Compared with T32's Wine export. Ribbon purple ink has the same bounds: x 1449 to 2230, rows 1866 to 2162. The rule is looser than B4's.
  - Per 50 px column, the ink rows agree within 1 px. At most 3 px in "Text".
  - Journal text letter edges differ a little. That is smoothing.
  - Wine numbers stand for Windows.
  - Added to `research/ribbon-text.md`, "Same export on Windows (T33)".
  - Files: `context/screenshots/t33/win-crafty-page1-full.png` and `ribbon-win-vs-wine-diff.png` (git-ignored).

## Run here, partly differs, fix filed
- T21 "Pointer shapes on a turned item and at other zooms".
  - On the windows-vm, opened T30's `turnedbare.sbm` (two frames turned 30 degrees).
  - Read the pointer with GetCursorInfo, pixel by pixel, round a selected frame. Steps: 2 px at 25%, 1 px at 50%.
  - Matches openscrap:
    - Sizes in screen px are the same at both zooms: handle reach 6, side band about 4, Rotate zone 16. So constants in screen points are right.
    - Two-way pointers follow the Handle's upright direction plus the turn, nearest of four. That is what `resize_cursor` does.
    - Move inside the item, arrow outside.
  - Differs: three of the four side-middle Handles get a half-disc Rotate zone. Filed as B7.
  - The app uses its own cursor images: 8 curved rotate arrows round one item. openscrap draws one turned arrow. T21 already noted this.
  - Added to `research/ui-inventory.md`.
  - Pictures: `context/screenshots/t33/pointers-turned-25.png`, `pointers-turned-50-corner.png`, and `vm-out/` (git-ignored).
- T25 "Undo or Redo on the page shown: does the original select the restored item".
  - On the windows-vm: moved a frame, clicked the stage (nothing selected), Ctrl+Z. The frame came back and was selected.
  - Deselected, then Ctrl+Y. The frame moved again and was selected.
  - openscrap leaves the selection as it was. Filed as B6.
  - Added to `research/page-tabs.md`.
  - Screenshots: `context/screenshots/t33/u1-moved.png` to `u4-redone.png`.

## Kept for a person (2)
- T15: how dragging photos feels with a physical mouse on a HiDPI monitor. This needs real hardware and a person's feel. Only simulated input is possible here.
- R17: Photo CD and Slideshow CD with a real burner. This needs a physical CD/DVD burner. This desktop has no `/dev/sr*`, and the Windows VM has no optical drive.

## How the VM was driven
- SSH reaches session 0 only. A scheduled task (`/IT`) ran a ctypes Python driver under pythonw in the console session, as T29 did.
- Driver kept in `context/screenshots/t33/drv.py`. It adds scan, drag, ctrl and rclick commands.

## What got in the way
- Windows hid the pointer. GetCursorInfo gave no cursor, because the VM had no pointer input. A move sent through the QEMU monitor (`mouse_move` on `/run/shm/monitor.sock` inside the container) made it show.
- Another session stopped the shared VM mid-run (exit 143). Started it again and redid the scan.
- The status-bar zoom chevron did not open its list from a synthetic click. Used the Page editor's right-click menu > Zoom In (25% to 50%) instead.

## Left behind
- The windows-vm container is left running. It was running when this task began.
- `C:\t29` and the scheduled task were deleted from the VM.
- Pillow stays installed in the VM from T29.

## Not verified
- The rule for which side-middle Handles get the Rotate zone. Only one turn angle (30 degrees) and one frame shape were scanned.
- Rotate zones on captions and embellishments when turned. Only empty photo frames were checked.
- Zooms other than 25% and 50%.
- Windows Server 2025 in a VM, not a desktop Windows of the app's era. The VM has no real mouse.
- Undo of kinds of change other than a move on the page shown (add, delete, properties).
- Whether the runner shows the list as 2 checks once T33 lands. The runner only reads the file, which was edited directly.
