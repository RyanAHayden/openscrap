# R8: open the dialogs R4 only read from help

## What I did
- Moved my private Xwayland :37 to its own Hyprland special workspace, so the window is 2376x1300.
- Drove the app with XTEST key and mouse events.
- Opened every menu dialog, all 8 preference pages, the object properties dialogs, the effects dialogs, and Customize.
- Read the toolbar tooltips by moving the mouse slowly and waiting about 2.5 s.
- Took 54 screenshots into `context/screenshots/R8` (git-ignored).

## What failed or surprised
- The compositor re-tiles the Xwayland window, and at times it came out 1181 wide.
- Menus close when a screenshot is taken.
- The app exited silently once while I stepped through the image effects quickly.
- Photo CD and Slideshow CD stop at a message that no burner was found.
- Image Effects and Red Eye Removal showed no dialog for some embellishments.
- I opened another agent's project `f8text.sbm` by mistake, and I answered No when asked to save.
- I once moved another agent's Xwayland :19 window to a hidden workspace.

## Side effects
- Created a scratch project `r8scratch` in the Wine prefix, under Documents/Scrapbook MAX! 2.0/Projects.
- Toggled the Align toolbar, the ruler and one Customize option, then restored them.
- Ran `wineserver -k` twice, which killed the shared Wine prefix both times.
- Nothing was saved to other projects.

## Findings worth acting on
- The exe-only commands in R4 section 7 are not reachable from the UI, as far as R8 could find. None of them is in Customize > All Commands. A few match a visible item under another name (Restore aspect and Bendable in the object right-click menu, Toggle Rulers = View > Ruler, maybe Duplicate Object = Page > Duplicate).
- The real Image Effects list differs from the one R4 wrote from help. It has 31 entries, with "Negative Noise" and no plain Negative or Noise. The inventory has the full list.
- The Publish toolbar button (printer icon, F7) opens the same list as File > Publish To.

## Not verified
- Same list as the "Not verified" section of `research/ui-inventory.md`:
  - Not seen: Order Prints Online, Ordering Information, the send-mail form, the Drag and Drop Assistant, the Register Online box, Customize > Keyboard descriptions beyond "New", Gmail/SMTP behaviour, later pages of the update wizard, the Select Embellishment dialog, and the crop box behaviour.
  - The real Photo CD and Slideshow CD dialogs need a CD or DVD burner.
  - The silent exit during the quick effects run did not come back on a second run with a pause. Not reproduced.
  - Effects > Advanced... and Red Eye Removal... with some embellishments: cause not found.
  - Ins and Ctrl+0 key events did not reach the page under XTEST.
  - Trial vs full: whether any menu item is limited here was not tested.
  - F-key behaviour beyond what was seen (F1, F7, F12 listed in menus and tooltips).
