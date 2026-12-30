# B89: Stock Photo Search tiles are never blank

Follow-up to B86. A Stock Photo Search tile is never blank now. It says "Loading..." while its photo comes. A photo that failed is tried again, and else shows "No preview". This is the same fix B86 made for Clipart Search.

## What changed

- Loading: the tile says "Loading..." on grey.
- Failed: the photo is tried 3 more times, after 2, 4 and 8 s. Only while the tile is in view.
- A busy service (429 or 503) is not asked again after its 5 tries.
- Still failing: the tile shows the faded photo icon with "No preview". A screen reader hears ", no preview".
- A see-through white drawing (black in Dark Mode) gets the grey ground. Ordinary photos never do.
- Code: `src/app/stock_photo_search.rs`, using the shared `src/app/found_picture.rs`. `src/app/picture_loader.rs` is unchanged.
- Tests: `tests/stock_photo_search_tiles.rs`.

## Reproduced

- Before the fix, on main's code, all 3 new tests failed:
  - `a_photo_that_is_still_loading_looks_like_it`: "a blank tile while it loads: 0 pixels".
  - `a_photo_that_failed_is_tried_again_and_else_shows_that_it_is_missing`: "never: the second time it failed is made good".
  - `a_white_drawing_can_be_seen`: "never: the white one".
- `before.png` is that window on main's code.
- `after.png` is the same moment after the fix.
- `missing.png` shows the failed tiles after the fix.

## Decisions

- Same waits and words as Clipart Search: 2, 4 and 8 s, "Loading...", "No preview".
- The grey ground is used here too. The task asked for the shared rule, and Openverse can give see-through pictures.
- The task text said "still broken after B80". That was added automatically. B80 is unrelated.

## Checked

- After the fix, all 3 new tests pass.
- `tests/stock_photo_search.rs` (28), `tests/online_search_cache.rs` (12) and 122 unit tests pass.
- Format, and clippy on the library and the new test file.
- The pictures were looked at, in the light look. Dark Mode is drawn by the code B86 checked; it was not looked at here.

## Not verified

- The window against the real services. Only a stand-in server was used.
- Windows and macOS.
