# T7: apply a shape and Invert shape in the running original

F5 skipped this check because activation was not done. R11 since found there is nothing to activate, and the full
install runs, so I ran the check live.

## What I did
- Copied the prefix to `context/wine-t7` (one prefix, one wineserver) and ran the app in a private headless sway +
  Xwayland `:27` + `wine explorer /desktop=` (R11 recipe), driven with python-xlib XTEST.
- New blank scrapbook, Paper > Cloth > `cloth-aqua`, Paper Scrap Properties > Custom shape > Select... >
  Objects > `photoshape-apple`.
  - Invert off: aqua apple on the checkerboard. White keeps (matches F5's template-preview finding).
  - Invert on: aqua square with an apple-shaped hole. Black keeps (F5 only inferred this).
  - Saved project has `ApplyShape="1" InvertShape="1"`; the shape file is copied into `Resources/AutoPlay/Images/`.
- Also tried Fancy > `photoshape-0040` (blurred edges): the edges come out half see-through, so grey is graded alpha.
- Wrote the results into `research/gallery.md` and trimmed its Not verified list.
- No code change: no shape renderer exists yet (`src/gallery.rs` only scans and loads).

## What got in the way
- The first Ctrl+S looked like it did nothing: the save worked, but Wine links the prefix's Documents to the home
  Documents folder, so the project landed in `~/Documents/Scrapbook MAX! 2.0/Projects/T7shape`. I copied it to
  `context/dumps/t7/` and deleted that one folder (other tasks' folders there were left alone).

## Left behind
- `context/wine-t7` (copy of the prefix), `context/dumps/t7/`, `context/screenshots/t7/` (all git-ignored).
  My sway, Xwayland and wineserver are stopped.

## Not verified
- Which channel of an RGB shape file counts (brightness, red, alpha): only white, black and grey shapes were tried.
- The grey-to-alpha curve: judged by eye in the dialog preview, not measured from pixels.
- Shapes on photos and embellishments: only a paper scrap was tried.
