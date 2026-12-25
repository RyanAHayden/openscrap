# T32: the crafty ribbon against the original's Save As Image

B4 and R20 both skipped one check: Save As Image of the original at full size, compared with our render of the crafty ribbon text. This entry runs that check.

## What I did
- Ran Scrapbook MAX! 2.0.7 under Wine, on a copy of T26's prefix (`context/wine-t32`). Headless sway, rootful Xwayland on `:52`, Wine desktop at 1600x1300. Input went through XTEST, from a python-xlib helper kept in the session scratchpad (not committed).
- Opened `C:\t26\crafty\crafty.sbm`, the Crafty Charm template.
- Save As Image is not in the File menu. It is on the page's right-click menu, with Paste, Photo, Embellishment, Paper Scrap, Caption, Ribbon Text, Journal Text and Settings.
- The dialog opened with these defaults:
  - filename `C:\users\<user>\Pictures\crafty - Page 1.jpg`;
  - preset Full Size, JPG, quality 90;
  - width and height 0 x 0, greyed out.
- Changed the type to PNG. The extension followed, and a "Make background transparent (save as embellishment)" box appeared. I left it unticked.
- Changed the filename to `C:\t26\t32-page1.png`. Not Pictures, because Wine links that folder to the real home folder.
- OK wrote the file in a few seconds, with no other prompt.
- The PNG is 2400 x 2400, 8-bit RGB, no alpha. So Full Size gives one image pixel per page pixel (a 12 in page at 200 per inch).
- Screenshots, both git-ignored:
  - `context/screenshots/t32/crafty-page1-full.png`, the export;
  - `context/screenshots/t32/ribbon-theirs-ours-diff.png`, a theirs / ours / difference strip.

## Measurements
- I measured the ribbon's purple ink with the same purple rule and plaid mask as B4's test.
- Original: page x 1449 to 2198, rows 1866 to 2119, 21814 px.
- Ours (200 ppi, the install's kawoszeh): x 1443 to 2206, rows 1870 to 2138.
- Centroids: original (1796.0, 2009.3), ours (1797.4, 2011.6).
- Coverage: ours covers 0.535 of the original's ink in place. The best is 0.577, with ours moved 3 px left and 4 px down.
- R20's 48% reading (1446 to 2194) agrees with these within 3 to 4 px.
- So B4's fix holds at full size. No product change.

## Added test
- `the_crafty_ribbon_matches_the_originals_saved_image`, in `tests/page_render_text.rs`.
- It checks three things:
  - the first ink column is within 8 px of the original's;
  - the last ink column is within 16 px;
  - ours covers more than 0.5 of the original's ink in place.
- It skips when the `context/` files are missing.
- It passes. It prints "theirs x 1449 to 2198, ours x 1443 to 2206; ours covers 0.53".

## Seen but not changed
- At the bottom of the arc (the "n" of Ribbon, around page x 1840), our letters reach about 19 px lower (2138 against 2119).
- At the right end (around x 2160), our "t" reaches about 30 px higher (1915 against 1947).
- So the letters turn a little differently, as T26 also saw.
- The journal text and the tag sit a little lower in ours. That is B5, already filed.

## What failed along the way
- Nothing notable. The File menu was tried first for Save As Image.

## Not verified
- The letters' turning difference at the arc's bottom and right end. Not explained, not changed.
- The drop shadow and the heavier strokes. Openscrap does not draw them.
- JPG, TIF, and the Standard, Web/Email and Custom presets. Only Full Size PNG was saved.
- Real Windows was not used. Wine ran the check.
