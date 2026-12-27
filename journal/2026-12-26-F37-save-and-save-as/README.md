# F37: Save and Save As

File > Save and File > Save As... now work. New, Open and Exit ask first when there are unsaved changes, with the "Save changes to <name>.sbm?" box. Save As asks for a new name and writes a whole copy of the scrapbook. New and Open are lit too, but only in part: New starts a blank scrapbook, and Open takes a typed-in path. The rules the original follows are in `research/saving.md`.

## What was built

- Files:
  - `src/app/save.rs`: Save, Save As, the question box, and the Notice and Confirm Overwrite boxes (new file).
  - `src/app/save/files.rs`: the safe writes: a hidden file or folder, flushed, then renamed into place (new file).
  - `src/editor/pages.rs`: Save compares the pages with the last saved state.
  - `src/app/file.rs`: New, Open, Save, Save As and Exit wired to the above.
  - Other code files changed for the wiring: `src/app.rs`, `src/editor.rs`, `src/editor/clipboard.rs`, `src/editor/render.rs`, `src/page_render/pictures.rs`.
- Tests:
  - `tests/app_save.rs` (16 tests).
  - `tests/app_menus.rs`: New, Open..., Save, Save As... and Exit added to the lit list.
  - `tests/app_toolbars.rs`: its greyed button is now Save, as New is lit.
- `docs/help.md`: the "Saving your scrapbook" topic, and the old line that said Save was not built.
- `research/saving.md`: what the original does, and where openscrap differs.
- `research/ui-inventory.md`: Save, Save As, Exit and the two section 5 lines are ticked. New and Open are not.

## Decisions

- Save is greyed again when a change is undone. The original keeps it lit. Nothing has changed, so greyed is right.
- Save As always goes to openscrap's own folder under Documents. It never writes among the original's projects.
- Save As copies only Resources, Pages and `thumbnail.dat`, plus the pictures the pages name. Other files are left out. A project opened from Downloads would otherwise drag all of Downloads along.
- Unused pictures are kept. Undo goes on after Save As and can bring one back.
- Undo, Redo and the selection go on after Save and Save As. The original loses them on Save As.
- A replaced scrapbook is moved aside and deleted only once the new one is in place. If anything fails, the old one is still there.
- Save As is refused when the target folder holds the open project.
- New and Open are lit, but not finished. New starts a blank 8 x 8 inch scrapbook (the theme screen is F39). Open takes a typed-in path (the scrapbook window is F38). Open is lit now because the question on Open needs an Open that works.

## How it was measured

See `research/saving.md`. The original was run under Wine, and its boxes and results were read from screenshots and saved files.

## Checked

- 16 tests in `tests/app_save.rs`.
- A real window on a private headless sway. The question was seen on New. Save wrote the file. Closing the window by the compositor, then Yes, saved the project and closed it. The name, overwrite and notice boxes were looked at.
- The original opened a file saved this way with no error.

## What failed

- The first look showed two faults: boxes kept the height of the one before, and a text field had no edge. Both are fixed.
- The spec review found gaps in Save As over an old scrapbook, now fixed and tested: copied pictures were not flushed, a cut-off save could leave the old one hidden, Enter held down also answered Yes, and a picture only Undo needs was not copied.
- `cargo fmt` and `clippy` are missing from the machine's 1.99.1 toolchain. The private 1.101 toolchain in `target/rustup` was used.

## Not verified

- Windows and macOS. A documents folder moved to OneDrive is not found. Renaming over a file that is open was not tried.
- A real power cut during a save.
- Whether the original writes safely.
- Whether the original keeps the clipboard, or To Page, across scrapbooks. openscrap drops the clipboard and keeps To Page.
- Project thumbnails. Save does not redraw `Pages/*.ptn` or `thumbnail.dat`, so they stay as they were. Thumbnails come with F38.
- The page's Thumbnail path is kept as it was read.
- Save As of a project whose pictures are named by absolute paths. None was seen.
