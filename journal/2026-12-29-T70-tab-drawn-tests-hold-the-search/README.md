# T70: The tab-drawn tests hold the search while it is busy

Result: the two `the_tab_is_drawn` tests (`tests/clipart_search.rs` and `tests/stock_photo_search.rs`) no longer fail when the test thread stalls while "Trying again" is drawn. Tests only. No product code changed.

## Found

- The tests drew the busy pictures while a Clipart Search or Stock Photo Search waited on 200 ms pauses.
- That search gives up after about 6 s of pauses. A stalled test missed the "Trying again" window.

## Fix

- Uses the test server's `stuck` field from T69.
- Commons is busy up to the first question, then holds the second back until the test lets go.
- Done for Load More ("gsroffset=20") and for the new search ("bed").
- The test waits until the second question is held, then draws the pictures.
- The 200 ms pause is gone. The usual 5 ms is used.
- Openverse no longer needs to refuse in these tests. The search is held at Commons' second question before it would turn to Openverse. The fallback is covered by other tests in the same files.

## Checked

- Temporary 7 s sleep before the busy-more and busy pictures:
  - Both old tests failed with "never: found", 75 s each.
  - Both new tests passed with the same sleeps, about 16 s each.
- Sleeps removed.
- Then both whole files, fmt check and clippy on both files, run without the sleeps.
- The four busy pictures were looked at. Each shows its "Trying again" text.

## Limit

- A question is held at most 60 s, the search's own limit for one request. A stall longer than that could still fail.

## Process note

- The temporary sleeps were added with one `sed -i`, against the brief. Everything else was made with the edit tool.

## Not verified

- Windows and Mac: not run.
- No artificial CPU load: the 7 s sleeps stand in for it.
