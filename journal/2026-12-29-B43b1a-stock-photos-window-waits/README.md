# B43b1a: the Stock Photos window says that it tries again

The Stock Photos window now says when a search is busy, the same as Clipart Search does since B43a. It tries again for up to a minute. Closing the window stops it. This is the window part of B43b1, which made the search itself wait.

## Reproduced

- Before the fix, on main's code, the new test `the_window_says_that_it_tries_again_until_a_new_search_or_until_it_is_closed` in `tests/stock_photo_search.rs` failed with "never: it says so". It waited 60 s for the text.
- Commons was busy for 1000 answers. Openverse answered 429 with retry-after 49509.
- After the fix the test passes.

## Decisions

- The text is shared with Clipart Search. It is one constant, so both windows say the same words.
- Leaving the tab stops every task. That includes a search that is not waiting yet.
- A stopped search clears the words it asked for, so the start text shows. The words typed stay in the box. Picking another shape then does not search until Enter or Search is pressed.
- A changed Pexels or Unsplash key needs no code. The callers of `use_preferences` were checked. The settings file is read only at start (`App::load_user`), so a restart is needed, and a restart forgets the refusals.

## Checked

- All 19 tests in `tests/stock_photo_search.rs`.
- All tests in `tests/clipart_search.rs`.
- The window test checks:
  - No Try Again button while the search waits.
  - A new search takes its place.
  - Load More says so too.
  - Closing the window stops both.
- `the_tab_is_drawn` now also draws the waiting window, both busy and busy-more. Both pictures were looked at: the text fits, and there is no Try Again button.
- Clippy and the format check on the stable toolchain.

## Not verified

- The wait against the real services while they are busy. They cannot be made busy. Only a stand-in server with short pauses was used.
- Windows and macOS.
