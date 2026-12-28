# B18: A theme's picture with a scrapbook picture's name

Page > Add could show the wrong picture. A Theme page's picture had the same file name as a different picture in the open scrapbook. The theme's page then showed, and saved, the scrapbook's picture.

## What was wrong

- Pictures are found by name. The scrapbook's own folder is checked first.
- The theme's page kept its names, so it found the scrapbook's picture.

## What was built

- Files:
  - `src/app/page_dialogs/theme_page.rs`: the check, run before the page loads.
  - `src/app/import_pages.rs`: the two name helpers are now visible to the app's other modules.
  - `src/app/save.rs`: no longer re-exports `picture_files`, which nothing else used.
- Tests: `a_themes_picture_named_as_another_of_the_scrapbook_gets_a_name_of_its_own` in `tests/app_pages.rs` (new).

## How it works

Before the page is loaded, each picture it names is checked:

- The name is free: the picture keeps its name.
- The same picture is already there under that name: it is used, not copied again.
- A different picture has that name: the theme's picture gets `name_1`, `name_2`, and so on. The page uses that name.

This is the same rule as Page > Import.

## Decisions

- A picture the theme does not have is taken from the Original install if it is there.
- If it is not there, it stays missing. It gets a free name if the scrapbook has a picture with that name, so it does not show the scrapbook's picture.
- Two pages from different themes with different pictures of one name use the same check. The first theme's pictures are looked up too.

## Checked

- Reproduced first: the new test failed. The theme's page showed the scrapbook's red leaf.
- The new test: a scrapbook page with its own `leaf.png` and background. The theme's page is added twice.
  - Each page shows its own picture before the save, after the save, and after opening the file again.
  - The folder holds `leaf.png` and `leaf_1.png`, once each.
- Test runs pass: `app_pages` (14), `app_import_pages` (9), `app_templates` (13).
- Review was skipped. The diff is small.

## Not verified

- Windows and macOS. File names that differ only in capitals are one file there. This is not handled or tested. Only this Linux machine was used.
- Two themes with the same picture name: no test of its own.
- A picture taken from the Original install: no test of its own.
- The original's own behaviour here. The original was not run (clean-room).
