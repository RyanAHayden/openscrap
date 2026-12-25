# R6: how to open the Unlock dialog

Result: no way, because there is none. The full installer's exe (2.0.7.0) has the trial and unlock dialogs and
messages in its resources, but no code uses them. Details and evidence: `research/activation.md`.

## What I did

- Read the earlier notes (`research/install-layout.md`) and the exe's strings (ASCII and UTF-16).
- Imported the exe into Ghidra (headless) and ran small scripts: find code that refers to a string, and find
  instructions that use a given number. Dumps are in `context/dumps/r6/` (git-ignored).
- Listed the dialog and string-table resources with pefile, to get their ids.
- Searched code for the ids of the Unlock, Enter Serial, Registration Key dialogs and of the trial messages.
  Only the two page-limit messages are used; the limit is a fixed 250 pages.
- Checked what `ProductType`, `ProductID`, `Commercial` and `Serial` strings do: project header (live) and an
  unreferenced block (dead). `ir_sc.dll` is the spell checker.

## What failed

- A live check (Save As PNG, many pages): private Xwayland :46/:47 was tiled by the compositor to
  586x317..643, too small for the app; changing the mode with `xrandr` blanked it. Stopped the servers and Wine.

## Follow-up

- R11: the live checks, on a larger display.

## Not verified

- Live Save As PNG and page-limit behaviour (display too small; see above).
- Operands built at run time (id tables) would not show in the search.
- The trial installer's exe was not compared with this one.
- The serial and activation code were never entered anywhere (no dialog to enter them in).
