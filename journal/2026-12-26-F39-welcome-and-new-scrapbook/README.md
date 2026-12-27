# F39: the welcome screen and New, with the themes

openscrap now starts on a welcome screen. Make a new scrapbook from a theme, or open a saved one. File > New shows the Create New Scrapbook window, with the themes of the user's install and a name box. When the install is not found, Find It... asks for its folder and keeps it. The original's rules are in `research/new-scrapbook.md`.

## What was built

- Files:
  - `src/app/welcome.rs`: the welcome screen (new file).
  - `src/app/new_scrapbook.rs`: the Create New Scrapbook window, the name checks and the search for the install (new file).
  - `src/template.rs`: the themes of an install, and making a project from a template (`new_project` and `unpack`).
  - `src/install.rs`: `keep_install` and `kept_install`, which read and write the `install = <folder>` line in the settings file.
  - `tests/app_new.rs`: 16 tests (new file).
  - `docs/help.md`, `README.md`, `research/saving.md`, `research/ui-inventory.md`, `research/new-scrapbook.md` (new file).
- Shared pieces, changed to serve F39:
  - `src/app/open.rs`: the grid of thumbnails, one thumbnail, the column count, and `Browsing::wait_for` for the folder window.
  - `src/app/save/files.rs`: `create`, which writes the project folder.
  - `src/app/artwork.rs`: `name_tab` and `keep_centred`, the lilac frame's name tab and its centring.
  - `src/app/save.rs`: the new boxes, Welcome, the theme window and Confirm Overwrite.

## Decisions

- The window matches the original where it can:
  - The theme list is Blank Scrapbook first, then the install's themes.
  - Blank Scrapbook is the default.
  - The name box holds "My Scrapbook", selected and focused.
  - Empty name, taken name and Cancel behave as in the original.
  - The project is written at once, with its pictures and its thumbnail.
- Left out, and why:
  - "Get More Themes >" leads to the vendor's site.
  - The advert line and the registration box are not part of openscrap.
  - Rename and Delete on a theme would change the user's install. The follow-up is F69.
- Double-click on a theme makes the scrapbook.
- The scrapbook goes in openscrap's own scrapbooks folder.
- It is written to a hidden folder first, then renamed in place. A failure leaves the old scrapbook.
- The `Images\Resized` copy is not written.
- A template file whose name leads outside its folder is refused.
- Without an install, only Blank Scrapbook is offered. Both screens say so, with Find It....
  - Find It... opens the system's folder window.
  - The folder is used at once and kept as `install = <folder>` in `~/.config/openscrap/settings`. Other lines stay.
  - The search order is `OPENSCRAP_INSTALL`, then the settings file, then the search.
  - A kept folder that is gone is passed over and the usual places are searched. A wrong `OPENSCRAP_INSTALL` gives way to the kept folder. (Both came from the review; tested in `tests/cli_install.rs`.)

## Checked

- 16 tests in `tests/app_new.rs`. A blank project and a template project are made from fixtures, saved, and opened again.
- A test that the Crafty Charm project equals the one the original made. It runs when `context/dumps/f39` is there.
- Live, on a private headless sway, with the install read from the settings file:
  - The welcome screen.
  - A theme picked with the keyboard.
  - Crafty Charm made, with its 5 pages, its pictures and its ribbon font.
  - The original, under Wine, opened that scrapbook and showed page 1 the same.
  - Find It... opened the real GTK folder window.

## What failed

- The first Wine start landed on another task's X display (:86). It closed at once, and the run moved to a private display.
- openscrap crashes on a software-rendered display. This is known and filed as B12. A GPU-rendered sway was used.
- wtype keys only arrived when sent in one run, with pauses between them.
- The window did not close after a scrapbook was made. The tests caught it, and it is fixed.
- The first source edits were made with a Python replace script, not the edit tool, against the brief. The result was reviewed in the diff.

## Not verified

- Windows and macOS.
- Picking a folder by hand in the real folder window. It was only seen to open. The answer is tested with a stand-in.
- Pages 2 to 5 of our Crafty Charm, compared on screen in the original. The file is equal, but the pages were not looked at.
- The welcome screen with a real mouse.
- Hints Of Autumn. It is checked only by test (its pages and pictures are found). It was not looked at.
