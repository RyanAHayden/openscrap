# T20: reopen F14's flocked saves in the original

T20 opened the six `flocked` saves from F14 in the original (2.0.7.0 under Wine). All six opened and showed their
objects where the file puts them. The lock on group `Locked="1"` with members `Locked="0"` was read back. Each file
was then moved, undone and saved again, and the re-save matched F14's save except for two known differences. The
findings are in the "Reopened in the original (T20)" subsection of the F14 findings in `research/project-format.md`.
Each fact is from one sample unless said.

## What I did
- Copied the Wine prefix `context/wine-f14` to `context/wine-t20` (a reflink copy). The shared prefix was not touched.
- Ran a private headless sway (`WLR_BACKENDS=headless`, `WLR_RENDERER=pixman`) and a rootful Xwayland on display `:77`.
- Opened each save with `wine explorer /desktop=sb,1290x930 "<exe>" "Z:\...\flocked-N.sbm"`. A project opens straight
  from the command line.
- Made one project folder per save in `context/dumps/t20/in/flocked-N/`. Each has the `.sbm`, `thumbnail.dat`,
  `Pages/page.ptn` from the real `flocked` project, and an empty `Resources` folder. The real project's `Resources` is
  empty too.
- Drove it with a python-xlib XTEST helper kept in the session scratchpad. It is not committed.
- Took screenshots with `import -window root` into `context/screenshots/t20/`.

## Results
- All six opened with no error. The only message was "Missing Fonts: Arial". The prefix has no Arial, so the files did
  not cause it.
- The caption and the journal text show `x?O??y`.
- flocked-3 (group `Locked="1"`, members `Locked="0"`):
  - Dragging the group did nothing.
  - Dragging the unlocked caption `aaa` moved it. I undid the move.
  - The lock is read back.
  - Edit showed Lock and Unlock All enabled.
- flocked-2 and flocked-4:
  - One click on `bbb` selected the whole group.
  - In flocked-4, Group2 holds Group1.
  - The cleared member lock stays cleared.
- Each file was moved, undone, and saved with File > Save. Save is greyed out until a change is made.
- The re-save matched F14's save byte for byte, with two differences:
  - the page `Thumbnail` path (the new folder), and
  - an empty `Typeface=""` became `"Arial"`, which T12 already showed.

## What got in the way
- The screen capture lags one step behind, so each screenshot was taken twice. R15 showed the same thing.
- Nothing failed.

## Side effects
- Private prefix copy `context/wine-t20` (about 940 MB, git-ignored, reflink).
- Dumps in `context/dumps/t20/` and screenshots in `context/screenshots/t20/` (both git-ignored).
- Stopped my wineserver on my prefix with `wineserver -k`. Stopped my Xwayland and sway by pid.

## Follow-up
- None.

## Not verified
- One open per file. Each fact is from one sample.
- Unlock All and Select > Inverse were not used on a reopened file. The lock was checked only by dragging.
- The files were reopened only under Wine, with no Arial font. Real Windows was not tried.
- openscrap's reader was not run on the re-saved files. The task did not ask for it. Apart from the two rewritten fields,
  the files are the same bytes as F14's saves.
