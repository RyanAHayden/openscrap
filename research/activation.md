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

## Not verified

- Live behaviour: a project with more than a few pages, and "Save As PNG" from an object's right-click menu, were
  **not run** this session. Tried: a private Xwayland on :46 and :47; the compositor tiles its window to about
  586x317 to 586x643, so the app (which needs about 1280x900) was clipped, and `xrandr` mode changes blanked the
  screen. The earlier recipe (1280x900) did not reproduce; a bigger or floating output is needed. The claim that
  PNG saving and the page count work rests on the static search above.
- The search covers direct operands only. A dialog id or string id built at run time (an index table, or a
  computed id) would not show up. The 250 cap and the dead strings are consistent, but a gate hidden that way
  was not ruled out.
- Whether the **trial** installer (`context/installer/scrapbook-max-trial.exe`) installs a build with live gating:
  not installed or compared. The two exes were not diffed.
- "Activation code verified" and the other success text were not seen on screen; the serial and activation code
  were never entered anywhere.
