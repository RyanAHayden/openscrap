# B85b: Stock Photo Search asks Openverse as soon as Commons is busy twice

Follow-up to B43b1 and B43b1a. Stock Photo Search now asks Openverse after about 2 s when Commons is still busy, not after 8 s. It works the same way as B85a's Clipart Search.

## What changed

- When Commons is still busy at its second question (about 2 s), Openverse is asked at once, once, beside it. Commons goes on being asked. The first answer that finds something is shown.
- Openverse's header `x-ratelimit-available-anon_search` says how many of the 10 daily searches are left. With 3 or fewer, Openverse is asked only after 4 pauses (8 s).
- The window says "Searching for ..." for the first 5 s, and only then that the search is busy.
- The same applies when a further part of a wanted shape is busy and there are no photos yet.
- Pexels and Unsplash keep their place.
- Only the stock photo files changed. The waiting code from B85a is reused as it was.
- `research/online-search.md` and `docs/help.md` (both searches) say this now.

## Why B43b1's check missed it

- As with B85a, its tests used 5 ms pauses.
- They only asked whether photos come in the end.
- Asking Openverse after 8 s was the design, so the tests passed with the wait the person saw.

## Reproduced

- Before the fix, on main's code, 7 of the 28 tests in `tests/stock_photo_search.rs` failed:
  - `openverse_is_asked_as_soon_as_commons_is_busy_twice`: with the app's own 2 s pauses and Commons busy for 5 answers, "after one pause, left: Some(5), right: Some(2)".
  - `the_window_says_that_the_search_is_busy_only_after_a_while`: "it says so after 1.403233ms".
  - `the_last_searches_of_openverse_are_kept_for_a_commons_that_stays_busy`: "not known to be few".
  - `openverse_is_asked_as_soon_when_the_next_part_of_a_shape_is_busy`: "not after 4 pauses".
  - `commons_is_asked_on_while_openverse_thinks_and_the_first_answer_is_shown`: "Openverse is waited for".
  - `an_answer_of_openverse_is_shown_while_commons_does_not_answer`: "Commons is waited for".
  - `an_openverse_that_failed_beside_a_busy_commons_is_not_asked_again`: "Err(Busy)".
- After the fix, all 28 pass, 3 runs in a row.
- Two new tests passed on the old code too. They guard the behaviour that must stay:
  - `when_openverse_finds_nothing_commons_still_gets_its_time`.
  - `busy_services_with_a_key_keep_their_place_before_commons_and_openverse`.
- One older test changed, because the wanted behaviour changed: the stopped search is stopped at the first and second question, not the second and fifth.

## Decisions

- Pauses spent on a busy Pexels or Unsplash count towards the 60 s, and towards the 8 s for which Openverse's last few searches are kept back. Commons still gets its second try before Openverse is asked. (The spec review found that Openverse was asked after the first try then. Fixed, with a check in `busy_services_with_a_key_keep_their_place_before_commons_and_openverse`.)
- When Commons has none of the wanted shape, Openverse is asked even with few searches left. Only it can help.
- When photos of the shape are already there, Openverse is not asked.
- `tests/stock_photo_busy_live.rs` (run by hand) no longer demands the busy text. Photos now often come before it. It takes more than 2 s as a sign that Commons was busy, so a Commons that is only slow could pass for a busy one.

## Tried that failed

- The live test in the real window ran into its 110 s limit with no result.
- This computer's network certificates are not trusted by the app (F103).

## Checked

- All 28 tests of `tests/stock_photo_search.rs`.
- `tests/clipart_search.rs` (20), `tests/online_search_cache.rs` (12), and the 121 unit tests.
- Clippy and fmt.
- The busy screenshot, looked at.
- The app's search code (not the window), with its own pauses, through a small relay on this computer. Commons was made busy 5 times, with real Openverse. Pictures came after 2.3 s and 2.2 s, with 20 photos each time.
- The relay's log shows Openverse asked right after Commons' second busy answer.

## Not verified

- A Commons that is busy by itself. The relay played busy.
- The real services through the window.
- A fresh Openverse searches-left header. The real answers were kept ones (age 81630), so rightly ignored. The stand-in server tests it.
- Few Openverse searches left together with a busy Pexels or Unsplash: read in the code, no test.
- Pexels and Unsplash for real. There are no keys.
- `tests/stock_photo_busy_live.rs` as changed. It was compiled, not passed.
- Windows and macOS.
