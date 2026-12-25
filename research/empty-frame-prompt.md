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
  show. **A turned frame turns its prompt with it, about the frame's centre** (see the section below).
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

`src/page_render/frames.rs` draws the prompt from these numbers (`EMPTY_FRAME_PROMPT_*`, `empty_frame_prompt_scale`).
`tests/page_render_frames.rs` renders the crafty page at 200 ppi, and with the frames resized as above, and compares
it with these ink boxes.

## Bigger and turned frames (T30)

The same template, with the two empty frames made bigger or turned. Checked in the running original at 100% zoom,
under Wine.

- **How:**
  - Prefix copy `context/wine-t30` (from `context/wine-t26`).
  - Files in `C:\t30\frames`:
    - `big.sbm` and `turned.sbm`: only the two empty frames' corner points changed.
    - `bigbare.sbm` and `turnedbare.sbm`: the same, with every other object on page 1 removed. The template's mats
      and diamond borders hide parts of the bigger and turned prompts (`big-start.png` shows that).
  - Screenshots in `context/screenshots/t30/` (git-ignored).
  - Removing the other objects does not move the prompt: `craftybare.sbm` (the template unchanged, other objects
    removed) gives both frames' prompts 457 px wide, at T27's columns and rows plus 1 px (within T27's 2 px
    reading).
- **Recipe:**
  - A private headless sway, its output set to 2800x2700 (`swaymsg output HEADLESS-1 resolution 2800x2700`).
  - A rootful Xwayland of that size, and `wine explorer /desktop=sb,2800x2700`.
  - The whole 2400 px page fits at 100%. Page coordinates come from the page's own edges (page = screen - (193, 177)
    here). The 1500 px frame's grey edges agree on all four sides. No status-bar reading is needed.
  - Exact 100% zoom: Ctrl + wheel steps are about 5% apart, and skip 100% when Fit All starts at 30% (97%, 102%).
    Use the keyboard instead: Alt, then Right arrows to View, Down to open it, Zoom Level, Right, Down six times
    to 100%, Enter.
- **Bigger frames:** scale = line 1 ink width / 457.

| Frame (page px) | Scale (rule) | Line 1 ink: columns, top, baseline | Line 2 baseline, columns |
|---|---|---|---|
| 1500 x 1500, at (880, 20)-(2380, 1520) | 1.446 (1.445) | 1302-1962, 675, 749 | 845, 1315-1944 |
| 1400 x 900, at (20, 1480)-(1420, 2380) | 1.151 (1.156) | 459-984, 1854, 1913 | 1990, 469-970 |

  - The 4:3 box rule holds above full size, for a square and for a height-limited frame.
  - Line spacing: 96 px at 1.446 (0.934 em), 77 px at 1.151 (0.941 em). The 0.942 em still fits.
- **Turned frames:** 30 degrees clockwise, about the template frames' centres.
  - Upper frame: 1038.4 x 519.2, centred (1788.03, 610.97). Lower frame: 1038.4 square, centred (593.04, 1806.01).
  - Measured by turning the screenshot back 30 degrees about each centre:
    - Upper: line 1 columns 1637-1941, top 567, baseline 601. Line 2 baseline 645, columns 1643-1932.
    - Lower: line 1 columns 366-823, top 1740, baseline 1791. Line 2 baseline 1858, columns 375-810.
  - These match the unturned 1038 x 519 frame and the template frame within 1-2 px. The turn back costs about 1 px.
  - **The prompt turns with its frame.** A turned frame scales its prompt by its own sides (0.665 and 1.0), not by
    the box around it (that would give 1.115 and 1.366).
- **Turned frames past the page edge:** in the original's view, they are drawn past it, onto the grey around the page.
- **Drop below centre:** the baselines' midpoint, in page px below the frame's centre, in six frames:

| Scale | 0.50 | 0.665 | 0.70 | 1.00 | 1.151 | 1.446 |
|---|---|---|---|---|---|---|
| Drop (page px) | 7.5 | 11.0 | 11.5 | 17.5 | 21.5 | 27.0 |

  - A plain multiple of the size (T27's 0.24 em) was out by 2.3 px at 1.446, close to the test's 3 px edge.
  - A straight line fits all six within 0.6 px: 0.29 of the prompt's size (em), less 2.8 page px (0.014 in).
  - The code now uses that: `EMPTY_FRAME_PROMPT_DROP` = 0.29, `EMPTY_FRAME_PROMPT_DROP_LESS` = 0.014 in.
  - Why that constant: unknown. It may be whole-pixel rounding in the text drawing.
- **Our renderer now:** the same numbers, within 1 px, in all four new frames (`tests/page_render_frames.rs`,
  `the_prompt_in_bigger_and_turned_frames_matches_the_original`, checks within 3 px).

## Open

- Why the prompt sits below the frame's centre, and why 4:3: the rule was not found in the program. It is measured
  from nine frames of one template (T27, T30).
- Whether the 2.8 px drop shortfall is a fixed distance on the page or on the screen: only 100% zoom was measured.
- The original's own font under Windows. Wine draws Arial with what it has, and the widths match Arial's metrics, so the shapes should be the same.
