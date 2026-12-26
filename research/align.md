# Align: what the original does (F35)

Measured on Scrapbook MAX! 2.0.7 under Wine, on 2026-12-26.
Each command was run from the menu, the project was saved, and the corner points were read from the `.sbm`.
Exact to 0.01 page pixel (the page is 200 dpi).

## Greying

- With To Page off, all 11 align commands need two or more selected objects.
- With To Page on, one selected object is enough.
- To Page itself is always lit, even with nothing selected.

## To Page

- It is a switch. It is off when the app starts, and off again after a restart.
- The Align toolbar's visibility is remembered. To Page is not.
- When it is on:
  - In the menu, its icon sits in a blue box. There is no check mark.
  - On the toolbar, the button keeps a blue outline.

## What counts as an object's edges

- Photos, papers and embellishments: the upright box round the turned outline.
  - Measured on empty photo frames only.
- Caption, journal text and ribbon text: the box round the letters drawn, not the text box.
- A group: its box.

## Left, Right, Top, Bottom, Center

- That box's edge, or its middle, goes to the dominant object's edge or middle.
- With To Page on, the page's edge or middle is the target.
- The dominant object stays put, unless To Page is on. Then it moves too.
- Turns are kept.

## Distribute

- Objects are sorted by the left edge (Horizontal) or the top edge (Vertical) of their box.
- The first and the last stay where they are.
  - Their order uses the left or top edge, not the right or bottom edge.
- The gaps between them are equal.
  - If the objects do not fit, the gaps are negative. The objects overlap by the same amount.
- Two objects: nothing changes. The original still lights Undo.
- Pinned objects are left out, as if they were not there (F33). The second of four frames went to 1051, not 834.
- With To Page on:
  - The first object goes to the page's left or top edge.
  - The last goes to the right or bottom edge.
  - A single object goes to the middle.
- Oddity: some vertical distributes with four or more objects made the gaps 1 page pixel bigger than even, with a smaller last gap.
  - Example: 54.86, 54.86, 54.87, 50.86, where even gaps would be 53.86 each.
  - It is repeatable. The horizontal distribute never did it.
  - The cause was not found.
  - openscrap does not copy it. It makes even gaps.

## Make Same Width and Make Same Height

- The object is scaled as a whole. Its shape is kept, also when MaintainAspectRatio is 0 in the `.sbm`.
- It is scaled about the middle of its box, until that box is as wide (or as high) as the dominant object's box, or the page.
- Journal and ribbon text: the font size grows by the same factor.
- Caption: the saved font size stays. The caption stretches to its box anyway.

## Make Same Size

- The frame gets the dominant object's width and height, measured before its turn. Or the page's.
- The shape is not kept.
- Its own turn is kept.
- Its own top-left corner (of the turned frame) stays where it is.
- Caption and journal text: the text box gets that size. The font size does not change.
- Ribbon text:
  - Its curve is stretched across and down the page. The factors are the target width divided by the letters' width, and the target height divided by the letters' height.
  - The stretch is about the midpoint between its first and last control point.
  - Its font grows by the root mean square of the two factors: sqrt((a² + b²) / 2).
- A ribbon text as the dominant object gives the size of its letters' box.
- A group keeps its shape. It is scaled to fit inside the target.
  - Example: 300x200 against a 265x238 target became 265x177.

## Pinned objects

- They are not moved or resized.
- They can still be the dominant object.
- To Page leaves them where they are (F33).
- Distribute passes over them, as if they were not there (F33).

## Undo

- One step per command.
- Undo keeps the selection.

## Sample numbers

The page is 2400x2400 px at 200 dpi.

- A: 600x400, centre (500, 450), upright, dominant.
- B: 500x300, centre (1350, 450), turned 30 degrees.
- C: 300x700, centre (450, 1450).

B's result after each command (page px):

| Command | B's centre (x, y) | B's size |
|---|---|---|
| Left | 491.51, 450 | not changed |
| Center Horizontal | 500, 450 | not changed |
| Right | 508.49, 450 | not changed |
| Top | 1350, 504.90 | not changed |
| Bottom | 1350, 395.10 | not changed |
| Make Same Width | 1350, 450 | 514.57 x 308.73 |
| Make Same Height | 1350, 450 | 392.31 x 235.38 |
| Make Same Size | 1368.30, 518.30 | 600 x 400 |
| To Page: Left | 291.51, 450 | not changed |
| To Page: Top | 1350, 254.90 | not changed |
| To Page: Make Same Width | 1350, 450 | 2058.29 x 1234.93 |
| To Page: Make Same Size | 1647.73, 1834.33 | 2400 x 2400 |

## How openscrap compares

- A replay of all measured cases matches every frames-only case within 0.05 page pixel.
  - The exception is the vertical oddity. There the difference is 1 to 3 px.
  - The replay is `context/screenshots/f35/replay.rs` (git-ignored). Copy it into `tests/` to run it.
- Text cases follow the same rules. They differ because our renderer draws the letters in other places.
- Letters' boxes in page px, ours against the original (left, top, width, height):

| Text | Ours | Original |
|---|---|---|
| Caption | 207.6, 1131.1, 591.3, 284.5 | 208.9, 1109.6, 597.7, 302.3 |
| Journal text | 1184.6, 1291.6, 248.9, 104.0 | 1246.2, 1267.9, 251.5, 106.8 |
| Ribbon text | 1634.8, 873.5, 318.1, 129.6 | 1620.8, 861.4, 336.6, 132.3 |

- The journal sample is centred text. Since F46 our renderer aligns journal text, so the table above was measured before that.

## Data and tools

All git-ignored, in `context/screenshots/f35`:

- `gen.py`, `gen2.py`, `gen3.py`: make the test pages.
- `sel.sh`, `run.sh`, `do.sh`, `up.sh`: drive the app.
- `pts.py`: prints the positions.
- `*-*-*.sbm`: the saved results.
- Wine prefix copy: `context/wine-f35`.

## Not verified

- Windows. Only Wine was used.
- Real pictures, papers and embellishments. Only empty frames were measured.
- Objects with a shadow or an outline.
- Locked objects.
- Whether To Page survives switching pages, or opening another project.
- Ties in the sort order.
- The toolbar button's chevron.

## openscrap: done in F33

- Pinned objects are not moved or resized now (F33).
- Groups are aligned as one object now, not member by member (F33).
