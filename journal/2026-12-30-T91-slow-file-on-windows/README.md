# T91: A slow online-only project file on Windows, after the B75 fix

With Documents moved to OneDrive, opening an online-only project file no longer freezes the window. T81 saw 5.8 s before B75. Now the longest wait is 0.28 s. It passes. No product code changed.

## What I did

- Ran the unchanged debug build of main with B75 (commit 0f0ebb3). It is x86_64-pc-windows-gnu and stripped.
- Ran it in the windows-vm, on Windows Server 2025. The VM has no graphics card. Microsoft's DXC v1.10.2611 DLLs sit beside the program.
- Moved Documents with `prep.py` from T44, to `OneDrive\Documents`.
- Used T81's `provider.py`, with only its folder and name changed from t81 to t91.
  - It is a stand-in sync program, not the real OneDrive.
  - 6 s per download. All files are online-only (attributes 0x400020).
  - Three scrapbooks: Beach, Garden and Wedding. Each has a project file and two pictures.
- Drove openscrap with `ui.py` in this folder. It is T42's driver, cut down.
  - It adds a watch. The watch sends the window an empty message every 10 ms and times the answer.
  - Checked by holding the program still for 2 s on purpose. The watch said 2.000 s.
- Started with another scrapbook open. Then Ctrl+O, pick, Enter.

## Results

Two rounds. The window stayed responsive.

- Longest wait while the project file downloaded:
  - Beach 0.28 s.
  - Garden 0.24 s and 0.23 s.
  - Wedding 0.24 s.
- After Cancel, the longest wait until the download had ended: 0.16 s, both times.
- The "Opening Scrapbook" box, with `Opening "NAME"...` and Cancel, showed each time. I looked at the screenshots.
- Cancel:
  - Beach: Escape. Wedding: a mouse click on Cancel.
  - The open scrapbook stayed, both times. It was still there after the download had ended.
  - The download went on and finished, as B75 says.
  - The box was still up 0.5 s after Escape. It was gone within about 1 s of the click.
  - Beach was not put in the recent list. I checked after round one. I checked Wedding after round two, and it was not there either.
- Without Cancel, Garden opened both times, about 6 s after picking. Its pictures were grey until they arrived, then drawn.

## Seen, not a fault of the read

- After the box closes, the page of the scrapbook that was open before stays up for up to about 0.9 s, until the new page is drawn.
- The longest wait of all was 0.74 s. It came when the opened scrapbook's pictures arrived and were drawn.
  - At openscrap's start, the waits were about the same: 0.69 to 0.78 s.
- Likely the debug build and Windows' software renderer. I did not look into the cause.

## What misled

- The DXC zip has backslashes in its file names. `unzip` with forward slashes found nothing. Python's zipfile read it.

## VM state

- The Documents setting and openscrap's `recent` file were put back.
- Removed: the sync folder registration, the OneDrive folder, the scheduled tasks and `C:\t91`.
- The VM was stopped and the lock released.
- `C:\t73` was there before and was left.

## Not verified

- The real OneDrive program, signed in. This needs a Microsoft account. It is already on the by-hand list from T81.
- A real graphics card, or a release build. So it is not known whether the 0.74 s and the 0.9 s are smaller there.
- Cancel with unsaved changes, and Cancel from the Welcome screen, on Windows. B75's tests cover both on Linux.
- A Windows 10 or 11 desktop.
