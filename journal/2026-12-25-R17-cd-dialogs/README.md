# R17: Photo CD and Slideshow CD dialogs

## What I did
- Found the no-burner message (string id 40541) in the exe's string table and the two code spots that show it. Each tests the drive combo's item count (`CB_GETCOUNT <= 0`) and shows the message.
- Copied the full prefix to git-ignored `context/wine-r17`, changed those two `jle` jumps to `nop nop` in the copied exe, ran it on a private Xwayland (`:17`) and drove it with python-xlib.
- File > Publish To > Photo CD... and Slideshow CD... both opened. Field lists are in `research/ui-inventory.md`. Screenshots: `context/screenshots/r17/`.

## Tried / ruled out
- A fake burner: StarBurn.dll and WnASPI32.dll enumerate by SPTI/ASPI, which Wine does not provide. Not attempted further. The Windows VM has no burner device (R16).

## Not verified
- The drive drop-down with a real burner (entry text format).
- The burn itself (progress, disc messages, files written).
- Page time limits, Background colour popup, tooltips in these two dialogs.
- Window titles (the bare Xwayland desk draws no title bars).
- Behaviour of the unpatched exe is as R8 saw it (message); I did not re-run it.
