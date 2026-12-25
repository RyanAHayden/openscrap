# Scrapbook MAX! 2.0.7 (full installer): activation

Answer: **there is nothing to activate in this build.** The Unlock dialog cannot be opened because no code in
the exe opens it. The full installer installs a build where the trial gating is dead: the dialogs and messages
are still in the exe's resources, but nothing loads them. No product key or activation code appears in this file.

## Evidence (static, from the exe in `context/wine-full`; Ghidra project in `context/dumps/r6/`, git-ignored)

- The exe carries these dialogs (resource ids 268 "Enter Registration Key", 414 and 1464 "Unlock Scrapbook MAX!",
  491 "Enter Serial Number", 9316 "Activate"). A search of every instruction for those ids (as a push, move or
  any operand) found **no use of 414, 491 or 1464**; the single hit for 268 is in the MFC runtime, not app code.
  So no dialog class creates them.
- The string table holds the trial and unlock messages: "Unlock Successful", "Product unlock failed. The program
  will now be closed.", "%d days left in your trial period", "Your evaluation extension key has now expired",
  "Valid registration key entered", "Trial Version Notice", "Invalid Serial Number", "Scrapbook MAX! Trial Edition",
  "Enter your serial number", "Saving as a PNG is not available in this version of Scrapbook MAX! 2.0". A search for
  the string ids of all of these found **no loader call** for any of them (the loader is the app's own
  string-table helper; the PNG message was checked by its call form, since its id is also a common number).
  The only two ids that are loaded are the page-limit messages.
- The page limit that is live is a **hard-coded 250 pages** (the format call passes 250), not a trial limit. Two
  functions show it: one with the text "This edition ... is limited to %d pages. %d pages were not loaded" (the
  load path) and one with "Scrapbook MAX! is limited to %d pages" (likely add page; the caller was not traced).
  For our remake: max pages 250.
- The wide string "TRIAL USER" and an ASCII block `sbmax.xml` / `CommonData` / `Serial` sit in the data with no
  reference at all. The live reader of `sbmax.xml` reads only `CommonData/InstallDir`; it never reads `Serial`.
  So a serial is not stored in `ProgramData\IndigoRose\Scrapbook MAX!\2.0\sbmax.xml` (it holds `ProductType`
  `cm`, install dir, shortcut folder, product name). `cm` is read by nothing either.
- `ProductType`, `ProductID` and `Commercial` in the exe are the **project file header** keys (written and checked
  when a `.sbm` is saved and opened), not a licence check. Useful for the `.sbm` format notes: a project records a
  product id and type in its header.
- `ir_sc.dll` is a spell-check library (all exports are `PS...`), not a licensing library. `Update.exe` is the
  generic updater; it needs the vendor's server and is not a licence path.
- Registry and files: the app writes no licence key anywhere (see `research/install-layout.md`). Consistent with the
  above.

## Why R1 never saw the dialog

No path reaches it: not any menu, start-up, New, print, publish, nor the expiry date. This is not a Wine problem.
The trial code was removed from calls but left in the resources.

## What this means for openscrap

- Do not build an activation or trial system. Nothing in the original behaves as limited.
- Limits to copy: 250 pages per project. No PNG limit and no print watermark in the full build (R1 saw no
  watermark on Print Preview).
- The key in `Key.txt` is not needed by this build. It is not used.

## Live checks (R11, run on the full install under Wine)

Recipe that worked where the R6 attempt failed: a private **headless sway** (`WLR_BACKENDS=headless
WLR_RENDERER=pixman sway -c conf`, config `output HEADLESS-1 resolution 1280x900`), a rootful `Xwayland :9
-geometry 1280x900` inside it, and the app started with `wine explorer /desktop=sb,1280x900 "...\Scrapbook MAX!.exe"`.
Without the Wine virtual desktop the app died at start with an X `BadWindow` error on `X_UnmapWindow`. Input via
python-xlib XTEST; screenshots with `import -window root`. Screenshots are in `context/screenshots/r11-*.png`
(git-ignored).

