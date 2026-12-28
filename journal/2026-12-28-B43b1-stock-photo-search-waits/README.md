# B43b1: Stock Photo Search waits for a busy service

Stock Photo Search no longer gives up after a short try when the services are busy. One search waits up to a minute in all, the same as Clipart Search. A refused Openverse (429 with a long retry-after) is not asked again until the time is up.

## Reproduced

- Before the fix, on main's code, the new test `when_all_are_busy_commons_is_waited_for_and_a_used_up_openverse_is_left_alone` in `tests/stock_photo_search.rs` failed: "called `Result::unwrap()` on an `Err` value: Busy". Commons was busy for 8 answers, and Openverse answered 429 with retry-after 49509.
- The full output is in `before.txt` beside this file.
- After the fix the test passes. Openverse is asked once over two searches.

## Split

- The window part is B43b1a. The task was over the size limit.
- Until B43b1a, the Stock Photos window does not say that it tries again, and does not yet use the stop.

## Decisions

- The services are asked in turn. A busy one is asked again until the first 8 s are used, then the next one.
- The 8 s are shared. Once they are used up, each later service is asked once.
- One search has one wait of 60 s in all, in pauses of 2, 2, 2, 2, 4, 6, 8, 10, 12 and 12 s.
- When all failed, Commons is asked until the 60 s are over, if it was only busy.
- If Commons is refused for long or its answer is broken, Openverse is waited for instead. This is only if it was busy and is not refused for long.
- Pexels and Unsplash are not waited for beyond their turn.
- If nothing helps, the message is that of the first service that failed.
- A refused key and offline are still said at once.
- Load More waits up to the full 60 s, on its own service only.
- With a shape wanted, Commons is asked for further parts. Once there are photos to show, a further part is waited for only within the first 8 s. Then what is there is shown, and Load More goes on from there.
- When a shape is wanted and Commons has none yet, Openverse is asked only briefly. Then Load More goes on in Commons.
- A search no longer wanted asks nothing more.

## Checked

- All 18 tests in `tests/stock_photo_search.rs`.
- All 14 tests in `tests/clipart_search.rs`.
- Four more new tests:
  - A shape Commons has none of is looked for in Openverse, also after the long wait. The spec review found that this was missed.
  - Openverse is waited for when Commons is broken.
  - Photos of a shape are not held back.
  - A stopped search asks nothing more.

## Not verified

- The 60 s wait against the real services while they are busy. They cannot be made busy. Only a stand-in server with short pauses was used.
- Windows and macOS.
- The window's text and stopping. That is B43b1a.
