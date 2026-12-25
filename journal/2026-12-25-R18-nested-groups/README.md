# R18: nested groups, pinned and locked members, Duplicate

R18 drove the original again to close the group and Duplicate gaps in `research/project-format.md`. The results are in the
"R18 findings" section there. Each fact is from one sample.

## What I did
- Ran the original (2.0.7.0 under Wine) in a private copy of the Wine prefix, `context/wine-r18`, so the shared prefix was not touched.
- Ran it under Xwayland on display `:71`.
- Used a small python-xlib helper to send keys and clicks. It lives outside the repo, and is not committed.
- Project `r18-nest` was saved 4 times. Dumps are in git-ignored `context/dumps/r18/`.
- Covered: a group inside a group (Ctrl+click on a group plus another object), Ungroup depth, group naming, a pinned member grouped
  by a rubber-band selection, a locked member (could not be grouped), Pin on a group, and Page > Duplicate with a Resources file.

## New input facts
- Ctrl+click on a group plus another object enables Group in the right-click menu.
- The rubber-band (marquee) selection picks up a pinned object but not a locked one.
- The toolbar Save button is at x=88, y=70.
- The app window here was 881 px wide, at a 0,30 offset.

## What failed
- Ctrl+click on a pinned or locked object did not select it (Group stayed greyed).
- The first nested-group attempt also pulled in an extra object `b` that I did not mean to select. The cause is unknown.

## Side effects
- A 1 GB private prefix copy, `context/wine-r18` (git-ignored).
- Dumps in `context/dumps/r18/` (git-ignored).
- Project `r18-nest` in the real home Documents, under `Scrapbook MAX! 2.0/Projects/r18-nest`.
- Stopped my wineserver on my prefix with `wineserver -k`, and my Xwayland by its pid.

## Follow-up
- None filed. The items still open are listed under "Not verified".

## Not verified
- Every fact in the R18 findings is from one sample.
- Reopening the saved files in the app was not checked.
- The saved nested file was not compared with the app's reading of it.
- No locked member inside a group was produced.
- Flip Vertical, Blur, `é` and other characters were not re-run (answered by R15).
- Characters above U+00FF with no Windows-1252 code were not typed.
- Whether Duplicate drops a file in other orders (e.g. Duplicate before the first Save) was not tried.
- Duplicate was checked once.
- The exe was not read again.
- Still open from R15: `PublishLocations`, Preadjust zoom and offset, the Pixels/cm resolution unit and the other size presets, `ty` of a
  top crop, and Blur strength variants.
