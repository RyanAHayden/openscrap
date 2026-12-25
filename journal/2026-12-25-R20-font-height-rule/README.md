# R20: what the saved Font Height means

## Result

- `Font Height` is the **em size** in page pixels (point size = Height / dpi x 72). Not the cell height (ascent + descent).
- The F23 gap on the crafty ribbon was not size: our words are the right size but sit 36 px too far right, because we centre them on the curve and the original starts at its first point (one template; likely, not proven). Filed as B4.
- Rule and numbers are in `research/project-format.md`, section "What `Font Height` means: the em size (R20)".

## What I did

- Made `r20.sbm` (git-ignored, `context/dumps/r20.sbm`): a Journal text and a straight Ribbon text, "HHHH" in kawoszeh, Height 150.
- Opened it in the original under Wine (prefix copy `context/wine-r20`, private Xwayland `:66`) and screenshotted it (`context/screenshots/r20/kawoszeh-test.png`).
- Measured the ink against kawoszeh's glyph metrics (fontTools). Em 150 fits; cell height (em 117) gives letters 23% too small.
- Measured the ribbon in F24's `crafty-48.png` (ink 748 px wide) against ours (742 px).

## Tried that failed

- Opening the View menu and the zoom list by keyboard did nothing under XTEST, so no status-bar zoom was read. The zoom (0.718) came from the page geometry (box left edge, ribbon baseline).
- No Save As Image: the zoom-free route above made it unnecessary, but it was not done.

## Not verified

- Save As Image output of the original at full size: not done (the screen measure at an inferred zoom was used; accurate to 1-2%).
- Zoom 0.718 is inferred, not read from the status bar. Crafty screenshot scale 0.48 and page edge x=17 are assumed.
- Ribbon start point rule: one template, one curve. Alignment of ribbon text was not tried.
- First-baseline rule of Journal text (0.74 em, one sample, one font) not settled.
- Only one font (kawoszeh) tested; fonts with other cell/em ratios would show a cell rule differently, but the em result is the same for any font.
