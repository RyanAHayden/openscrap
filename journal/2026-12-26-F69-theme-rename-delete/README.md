# F69: rename and delete a theme

In Create New Scrapbook, right-click a theme to rename or delete it. Both change the theme's file in the user's own install. The original's rules are in `research/new-scrapbook.md`.

## What was built

- Files:
  - `src/app/new_scrapbook.rs`: the right-click menu with Rename and Delete, the name field under the picture, and what is done for each.
  - `src/template.rs`: the file name for a theme, and renaming a theme's file.
  - `src/app/save.rs`: one new box, the question before a theme is deleted.
  - `tests/app_new_themes.rs`: 8 tests on a fixture install (new file).
  - `docs/help.md`, `research/new-scrapbook.md`: the new behaviour and the original's.

## Decisions

- The same as the original, except:
  - Blank Scrapbook is refused with a Notice. New scrapbooks with one empty page start from it.
  - The list shows the file's real name at once.
  - The taken-name box is titled Notice.
  - An empty name leaves the theme as it was.
  - A click elsewhere takes the typed name.
  - Delete goes to the system's Trash (Recycle Bin on Windows).
  - A read-only install gives a Notice with the reason, for both. Nothing changes.
- A character the file system cannot take becomes `_` in the file's name, as the original does.
- Page > Add's window has no such menu. Its entries are pages, not themes.

## Checked

- 8 tests in `tests/app_new_themes.rs`, on a fixture install:
  - Rename, in the list and in the file.
  - Escape.
  - An empty name.
  - A click elsewhere: on another theme, on OK, and a right-click on another theme.
  - A taken name.
  - Delete, to a stand-in trash.
  - Blank Scrapbook refused.
  - A read-only folder.
- Headless screenshots, with the real install's themes: the menu, the name field and the question.

## What failed

- A click on another theme to end the typing renamed that other theme. The tests caught it. Now the name keeps the theme it was typed for.
- The review found that OK, pressed while a name was typed, made the scrapbook and lost the name; that a right-click then opened a menu that could end up on another theme; and that a theme clicked to end the typing was not picked. All three are fixed and tested.
- The first draft's name field had no accessible label. The test harness caught it.

## Not verified

- Windows and macOS.
- The system's real Trash. The tests use a stand-in. The call is the one Open's Delete already uses.
- A real mouse. The checks were tests and headless screenshots only.
- Whether the original's Delete on Blank Scrapbook really removes it. The question was cancelled, so it was not seen through.
