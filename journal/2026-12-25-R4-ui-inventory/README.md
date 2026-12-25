# R4: UI inventory of the original

## What I did
- Read the original's own help (`sbmax20.chm`, unpacked with 7z) and `User Guide.pdf` (pdftotext) for each menu's meaning and each dialog's fields.
- Ran the full install under Wine on a private Xwayland (`:19`, recipe in `research/install-layout.md`), made a project, and captured every top-level menu and the Publish To, Select, Arrange, Zoom Level and Toolbars submenus, both context menus, the Caption properties dialog (both tabs), Page Settings and Preferences. Shortcuts are read off the menus.
- Pulled the status-bar help strings out of the exe (`strings -el`) to name the toolbar icons and to find commands that are not on any default menu.
- Wrote `research/ui-inventory.md` as a tick-box checklist. Screenshots are in `context/screenshots/R4/` (git-ignored).

## What failed
- Tooltips never drew under Xwayland (jittered mouse moves, 2-3 s waits), so toolbar names come from the exe strings instead.
- Page > Add via the Insert key did nothing; a click mis-fired once and opened the wrong dialog. Not retried at length; Add Page fields are from help.

## Side effects
- Overwrote R1's throwaway "My Scrapbook" project in the Wine prefix and added a caption to it. Nothing outside `context/`.

## Not verified
- See the "Not verified" section of `research/ui-inventory.md`: tooltips, most dialogs (opened only from help text), F1, the exe-only commands, and trial limits.
