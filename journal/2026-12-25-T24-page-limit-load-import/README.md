# T24: page limit on load and on Page > Import

Checked the 250-page limit on two paths that T10 did not cover: loading a project over the limit, and Page > Import.
Recorded the results in `research/activation.md` (Live checks section, and its Not verified).

- Test projects: blank projects of 251, 250, 249 and 2 pages. Made by copying the `<Page>` element of R2's
  `s-blank.sbm` with a throwaway Python script (scratchpad, not committed). In git-ignored `context/dumps/t24/`.
- Setup: reflink copy of the full prefix at `context/wine-t24`. Private headless sway (1600x1000), rootful Xwayland
  `:24`, Wine virtual desktop `/desktop=sb,1600x1000`. Project opened from the command line. Clicks via python-xlib XTEST.
  Screenshots: `context/screenshots/t24-*.png` (git-ignored).

## Results

- Load of 251 pages: box "Page Limit Reached", "This edition of Scrapbook MAX! is limited to 250 pages." and
  "1 pages were not loaded.", information icon, OK. Tabs end at Page 250.
- Page > Import, 1 page, at 250 pages: "Warning" box "Warning the maximum number of pages has been reached", then
  "Notice" box "An error occured when importing the page." No page added.
- Page > Import, 2 pages, at 249 pages: same "Warning" box, then "Warning, not all pages could be added to your
  scrapbook." First page added as tab "Copy of My Scrapbook Page 1". Second page dropped.

## Slow part

- Scrolling the tab strip to the end needs one click on the right arrow per tab. About 600 clicks, several minutes.

## Left behind

- Prefix copy `context/wine-t24`. Shared `context/` is outside the worktree, so it was not deleted.
- Projects in `context/dumps/t24/`.
- My sway, Xwayland and wineserver were stopped by pid and `wineserver -k` on my prefix.

## Not verified

- Only one size per path tried: 251 on load; 1 page at 250 and 2 pages at 249 on import.
- No project above 251 pages.
- No import of pages with objects.
- Whether the import message texts are in the exe's string table was not looked up.
- The dropped page on load was identified only by tab names (all pages blank).
- Wine only, not Windows.
