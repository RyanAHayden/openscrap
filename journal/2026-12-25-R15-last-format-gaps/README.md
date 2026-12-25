# R15: the last format gaps, from more saved projects

R15 closed most of the open questions in `research/project-format.md` by saving more small projects from the original.
The results are in the "R15 findings" section there. Each fact is from one sample.

## What I did
- Ran the original (2.0.7.0 under Wine) in a private copy of the Wine prefix, `context/wine-r15`, so the shared prefix was not touched.
- Ran it under Xwayland on display `:53`.
- Used the R12 recipe for driving the app and saving, and dumped the saved `.sbm` files.
- Used a small python-xlib helper to send keys and clicks. It lives outside the repo, and is not committed.
- Projects saved: `r15-main.sbm` and `r15-copy.sbm`. Dumps are in git-ignored `context/dumps/r15/`.
- Covered: crop with offset, name clashes (three files, one same-path import, one same-content file), Resources cleanup
  (Delete, Page > Add, Save, File > Save As), three pages, accented and euro typing, Flip Vertical, Blur on a photo, page size in pixels.

## New input facts
- Wine drops keys that are mapped on the fly to a spare keycode (247). Remapping a real key (`;`, keycode 47) with
  `XChangeKeyboardMapping` works, if you wait about 1.5 s so Wine reads the mapping change.
- The photo dialog remembers its last folder.
- Dialogs need about 3 s waits. Without them, the clicks desync from the dialog that is shown.
- The screenshot lags one step behind the app, so check the next screenshot before acting on the last one.
- The app's project folder is the real home Documents folder, shared with other tasks.

## What failed
- The first sequence of imports desynced, because the photo dialog opened late. Fixed with the longer waits above.
- Alt+numpad codes (Alt+0233) typed nothing.
- Keys mapped to a spare keycode (247) were dropped.

## Side effects
- Real home Documents, shared with other tasks:
  - The default "My Scrapbook" project was overwritten.
  - "Copy of My Scrapbook" was created.
  - Test files were put under `Documents\r15clash`.
- A 1 GB private prefix copy, `context/wine-r15` (git-ignored).
- Dumps in `context/dumps/r15/` (git-ignored).

## Follow-up
- Filed R19 (low) for what remains open: nested groups, `PublishLocations`, Preadjust zoom and offset,
  the Pixels/cm resolution unit and the other size presets, `ty` of a top crop, Blur strength variants, and whether Duplicate cleanup
  differs from Save As. This run did not file it.

## Not verified
- Every fact in the R15 findings is from one sample.
- The crop rule for `ty`, and for a top, right or bottom crop, was not tested. Only the left edge was cut.
- The same-content reuse rule is from one pair of files.
- Save As cleanup was not compared with Duplicate cleanup.
- The app's reading of the files (reopening the saved projects) was not checked.
- Eraser, invert shape, picture Transparency, Adjust Color and pattern fill were not re-run here (answered by R13).
- Not done: nested groups, `PublishLocations`, Preadjust zoom and offset, and the Pixels/cm resolution unit.
