# F71: a gallery pack's sets in the Picture picker

The Picture picker shows the user's own gallery everywhere: its sets for Embellishment and Paper Scrap (F73 built that, F71 tests it), and now also behind Photo's Gallery shortcut.

## What was wrong

- The Gallery shortcut opened one folder only, the built-in gallery first. A user whose own gallery has no Photos folder could not reach it from there.
- No test checked that an imported gallery pack's sets are listed.

## What was built

- `src/app/picture_picker.rs`: with two galleries there, Gallery shows two folders, Built-in Gallery and My Gallery, and then the folders and pictures in the Photos folder of each.
- With only one gallery it works as before: its Photos folder, else the gallery itself.
- `tests/app_gallery_packs.rs` (new), with the real built-in content in `assets/`:
  - A pack is imported in the app's window. Embellishment and Paper Scrap then list its sets beside the built-in ones, with no restart, and a picture from each is added. Before the import they are not there.
  - A pack's photo is shown at once by Photo > Gallery, and can be added.
  - With no photos in either gallery, the shortcut reaches a picture of both.

## Decisions

- Two named folders, not one merged list: sets of the same name in both galleries stay apart.
- Photos are shown right under the folders, so they are still one click away. Written down in `research/adding-pictures.md`.
- The shortcut's scope was first left as a follow-up. A note on the task then asked for it here.

## Tried and changed

- The first test did not scroll the list of sets. The list keeps its scroll position from the last opening, so the pointer, put over the first set, was above the list. The test now points at the middle of the list. The kept position is a small flaw of the app: filed as **B26**.

## Checked

- The new tests, and those of adding pictures, page settings, built-in content and running without an install, pass. Clippy is clean.
- A picture of the window at the Gallery shortcut was looked at: two folders and the photo.

## Left for later

- Up from My Gallery goes to the folder on disk, not back to the two galleries. Back and the shortcut do. Filed as a follow-up.

## Not verified

- Windows and macOS. Only this Linux machine was used.
- A real gallery pack made for the original. The test makes its own.