- **Page limit: confirmed at 250.** New Scrapbook, Blank Scrapbook, then Add Page (toolbar) with Blank Page, 249
  times. The tab bar ends at "Page 250". The next Add Page gives a message box titled **"Cannot Add Page"**, text
  **"Scrapbook MAX! is limited to 250 pages."** (full text read on screen by T10, on a 1600x1000 desktop where the
  box fits). It has an information icon and one OK button. This is the add-page path, so the second page-limit
  string is the add-page one. Adding 250 pages took no noticeable delay.
- **Both page-limit messages are one string pair (T10).** The title comes from the string "Cannot %s Page" and the
  text from "Scrapbook MAX! is limited to %d pages." (the string table's length prefix is 38, the exact length of that
  text, so nothing follows "pages."). Page > Duplicate at 250 pages gives the same box titled **"Cannot Duplicate
  Page"**, same text. So the title's verb is the action: Add, Duplicate. Page > Import uses other messages (T24, below).
  The next string in the table, "This trial edition of Scrapbook MAX! is limited to %d pages. Please visit
  www.scrapbookmax.com to purchase the full version.", was not shown by either path.
- **Save As PNG works.** Right-click an embellishment object: the menu is Properties, Cut, Copy, Delete, Align >,
  Arrange >, Effects >, Group, Ungroup, Lock, Pin, Unpin, Restore aspect, **Save As PNG...** (last item, enabled).
  It opens a Save dialog (title "Save", file type "PNG Image (*.png)", default name `*.png`). Saving wrote a valid
  PNG (8-bit RGBA, interlaced, 400x398 for an apple embellishment that shows about 290 px wide on screen at the
  default zoom). No "not available in this version" message, no watermark, no other prompt. So the limit text in the
  exe is dead, as the static search said.
- **Opening a project of more than 250 pages (T24).** A project with 251 blank pages (R2's `s-blank.sbm` with its
  `<Page>` copied, named Page 1 to Page 251), opened from the command line. After the pages load, a message box titled
  **"Page Limit Reached"**, text **"This edition of Scrapbook MAX! is limited to 250 pages."** then on a second line
  **"1 pages were not loaded."** (sic, "1 pages"), information icon, one OK. The project opens with the first 250
  pages; the tab bar ends at "Page 250". So the load path keeps the first 250 `<Page>` elements and drops the rest. The
  window title is `p251.sbm - Scrapbook MAX!`; nothing else is asked.
- **Page > Import at 250 pages (T24).** The Import Page dialog ("Select Page(s)": projects on the left, their pages on
  the right) opens with no check. Pick one page and press OK: a box titled **"Warning"**, text **"Warning the maximum
  number of pages has been reached"** (no comma, no full stop), warning icon, one OK. After OK the dialog closes and a
  second box follows, titled **"Notice"**, text **"An error occured when importing the page."** (sic, "occured"),
  warning icon, one OK. No page is added; the tab bar still ends at "Page 250".
- **Page > Import of 2 pages at 249 pages (T24).** Same "Warning ... maximum number of pages has been reached" box
  first; then, instead of the error notice, a box titled **"Warning"**, text **"Warning, not all pages could be added
  to your scrapbook."**, warning icon, one OK. The first chosen page was added as the last tab, named
  **"Copy of My Scrapbook Page 1"** (the source project's name, a space, the page's name); the second was dropped. Undo
  became enabled. So import adds pages one by one until 250, and the closing message says whether any got in.
- So the page limit has four messages, one per path: Add and Duplicate ("Cannot %s Page"), load ("Page Limit Reached"),
  and import (the "maximum number" warning, then "error occured" when none got in or "not all pages" when some did).
  Screenshots: `context/screenshots/t24-load-251.png`, `t24-load-251-last-tab.png`, `t24-import-at-250.png` (the
  dialog), `t24-import-ok.png` (the warning), `t24-import-error.png`, `t24-after-import.png`, `t24-import-2-at-249.png`,
  `t24-import-partial.png`, `t24-after-partial.png` (git-ignored). Projects in `context/dumps/t24/`.
