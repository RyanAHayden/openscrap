# B86: Clipart Search tiles are never blank

Follow-up to B43a. A Clipart Search tile is never blank now. It says "Loading..." while its picture comes. A picture that failed is tried again, and else shows "No preview".

## What changed

- Loading: the tile says "Loading..." on grey.
- Failed: the picture is tried 3 more times, after 2, 4 and 8 s. Only while the tile is in view. It says Loading meanwhile.
- Still failing: the tile shows the faded photo icon with "No preview".
- A see-through drawing that would not show on the tile gets a grey ground.
  - White drawings get it in the light look. Black ones get it in Dark Mode.
- A screen reader hears ", no preview".
- Gallery and folder tiles are unchanged.
- New module `src/app/found_picture.rs`.

## What the person saw

- It was still loading. This is worked out by ruling out the others. The moment itself was not recorded.
- The same list came from real Openverse, in the same order.
- The blank tiles were "Extlink for End-user Computer Security book -4" and, by order, "Computer keyboard ES layout".
  - Both exist (HTTP 200) and are easy to see on white. So they are not white drawings.
  - A failed one already showed a faded photo icon on main. So they did not fail.
  - Loading tiles drew nothing at all.
- Of about 50 real small pictures fetched on 2026-12-30, most took 0.2 to 0.7 s.
  - One took 1.9 s and one took 10.2 s.

## Why B43a's check missed it

- It only asked whether the search finds pictures while the services are busy.
- It never looked at the tiles, or at whether their small pictures came.

## Reproduced

- Before the fix, on main's code, the 4 new tests in `tests/clipart_search_tiles.rs` failed:
  - `a_picture_that_is_still_loading_looks_like_it`: "a blank tile while it loads: 0 pixels".
  - `a_picture_that_failed_is_tried_again_and_else_shows_that_it_is_missing`: "never: the second time it failed is made good". Main showed an icon here, not a blank tile. What was missing was the second try.
  - `a_white_drawing_can_be_seen`: "never: the white one".
  - `a_black_drawing_can_be_seen_in_dark_mode`: "never: the black one".
- After the fix, all 4 pass.

## Decisions

- A failed picture is tried 3 more times, after 2, 4 and 8 s, only while in view.
- A busy service (429 or 503) was asked 5 times already, 2 s apart. That is not repeated. The spec review found that it was, up to 20 questions for one tile. Fixed, with a test.
- Nearly white includes pale cream, also after the review.
- A new search tries again.
- No moving spinner. The window would redraw all the time.
- The grey ground is used when less than a quarter of the drawing stands out from the tile.
  - A picture without clear parts never gets it.
- Plain grey, not the checkers used elsewhere. Their white squares would hide a white drawing.

## Tried that failed

- The first rule (1 in 100 pixels seen) was fooled by the thin dark line that shrinking puts round white drawings. The rule was changed to the quarter rule. The thin line itself is B90.
- One test edit was made with a script, against the brief. Later edits were made with the edit tool.

## Filed

- B89: the same fix for Stock Photo Search.
- B90: the thin dark line round white drawings.

## Checked

- The 4 new tests.
- `tests/clipart_search.rs` (20).
- 122 unit tests.
- Also, all run again after the review's fixes:
  - `tests/stock_photo_search.rs` (28)
  - `tests/online_search_cache.rs` (12)
  - `tests/app_add_pictures.rs` (20)
  - `tests/app_gallery_packs.rs` (4)
- Clippy on the library and on the new test file.
- The pictures were looked at, in the light look and in Dark Mode.

## Not verified

- The fixed app's window against the real services. Only the stand-in server was used.
  - The app does not trust this network's certificates, see F103.
- Windows and macOS.
