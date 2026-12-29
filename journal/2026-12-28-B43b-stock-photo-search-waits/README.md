# B43b: Stock Photo Search waits for a busy service

The bug is fixed. Stock Photo Search waits up to a minute for a busy service, as Clipart Search does.

- The build landed in B43b1 (the search) and B43b1a (the window).
- On 2026-12-29 this session compared both with the plan, found nothing missing, and changed no code.

## Worked out

- One wait of 60 s for the whole search. Each service in turn is asked again for the first 8 s of it, then the next one is asked once.
- When all are busy, Commons is asked until the 60 s are over. If Commons is refused for long or broken, Openverse is.
- Load More waits the full time on its own service.
- The window side is the same as in `src/app/clipart_search.rs`.
- The steps and the check are in the text of B43b1.

## Reproduced

- The bug was shown failing on main before the fix, in B43b1 and B43b1a. Not run again in this session.
- Test `when_all_are_busy_commons_is_waited_for_and_a_used_up_openverse_is_left_alone` failed on main with "called `Result::unwrap()` on an `Err` value: Busy". Output: `journal/2026-12-28-B43b1-stock-photo-search-waits/before.txt`
- Test `the_window_says_that_it_tries_again_until_a_new_search_or_until_it_is_closed` failed on main with "never: it says so" (from B43b1a's journal).
- Both pass now.

## Checked

- 2026-12-29, on this branch, which has both parts.
- All 19 tests in `tests/stock_photo_search.rs` pass.
- All 14 tests in `tests/clipart_search.rs` pass.
- The code of the search and the window, `docs/help.md` and `research/online-search.md` were read against the plan.

## Not verified

- The wait against the real services while busy. They cannot be made busy; only a stand-in server with short pauses was used.
- Windows and macOS. This machine is Linux.
