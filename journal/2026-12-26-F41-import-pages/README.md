# F41: Page > Import

Page > Import adds pages from another saved scrapbook. The Import Page window lists the scrapbooks on the left and their pages on the right. Pictures are copied into the open scrapbook when it is saved. The original's rules are in `research/import-pages.md`.

## What was built

- Files:
  - `src/app/import_pages.rs`: the Import Page window (new file).
  - Hooks in `src/app/page.rs`, `src/app/page_dialogs.rs`, `src/app/page_dialogs/theme_page.rs`, `src/app/open.rs` and `src/app.rs`.
  - `src/editor/render.rs`: `Editor::picture_of`.
- Tests: `tests/app_import_pages.rs` (9 tests, new file).

## Decisions

- Same name, numbered: a page whose name is taken gets a number, "Trip Page 1 (2)". The original allows two pages with one name here. openscrap does not, because Add and Rename allow no two equal names.
- Nothing picked: "Please select one or more pages." The original shows a Select a Theme box instead.
- At 250 pages: Import says "openscrap is limited to 250 pages." at once, without opening the window. When only some pages fit, those are added and one box says how many were not.
- Pictures wait until the save: they go into a temporary folder of the app's own first, as theme pages do. So the source scrapbook can be deleted in the meantime. Cancel, or closing without saving, leaves nothing behind. Only a save copies the pictures in. Why: the source can be deleted meanwhile, and a cancel should leave nothing behind. The original copies at once.
- The source scrapbook is never written to. The original writes its missing `.ptn` files and its `.sbm`. openscrap draws the pages fresh when there is a graphics card. Without one, it shows the `.ptn`, else the blank sheet.
- A picture named by a full path is copied in too.

## How it was measured

See `research/import-pages.md`. The original ran under Wine. The window's layout, its picks and its boxes were read from screenshots. The Wine run used a private headless sway and Xwayland on :91. Scripts are in `context/screenshots/f41`.

## Checked

- 9 tests in `tests/app_import_pages.rs`.
  - Two pages are drawn after the source folder is deleted, before and after the save and reopen.
- The window was driven in the test harness on Charm1, a five-page scrapbook the original made.
  - The pages were drawn like the original's.
  - The first draw took about 1 s in a debug build.
- The pictures were looked at.

## What failed

- At first the window showed 2 pages a row, not 3. It is 3 now.
- The test's custom shape was not saved. openscrap cannot save a changed shape yet, so the test writes the shape into the file itself.

## Review

- Fixed: a picture that is not in the source scrapbook's own folder (the install's, or a missing one) kept its name with no check. The imported page could show another picture of the open scrapbook. It gets a free name now, and a test covers it.
- Kept: the scrapbook's name before the page's, Shift-click, arrow keys and double-click. The original has them.
- Filed: B18, a theme page added with Page > Add can show the scrapbook's own picture when two have the same file name.

## Not verified

- Windows and macOS.
- A real mouse in a live window. Only the test harness was used.
- Very large scrapbooks in a release build.
- The original opening a scrapbook that has imported pages saved by openscrap.
