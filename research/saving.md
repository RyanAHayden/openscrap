# Saving: what the original does (F37)

Measured on Scrapbook MAX! 2.0.7 under Wine, on 2026-12-26.
Screenshots and scripts are in git-ignored `context/screenshots/f37`. The Wine copy is `context/wine-f37`.

## Save

- Save is greyed on a freshly opened project.
- It is lit after a change.
- It stays lit after that change is undone.

## Unsaved changes

- New asks at once when there are unsaved changes. Exit asks too.
- The box:
  - Title: "Scrapbook MAX!", with a question sign.
  - Text: "Save changes to t.sbm?"
  - Buttons: Yes (the default), No, Cancel.
- Open shows its scrapbook list first.
  - The question comes only after a scrapbook is picked and OK is pressed.
  - The question then has title "Confirm", a warning sign, the same words and the same buttons.

## Save As

- The box:
  - Title: "Save Scrapbook As".
  - Text: "New scrapbook name:" with "Copy of <name>" selected.
  - Buttons: OK, Cancel.
- It always writes to `Documents\Scrapbook MAX! 2.0\Projects\<name>\<name>.sbm`.
  - This is true wherever the open project is.
- It copies everything in the project's folder, even an unrelated file such as `other.txt`.
  - It does not copy Pages. It writes those later.
  - Unused pictures are dropped.
- The first project's file stays as it was last saved.
- After Save As, it loads the copy:
  - The title shows the new name.
  - Undo and Redo are empty.
  - Nothing is selected.
  - Save is greyed.

## Notices

Each notice has title "Notice", a warning sign and an OK button. After OK it goes back to the name box.

- Empty name: "You must enter a scrapbook name."
- Bad characters: "Scrapbook names cannot contain the following characters: \ / : * ? " < > |"
- Own name: "That is already the name and save location of the scrapbook. You cannot perform a Save As operation to the same location."

## Taken name

- Title: "Confirm Overwrite".
- Text: 'A scrapbook called "Other" already exists. Saving this scrapbook with the same name will delete the existing scrapbook. Do you want to overwrite the existing scrapbook?'
- Buttons: Yes, No.
- No goes back to the name box.
- Yes empties the old folder first. A stray file in it was gone.

## Where openscrap differs

- The boxes, words, order and defaults are the same, with three differences:
  - The own-name notice is reworded.
  - Open's question uses the same box as the others.
  - Enter is the first button and Escape the last. Y and N work.
- Save compares the pages with the last saved state.
  - So Save is greyed again when a change is undone.
  - The original keeps it lit. openscrap does this on purpose, because nothing has changed.
- Save writes a hidden file beside the project file, then flushes it to disk.
  - Then it renames the file over the old one.
  - Permissions are kept. A link stays a link.
  - A read-only file is refused.
- Save As writes a whole hidden folder beside the target, flushes every file in it to disk, then renames it.
  - A replaced scrapbook is moved aside.
  - Once the new one is in place, the old folder goes to the system's trash with all that is in it, as "<name> (replaced)" (B13a). The original deletes it for good. The question still says "delete", as the original's does.
  - If the trash refuses, the old scrapbook gets its name back and nothing is saved. A Notice says why.
  - A folder left aside by a save that was cut off goes to the trash too, before the next one takes its place.
  - If anything fails, the old scrapbook is still there. A Notice says why.
  - If the computer stops between the two renames, the next start gives the old scrapbook its name back.
  - New, Open and Exit then do not go on.
- Save As goes to `<Documents>/openscrap/Projects/<name>/<name>.sbm`.
  - The documents folder comes from the desktop's user-dirs.dirs file, else `~/Documents`.
  - On Windows, Windows is asked for the Documents folder instead, so a moved folder (OneDrive) is found. If Windows gives no answer, `~/Documents` is used.
  - openscrap has its own folder. It never writes among the original's files.
- Save As copies only Resources, Pages and `thumbnail.dat`.
  - It also copies pictures the pages name, if they are found beside the project file or in the install.
  - It does not copy other files. A project opened from Downloads would otherwise pull all of Downloads along.
  - Unused pictures are kept. Undo goes on after Save As and can bring one back. Pictures only Undo or Redo needs are copied too.
- Undo, Redo and the selection go on after Save and after Save As.
  - The original loses them on Save As.
- A page never saved is called "My Scrapbook", the original's New default. Save asks for its name.
- Save As is refused when the target folder holds the open project.
- New opens the theme screen, Create New Scrapbook (F39). OK makes the scrapbook from the theme picked, or a blank one, under the name typed on that screen. See `research/new-scrapbook.md`.
- Open shows the Select A Scrapbook window now (F38). The typed-path box is gone. See `research/opening.md`.
- The window's own close button asks, as Exit does.

## Not checked

- Windows and macOS.
- Whether the original writes safely.
- Thumbnails. Save now writes `thumbnail.dat` (F38), drawn from page 1. Save still does not redraw `Pages/*.ptn`. Those stay as they were.
