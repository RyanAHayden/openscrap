# T22: page tabs and per-page Undo compared with the original

## What

- Ran F13's skipped check: the original's page tabs and Undo across pages.
- The original needs no activation (R6), so it was run.
- Findings are in research/page-tabs.md.

## How

- Built the two-page test project from t21's s-photo copy, with the page duplicated as "Page 2". Folder: context/dumps/t22.
- Wine prefix copy: context/wine-t22.
- Recipe as R11 and T12:
  - headless sway
  - rootful Xwayland on :47
  - `wine explorer /desktop=sb,1270x860`, with the project passed on the command line
- Input by python-xlib XTEST.
- Screenshots with `import -window root`.

## Findings

- Tabs look: the original draws a white raised shown tab, open to the page, with flat other tabs on a black baseline. See research/page-tabs.md.
- Undo is one history across pages. Ctrl+Z on one page can undo an edit made on another. openscrap keeps Undo per page; follow-up F19 covers this.

## Changed

- src/editor/pages.rs draws the tabs as the original does:
  - white raised shown tab, open to the page
  - flat other tabs on a black baseline with a grey closing line
  - page icon
  - light strip and gap down to the stage, closed by a grey line, as the original's rows run
  - icon 11x14, tabs start 5 px in (fixed after the spec review, which found them 1 px off)
- Tabs report as accessibility tabs with the page name, so tests still find them by label.

## Test

- tests/editor_open.rs `screenshot_of_the_page_tabs` saves target/tmp/editor-shots/page-tabs.png.
- The test checks that the tabs sit side by side, that the shown tab has no dark baseline under it, and that the other tab has one.
- It also pins the rows right of the tabs to the original's, top to bottom: strip 245, black baseline, white line, light rows, grey 166 line, stage 220.
- Looked at the shot beside the original's crop (context/screenshots/t22/tabs-*.png): same layout and colours. Left different: the font (egui's default) and the icon's gradient.

## Follow-up

- F19: Undo and Redo as one history for the whole project.

## What got in the way

- The edit tool refuses files under context/, because it is a link to the main checkout. So the test project was edited in the scratchpad and copied in.

## Left behind

- context/wine-t22: Wine prefix copy, about 940 MB.
- context/dumps/t22.
- context/screenshots/t22.
- All are git-ignored.
- Wine, Xwayland and sway are stopped.

## Not verified

- (a) The tabs on real Windows. Wine draws the tab control with its own theme, so colours may differ there.
- (b) The original's tab font (the system font) against egui's default font. Not matched.
- (c) The tab's right-click menu, rename by double-click, and tab overflow with many pages. Not looked at; not part of this check.
- (d) Per-page Undo in openscrap was not changed. Follow-up F19.
- (e) Undo of other kinds of change (add, delete, properties) across pages. Only moves were tested.
- (f) Whether the original's Undo levels (10) count across all pages together. Not tested.
