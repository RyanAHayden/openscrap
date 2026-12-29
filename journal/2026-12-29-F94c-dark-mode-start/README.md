# F94c: Dark Mode in the page editor and first screens

Done. The stage, scroll bars, page tabs, Welcome screen, Create a New Scrapbook, Select A Scrapbook and Save As are dark in Dark Mode. Other windows share their frames, and some words in those stay hard to read until other tasks land (see below).

## What I did

- `src/app/colours/page_editor.rs` (new): colours for the stage, the scroll bars and the page tabs. `colours::page_editor::of(ctx)` gives the one in use.
- `src/app/colours/first_screens.rs` (new): colours for the Welcome screen, the lilac windows, the thumbnails and the small boxes. `colours::first_screens::of(ctx)` gives the one in use.
- These take their colours from the new modules:
  - `src/editor.rs`
  - `src/editor/scroll.rs`
  - `src/editor/pages.rs`
  - `src/app/welcome.rs`
  - `src/app/artwork.rs`
  - `src/app/new_scrapbook.rs`
  - `src/app/open.rs`
  - `src/app/save.rs`
- Own modules, so that F94b and F94d merge cleanly. They also change `colours.rs` at the same time.

## Shared colours turn dark too

The lilac window, the thumbnails and the small box are shared. So these also turn dark:

- Import Pages.
- All messages and questions.
- The frames of the page dialogs, the publish boxes, the template boxes and Remove Background.

Words that are fixed to black stay hard to read in dark until their tasks land:

- Import Pages: the "no scrapbooks" text. F94f.
- Organize Pages: the move buttons. F94f.
- Template boxes: F94e, waiting for this.

## Checks made

`tests/app_dark_mode_start.rs`, 6 tests:

- Every word is 4.5:1 or more against its face, in each screen.
- The question and warning signs are readable.
- Stage, tabs and scroll bar fills are right.
- A picked stage colour is kept in both looks.
- The old light colours are written out as numbers.
- Page pixels are equal in light, in dark, and in dark with a picked stage.
- Screenshots go to `target/tmp/dark-mode-start-shots`. All the dark ones were looked at: readable.
- Light against the main branch: the screenshots of `app_new`, `app_open` and `app_view` were made on both. All 22 have 0 pixels of difference. They show the stage, scroll bars, Welcome, New, Open and two message boxes. They do not show the page tabs or Save As: for those, only the numbers in the new test speak. The mark on a sign and the tint on a picked thumbnail moved into the colour set after that; the values are the same.

## What failed on the way

- Most source edits were first made with a script, against the brief. The diff was read through after.

- The whole suite then failed in `editor` and `editor_open`. Two tests there draw the page editor without the app and check the original's light colours, but the test harness asks for a dark look unless told otherwise. They now ask for light. Their checks are unchanged. After that the whole suite (966 tests), format and clippy pass.

## Not verified

- A real window on Windows or macOS. The tests draw with the app's own UI on Linux.
- The whole suite after merging main with F94b in it. The dark mode and page editor tests were run again and pass, and the editor and Save As were looked at beside F94b's dark menus. The merge gate runs the rest.
