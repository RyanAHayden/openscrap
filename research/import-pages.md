# Import Page: what the original does (F41)

Measured on Scrapbook MAX! 2.0.7 under Wine, on 2026-12-26.
Screenshots and scripts are in git-ignored `context/screenshots/f41`. The Wine copy is `context/wine-f41`.

## The Select Page(s) window

- Title: "Import Page".
- Caption: "Select Page(s)".
- Buttons: OK, Cancel.
- There is no Browse button.
- Left: the scrapbooks, one per row, with a scroll bar.
- Right: the pages of the picked scrapbook.
  - 3 thumbnails a row, each 136 x 136.
  - A name sits under each one.
- On opening, the first scrapbook is picked, and its first page too.
- Picking another scrapbook picks its first page.
- When the list does not have the focus, its pick shows only as a pale grey name.

## Picking

- Click picks one page.
- Ctrl-click adds one page, or removes it if it is picked.
- Shift-click picks a range.
- Up and End move in the scrapbook list.
- Enter is OK.
- Double-click on a page imports it.
- Double-click on a scrapbook only picks it.

## What is added

- Pages go after the last page of the open scrapbook.
  - They keep the source scrapbook's order, not the order they were picked.
  - Example: Page 3, then Page 1 picked. Page 1, then Page 3, are added.
- The last page added is the one shown.
- Name: "<scrapbook> <page>", for example "Charm1 Page 3".
- The same page imported twice gives two pages with the same name.
- Each page is one Undo step.
  - Undo of any of them goes back to the page shown before the import.
- Imported pages keep their own size.
  - A 2400 x 2400 page imported beside 1600 x 1600 pages stays 2400 x 2400.

## Pictures

- Pictures are copied into the open scrapbook's `Resources\AutoPlay\Images` at once, before any save.
- A picture already there with the same contents is not copied again.
  - None of the shared Crafty Charm pictures were doubled.
- A different picture with a name already taken is copied under a new name.
  - Example: "Crafty Charm 020_1.png". The page uses that name.

## Pictures of the source pages

- A page's picture comes from the source scrapbook's `Pages\*.ptn`.
- When that file is missing, the original draws it.
  - One that no longer matches the page is shown as it is: a scrapbook with a changed picture file still had its old page picture.
  - It writes the new `.ptn` into the source scrapbook.
  - It also changes the source scrapbook's `.sbm` on disk, though only looking was asked (Charm1.sbm changed).

## Nothing picked

- OK with no page picked shows a box.
  - Title: "Select a Theme".
  - Text: "Please choose a theme for your page by clicking on one of the preview pictures."
- Then the window comes back.

## The page limit

- The limit of 250 pages is in `research/activation.md` (T24, T29).

## Where openscrap differs

- A name a page already has gets a number: "Trip Page 1 (2)".
  - The original allows two pages with one name here.
  - openscrap does not, because Add and Rename allow no two equal names.
- With nothing picked: "Please select one or more pages."
- At 250 pages, Import says at once "openscrap is limited to 250 pages." It does not open the window.
  - When only some pages fit, those are added. One box says how many were not.
- Pictures wait in a temporary folder of the app's own until the scrapbook is saved. This is how theme pages work too.
  - So the source can be deleted in the meantime.
  - Cancel, or closing without saving, leaves nothing behind.
  - Only a save copies the pictures in.
- The source scrapbook is never written to.
  - Its pages are drawn fresh when there is a graphics card.
  - Without one, the `.ptn` is shown. If there is no `.ptn`, the blank sheet is shown.
- Both picks are shown in blue.
- Arrow keys work in the list clicked last. Shift+arrow picks a range.
- The scrapbook list is the same as File > Open's: openscrap's folder and the original's.
  - A scrapbook that cannot be read says why, on the right.
- A picture named by a full path is copied in too.
- A picture missing in the source scrapbook stays missing, even when the open scrapbook has one of that name.

## Not checked

- Windows and macOS.
- Whether the open scrapbook is listed when it lies in the original's Projects folder.
- A source page that names a picture which is missing.
- The original opening a scrapbook saved by openscrap with imported pages.
