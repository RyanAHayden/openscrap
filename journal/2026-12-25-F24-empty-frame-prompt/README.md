# F24: the empty frame's prompt checked against the running original

F16 and F17 drew empty photo frames grey with the "Double-click to / select a photo" prompt. Its font, size and colour were only guessed from 136 px page images. This entry measures the running original at 100% zoom and fixes the prompt to match.

## What I did
- Ran Scrapbook MAX! 2.0.7 under Wine on a private Xwayland (`:44`) with a copy of the full install's prefix (`context/wine-f24`). It is not activated, but it opens projects.
- Opened the Crafty Charm template by passing its `.sbm` path on the command line, after copying the template's unpacked folder into the prefix.
- Zoomed to 100% with Ctrl + wheel and took screenshots (in `context/screenshots/f24/`). Read page coordinates from the status bar.
- Findings, in `research/empty-frame-prompt.md`:
  - Colour: 128 grey, as F17 guessed.
  - Font: Arial (its shapes and widths).
  - Size: 71 page px to the em, which is 25.6 pt (F17 had 26).
  - Line spacing: 0.942 em (ours used the font's 1.15 em, so our second line sat 19 px too low).
  - Place: the midpoint between the two baselines is 0.134 em above the frame's centre. Ours was centred on the layout box, 23 px too low.
- `src/page_render.rs`: the prompt names Arial (falling back to sans-serif) and is drawn at 25.6 pt with 0.942 line spacing. It is placed by its baselines. New constants: `EMPTY_FRAME_PROMPT_FONT`, `EMPTY_FRAME_PROMPT_LINE_SPACING`, `EMPTY_FRAME_PROMPT_RAISE`.
- `tests/page_render_frames.rs`: a new test renders the crafty page at 200 ppi and compares the prompt's ink with the original's at 100%. Both lines' ends and both baselines are within 3 px (they come out within 2), and the ink is 128 grey.
  - Our render and the original's screenshot, cropped side by side, look the same.
- The older 136 px page-image test sampled one point at the edge of the prompt's "s", which the moved prompt now touches. I moved that point beside the prompt, clear of it.

- After the spec review:
  - The prompt names "Arial, Liberation Sans", so it does not depend on fontconfig mapping Arial to Liberation Sans. `TextLayouts::layout` now tries a comma-separated list of font names in order.
  - The test checks the lower-left frame's prompt too: it sits the same way on its frame's centre.
  - Fixed the line-spacing comment so its numbers give 0.942.

## What failed along the way
- Clicking menus (View) and the status-bar zoom list opened nothing in the screenshots. The window had been resized through X, which may have upset Wine's idea of where it is. Ctrl + wheel and the keyboard worked, so I used those.

## Not verified
- The prompt in frames of other sizes: both crafty frames are 1038 px square, so whether the prompt keeps its size or scales with the frame is unknown.
- The rule behind the 0.134 em raise: it is measured from this one template's two frames, not read from the program.
- The original under real Windows with real Arial: Wine used its own Arial substitute. The widths match Arial's metrics, but the shapes were not compared against real Arial.
- The 1 px differences at 100% (top of line 1 at 516 vs 518) are left as they are. They are below what the screenshot can settle.
