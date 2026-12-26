# F32: cut, copy, paste, delete, arrange and the arrow keys

Cut, Copy, Paste and Delete work in the page editor. The four Arrange commands work. The arrow keys move the selection. The copies go on top, and Undo takes them back off.

## What was built

- Files:
  - `src/editor/clipboard.rs`: cut, copy, paste, delete (new file).
  - `src/editor/arrange.rs`: the four Arrange commands and the arrow keys (new file).
  - `src/project_model.rs`: `CopiedItem`, `LoadedPage::copy_item` and `LoadedPage::paste_item`. The whole saved object travels with the copy.
  - `src/editor/pages.rs`: undo of a layer change selects its items. Copy and paste work on the shown page.
  - `src/model.rs`: ids are never given twice, also after Undo.
  - `src/app/edit.rs`, `src/app/commands.rs`: egui's Copy, Cut and Paste events count as Ctrl+C, Ctrl+X and Ctrl+V.
  - `src/app/help.rs`: the About box also holds back a pasted picture.
- Tests: `tests/editor_clipboard.rs` (15 tests). `tests/app_menus.rs` changed, because Cut is built now.

## Decisions

- Copy takes the object as the project file would save it at that moment. So everything the page model does not show comes along: outline, spacing, pinned, own shadow.
- The clipboard lives in the editor. Copy also puts one short line of text on the system's clipboard. With an empty system clipboard, egui never reports Ctrl+V.
- Exchange with the original, or with a second window, is a follow-up.
- An item id used to be given again after an Undo. A new caption could then be saved with the undone copy's properties. So a page put back by Undo keeps counting on.
- A key pressed during a drag ends the drag as an Undo step of its own.
- Undo of an Arrange step selects its items again. The original does that too.

## Not built

- Pinned objects still move, as the page model has no pin yet (F33).

## How the original was measured

- Original 2.0.7 under Wine.
- Scripts, screenshots and the clipboard text are in `context/screenshots/f32/`. That folder is git-ignored.
- Wine prefix copy: `context/wine-f32`.
- The clipboard text was read with python-xlib.
- Same input, same steps in both apps: a paper scrap, a pinned photo and a caption, copied and pasted on their page and on a second page of half the resolution with another shadow. The two saved files hold the same objects: names, points, sizes, shadows. The differences left are what the original fills in on any save (the font's name, the `OutlinePipeline` element, the thumbnail) and one shadow angle in its 16th digit.
- The original opens our saved file and shows both pages as its own.

## How openscrap was checked

- Besides the tests, the real window was driven with xdotool: Ctrl+C, Ctrl+V, Shift+Down, Ctrl+X, Page Down and Ctrl+V on a caption. Each did what it should, and the Edit menu showed the commands lit.

## What failed

- The first version gave every Global shadow the new page's settings. The comparison showed that the original does so only when the shadow is on. Fixed.

## Second session

Opened again on 2026-12-26. F32 was built in 533862e but never ticked, so a second session checked it on today's main.

- Passed: all 15 tests in `tests/editor_clipboard.rs`. The full gate passed too: all tests, format and clippy.
- A spec review, reading code only, found two things nobody had written down:
  - New and Open empty the clipboard, so Paste is grey after opening another scrapbook. The cause is the code in `src/editor/pages.rs` that shows another scrapbook (added by F37). It is not fixed here. A copied picture names a file in the first scrapbook's Resources folder. Carrying the clipboard over without that file would show a missing picture, or another one with the same name. Noted on F67.
  - An object of a group that is brought above an object outside the group shows there. Saving puts the whole group at its lowest member's layer (`src/project_model.rs`, about line 1042). So the object is back down after a reload. Noted on F33.

## Not verified

- Names of embellishments, journal text and ribbon text after a paste. Assumed to follow photos, captions and paper scraps.
- Objects inside a group. The page model lays groups out flat (F33).
- The layer of a group's object after save. This was found by reading the code, not run.
- Whether the original can paste into another scrapbook. Not tried. Its clipboard is the system's, so it is expected to.
- The original on Windows. Only Wine was used.
- Our window on Wayland. It ran on a private X display.
