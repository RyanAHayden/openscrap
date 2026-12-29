# T64: Dark Mode in Print and the Publish windows

Done. The windows were already right in dark. No product code changed. One new test, `tests/app_dark_mode_publish.rs`, with 5 tests.

## What I did

- `tests/app_dark_mode_publish.rs` (new): opens these in dark and checks each one.
  - Print Setup, also with Scale to size. Its lists of printers, papers, sources and units. The notice about a wrong size.
  - Print, also with Print to file and with no printer. Printer Properties and its Sides list. The box while it prints, the box after, the file window's box, and the no-printer notice.
  - Save As Image. It is the same window as Publish to Images.
  - Publish to Images, also Custom with PNG. The Preset and JPEG quality lists, the Browse box, Publish Complete, and the overwrite question.
  - Publish to PDF and to HTML, with Publish Complete. HTML's Preset list.
- Checks in each window:
  - Every word is 4.5:1 or more against the face behind it, on a dark face.
  - Greyed words are 3:1 or more. Only the words that should be greyed are greyed.
- The printer is a stand-in. Nothing is really printed. The stand-in is held busy, so the "Printing" box can be looked at without a race.
- Screenshots go to `target/tmp/dark-mode-publish-shots`. There are 29, and I looked at all of them. Nothing wrong was seen.

## Checks made

- Shown to catch a fault: I set the windows' words to grey 120 for a moment in `src/app/page_settings.rs`. All 5 tests failed, with 3.12:1. Then I undid it.
- Ran green 4 times in a row on the finished file, about 30 s each.
- Format and clippy are clean for the file.

## What failed on the way

- The first version copied how the older dark tests read a word's colour. That is the colour asked for. egui fades the drawn letters of words that cannot be used, not that colour. So greyed words looked unfaded to the test.
- The new test reads the colour of the drawn letters instead.
- The older tests still read it the old way. Follow-up T68 fixes them.
- One edit of the test was made with a small script, against the brief. I read the result through.

## Not verified

- The progress box was seen only full (100%), not part full.
- The progress boxes for pictures, PDF and HTML were not looked at. The same code draws them, but they finish too fast to catch.
- Failure notices of publishing (disk full and such) use the same notice box. They were not opened.
- Words under the pointer (hover) were not checked.
- The whole suite is left to the merge gate.
- The tests skip where there is no graphics adapter.
