# TODO — open tasks, in order

Goal: openscrap: a Rust remake of Scrapbook MAX! 2 that opens and saves the original's projects and uses the user's own installed content; feature parity first, then improvements

### Next

- [ ] **T15** Next try at Run the check T6 (Run the check F3 (Feature switches for extras beyond the original (things Scrapbook MAX!) skipped) skipped (T13): Pick the GUI stack (research/gui-stack.md recommends egui + vello), build the editor, then screenshot an object with an extra on beside a selected one | after: T13
### Follow-ups


- [ ] **R15** (follow-up, low) Save the last gaps from research/project-format.md (Still open) in the original under Wine: eraser, invert shape, picture Transparency, Adjust Color, pattern fill, delete-object Resources cleanup, 3rd name clash, 3 pages. Use a private Wine prefix copy (cp -a context/wine-full to context/wine-rN) because tasks share one prefix and one wineserver; the xtest recipe and the Hyprland float/resize trick are in journal/2026-12-25-R12-more-project-samples/recipe.md. Check: each item in Still open is answered or marked unknown with what was tried. | files: research/project-format.md — also check what R12 skipped: typing an accented letter inside text, eraser, picture transparency, colour adjust, pattern fill, object delete cleanup
- [ ] **T12** (follow-up, low) Open projects saved by openscrap (a moved photo, edited caption text, a new photo and new journal text, a refitted group, via project_model::ProjectPages) in the original Scrapbook MAX! 2 under Wine, and compare what it shows and what it writes on its own save against our output; fix the new-object defaults in src/project_model.rs where they differ. Check: the original opens each file without error and its re-save matches ours apart from fields it always rewrites (noted in research/project-writer.md). | files: src/project_model.rs, tests/project_model.rs, research/project-writer.md | after: F9 — also check what F9 skipped: Open a project saved by openscrap in the original Scrapbook MAX! 2
- [ ] **R17** (follow-up, low) Open the Photo CD and Slideshow CD publish dialogs of the original (under Wine they stop at a 'could not find any CD or DVD burner drives' message): try the windows-vm container or a fake burner, then add the real field lists to research/ui-inventory.md | files: research/ui-inventory.md | after: R16
- [ ] **R18** (follow-up, low) Drive the real app (Wine) for what R13 left open: which action deletes unused files from a project's Resources folder (Save, Duplicate, Page > Add), nested groups (Group on a group needs a click method that picks one), a locked or pinned member inside a group, Effects > Flip Vertical, Blur on a photo, é and characters above U+00FF typed into text. Check: new saved .sbm files exist and research/project-format.md lists each value seen. See journal/2026-12-25-R13-rich-project-sample/README.md | files: research/project-format.md
- [ ] **T14** (follow-up, low) Triage the Try these by hand list: 11 checks, more than [run] by_hand_max (10). Drop duplicates and stale ones, run what a shared tool here can run, and keep at most 10 for a person. Check: the list holds at most 10 checks
### Parked

- [ ] **R14** (follow-up, later) Needs a pack from the user: list a real .smb gallery pack (none on this machine; R10 searched). Also save a project with a shape, a non-ASCII caption, two pages, and wait for an autosave file | files: research/file-formats.md
