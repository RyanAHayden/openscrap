# Opening: what the original does (F38)

Measured on Scrapbook MAX! 2.0.7 under Wine, on 2026-12-26.
Screenshots and scripts are in git-ignored `context/screenshots/f38`. The Wine copy is `context/wine-f38`.

## The Select A Scrapbook window

- Title: "Open Scrapbook".
- Caption: "Select A Scrapbook:".
- Thumbnails: 4 a row, each 136 x 136.
  - A name sits under each one.
  - The first one is picked when the window opens.
- Buttons: OK, Cancel.
- There is no Browse button.
- Double-click on a thumbnail opens that scrapbook.
- OK with none picked shows a Notice: "Please select a scrapbook."

## What it lists

- Every `.sbm` in `Documents\Scrapbook MAX! 2.0\Projects`, and in every folder below it.
  - Nested folders are listed.
  - A loose file directly in `Projects` is listed.
  - Two projects in one folder are both listed.
- The list is sorted by the project file's name, not the folder's name.
- An empty folder is not listed.
- A scrapbook with no `thumbnail.dat` shows a cream sheet with a folded corner.

## Right-click: Delete

- Right-click picks that scrapbook.
- A menu opens with one row: Delete.
- Delete asks:
  - Title: "Confirm Delete".
  - A question sign.
  - Text: 'Send project "Delta" to the Recycle Bin?'
  - Buttons: OK (the default), Cancel.
- OK sends everything in the project's folder to the Recycle Bin.
- Nothing is picked afterwards.

### Danger in the original

- Deleting a loose project file (one directly in `Projects`) sent every scrapbook in `Projects` to the Recycle Bin.
- This was seen.

### The open scrapbook

- The original deletes the open scrapbook with no warning.
- The app goes on with it open.

## The recent list

- The File menu lists the last ten scrapbooks, newest first.
- The list sits above Exit, with a line under it.
- A row looks like `1 C:\users\...\A8\A8.sbm`.
  - The middle of a long path is left out.
  - A row is about 30 characters.
- Opening a scrapbook puts it first.
- Save As puts the new project first.
- Deleting a scrapbook leaves its row in the list.
- Picking a row whose file is gone:
  - A message says "Error: couldn't load <path>".
  - The row goes from the list.
  - The app is left with an untitled page.

## Where openscrap differs

- Browse is added.
  - The task asks for it.
  - Without it, a scrapbook outside those folders could not be opened.
  - It uses the system's own file window.
- The list shows openscrap's own scrapbooks folder and the original's.
  - The original's folder is the user's Documents folder.
  - On Linux, it is the documents folder of each user of the Windows drive the install is on.
  - The same folder reached by a link is listed once.
- Hidden folders, `Resources` and `Pages` are not searched.
- Hovering over a thumbnail shows its full path.
- The Delete item says "Trash" instead of "Recycle Bin", except on Windows.
- Delete takes only what is the scrapbook's own:
  - The whole folder, when it lies inside a scrapbooks folder and holds only the project file, `Resources`, `Pages` and `thumbnail.dat`.
  - Those parts alone, when the folder holds other files too. The other files stay.
  - The project file alone, when the folder is a scrapbooks folder itself or holds another project file.
- The open scrapbook is refused with a Notice.
- A deleted scrapbook leaves the recent list.
- A missing recent project leaves the open scrapbook open.
- The artwork is drawn by openscrap, not copied from the original.
- Arrow keys, Tab, Enter and Escape work in the window.
- The recent list is a text file named `recent`, beside the settings file (`~/.config/openscrap/recent`).
  - It holds one path per line.
- Save and Save As now draw page 1 as `thumbnail.dat`.
  - It is a JPEG, 136 x 136, with the page centred on white.
  - This needs a graphics card that can draw it.
  - Two project files in one folder would share it. So it is not written there, and both show the blank sheet.

## Not checked

- Windows and macOS.
- How the original draws the thumbnail of a page that is not square.
- Whether the original keeps the recent list in the registry.
- Pages (`*.ptn`) are still not redrawn on save.
