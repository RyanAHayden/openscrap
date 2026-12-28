# F67: the system clipboard, between windows and scrapbooks

Cut, Copy and Paste now go through the system's clipboard. Objects go from one openscrap window to another, and into another scrapbook. What was copied also stays when New or Open shows another scrapbook.

## What was done

- Cut and Copy put the objects on the system's clipboard as text. The text has the shape the notes on the original describe.
- Paste (Ctrl+V and Edit > Paste) reads that text and puts the objects on the page.
- Pictures, shapes and erasers are copied into the other scrapbook's Resources\AutoPlay\Images.
  - When a different file has that name, the copy gets a number (beach_1.jpg).
  - When the same file is already there, it is used again.
- The decisions are in `research/ui-inventory.md`, under "The clipboard's text [decided F67]".

## Files

- `src/project/copied.rs`: the text.
- `src/project_model/copied.rs`
- `src/editor/clipboard.rs`
- Small changes in `src/editor.rs`, `src/editor/pages.rs`, `src/editor/pictures.rs`, `src/editor/input.rs`, `src/page_render/pictures.rs`, `src/project_model.rs`, `src/app.rs` and `src/app/import_pages.rs`.
- `tests/editor_system_clipboard.rs`: 11 tests.

## Found

- The built app had no link to the system's clipboard at all. The eframe "clipboard" feature was off in `Cargo.toml`, so egui kept the text inside the app.
- The feature is on now.
- The `arboard` crate is a direct dependency now. egui uses it too, but egui only tells the app about the clipboard on Ctrl+V. Edit > Paste must read it as well.

## Also fixed on the way

- A new picture's crop was lost when an item of a never-saved scrapbook was copied. Its pixel size was not known. Sizes are now read wherever the picture is found.
- Adding a picture no longer takes the name of a different picture that waits in a theme's or import's folder.

## Checked by running

- Two real windows of the debug build, with same-named but different photos: A's photo is red, B's is blue.
- On a private headless Wayland desktop (sway): Ctrl+A, then Ctrl+C in A, then Ctrl+V in B gave A's red photos in B. `wl-paste` showed the text, with whole paths.
- On a private X display: Paste was lit in B's Edit menu with nothing copied there.
- There, a click on Edit > Paste and then Ctrl+S put A's photos in B's project file, as `beach day_1.jpg` and `red-check_1.jpg`. B's own two pictures stayed.
- Both runs were before the change to Windows paths below. That change is checked by the tests only.

## Spec review

- It found that Windows paths in the text (`C:\...`, `Z:\...`, as the original under Wine would write) were dropped on Linux. Fixed: they are read, and our own text has `Z:\` paths.
- It noted that adding a picture also checks the other folders for the name now. Kept: Paste shares that code, and it only matters when the name is taken by another picture.
- A picture that fills letters, copied from a never-saved scrapbook, is missing in another window. The text has no place for it. Not fixed.

## What failed

- Keys sent by wtype did not arrive until one virtual keyboard was kept open.
- sway's cursor commands did nothing without a pointer device. So the menu was clicked on X.

## Not verified

- That the original reads our text, and that its real text has the shape we read. This repo's clean-room rule forbids running the original. The sample is hand-written from the notes.
- Windows and macOS: not run. No such machine here.
- Wayland desktops without the data-control protocol: Edit > Paste may not see another window's copy there. Ctrl+V goes another way.
- A picture of a page added from a theme or import that was never saved: if the first scrapbook's app closes before the paste, its file is gone and the picture is missing.
- New with the name of the open scrapbook, replacing it, deletes the copied pictures' files before the paste. Not handled.
