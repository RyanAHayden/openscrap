# F38: Open, the Select A Scrapbook window, and the recent list

File > Open... now shows the Select A Scrapbook window. It lists the scrapbooks in Documents, picks one by thumbnail, and has Browse for a file elsewhere. Right-click gives Delete, which sends a scrapbook to the trash. The File menu lists the last ten scrapbooks. Save and Save As now write a `thumbnail.dat`. The original's rules are in `research/opening.md`.

## What was built

- Files:
  - `src/app/open.rs`: the Select A Scrapbook window, Browse, right-click Delete and the Notices (new file).
  - `src/app/artwork.rs`: the lilac frame the window is drawn in. It is here so later windows, such as New in F39, can use it (new file).
  - `src/app/recent.rs`: the recent list, kept in the text file `recent` beside the settings file (new file).
  - `src/app/thumbnails.rs`: makes the 136 x 136 JPEG `thumbnail.dat` (new file).
  - `src/app/save.rs`: Save and Save As now write the thumbnail. Save As also adds to the recent list.
  - `src/app/menus.rs`: the recent list above Exit, with a line under it.
  - `src/app/commands.rs`: `Entry::Recent`, the menu row kind for the list.
  - `src/editor/render.rs`: `page_picture`, which draws page 1 for the thumbnail.
- Crates added: `rfd` (the system's file window, for Browse) and `trash` (Delete to the trash).
- Tests:
  - `tests/app_open.rs` (20 tests, new file).
  - `tests/app_save.rs` (the F37 tests). They now go through Browse.

## Decisions

- Save and Save As both write the thumbnail. Save As also puts the new project first in the recent list.
- The window matches the original on these points:
  - Title, caption, OK and Cancel, 4 thumbnails a row at 136 x 136.
  - The first scrapbook is picked, and a double-click opens.
  - OK with none picked shows the Notice.
  - The list is every `.sbm` under Projects, sorted by the project file's name.
  - Empty folders are not listed.
  - Right-click gives one row, Delete, with the same Confirm Delete box.
  - Recent list: ten at most, newest first.
- Browse is shown always, not as an Extra. The task asks for it as part of the window. It replaces F37's typed-in path. Without it, a scrapbook outside the two folders could not be opened.
- Browse uses the system's own file window.
- The list has two folders: openscrap's own scrapbooks folder and the original's. The original's is the user's Documents. On Linux, it is the documents folder of each user of the Windows drive the install is on. The same folder reached by a link is listed once.
- Hidden folders, `Resources` and `Pages` are not searched.
- Hovering over a thumbnail shows its full path.
- The word is "Trash" except on Windows, where it is "Recycle Bin".
- Delete takes only what is the scrapbook's own. The whole folder goes only when it lies inside a scrapbooks folder and holds nothing else. Other files in it stay. With another project file there, only the picked project file goes. This keeps a loose file in Projects from taking every scrapbook with it. That was the original's danger.
- The open scrapbook is refused with a Notice. The original deletes it with no warning.
- A deleted scrapbook leaves the recent list.
- A missing recent project leaves the open scrapbook open.
- The artwork is drawn by openscrap, not taken from the original.
- Arrow keys, Tab, Enter and Escape work in the window.
- Save and Save As draw page 1 as `thumbnail.dat`, when there is a graphics card to draw it. The page is centred on white.

## How it was measured

See `research/opening.md`. The original was run under Wine, and its boxes, lists and recent rows were read from screenshots and from the files it left.

## Checked

- 20 tests in `tests/app_open.rs`.
- The F37 tests in `tests/app_save.rs`, now going through Browse.
- A real window on a private headless sway, with its own home folder:
  - The list showed both folders.
  - Browse opened the GTK file window through the desktop portal. The file picked was opened.
  - The recent file was written.
  - A real save wrote the thumbnail.
  - The real trash call put a folder in that home's Trash.

## What failed

- The first live try was on Xwayland. Xwayland has no Vulkan here. openscrap crashed at start in the page renderer. The fault was there before this task. It is filed as its own task, B12.
- sway's fake pointer clicks did not reach the app. Right-click Delete was therefore driven in the test harness, not in the live window.
- Typing a path into the GTK window and pressing Enter did nothing in the headless session. Picking the file with the keys worked.

## Review

- Fixed: Delete could take other files kept in a scrapbook's folder. They stay now.
- Fixed: two scrapbooks in one folder shared one thumbnail. Both show the blank sheet now.
- Filed: B13, Save As over a taken name deletes the old folder for good. B14, a moved Documents folder on Windows is not found.

## Not verified

- Windows and macOS: the file window, and the Recycle Bin.
- Right-click Delete with a real mouse.
- The thumbnail of a page that is not square, against the original.
- The original opening a scrapbook that has our `thumbnail.dat`.
- A very big library.
