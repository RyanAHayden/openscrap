# Page Settings: Background and Size (F43)

Findings and decisions from F43. No original program was run for this (clean-room). Known facts come from
`research/ui-inventory.md` section 5 and `research/project-format.md`. Terms are in GLOSSARY.md: Page model,
Project file, Original install, Gallery set, Picture picker, Page renderer, Page tabs.

## The window

- Page > Settings opens a plain window titled "Page Settings". It has two tabs: Background and Size.
- Bottom right: OK, Cancel, Help. Help opens the Pages topic of the help.
- Background tab:
  - Preview: the page on a checkerboard, in the page's shape.
  - Background color.
  - Background image (checkbox), with Select...
  - Tile image.
  - Transparency, 0 to 100.
- Size tab:
  - Presets: 4K - Wide (3840 x 2160) first, then the 13 presets and Custom (list in `research/ui-inventory.md`,
    "Blank Project Defaults"). 11 by 8.5 inches at 400 per inch also shows as Letter - Wide. See `research/preferences.md`.
  - Width and Height.
  - Size units: Pixels, Inches, Centimeters.
  - Resolution, and Resolution units: Pixels/Inch, Pixels/Centimeter.

## Known from the format notes and followed

- Page pixels are rounded to the nearest pixel.
- Switching the resolution unit to Pixels/Centimeter turns 200 into 78.74 and the preset into Custom.
- Switching only the size unit leaves the resolution as it was.
- Transparency 50 saves `ImageAlpha` 127 (cut down, not rounded up).
- Unticking the background image keeps `ImageFile` and `ImageAlpha` in the file.
- The question when the page size changes: "Would you like Scrapbook MAX! to change the layout of your objects to
  fit the new page size?" with Yes, No and Cancel.
- Codes: `HeightWidthUnit` 0 = pixels, 1 = inches, 2 = centimeters. `ResolutionUnit` 0 = Pixels/Inch,
  1 = Pixels/Centimeter.

## Decisions (research was silent)

- The whole window is one Undo step. Nothing changes, and no file is copied, before OK.
- Ticking Background image with no picture yet opens Select at once. Cancel there leaves it unticked.
- Tile image and Transparency are greyed while Background image is unticked.
- Select opens the gallery's Backgrounds (window title "Select Background"). Browse picks a file from disk.
  With no gallery, it starts on folders.
- The page's background color shows behind a see-through picture, and behind a picture with see-through pixels.
- A tiled background or paper scrap repeats at one picture pixel per page pixel, at the page's own resolution.
  Before, it always used 200.
- The question is asked only when the size in pixels changed and the page has objects: with the same pixels Yes and
  No would do the same. Cancel goes back to the window.
- The original's extra copy of a background in `Resized` is not written, as in `research/new-scrapbook.md`.
- No: objects keep their size and their place in pixels, counted from the top-left corner.
- Yes: everything is scaled by one factor, the smaller of the width and height ratios, and centered on the page.
  That covers letters, outlines, shadows, pinned and locked objects too, so the layout keeps its shape.
  Objects of a kind openscrap does not know are not moved.
- Limits: 1 to 30000 pixels a side. Resolution up to 2400 pixels per inch, and at least 1.
  A page that is already over them keeps its size until a size field is changed.
- A comma is read as a decimal point.
- A wrong value is said on OK. Then the window is back, to fix it.
- Picking a preset sets its own unit and resolution: 4K - Wide sets pixels at 400 per inch, the others inches at 200
  pixels/inch. A size shows as a preset only when width, height, unit and resolution all equal that preset's. The one
  exception is 11 by 8.5 inches at 400, which still shows as Letter - Wide, since blank scrapbooks started with it.
  Custom in the list changes nothing.
- Sizes are shown and saved with the fewest decimals that still give the same whole number of pixels.
  Example: 2362 px at 78.74/cm shows as 30 cm.
- A page given in Pixels/centimeter is now read as that. Before, its resolution was taken as per inch, so it came
  out 2.54 times too large in inches.
- The color button opens our own small box (a table of colors, plus Red, Green and Blue), not Windows' color
  window. egui's own picker has a button whose symbol is not in the app's font.
- A picked background is read beside the window, not on the window's thread. OK gives the page what was read.
- OK pressed before the background is read waits, with a busy pointer. Cancel and Escape work while it waits.
- A background file that cannot be read is told at OK, and the window stays.

## Not verified

- What the original does on Yes for a page of another shape.
- The original's limits (pixels, resolution).
- The title of the original's Select window.
- Whether the original asks the question when only the units changed. One note saw it asked on a Pixels/Centimeter
  switch.
