# The empty photo frame's prompt, measured in the running original (F24)

The prompt "Double-click to / select a photo" inside an empty photo frame (a template's photo slot with `File=""`).
It was measured in Scrapbook MAX! 2.0.7 running under Wine, at 100% zoom, on the Crafty Charm template's page 1.
Screenshots are in the git-ignored `context/screenshots/f24/` (`crafty-48.png`, `crafty-100.png`).

## How it was measured

- A copy of the full install's prefix (`context/wine-f24`) and a private Xwayland (`:44`), as in the R12 recipe.
- The template's unpacked folder (`context/dumps/r3/crafty`) was copied into the prefix's Documents folder, with `_sbm_template.sbm` copied to `crafty.sbm`.
  - Passing that file's Windows path to `Scrapbook MAX!.exe` on the command line opens it.
- Zoom: Ctrl + mouse wheel over the page, through XTEST. Each wheel step adds about 4%, from 48% (Fit All) to 100%.
  - Clicks on the menus and the status-bar zoom list did not open them here. The wheel and the keyboard worked.
- Page coordinates come from the status bar's cursor cell. At 100% zoom with the view scrolled, screen (877, 420) showed page (1788, 591), so page = screen + (911, 171).
  - **T27 found this reading 27 px off vertically.** Measured again with two status-bar readings that agree and checked
    against a frame's straight grey edge (within 2 px), the rows below are 26 to 27 px lower than F24 wrote. The
    columns were right. The corrected rows are given below.

## Findings

- **Colour:** the letters are exactly 128,128,128, on the frame's 201,201,201. The edge pixels are anti-aliased between the two.
- **Font:** Arial's shapes and proportions.
  - The x-height to ascender ratio is 37/51 = 0.725 (Arial 0.725).
  - The line widths match Liberation Sans (Arial's metric twin, used here by Wine) at one em size for both lines.
- **Size:** 71 page pixels to the em on the 200 pixels-per-inch page, which is 25.6 pt.
  - First line's ink: 457 px wide (6.434 em in Liberation Sans).
  - Second line's ink: 436 px wide (6.157 em).
- **It scales with zoom:** the first line is 220 screen px at 48% and 231 at 50%. That is 458 page px either way, the same as at 100%. So the prompt has a fixed size on the page, not on the screen.
- **Line spacing:** the baselines are 67 page px apart, which is 0.942 em. That is less than the font's own line height (1.15 em).
- **Place:** centred across the frame. The upper-right frame's centre is (1788, 611) from its rectangle in the file, and the lines' ink is centred on 1788 and 1786.5.
  - Vertically, the first baseline is 16 px above the frame's centre and the second is 51 px below it. So the midpoint between the baselines is 0.247 em **below** the centre. (F24 wrote 43 above and 24 below, 0.134 em above: its rows were 27 px too high.)
  - In the 48% screenshot, the lower-left frame's prompt is the same distance from its frame's centre (within 1 px).
- **Level:** both crafty frames look like diamonds, but the frames themselves are not turned (their corner points are
  level in the file): the frame embellishment on top hides the grey square's corners, as the resized frames of T27
  show. Whether a turned frame turns its prompt is not known.
- Ink boxes at 100% (page px), upper-right frame:
  - Line 1, "Double-click to": columns 1560 to 2016, rows 544 (top of the tall letters) to 595 (baseline).
  - Line 2, "select a photo": columns 1569 to 2004, rows 610 to 676 (bottom of its descenders), baseline 662.

## Frames of other sizes (T27)

The same template with only the two frames' corner points changed in the `.sbm` (copied to `C:\t26\sizes`, prefix
`context/wine-t26`), opened in the running original at 100%. Screenshots in `context/screenshots/t26/` (`sizes-*`,
`wide-*`, `tall-*`, git-ignored).

- **The prompt scales with its frame**, as if it were a 4:3 picture fitted inside the frame, keeping its shape:
  scale = the smaller of (frame width / 1038.4 px) and (frame height / 778.8 px).

| Frame (page px) | Scale (line 1 ink / 457) | Line 1 ink: columns, top, baseline | Line 2 baseline, columns |
|---|---|---|---|
| 1038 x 1038 (the template's) | 1.00 | 1560-2016, 544, 595 | 662, 1569-2004 |
| 727 x 727 | 0.700 | 1628-1947, 563, 599 | 646, 1634-1938 |
| 519 x 519 | 0.501 | 479-707, 1772, 1797 | 1830, 484-701 |
| 1038 wide x 519 tall | 0.665 | 1636-1939, 566, 600 | 644, 1642-1931 |
| 519 wide x 1038 tall | 0.501 | the same as 519 x 519 | the same |

- The wide frame gives 0.665, not 0.5 or 1: so it is neither the width, the height nor the smaller side alone. A box
  778.8 px tall (0.75 of 1038.4) gives 0.667, within the measurement.
- The line spacing (0.942 em) and the place (centred across, the baselines' midpoint about 0.24 em below the centre)
  scale with it: 0.247, 0.232, 0.211 and 0.234 em in the four frames that differ. The spread is about one pixel.

`src/page_render.rs` draws the prompt from these numbers (`EMPTY_FRAME_PROMPT_*`, `empty_frame_prompt_scale`).
`tests/page_render_frames.rs` renders the crafty page at 200 ppi, and with the frames resized as above, and compares
it with these ink boxes.

## Open

- Why the prompt sits below the frame's centre, and why 4:3: the rule was not found in the program. It is measured
  from five frames of one template.
- Turned frames: the prompt stays level, but whether a turned frame scales it by its own sides was not tried.
- The original's own font under Windows. Wine draws Arial with what it has, and the widths match Arial's metrics, so the shapes should be the same.
