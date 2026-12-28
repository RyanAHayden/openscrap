# B43a: Clipart Search waits for a busy service

Clipart Search no longer gives up at once when Wikimedia Commons and Openverse are busy. It asks again for up to a minute, and the window says so. A refused Openverse (429 with a long retry-after) is not asked again until the time is up.

## Reproduced

- Before the fix, on main's code, two new tests in `tests/clipart_search.rs` failed:
  - `when_both_are_busy_commons_is_waited_for_and_a_used_up_openverse_is_left_alone`: "called `Result::unwrap()` on an `Err` value: Busy". Commons was busy for 8 answers, and Openverse answered 429 with retry-after 49509.
  - `the_window_says_that_it_tries_again_until_a_new_search_or_until_it_is_closed`: "never: it says so".
- After the fix both pass. Openverse is asked once over two searches.

## Decisions

- Commons is asked 5 times, 2 s apart. If still busy, Openverse is asked once.
- If Openverse is busy or fails too, Commons is asked again after pauses of 4, 6, 8, 10, 12 and 12 s. With the first four that is 60 s of pauses in all.
- A Commons that itself sends a 429 with a long retry-after is not waited for: Openverse is asked at once.
- Then the busy message, with Try Again.
- While waiting, the window says "The online search is busy. Trying again for up to a minute...".
- A new search, closing the window or going to the Gallery tab stops the asking. A stopped search shows the start text again. A stopped Load More keeps what was found.
- Leaving the tab stops every search, also one that is not waiting yet. It might start to wait afterwards.
- Load More waits up to the same 60 s, on its own service only.
- A Commons answer that cannot be read: Openverse is asked at once. It is waited for if busy.
- A 429 whose retry-after is more than 60 s: that address is not asked again until then. This is kept in memory only, until the app is closed. It is per address, so Openverse's small pictures, which have their own limit, still work.
- A retry-after written as a date is not read. That is treated as plain busy.
- Stock Photo Search shares the skipping of refused services, but not yet the long wait. That is B43b. Until then it is still 5 times, 2 s apart.
- One line in `src/online_search/photos.rs` changed, because the shared function now takes the address.
- Code: `src/online_search/waiting.rs`.

## Checked

- All 12 tests in `tests/clipart_search.rs`. One is from the spec review: a search stopped while Commons answers does not use up an Openverse search.
- All 11 tests in `tests/stock_photo_search.rs`.
- The unit tests of `online_search`.
- The pictures of the waiting window (busy, busy-more) were looked at.
- Openverse really sends 429 with retry-after 49130. Measured again with curl.

## Not verified

- The 60 s wait against the real Commons while it is busy. Commons cannot be made busy. Only a stand-in server was used, with short pauses.
- Windows and macOS.
