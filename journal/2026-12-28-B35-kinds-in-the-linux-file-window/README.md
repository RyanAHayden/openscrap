# B35: The Linux file window no longer offers a picture kind it cannot pass on

On Linux, Save As Image's file window lists one entry: "Pictures (*.jpg, *.png, *.tif)". The kind picked in the list was never passed on, so the list no longer promises it.

## What

- The name's ending sets Image type. With no ending, Image type stays as set in the window.
- Chosen over getting the picked kind, because that needs a change in the rfd library.
- The code is picture_kinds in src/app/publish_images.rs.
- Windows and macOS keep their three entries, the set kind first. Their lists are unchanged.

## Tests

- Two new tests in tests/app_export_images.rs:
  - the entries offered;
  - picked names with and without an ending keep or set Image type, and the file written.
- All 15 tests there pass.
- The first code edits were made with a Python script run through the shell, not the editing tool. Later edits used the tool.

## Real-window run

Set up as in the T51 journal: a private headless sway at 1280 x 900, its own D-Bus session, its own home folder, and the GTK portal.

- Image type set to PNG.
- Browse. The list showed only "Pictures (*.jpg, *.png, *.tif)".
- Typed "other" with no ending, then Save. The window still showed PNG.
- OK wrote other.png, a real PNG of 2400 x 2400.

## Not verified

- Windows and macOS file windows. This machine is Linux only.
- The KDE file window.