- A new scrapbook defaults to the name "My Scrapbook" and asks "Confirm Overwrite" if one with that name exists. The
  welcome dialog's close button asks "Do you really want to close this program?".

## Same checks on Windows (T29)

Run on the Windows VM (Server 2025, 1280x800), same exe as the Wine install (sha256 `19f542a8…fa35c65` for both),
same test projects (`context/dumps/t24/`). Box texts were read with `GetWindowText` on the box's controls, so
they are exact, not read off a picture. Screenshots, the saved project and the driver script are in
`context/screenshots/t29/` (git-ignored).

- **Load of 251 pages: same as Wine.** Box "Page Limit Reached", information icon, one OK. Its text is **one string**:
  `This edition of Scrapbook MAX! is limited to 250 pages. 1 pages were not loaded.` followed by a CR LF. There is no
  line break after "pages."; the box wraps the text to its width (on Windows the wrap fell after "250 pages. 1"). So
  the "second line" seen under Wine is word wrap, not part of the text. After OK, Page > Duplicate gives "Cannot
  Duplicate Page" / "Scrapbook MAX! is limited to 250 pages.", so the project holds 250 pages.
- **Page > Import of 1 page at 250 pages: same as Wine.** Dialog title "Import Page" (the "Select Page(s)" tab inside
  it). OK gives "Warning" / `Warning the maximum number of pages has been reached`, then "Notice" / `An error occured
  when importing the page.` The skinned OK button of the Import Page dialog ignores a `BM_CLICK` message; it needs a
  real mouse click.
- **Page > Import of 2 pages at 249 pages: same as Wine.** "Warning" / `Warning the maximum number of pages has been
  reached`, then "Warning" / `Warning, not all pages could be added to your scrapbook.` Undo became enabled. The last
  tab is the first chosen page; Save As then wrote 250 `<Page>` elements, the last named `two Page 1`.
- **Name of an imported page: "<source project name> <page name>"**, on both. Source project "two" gives
  `two Page 1`; source "My Scrapbook" gives `My Scrapbook Page 1` (checked on Windows, last tab). The Wine run's
  "Copy of My Scrapbook Page 1" is the same rule: its source project was named "Copy of My Scrapbook" (that project is
  in the Wine prefix). No "Copy of" is added by the import.
- **After an import, File > Save is greyed out** (Windows): the import does not mark the project as changed, though
  Undo is enabled. Only Save As saved it. Not looked at under Wine.

## Not verified

- Load and import messages (T24): only one size each was tried (251 pages on load, so "1 pages"; 1 page at 250 and 2
  at 249 on import). A project of 300 pages, or an import of pages with objects, was not tried. Whether the strings
  for the import messages come from the string table or are hard-coded was not looked up in the exe. The page dropped
  on load was not checked to be the last one by content (all 251 pages were blank; only the tab names show it).
  All three paths were run again on Windows by T29, with the same results (see above).
- T29 on Windows: the last tab after loading 251 pages was not read (the Duplicate box shows the count is 250, not
  which page was dropped). Whether Save stays greyed after an import under Wine was not tried. Only one Windows build
  (Server 2025) was used; no older Windows (7, 10) of the app's own era.
- Whether the save runs through the same PNG path for text, photos or groups: only an embellishment was tried.
- The PNG's size rule (400x398 against about 290 px on screen) was not explained; not compared with the object's
  stored size.
- The search covers direct operands only. A dialog id or string id built at run time (an index table, or a
  computed id) would not show up. The 250 cap and the dead strings are consistent, but a gate hidden that way
  was not ruled out.
- Whether the **trial** installer (`context/installer/scrapbook-max-trial.exe`) installs a build with live gating:
  not installed or compared. The two exes were not diffed.
- "Activation code verified" and the other success text were not seen on screen; the serial and activation code
  were never entered anywhere.
