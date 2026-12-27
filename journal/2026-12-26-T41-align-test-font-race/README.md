# T41: the align test no longer races for its font

The test helper in `tests/editor_align.rs` had the same race as T40. The fix is in the helper `fonts()` only. No product code changed.

## Cause

- The font `Ubuntu-Light.ttf` was missing from `target/tmp/editor-align-fonts/Fonts`.
- Several tests ran side by side.
- Each one renamed a copy of the font into place.
- On btrfs, a folder listed during such a rename can come out empty.
- Then text is measured in another font.
- This only happens on a first run with a fresh target folder.

## Evidence

- inotifywait on the Fonts folder, over 200 runs each:
  - Before: 200 deletes, 680 renames into place (several per run).
  - After: 200 deletes, 200 renames (exactly one per run).
- Before the fix, the old code had 0 failures in 200 runs. It also had 0 in 3000 runs, then 0 in 200 more. Each run had the font deleted first.
- So the race was never seen to fail this test here.

## Fix

- `fonts()` puts the font in place once per process, using a `OnceLock`.
- It does this before any test looks.
- If the same bytes are already there, it leaves the file alone.
- The part file is now named by process id, not thread id. Two processes do not share it.

## After

- 200 runs of the test binary, font deleted before each run: 0 failed, 17 tests passed on each run.
- The loop script was kept in the git-ignored `target/` folder. The session's scratchpad was outside the allowed worktree.

## Not verified

- A failure of the old code in this file caused by the race. It was never reproduced.
- File systems other than btrfs.
- Two separate runs of the binary that share one target folder and both start with no font. A small window is left there, as in T40.
