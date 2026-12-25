# T10: full text of the 250-page message

Re-ran R11's page-limit check on a bigger screen so the message box fits, and recorded the full text in
`research/activation.md`.

- Full text: title "Cannot Add Page", text "Scrapbook MAX! is limited to 250 pages.", information icon, one OK.
- Static cross-check: the exe's string table holds "Cannot %s Page" and "Scrapbook MAX! is limited to %d pages."; the
  length prefix (38) matches the text exactly, so nothing follows "pages.".
- Extra: Page > Duplicate at 250 pages shows the same text titled "Cannot Duplicate Page".
- Setup: private headless sway with a 1600x1000 output, rootful Xwayland `:19` at 1600x1000, Wine virtual desktop
  `/desktop=sb,1600x1000`, on a reflink copy of the full prefix (`context/wine-t10`) so other tasks' prefixes were not
  touched. Clicks via python-xlib XTEST: Add Page toolbar, Blank Page, OK, 249 times (about 2 s each).
- Screenshots: `context/screenshots/t10-page-limit-full.png`, `t10-page-limit-duplicate.png` (git-ignored).
- Nothing failed this time; R11's clip came from the 1280-wide screen.

## Not verified

- Page > Import at 250 pages: not tried (out of scope; Add and Duplicate already show the shared message).
- The load-path message for a project of more than 250 pages: not tried, needs a project file with 251+ pages.
