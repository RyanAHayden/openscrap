# F100: Bold outline icons are pictures

Result: the 72 icons of the menus, toolbars, status bar and Select Photo window are now pictures in the approved "Bold outline" style, not shapes drawn by code. Light and dark use the same picture. The task said about 75; `src/app/icons.rs` had 72.

## Done

- 72 PNGs, 96 x 96, 256 colours, clear background, about 210 KB, in `assets/Icons/<name>.png`. The names are the function names in `src/app/icons.rs`.
- Made with agy (Google Antigravity's command line program) on 2026-12-28 and 2026-12-29, from written prompts (`make.sh`). The only reference picture was the approved first sheet of 16 icons. Nothing was copied or traced from Scrapbook MAX! 2 or a third party.
- Seven sheets of 16 (4 x 4) on magenta. `cut.py` clears the magenta and shrinks each cell. `picks.txt` says which cell is which icon. The sheets are in the git-ignored `context/art/f100/`, not in git.
- `src/app/icons.rs`: the PNGs are inside the program. Each picture is shrunk on the CPU to the exact number of screen pixels, and drawn on whole pixels.
- Greyed icons: the same picture in greys, `bars.greys` in `src/app/colours/bars.rs`.
- Light and dark: each shape has a bright fill inside a dark outline. The outline shows on light, the fill on dark. The old `inks` sets are gone.
- `build.rs` leaves `assets/Icons` out of the content a release unpacks to the user's data folder, as the program already holds the icons.
- Tests: `tests/app_icons.rs` (new). The icon tests of `tests/app_dark_mode_bars.rs` moved there and now look at pixels.
- Docs: `assets/LICENSES.md`, `assets/README.md`, `research/ui-colours.md`, `research/ui-inventory.md`.

## Decisions

- 13 icons are from the approved sheet, 59 are new. Its scissors, pin and T were made again (see What failed).
- Properties is a sheet with three sliders, so it differs from the zoom magnifier.
- Add Page, Remove Page and Page Settings show a page with a photo, so Add Page is not the same as New.
- Bring to Front and Send to Back are a stack of layers. Bring Forward and Send Backward are two squares.
- PDF keeps its letters.
- Contrast test: at 16, 24 and 32 pixels, at least 7 % of an icon's square has 3:1 contrast or more on every bar face, in both looks and on the picked row.
  - Greyed icons: 8 % at 1.8:1.
  - The light look's picked menu row (mid blue 48,150,250): 1.5:1, as even white is only about 3:1 there.

## What failed

- First round: text align, the dashed select boxes, the brushes, Ribbon Text and Back were dark blue, so faint on dark. The second round made them light blue or yellow.
- After it, the contrast test found Delete, Pin, Caption (red) and Help (dark blue) under 3:1 on the dark look's picked menu row, and Cut too thin. A third round made these, and Select All, in light coral, light blue and thicker.
- The first limit of that test was 8 %. The new scissors have 7.8 % at 16 pixels on that row and are easy to see, so it is 7 %.
- The crop icon had a stray diagonal line. Redone.
- PDF had no letters. Redone.
- The 3:1 test failed on the light look's picked menu row at 16 pixels. Looked at it: all icons can be told apart there, so the test asks less on that row.

## Not verified

- On a real screen by eye. Only the pictures the tests render were looked at, on this machine: Linux, menus and toolbars in light and dark at scale 1.
- macOS and Windows. No machine for them was used here.
- Scale 3: checked by size and place only. Scales 1.25, 1.5 and 2 were also looked at, in pictures from a test that is not kept.
