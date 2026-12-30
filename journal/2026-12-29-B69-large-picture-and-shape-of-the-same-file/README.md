# B69: OK with a large picture and a large shape of the same file no longer compares them on the window's thread

- What: OK in Photo Properties with a large new picture and a large shape of the same file, or the same name and contents, no longer compares the two on the window's own thread.
- The first got its name in the scrapbook at OK, and the second was then compared with it at once.

## Reproduced first

- New test: ok_with_a_large_picture_and_a_shape_of_its_name_does_not_compare_them_in_a_frame in tests/app_same_shape_and_picture.rs.
- Run on main's code (df0d3cc), before the fix, debug build. FAILED: "the window's thread read the files to compare them", in all 12 cases.
- The test counts the bytes the window's thread reads (/proc/thread-self/io) from OK until the window closes.
- File of 2097152 bytes:
  - main read about 4194420 bytes (both files whole) in 10 cases.
  - main read 8388728 bytes in 2 cases (two comparisons).
- After the fix: 109 to 119 bytes in every case. PASSES.
- The 12 cases:
  - the shape is the same file, a copy with the same name, or another file of the same name and length but other contents
  - the new photo or a photo frame on the page
  - the scrapbook saved or never saved
- The test also checks that the scrapbook has the file once. In the third case, each file is there under its own name.

## Why B62's check missed it

- B62's test picks the same photo twice as a picture, each with its own OK.
- So the file to compare with was in the scrapbook before the second OK, and could be compared beforehand.
- It never picked a shape.
- With picture and shape in one OK, neither is in the scrapbook when the window asks what must be compared. So nothing was found to compare.
- B68's review found it by reading.

## Fix

- Before OK is carried out, the two files are compared with each other beside the window. This is in src/app/picture_properties/preview/compare.rs and src/editor/pictures.rs. Either one can be the first to go to the page, so both orders are looked at.
- When a waiting copy gets its name, the app remembers it is the same as the file it was made of. Whatever was found for that file holds for the copy. This is in src/editor/compared.rs and src/editor/pictures/copied.rs.
- A file is never compared with itself.

## Side effect

- Picking the same large photo again in the same run needs no comparing at all.
- So B62's test (tests/app_same_picture_twice.rs) failed on "that frame compared the files itself".
- It now changes the photo's time between the two picks, so it still tests the comparing.

## Tests

- Debug, passing:
  - the lib tests
  - tests/app_same_shape_and_picture.rs
  - tests/app_same_picture_twice.rs
  - tests/app_picture_properties.rs
  - tests/app_add_pictures.rs
  - tests/app_adjust_to_fit.rs
  - tests/app_page_settings.rs
  - tests/app_text_properties.rs
  - tests/app_paste_large_picture.rs
  - tests/editor_clipboard.rs
  - tests/editor_picture_loading.rs
- Clippy and format are clean.

## What B68 skipped

- The Mac check same-photo-twice on main (df0d3cc, which has B68): red. https://github.com/RyanAHayden/openscrap/actions/runs/52652453281
- Numbers (T71 before B68 in brackets):

| OK | Longest wait | At |
|---|---|---|
| First (418 MB photo) | 427 ms [962 and 1018 ms] | 9.83 s |
| Second | 193 ms [44.6 and 36.8] | 2.04 s |
| 18 MB photo | 92 and 102 ms | |

- Cancel: 35 ms on the 418 MB photo, limit Cancel + 100. Cancel 17 ms on the 18 MB photo.

- The scrapbook held each photo once, and the pictures show the photo on the page.
- Its Rust test passed: longest frames 2.4 ms first, 1.0 ms second.
- Filed as B72.

- tools/mac_same_photo.py now touches the photo before the second OK, because after B69 the app would not compare it otherwise. That change was not run on a Mac.

## Spec review

- Found the Mac check would no longer compare anything the second time. Fixed.
- If giving the waiting copy its name fails, the file is copied, and maybe compared, on the window's thread. Left as it is: the copying was so before.

## Not verified

- Not tried by hand in the real App window.
- The case of a failed naming of the waiting copy (above).
- The changed Mac check (tools/mac_same_photo.py) was not run on a Mac.
- The new test's byte count is only checked on Linux. Elsewhere the test only checks what ends up in the scrapbook.
- Not run on Windows or a Mac.
- When picture and shape are two files with the same contents, both are still copied beside the window and one copy is thrown away. This is extra disk work, as before.
- A file changed without its length or time changing is not noticed (as B62).
