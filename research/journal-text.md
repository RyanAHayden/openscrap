# Journal text: where its lines go down the box (B5)

**F46 update.** The line rule below is superseded. The rules now in use are in [text-look.md](text-look.md).

- First baseline: the larger of the height of "H" and the typographic ascender, below the box's top.
- Line pitch: `LineSpacing` x the height of the text's ink, with "|y" counted in. Not the typo ascender plus descender.
- A line that does not fit whole in the box is dropped.
- openscrap's `journal_baselines` and `JOURNAL_LINE_SPACING` are gone. The text is laid out by the F46 rules.
- The sample and the measurements below are kept as B5 made them.

Measured on the crafty template's page 1 (`Journal Text1`: Arial, `Height="69.44"` = 25 pt at 200 dpi,
`LineSpacing="1.2"`, box top at page y 1643.89, box 295.57 px tall) against T26's screenshot of the running
original at 100% zoom (`context/screenshots/t26/ribbon-100.png`, page pixel = screenshot pixel + (823, 1061)).
Wine draws Arial with Liberation Sans (same metrics: em 2048, typo ascender 1491, typo descender -431,
hhea ascender 1854, descender -434, line gap 67).

## What the original does

- **First baseline: the font's typographic ascender (OS/2 `sTypoAscender`) below the box's top.** Screenshot rows
  583 to 632 hold "This" (no descenders), so the baseline is at screenshot row 633, page y 1694: 50.1 px below the
  top. Arial's typo ascender is 0.728 em = 50.55 px. R20's kawoszeh sample (baseline 0.74 em, typo ascender 0.74)
  fits the same rule. Not the hhea or Windows ascent (0.905 em = 62.8 px for Arial).
- **Line pitch: `LineSpacing` x (typo ascender + typo descender).** The three baselines are at screenshot rows
  633, 712 and 791: 79 px apart (1.138 em). 1.2 x 0.9385 em = 78.2 px unrounded; 1.2 x (51 + 15), the two
  metrics rounded to whole page pixels first, is 79.2 px and fits a little better. Not 1.2 em (83.3 px) nor the
  hhea line height with its gap (1.150 em = 79.85 px, 1.7 px off over two lines).
- **Only whole lines are shown.** The fourth line's baseline (285 px) is inside the 295.6 px box, but the
  original does not draw it: its descent (14.6 px) would end below the box. So a line is drawn when its baseline
  plus the typo descender is inside the box (the first line always). "The line pitch times the line count fits
  in the box" gives the same answer here; one sample does not tell them apart.

## What openscrap does

`src/page_render/text.rs`, `journal_baselines`: the first baseline at the line's font's typo ascender, each next
one `JOURNAL_LINE_SPACING` x (typo ascender + descender) lower, unrounded; a line drawn while baseline + typo
descender is inside the box. Parley lays the words out and breaks the lines; each line is then moved to its
baseline. `tests/page_render_journal.rs` checks it against the screenshot: each line within 1 px.

## Open

- Whether the original rounds the metrics to whole pixels (79.2 px pitch) or not (78.2 px). Needs a sample with
  more lines or a bigger font.
- Other line spacings than 1.2, fonts with `USE_TYPO_METRICS` unset and very different typo and hhea metrics,
  mixed fonts in one box: not sampled.
