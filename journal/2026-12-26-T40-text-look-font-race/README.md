# T40: the bold/italic text test no longer races for its font

The test `bold_is_wider_italic_leans_and_the_lines_lie_where_the_font_says` in `tests/page_render_text_look.rs` failed in F39's merge gate and passed alone. No product code changed. The fix is in the test helper.

## What failed

- The gate said "the l leans right", with a lean of 4.97 px. The test needs over 5 px.
- Run alone, the test passed.

## Cause

- The helper `fonts()` ran for every test, many times.
- Each call renamed a new copy of `Ubuntu.ttf` over the one in `target/tmp/text-look/Fonts`.
- Tests run side by side in threads.
- On this machine's file system (btrfs), a folder listed while a file in it is being replaced can come out empty.
- The text code lists a font folder once per thread and remembers it as done.
- So that thread had no Ubuntu font for the rest of its run.
- It measured in a fallback font of the machine. I inferred this is Liberation Sans. I did not print the name. Its italic leans 4.97 px.

## Evidence

- Before the fix, 4 of 150 runs of the test binary failed. All four had the same numbers as the gate.
- A small probe had one thread renaming over a file and one listing the folder. It got 8193 empty listings out of 200000.

## Fix

- `fonts()` now puts the font in place once per process, using a `OnceLock`.
- It does this before any test looks.
- If the same bytes are already there, it leaves the file alone.
- The 5 px limit is unchanged.

## After

- 0 of 400 runs failed, beside 40 busy loops on 32 cores for the first 280 seconds at most. At the old rate about 10 would have failed.
- Those runs, and the 150 before the fix, left out the two slow tests that draw from the original's install. A whole run of the file passes with them.

## Follow-up

- The same helper in `tests/editor_align.rs` has the same race.
- It only bites on a first run with a fresh target folder.
- This is filed as T41.

## Not verified

- Many runs that each start with no font in the folder. The stress command for it deleted the font before each run, and the session's safety check refused the delete. By reading: the font is in place before any test in that run lists the folder.
- Other file systems. Only btrfs was tried here.
- The small window left when two separate runs of this test binary share one target folder and both start with no font there.
