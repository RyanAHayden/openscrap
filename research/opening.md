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
  - openscrap no longer searches the documents folders of the Windows drive's users, or any Wine prefix (C6a).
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
- Browse's file window belongs to openscrap's window. On Windows, openscrap waits for it (B20, fixed).
- A refused delete says why in plain words (B21, fixed).
- A double-click counts by when the two clicks could have come in, so a slow frame between them does not break it. With quick frames, clicks more than 0.3 s and one frame apart are two single clicks (B22, fixed).
  - The two clicks must also be within 6 points of each other.
  - The same rule holds for themes, pages to import, pictures in the Picture picker and objects on the page (B31).
  - On the page, the second press counts, before the button is let go (B87a).
    - The button does nothing more until it is let go.
    - Lists still wait for the release (B87a).
- A slow project file no longer freezes the window (B75, fixed).
  - The project file is read on a thread of its own.
  - If it is not read within 50 ms, an "Opening Scrapbook" box says `Opening "NAME"...` with a Cancel button. Most files are read by 50 ms, so the box would only flash. Hence the wait.
  - Escape is Cancel. Enter is not, since it may be the Enter that picked the scrapbook.
  - Cancel keeps the open scrapbook with its unsaved changes. From the Welcome screen, it goes back there.
  - A cancelled scrapbook never opens later and is not put in the recent list.
  - The read cannot be stopped. It, and OneDrive's download, goes on in the background and its result is dropped.
  - The check whether a missing file should leave the recent list also runs off the window's thread.

## Browse and the Recycle Bin on Windows [seen T39]

Measured on Windows Server 2025 (build 26100) in the windows-vm, with a throwaway build that had the page renderer switched off. Browse and Delete code in it was unchanged. The driver is in `journal/2026-12-26-T39-browse-and-recycle-bin-on-windows/ui.py`.

- Browse opens Windows' own file window, titled "Open Scrapbook".
  - It starts in the Projects folder, with the filter "Scrapbooks (*.sbm)".
  - Its Cancel brings the Select A Scrapbook window back.
  - Going to another folder and double-clicking a scrapbook opens it. It goes into the recent list.
- Right-click > Delete asks: Send project "Beach" to the Recycle Bin? Then OK.
  - The whole folder goes to the Recycle Bin, with its original place.
  - Windows' Restore puts it back, with the same files and sizes.
  - A scrapbook with a non-ASCII name goes to the bin as well.
  - A folder with another file (notes.txt) in it: only the project file and Pages go. notes.txt stays.
  - The open scrapbook is refused with the Notice "That scrapbook is open...".
  - A scrapbook another program holds open: a Notice, and nothing is deleted. The raw error text was B21; fixed, the Notice now gives the reason in plain words.
- Documents moved to a network share: its scrapbooks are listed. Windows keeps a Recycle Bin there, and Delete uses it.
- A share with no Recycle Bin: Delete is refused with a Notice, and the scrapbook stays.
- Flaws filed:
  - B22: a quick double-click in the list (about 120 ms) only selected, three times of three. One of about 200 ms opened. Fixed: egui times each click by the frame it arrives in, so a slow frame between two quick clicks made them two single clicks (see the last bullet under "Where openscrap differs").
  - B20: Cancel in the Select A Scrapbook window leaves the Browse file window open, behind openscrap. Fixed: see the first bullet under "Where openscrap differs".
  - B19: fixed. openscrap crashed at start with no graphics card, because the Page renderer crashed on Windows' software renderer (WARP). It now opens, with stand-ins, unless Microsoft's DXC files sit beside the program, which lets the Page renderer draw. See `research/gui-stack.md`, "Windows without a graphics card (B19)".
- Not tried on Windows:
  - A scrapbook too big for the Recycle Bin. The trash code says it refuses rather than deleting for good.
  - The unchanged build with a real graphics card.
- macOS Browse and Trash are not checked. The trash code deletes through Finder by osascript, so macOS may ask once to let openscrap control Finder. A refusal should give the "could not be deleted" Notice. That comes from reading the code, not from a run.

## Documents moved to OneDrive on Windows [seen T44]

Measured on Windows Server 2025 (build 26100) in the windows-vm, with the unchanged debug build. Documents was moved to `C:\users\<user>\OneDrive\Documents`. The driver is in `journal/2026-12-27-T44-onedrive-documents-on-windows/`.

- Open a Saved Scrapbook (Welcome screen) and File > Open both list the same three project files in the moved folder.
  - Two are in `OneDrive\Documents\openscrap\Projects`.
  - One is in `OneDrive\Documents\Scrapbook MAX! 2.0\Projects`.
  - The project file in the old `Documents\openscrap\Projects` is not listed. Browse is the way to it; Browse was not tried here.
- Opening one with OK works.
- Save As puts the new project file in `OneDrive\Documents\openscrap\Projects`.
- Online-only project files (cloud sync folder, Windows Cloud Files API):
  - All four are still listed after a restart of openscrap.
  - With no sync program running, opening one gives a Notice: "The scrapbook could not be opened. ... The cloud file provider is not running. (os error 362)". No crash.
- With a sync program running [seen T81]. The sync program was a stand-in using the Cloud Files API, not the real OneDrive program:
  - All three scrapbooks in the moved folder are listed. Listing downloads nothing.
  - At 2 s per download, opening one works and both pictures are drawn. The window's longest wait was 1.9 s.
  - At 6 s per download, opening works. The window gave no answer for 5.8 s before B75 while the project file downloaded. The pictures did not hold it up: they show grey until they arrive.
  - A failed download gives the Notice "The scrapbook could not be opened. ... project file: The version of the cloud file property store is not supported. (os error 375)". The open scrapbook stays.
    - The words come from the stand-in's status, not from a real network failure.
  - The slow project file read is fixed in B75 [seen T91]. Checked on Windows, it passes. No product code changed.
    - Longest wait of the window while the project file downloaded: Beach 0.28 s, Garden 0.24 s and 0.23 s, Wedding 0.24 s.
    - After Cancel, the longest wait until the download had ended: 0.16 s, both times.
    - Cancel keeps the open scrapbook both times. The box was gone within about 1 s of the click.
    - Without Cancel, Garden opened both times, about 6 s after picking.
    - Not a fault of the read: after the box closes, the old page stays up for up to about 0.9 s. The longest wait of all was 0.74 s, while the opened scrapbook's pictures were drawn. Likely the debug build and Windows' software renderer; cause not looked into.
    - Not verified: the real OneDrive program, a real graphics card or release build, Cancel with unsaved changes or from the Welcome screen on Windows, Windows 10 or 11.

## Not checked

- macOS. What is left on Windows is in the section above.
- How the original draws the thumbnail of a page that is not square.
- Whether the original keeps the recent list in the registry.
- Pages (`*.ptn`) are still not redrawn on save.
