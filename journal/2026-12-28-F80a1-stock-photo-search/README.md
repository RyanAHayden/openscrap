# F80a1: Stock Photo Search docs

F80's session ended before its journal and docs. F80a landed the code as "part", again with no journal.

F80a1 compared the code with the F80 text. Every asked part was in place.

## One fix

- A run against the real services found a weakness. Square gave an empty tab for "beach": 0 of the first 200 Commons photos.
- Now Openverse is asked when Commons has none of the shape but has more to look at. If Openverse gives none, or fails, Load More goes on in Commons.
- New test: `a_shape_commons_has_none_of_is_looked_for_in_openverse`, in `tests/stock_photo_search.rs`.
- The tab's line on where the words go now says "busy or finds none".

## Docs written

- `research/online-search.md`: the title and intro cover photos too. New section "Free photos (F80)".
- `research/adding-pictures.md`: one bullet under "Where openscrap differs, on purpose". Select Photo has a Stock Photos tab.
- `research/preferences.md`: one bullet in "The settings file" on the `pexels key` and `unsplash key` lines.
- `docs/help.md`: bullets at the end of "Adding pictures".
- `README.md`: Stock Photo Search is no longer listed as still to come. Built-in stock photos still is.

## Checked

- The 11 tests in `tests/stock_photo_search.rs` pass.
- The pictures of the Stock Photos tab were looked at: before a search, and with photos found.
- One real run of the search code, with a throwaway example that is not kept:
  - Wikimedia Commons, "beach", All: 20, then a next 20. Landscape 46. Portrait 14.
  - A small picture was read. Downloads were 1920 x 1278 and 1920 x 2550.
  - Openverse, Portrait: 20. One was downloaded at 936 x 1024.
  - After the fix, Square "beach" gave 20 from Openverse. "flower" gave 10, "cat" 2 and "birthday" 5, all from Commons.
- Seen: Commons is often busy. One Square search took 31 s. Others took 4 to 23 s.
- Before the fix, "cat" and "birthday" once ended as busy on both services.

## Not verified

- Pexels and Unsplash with a real key. None was here.
- The real services through the app window, by hand. The window was only driven against the test server.
- Windows and macOS.
