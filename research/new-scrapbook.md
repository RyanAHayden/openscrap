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
- Rename and Delete on a theme are not built.
  - They would change the user's install.
  - A follow-up is filed.
- Double-click on a theme makes the scrapbook.
- The scrapbook goes in openscrap's scrapbooks folder.
- It is written to a hidden folder first, then renamed in place.
  - If a step fails, the old scrapbook is left.
- The `Images\Resized` copy is not written.
- A template file whose name leads outside its folder is refused.
- Without an install:
  - Only Blank Scrapbook is listed.
  - Both screens say "Scrapbook MAX! 2 was not found on this computer..." with a Find It... button.
  - Find It... opens the system's folder window.
  - The folder can be the install folder, a Wine prefix or a drive.
  - It is used at once.
  - It is kept as `install = <folder>` in `~/.config/openscrap/settings`.
  - Other lines in that file stay.
  - Everything after `=` is the path.
- Search order: `OPENSCRAP_INSTALL`, then the settings file, then the search.
- A kept folder that is gone is passed over and the usual places are searched. The app asks again only when they have no copy either.
- A wrong `OPENSCRAP_INSTALL` gives way to the kept folder.

## Not checked

- Windows and macOS.
- `.smt` themes. They are not listed.
