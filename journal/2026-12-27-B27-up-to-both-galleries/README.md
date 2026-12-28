# B27: Up One Level from a gallery goes back to both

In the Picture picker, Up One Level from Built-in Gallery or My Gallery now shows both galleries again, and Look in shows the gallery's name.

- The change is in `src/app/picture_picker.rs`: a place that is a gallery's own folder has that gallery's name, and its next level up is the view of both. The Look in list and Backspace follow the same rule.
- With only one gallery there is no such view, so Up goes to the folder on disk as before. Its name is still shown.
- It works however the gallery was reached, also from My Computer.
- Written down in `research/adding-pictures.md`.

## Checked

- New test in `tests/app_gallery_packs.rs`: opens each gallery from the shortcut, reads Look in, goes into a folder, and presses Up One Level back to both.
- All tests of that file and of `tests/app_add_pictures.rs` pass.

## Not verified

- Windows and macOS: only this Linux machine was used.
