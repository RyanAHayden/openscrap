# B71: Paste reads only the start of a picture file

Result: Ctrl+V of objects copied in another scrapbook no longer reads each picture's whole file on the App window's thread. Only the start is read. Both checks pass in a release build.

## Found

- Ctrl+V read each picture's whole file, only to see that it is a picture.
- Cause: the size check used the image crate's JPEG decoder, which reads the whole file before it tells the size.
- Only JPEG did this. PNG, GIF, BMP and TIFF already read about 16-18 KB.
- Why R24's check missed it: it looked for a different wait, pasted nothing from another scrapbook, and counted no bytes. Here the read is a few ms from the file cache, so times did not show it. T77 found it by counting bytes.

## Fix

- The same decoder gets the first 64 KB. If that is not enough, it gets four times as much, up to the whole file.
- What counts as a picture is unchanged. No byte is read twice, beyond the first few that tell the format.
- A JPEG with a broken start is still read whole, once, as before. The paste does not break.
- Other callers get the fix free, since they use the same function:
  - Dropped files (`src/app/drop.rs`) matter.
  - `src/project_model.rs` reads sizes when pictures are saved to the project.

## Checks

Release build, Linux.

- Before the fix, with the allowance in `tests/app_paste_large_picture.rs` set to 0, the test FAILED: "Nothing: a frame read 11889218 bytes itself" (file 11880866 bytes).
- Before the fix, new `tests/picture_size.rs` FAILED: "Jpeg: read 1296992 of 1288698".
- After the fix, both pass.
- Bytes read by `picture_size`, of the file's size:
  - JPEG 73830 of 1288698
  - PNG 16491 of 3241213
  - GIF 16491 of 1003792
  - BMP 16492 of 3240054
  - TIFF 17706 of 3240242
- Paste test, longest frame, best of 5, before to after:
  - Nothing: 2.98 to 1.18 ms
  - Same: 2.95 to 0.90 ms
  - Another: 3.11 to 0.97 ms
- Also pass: gallery_scan, editor_clipboard, editor_system_clipboard, project_model, app_add_pictures.
- `fmt` clean. `clippy` clean on the library and the two changed test files.

## Not verified

- A slow or network drive was not timed. Only bytes were counted.
- Windows and macOS were not run. Bytes are only counted on Linux. The code is the same on all.
- Dropping files was not measured by itself. Only the function it calls was.
