# T35: the whole app, start to finish

One scrapbook was made from start to finish with only what openscrap brings and its online photo search. Every box
in research/ui-inventory.md has a tick, a reason or a task id.

## How

- Release build of this branch.
- A private headless sway at 1280 x 900, with its own D-Bus session and its own `XDG_RUNTIME_DIR`.
- An empty home folder. No Scrapbook MAX! 2 was in it, and the app does not look for one.
- The GTK file window, as in T51.
- Mouse: a scratch copy of `research/gui-stack/vpointer` with click, double-click and right-click added. Not
  committed.
- Keys: `wtype`.
- Screenshots: `grim`. Looked at, not kept in git.

## The scrapbook

- Welcome > Create a New Scrapbook > Everyday Bright.
- Page 1:
  - Double-clicked the Empty photo frame. Stock Photos, "sunflower field". Picked a CC0 photo. Adjust to Fit.
  - Custom shape: Oval.
  - Caption changed to "Sunflower Days".
  - Sunflower embellishment added and dragged.
- Page 2:
  - Two more photos: Oil Painting on one, Sepia on the other.
  - New ribbon text "Summer 2026".
  - Journal text changed.
- Pages 3 and 4 removed.
- Saved. App closed with Ctrl+Q, started again, opened from Open Scrapbook.
  - Page 2: the same picture, except the selection outline and the status bar's numbers. Compared by a pixel
    compare and by eye.
  - Page 1: checked by eye.
- Publish To > PDF: 2 pages, 864 x 864 pt (12 in). Looks like the pages.
- Publish To > Images: two 2400 x 2400 JPGs. They look like the pages.

## Then, in the same window

- A page renamed.
- A page imported from the saved scrapbook.
- A template exported. A copy of it imported through the GTK file window, and seen in Add Page.

## Opened and looked at

- Every menu.
- Print Setup, Print, Print Preview. The printer list came after a few seconds. Nothing was printed.
- Preferences, all six pages.
- Customize, all four tabs.
- Image Effects, Eraser, Red Eye Removal, Adjust Color.
- Both right-click menus.
- Page Settings, Organize Pages.
- Help, About.
- Select Image/Pattern, Select Shape, Select Embellishment, Select Paper Scrap.
- Publish to HTML and Save As Image: the windows only.
- Clipart Search: a search with results. None was added.
- A paper scrap added, dragged and deleted. All objects grouped, then Undo.
- A locked photo greys Properties and all Effects.

## Went wrong

- The first typing in the name box lost Ctrl+A and one letter, so the scrapbook was called "My Scrapbookunny Days". With
  a short wait before each `wtype` run it did not come back, so it is taken for the test tool's fault.

## Found

- Seven follow-up tasks filed:
  - B41: Wikimedia photos 1920 px wide or less cannot be added. The original answers 429.
  - C8: take out the four greyed commands.
  - F89: the Edit menu names the step to undo or redo.
  - F90: bundle an English (US) dictionary.
  - F91: say so when openscrap crashes.
  - B42: Chinese, Japanese and other titles show as empty boxes.
  - C9: take out the clipart-search extra, which does nothing now.

## Decisions

- Section 7 of the inventory lists commands known only from the original's program file. Some are built under another
  name and are ticked. Those the original gave no way to reach are not gaps. The reason is written beside each box.
- No photos come with openscrap, and that is not filed as a gap: the project's goal names stock photo search for them.
  So the photos here came from Stock Photo Search, and that step needs the internet.

## Test suite

`cargo test --workspace` on this branch: 880 passed, 0 failed, 7 ignored.

## Not verified

- Boxes ticked by earlier tasks whose window or action was not used by hand again. Examples: each of the 31 effects'
  result, resizing, turning and snapping, dropping a file, bending, Add or Remove Buttons, changing a shortcut, the
  HTML and Save As Image files, adding from Clipart Search. These rest on those tasks' own checks and on
  the test suite.
- Windows and macOS.
- Real printing.
- Whether an install exists elsewhere on the machine. It was not searched for: the clean-room rule forbids using one,
  and the app cannot find one.
- The PDF was drawn by poppler only.
- Page 1 after the reload was compared by eye only, not pixel by pixel.
