# B41: pictures from Commons use a resized copy when the original is refused

Before, Commons photos and clipart were fetched as originals, except very large photos. Commons soon refuses originals with 429 and a long retry-after, so those searches came back busy. Now a copy is used, the largest one that is not wider than the picture.

## What was wrong

- The cause: `src/online_search/photos.rs` used a copy only for photos wider than 1920 px.
- `src/online_search/clipart.rs` used a copy only for SVG drawings.
- All other pictures used the original.

## Reproduced

- Before the fix, on main's code, the two new tests failed:
  - `tests/stock_photo_search.rs`, `a_photo_is_added_while_commons_refuses_to_send_originals`: `Beach 001: Err(Busy)`
  - `tests/clipart_search.rs`, `clipart_that_is_no_drawing_is_added_while_commons_refuses_to_send_originals`: `Err(Busy)`
- The stand-in server answers 429 with Retry-After 600 for originals, and 200 for copies.
- After the fix both pass. The photos were 1500, 960 and 3000 px wide. The clipart was a 700 px PNG.

## Decisions

- Never a copy wider than the picture. Copies wider than the original are only enlarged.
- 330 and 1280 px were added to the list, because they were measured to answer 200.
- Openverse's files from Commons get the same rule, as they are the same originals.
- Openverse names over 160 bytes keep the original. Commons shortens long names in the copy's address. This is from general knowledge of MediaWiki, not measured.
- Drawings (SVG) keep 960 px.
- One existing test expected the original for a 1600 px photo. That expectation was the fault, so it now expects a copy.

## Checked

- The two tests above.
- The unit test `a_picture_in_commons_has_a_copy_that_is_not_wider` in `src/online_search/clipart.rs`.
- All of both test files.
- A throwaway test (not kept) searched the real Commons for "beach family" and downloaded the first six photos that are under 1920 px wide. All six came. "Family Beach (7705349068)", the one in the report, came as 960 x 634, its full size.

## Not verified

- Real originals answering 429 at the moment of the live run. An original answered 200 here today, so the refusal was only seen with the stand-in server.
- GIF copies. They were not measured, as search was busy.
- Openverse's `width` field in a real answer. Openverse answered throttled, with 42114 s left. The field is taken from its documentation.
- Whether Clipart Search ever gets a non-SVG from Commons itself. Search was too busy to tell.
