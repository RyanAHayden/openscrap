# T69: The busy search tests stop a search while its question is held back

Result: the test `the_window_says_that_it_tries_again_until_a_new_search_or_until_it_is_closed` no longer depends on timing. Fixed in `tests/clipart_search.rs` and `tests/stock_photo_search.rs`. Tests only. No product code changed.

## Found

- The gate log said "pot is still asked for, left: 3, right: 2".
- The test pressed Cancel, counted the questions its server had noted, slept 700 ms, and counted again.
- A question already on its way at Cancel was noted after the first count. The product was right: it asks nothing new after that one.
- Second race, found by reading: the search gives up after about 6 s of pauses. A test stalled that long would miss the "Trying again" text.

## Fix

- The test server has a new field, `stuck`. Commons is busy to the first question with those words, and holds the second back until the test lets go.
- The test stops the search while the second is held, so it is already counted. It lets go, then checks after 300 ms that there is no third.
- No pause can run out while the question is held.
- The special 200 ms pause is gone. The usual 5 ms is used.
- The 300 ms can only make the test miss a bug on a very stalled machine. It never fails wrongly.

## Checked

- Reproduced with temporary sleeps (server notes each question 150 ms late, test stalls 250 ms before the last Cancel). Both old tests failed with "left 2, right 1". A slow server alone did not do it. The new tests passed with the same sleeps. Sleeps removed.
- Still catches the bug, with temporary product edits, undone:
  - Closing the window does not stop the search: both fail at Load More ("gsroffset=20 is still asked for").
  - A stopped search is still wanted: both fail at the new search ("xyzzy is still asked for").
- `load.sh` (in this folder), two cores shared with 8 busy loops: 0 of 15 failed for each file. Whole files pass there and on the whole machine (14 and 19 tests).

## Filed

- T70: the two `the_tab_is_drawn` tests also rely on the search's 6 s of pauses.

## Process note

- The main test edit was made with a small heredoc script in the scratch folder, not the edit tool, against the brief. The diff was read afterwards.

## Not verified

- Windows and Mac: not run.
- The old test was not run under load.sh, so its failure rate there is not known.
