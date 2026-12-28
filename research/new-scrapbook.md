# New scrapbook: what the original does (F39)

Measured on Scrapbook MAX! 2.0.7 under Wine, on 2026-12-26.
Screenshots and scripts are in git-ignored `context/screenshots/f39`. The Wine copy is `context/wine-f39`. The made project is in `context/dumps/f39`.

## The welcome screen

- Title: "Welcome to Scrapbook MAX!".
- Two buttons: "Create a New Scrapbook" and "Open a Saved Scrapbook".
- A line advertises scrapbookmax.com.
- Its close button asks "Do you really want to close this program?" (see `research/activation.md`).

## Create New Scrapbook

- Title: "Create New Scrapbook".
- Caption: "Select a Theme:".
- Themes, in this order:
  - Blank Scrapbook.
  - Crafty Charm.
  - Hints Of Autumn.
- The first one, Blank Scrapbook, is the default.
- A name box, captioned "Give Your Scrapbook A Name:".
  - It holds "My Scrapbook", selected and focused.
- Buttons: OK, CANCEL, and "Get More Themes >".
- Right-click on a theme gives two rows: Rename, Delete.
- Cancel goes back to the welcome screen when the window was opened from it.
- Cancel goes back to the open scrapbook otherwise.

### Name checks

- An empty name shows a Notice: "You must enter a scrapbook name."
- A taken name opens "Confirm Overwrite":
  - Text: 'A scrapbook called "A1" already exists. Creating a new scrapbook with the same name will delete the existing project. Do you want to overwrite the existing scrapbook?'
  - Buttons: Yes, No.
  - No goes back to the window.

## Rename and Delete (F69)

Measured on Scrapbook MAX! 2.0.7 under Wine, on 2026-12-26.

- Right-click on a theme selects it and shows Rename (bold) and Delete. Both are there for Blank Scrapbook too.
- Rename:
  - Edits the name in place, under the picture, with all of it selected.
  - Enter takes it. Escape leaves it.
  - A character a file cannot have becomes `_` in the file's name. "Autumn/2" gave `Autumn_2.sm2t`.
  - The list showed "Autumn/2" until the window was opened again, then "Autumn_2".
  - A taken name opens "Duplicate Name": "A template named 'Crafty Charm' already exists, please try another name", with OK.
- Delete opens "Confirm Delete": 'Send template "Hints Of Autumn" to the Recycle Bin?', with OK and Cancel.
- The original lets you rename and delete Blank Scrapbook. Its Delete question was seen and cancelled, so the delete itself was not seen.

## What OK writes

OK writes the project folder at once. The folder holds:

- `<name>.sbm`, the project file.
- `thumbnail.dat`, drawn again.
- `Resources\AutoPlay\Images`, with every picture of the template.
- `Resources\AutoPlay\Audio`, empty.
- `Images\Resized`, with a small copy of the background of the page shown.
- No `Pages` folder.

## Project file against template

The project file differs from the template in these ways:

- ProductVersion is 2.0.7.0.
- TemplateName is the template's own Windows path.
- PublishLocations and MasterPipelineSettings are added.
- Transforms becomes ImageTransforms.
- Eraser and shape transforms are added.
- Every font has CharSet="1".

After that, the original shows the "Register Scrapbook MAX!" box.

## Where openscrap differs

- Own artwork.
- The title is "Welcome to openscrap".
- No advert line.
- No "Get More Themes >". It leads to the vendor's site.
- No registration box.
- Rename and Delete on a theme (F69), with these differences:
  - Blank Scrapbook is refused with a Notice: "Blank Scrapbook cannot be renamed or deleted: new scrapbooks with one empty page start from it."
  - The list shows the file's real name at once.
  - The taken-name box is titled Notice.
  - An empty name leaves the theme as it was.
  - A click elsewhere takes the typed name.
  - The trash is the system's Trash (Recycle Bin on Windows).
  - A read-only theme file gives a Notice with the reason, for both, and nothing changes.
- Double-click on a theme makes the scrapbook.
- The scrapbook goes in openscrap's scrapbooks folder.
- It is written to a hidden folder first, then renamed in place.
  - If a step fails, the old scrapbook is left.
- A taken name, answered Yes: the old folder goes to the system's trash with all that is in it, as "<name> (replaced)" (B28), as Save As does (`saving.md`). The original deletes it for good. The question still says "delete", as the original's does.
  - If the trash refuses, the old scrapbook stays and no new one is made. A Notice says why, and the window comes back.
  - Seen on Windows (T48, Server 2025): the folder is in the Recycle Bin as "<name> (replaced)", with the other scrapbooks and photos in it. Also when the replaced scrapbook is the open one. Not tried on macOS.
- The `Images\Resized` copy is not written.
- A template file whose name leads outside its folder is refused.
- No install is looked for (C6a). New lists the built-in themes and the user's own Templates folder, the one beside their scrapbooks folder.
- Built-in themes cannot be renamed or deleted, as Blank Scrapbook cannot. The user's own can.

## Not checked

- Windows and macOS.
- A real `.smt` theme. They are listed since F60, and read like `.sm2t`.
