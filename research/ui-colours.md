# UI colours of the original

Sampled from screenshots of Scrapbook MAX! 2.0.7 under Wine (git-ignored `context/screenshots/R4/`,
`R8/`), with ImageMagick `%[pixel:p{x,y}]`. Wine draws the Windows parts (highlight, dialog grey) with its
own theme, so those may differ on real Windows.

| What | Where seen | RGB |
|---|---|---|
| Selected object outline (default) | Preferences > Environment, "Selected" | 152,176,192 |
| Grouped object outline (default) | Preferences > Environment, "Grouped" | 76,137,22 |
| Pinned object outline (default) | Preferences > Environment, "Pinned" | 130,57,71 |
| Stage background (default) | Preferences > Environment, "Background"; the area around the page | 220,220,220 |
| Selection highlight (Windows/Wine) | Preferences tree, selected item | 48,150,250 |
| Welcome screen artwork | "What would you like to do?" lavender frame | 233,212,245 to 188,157,214 |
| Welcome screen buttons | orange and yellow notes | 244,168,49 and yellow |

## The extras accent against these (T6)

- The first accent, magenta `#d02fc8`, sat far in hue from every editor colour above, but white badge
  text on it reached only 4.27:1 contrast (under the 4.5:1 that small text needs).
- Now `#b824b0` (same hue, about 303 degrees, a little darker). Hue gap to the nearest editor colour, the
  pinned outline, is about 45 degrees; to the selected outline and the highlight blue about 100. Contrast:
  5.4:1 for white badge text, 5.4:1 against the white page, 3.9:1 against the grey stage.
- The lavender welcome artwork is the closest hue (about 30 degrees) but much paler, and extras are not
  drawn on the welcome screen.
- `tests/features.rs` checks the hue gaps and contrasts, so a later change to `ACCENT` cannot drift
  into the original's colours unnoticed.
- A mock-up (magenta outline beside the original's selected outline, drawn on a screenshot of the
  editor) is at `context/screenshots/T6/accent-on-stage.png`; the two are easy to tell apart.
