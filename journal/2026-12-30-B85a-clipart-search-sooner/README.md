# B85a: Clipart Search asks Openverse as soon as Commons is busy twice

Follow-up to B43a. Clipart Search now asks Openverse after about 2 s when Commons is still busy, not after 8 s.

## What changed

- Commons is asked at the same pace as before: pauses of 2, 2, 2, 2, 4, 6, 8, 10, 12 and 12 s, 60 s in all.
- When Commons is still busy at its second question, Openverse is asked at once, once per search. Commons goes on being asked. The first that finds something is shown.
- Openverse's header `x-ratelimit-available-anon_search` says how many of the 10 daily searches are left. With 3 or fewer, Openverse is asked only after 4 pauses (8 s).
- The window says "Searching for ..." for the first 5 s, and only then that the search is busy.
- Each question runs on a thread of its own.
- `research/online-search.md` "When Commons is busy" says this now. Its Stock Photo Search lines say what is still the same.

## Why B43a's check missed it

- Its tests used 5 ms pauses.
- They only asked whether pictures come in the end.
- No test counted the pauses before pictures, or looked at how soon the busy text shows.
- Openverse after 8 s was its design, so its tests passed with the wait the person saw.

## Reproduced

- Before the fix, on main's code, these new tests in `tests/clipart_search.rs` failed:
  - `openverse_is_asked_as_soon_as_commons_is_busy_twice`: with the app's own 2 s pauses and Commons busy for 5 answers, "after one pause, left: Some(5), right: Some(2)". Openverse was asked only after 5 Commons questions, 4 pauses.
  - `the_window_says_that_the_search_is_busy_only_after_a_while`: "it says so after 2.972628ms".
  - `the_last_searches_of_openverse_are_kept_for_a_commons_that_stays_busy`: "not known to be few".
  - `an_answer_of_openverse_is_shown_while_commons_does_not_answer`: "never asked", in its first version.
- After the fix, all of them pass.
- Two more passed on the old code too. They guard the new behaviour:
  - `commons_is_asked_on_while_openverse_thinks_and_the_first_answer_is_shown` (it took over 60 s there).
  - `when_openverse_finds_nothing_commons_still_gets_its_time`.
- Two older tests were changed, because the wanted behaviour changed:
  - One has Commons busy once instead of twice before a Commons-only answer.
  - The stopped search is stopped at the second question instead of the fifth.

## Decisions

- Few means 3 or fewer searches left.
- An Age header above 0 means the count is not believed. Cloudflare keeps Openverse's answers, and they carry the count from when they were first made. Measured 2026-12-30: "computer" gave `cf-cache-status` HIT, age 2019, available 7.
- The count is kept in memory only, per address, for at most a day. Unknown counts as enough.
- An empty Openverse answer does not stop Commons. Commons is asked until 8 s are over, then "nothing was found" is shown.
- If Openverse is refused or fails, it is not asked again in that search. Only when it was just busy and Commons itself stops working is it asked again. Commons is waited for up to 60 s. (The spec review found that an Openverse that failed could cost a second search. Fixed, without a test of its own.)
- Load More shows "Loading more..." for the first 5 s too.
- Each question runs on a thread of its own, so a slow service does not hold back the other's answer.

## Tried that failed

- The relay script could not be written outside the worktree, so it lived in `target/`.
- The first test edit was made with a script, against the brief. Later edits were made with the edit tool.

## Checked

- All 20 tests of `tests/clipart_search.rs`, 8 times in a row.
- `tests/online_search_cache.rs` (12), `tests/stock_photo_search.rs` (19), and the 121 unit tests.
- Clippy and fmt.
- The real window against the real services, through a small relay on this computer. The app does not trust this network's certificates, see F103.
  - Real Commons not busy: pictures after 0.3 s.
  - Commons made busy 5 times, with real Openverse: pictures after 2.3 s, and no busy text.

## Not verified

- A Commons that is busy by itself. It was not at the time, so the relay played busy.
- A fresh Openverse answer's header through the app. The real answer was a kept one (age 2438), so its number was rightly ignored. The reading is tested with the stand-in server.
- That an Openverse that failed (not busy) is not asked again when Commons then stops working too: read in the code, no test.
- Windows and macOS.
