# Ribbon Text along its curve, measured in the running original (T26)

**F46 update.** F46 superseded the "15 px below" baseline guess in Findings below, and openscrap's old constants
(`RIBBON_BASELINE_BELOW` and `draw_on_path`'s baseline offset). The full rules are in [text-look.md](text-look.md).

- `DistBelowPath` is the baseline's distance below the curve, in px. -3 means 3 px above it. This is the real rule, with a real font.
- The crafty ribbon's baseline was measured here as about 15 px below the curve. That is not re-explained. Treat the 15 px as a
  mismeasure from matching ink, unless the file shows otherwise.
- The history below is kept as it was measured.

Ribbon Text (`Object Type="6"`, `InteractiveBendableText`) is drawn along the smooth curve through its control points.
F22 placed the words centred on the curve with the baseline on it, matched against 136 px page images only.
T26 compared it with Scrapbook MAX! 2.0.7 running under Wine at 100% zoom, on the Crafty Charm template's page 1.

## How it was measured

- A copy of the full install's prefix (`context/wine-t26`), headless sway, a rootful Xwayland, the app in a Wine desktop
  (the R11 recipe in `research/activation.md`). The template's folder was copied to `C:\t26\crafty` (not into
  Documents, which Wine links to the real home folder) and opened by passing its `.sbm` on the command line.
- Zoom: Ctrl + mouse wheel over the page through XTEST, from 48% to 100%.
- Page coordinates come from the status bar's cursor cell, read at two points. Screenshot pixel (x, y) is page pixel
  (x + 823, y + 1061). Screenshot: `context/screenshots/t26/ribbon-100.png` (git-ignored).
- openscrap renders the same page at 200 pixels per inch with the install's fonts (so the ribbon is in kawoszeh, as in
  the original). The purple ink of the two is compared pixel by pixel, over shifts of up to 30 px each way.

## Findings

- The crafty ribbon: `Font Typeface="kawoszeh" Height="166.67"` (page px, 60 pt), `Spacing="1"`, `DistBelowPath="-3"`,
  three control points, `Smoothness="1"`. The curve is 874 px long and the words 841 px.
- **The words start at the curve's start**, not centred. Centred (F22), our letters lay 24 px right of and 9 px above
  the original's. Started at the start, the best match is within 2 to 4 px.
- **The baseline sits about 15 px below the curve** (0.09 em of this font; kawoszeh's line gap is also 0.09 em, which
  may be the rule, or a coincidence). With the baseline on the curve ours lay 12 px high.
- **The letters' spacing is the font's own.** Spreading the words by 2 to 4% to fill the curve made the match worse
  (0.41 of the original's ink covered, against 0.58).
- Each letter is turned with the curve, as ours. The original's first letters lean a little more than ours.
- The original's strokes are slightly heavier than ours and it draws the text's drop shadow (`Shadow Enabled="1"`),
  so at best 0.58 of its purple ink is covered by ours.

`src/page_render.rs` (`draw_on_path`, `RIBBON_BASELINE_BELOW`) draws from these numbers.
`tests/page_render_ribbon.rs` compares our full-size page with the screenshot.

## Checked against Save As Image (T32)

Scrapbook MAX! 2.0.7's Save As Image at Full Size, on the Crafty Charm page 1, run under Wine as in T26
(`context/screenshots/t32/crafty-page1-full.png`, git-ignored).

- The export is 2400 x 2400, 8-bit RGB, no alpha. Full Size is one image pixel per page pixel.
- Ribbon purple ink (same rule and mask as B4's test): original x 1449 to 2198, rows 1866 to 2119; ours (200 ppi, kawoszeh) x 1443 to 2206, rows 1870 to 2138.
- Coverage of the original's ink: 0.535 in place, 0.577 at best (ours moved 3 px left and 4 px down).
- The start rule holds at full size: the first ink column is 6 px apart, within B4's 8 px. R20's 48% reading (1446) agrees within 3 to 4 px.
- The letters turn a little differently. At the arc's bottom (around page x 1840) ours reach about 19 px lower; at the right end (around x 2160) our "t" reaches about 30 px higher. Not explained.

## Same export on Windows (T33)

The same Save As Image (Full Size, PNG) of the same page, run on Windows (the `windows-vm` container, Server 2025)
instead of Wine (`context/screenshots/t33/win-crafty-page1-full.png`, git-ignored).

- Same size, 2400 x 2400. The ribbon's purple ink has the same bounds as Wine's export (x 1449 to 2230, rows 1866
  to 2162 with a looser purple rule), and per 50 px column the ink rows agree within 1 px, at most 3 px in "Text".
- The journal text's letter edges differ by a little (smoothing), not in place.
- So the Wine numbers above stand for Windows too.

## Not found

- ~~What `DistBelowPath` (-3 in every file seen) and `Spacing` (1) mean: one sample cannot tell them apart from the
  15 px drop. Changing them in the app was not tried.~~ Answered in F46: `DistBelowPath` is the baseline's distance below
  the curve; `Spacing` is the character spacing, as in [text-look.md](text-look.md).
- Whether the drop is a fixed share of the font size or the font's own line gap: only kawoszeh at one size was measured.
- ~~How the words sit on a curve shorter than them~~ Answered in F46: letters that do not fit are dropped.
  Still open: when the text is right or centre aligned (no such sample).
- The heavier strokes and the shadow: not drawn by openscrap.
