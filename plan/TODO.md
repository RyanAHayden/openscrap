# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next

- [ ] **T15** Next try at Run the check T6 (Run the check F3 (Feature switches for extras beyond the original (things Scrapbook MAX!) skipped) skipped (T13): Pick the GUI stack (research/gui-stack.md recommends egui + vello), build the editor, then screenshot an object with an extra on beside a selected one | after: T13
### Follow-ups

- [ ] **R15** (follow-up, low) Save the last gaps from research/project-format.md (Still open) in the original under Wine: eraser, invert shape, picture Transparency, Adjust Color, pattern fill, delete-object Resources cleanup, 3rd name clash, 3 pages. Use a private Wine prefix copy (cp -a context/wine-full to context/wine-rN) because tasks share one prefix and one wineserver; the xtest recipe and the Hyprland float/resize trick are in journal/2026-12-25-R12-more-project-samples/recipe.md. Check: each item in Still open is answered or marked unknown with what was tried. | files: research/project-format.md — also check what R12 skipped: typing an accented letter inside text, eraser, picture transparency, colour adjust, pattern fill, object delete cleanup
- [ ] **R16** (follow-up, low) Reproduce and explain two Wine oddities seen in R8: (1) Scrapbook MAX! 2.0.7.0 exited silently once while stepping fast through the Image Effects list (Lens to Mosaic), not at a 1.5 s pace; (2) Effects > Advanced and Red Eye Removal showed no dialog when some embellishments were selected (worked for a photo with a picture). Check whether it is Wine or the app (try the windows-vm container), record in research/ui-inventory.md | files: research/ui-inventory.md — also check what R8 skipped: Photo CD and Slideshow CD real dialogs, send-mail form, Order Prints Online
- [ ] **R17** (follow-up, low) Open the Photo CD and Slideshow CD publish dialogs of the original (under Wine they stop at a 'could not find any CD or DVD burner drives' message): try the windows-vm container or a fake burner, then add the real field lists to research/ui-inventory.md | files: research/ui-inventory.md | after: R16
- [ ] **R18** (follow-up, low) Drive the real app (Wine) for what R13 left open: which action deletes unused files from a project's Resources folder (Save, Duplicate, Page > Add), nested groups (Group on a group needs a click method that picks one), a locked or pinned member inside a group, Effects > Flip Vertical, Blur on a photo, é and characters above U+00FF typed into text. Check: new saved .sbm files exist and research/project-format.md lists each value seen. See journal/2026-12-25-R13-rich-project-sample/README.md | files: research/project-format.md
- [ ] **T14** (follow-up, low) Triage the Try these by hand list: 11 checks, more than [run] by_hand_max (10). Drop duplicates and stale ones, run what a shared tool here can run, and keep at most 10 for a person. Check: the list holds at most 10 checks
### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
