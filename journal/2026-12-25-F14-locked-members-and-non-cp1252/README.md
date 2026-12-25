# F14: locked group members and characters with no Windows-1252 code

F14 drove the original again for what R13 and R18 left open. The results are in the "F14 findings" section of
`research/project-format.md`. Short version: grouping clears a member's lock, Lock on a group sets only the group,
and Ungroup does not bring the lock back. Typed Ω becomes `O` and Ж, 中 and ✓ become `?`, already in the text box, and
are saved as those ASCII bytes. Each fact is from one
sample unless said.

## What I did
- Ran the original (2.0.7.0 under Wine) in a private copy of the Wine prefix, `context/wine-f14`, a reflink copy of
  `context/wine-r18`. The shared prefix was not touched.
- Ran it on a private rootful Xwayland on display `:74`.
- Drove it with a small python-xlib XTEST helper kept in the session scratchpad. It is not committed.
- Project `flocked` (in the real home Documents, under `Scrapbook MAX! 2.0/Projects/flocked`) was saved 6 times.
  Dumps are `flocked-1.sbm` to `flocked-6.sbm` in git-ignored `context/dumps/f14/`.
- Covered:
  - selecting a locked object
  - grouping a locked object
  - Lock on a group
  - a locked group grouped into a new group
  - Ungroup after that
  - typing Ж, Ω and 中 and ✓ into a caption and a journal box
- Did not re-run Resources cleanup (Save As drops unused files, R15) or nested groups (R18). Both are already answered.

## New input facts
- The main window opened 2376 px wide on a 1181 px wide Xwayland root. It could not be resized from X, because Wine
  kept its own size.
- Running it as `wine explorer /desktop=f14,1180x1290 "<exe>"` (a Wine virtual desktop) fixed the size.
- Edit > Select > Inverse selects a locked object. Select All (Ctrl+A) and Tab skip it.
- Ctrl+L locks. Ctrl+Shift+G ungroups.
- In that desktop, the toolbar Save button is at x=84, y=66.
- The screenshot still lags one step behind the app, as R15 said.
- The real-key remap from R15 (keycode 47) typed U+0416, U+03A9, U+4E2D and U+2713.

## What failed
- The first start had no virtual desktop. The window was too wide and the page was off screen. Resizing the X window did
  not change Wine's layout.
- A first project, `My flocka`, was made in that run and was never saved.

## Side effects
- A private prefix copy, `context/wine-f14` (git-ignored, reflink).
- Dumps in `context/dumps/f14/` (git-ignored).
- Project `flocked` in the real home Documents.
- Stopped my wineserver on my prefix with `wineserver -k`, and my Xwayland by its pid (read from `/tmp/.X74-lock`).

## Follow-up
- None filed. What is still open is listed in `research/project-format.md` under "Still open".

## Not verified
- Locked-member facts come from two groupings. The character facts come from one caption and one journal box.
  Everything else is from one sample.
- The saved files were not reopened in the app.
- Only 4 characters with no Windows-1252 code were tried. Word Art text, page names and file names were not tried.
- Characters typed via IME or paste were not tried. Only the key remap was used.
- The exe was not read for F14.
- Still open from earlier runs and not touched: `PublishLocations`, Preadjust zoom and offset, the Pixels/cm resolution
  unit and other size presets, `ty` of a top crop, Blur strength variants, and Duplicate before the first Save.
