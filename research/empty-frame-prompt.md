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
  - Vertically, the first baseline is 43 px above the frame's centre and the second is 24 px below it. So the midpoint between the baselines is 0.134 em above the centre.
  - In the 48% screenshot, the lower-left frame's prompt is the same distance from its frame's centre (within 1 px).
- **Level:** the prompt is not turned with the frame. Both crafty frames show as diamonds, and their prompts are level.
- Ink boxes at 100% (page px), upper-right frame:
  - Line 1, "Double-click to": columns 1560 to 2016, rows 518 (top of the tall letters) to 568 (baseline).
  - Line 2, "select a photo": columns 1569 to 2004, rows 585 to 649 (bottom of its descenders), baseline 635.

`src/page_render.rs` draws the prompt from these numbers (`EMPTY_FRAME_PROMPT_*`).
`tests/page_render_frames.rs` renders the crafty page at 200 ppi and compares it with the ink boxes above.

## Open

- Whether the prompt keeps the same size in a frame of another size. Both crafty frames are the same size (1038 px square).
- Why the prompt sits above the frame's centre: the rule behind 0.134 em was not found in the program. It is measured from one template.
- The original's own font under Windows. Wine draws Arial with what it has, and the widths match Arial's metrics, so the shapes should be the same.
