# D2: help topics for each window

F1 in any window now opens that window's help topic, and the Help window comes up over it. Tests pass, clippy and fmt are clean. One older bug found and filed: B39.

## What I did

Help text (`docs/help.md`):

- Added topics for New scrapbook, Page Settings, Adjust to Fit, Drag and Drop Assistant, Shadow Settings, Spelling window and Customize window.
- Removed stale claims. Only Email, Order Prints Online, Home Page and Online Community are grey. Built-in papers and themes exist.

Help code:

- `src/app/help/topics.rs` (new) maps each window to its topic.
- F1 in any window opens that window's topic.
- F1 in the About box closes it and opens its topic.
- F1 follows the Help command's shortcut, so a re-assigned key works.
- On Customize's Keyboard tab, a key press being assigned is not taken as F1.
- In the main window, F1 keeps the topic being read, as before.
- The Help buttons of Shadow Settings and Page Settings now open their own topic.
- Windows that had no Help button before did not get one.

Tests (`tests/app_help.rs`):

- Presses F1 in each window and clicks the Help buttons. All 10 pass.
- Looked at a screenshot of Help over Preferences.

## What failed or misled

- Some tests ran while `docs/help.md` was still being edited, so they got the wrong topics.
- A default test harness is too slow for a double-click. It needs a step of 1/60 s.
- Publish windows need `editor.attach_gpu`.

## Filed

- B39: lines starting with `###` show the `#` marks as text.

## Spec review

- Fixed: the box after printing opened "Pictures of your pages", now "Printing". It has its own `Printed` step.
- Fixed: the New, Rename, Delete and Reset Menu boxes now open "Changing the menus".
- Fixed: the About box no longer says openscrap reads content from your own copy. B40 was filed for this, then dropped.

## Not verified

- F1 with a system file window open. That window belongs to the system, so F1 goes to it. Not testable here.
- The Publish "working" and "saved" boxes, the Replace and Delete confirm boxes, and the Import Template result boxes were not each pressed with F1. They share the one F1 path and map by their parent.
- Windows and macOS were not run.
- `docs/help.md` was spot-checked against the code, not every line.
