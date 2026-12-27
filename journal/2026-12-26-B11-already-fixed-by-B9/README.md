# B11: already fixed by B9

B11 needed no code change. It is a duplicate of B9, filed from the same F29 session.

## Reproduced

Check failing on main before the fix (commit 42166ac, the parent of B9's), on this machine (no Tahoma or DejaVu Sans in `fc-list`):

- Command: `cargo test --test editor --test text_metrics --no-fail-fast`
- `new_ribbon_text_in_another_font_gets_the_box_the_original_gives_it_when_present` FAILED at `tests/editor.rs:485`.
  - Box bottom y 0.33 + 0.2403 in, times 200 dpi = 114.07.
  - The original gives 115.4.
- `builder_marker_measures_as_the_originals_when_present` FAILED at `tests/text_metrics.rs:55`: 99 against the original's 101.
- 2 failed, 14 passed.

## Fix

Already on main from B9.

- Wine's own Tahoma supplies the `|` that BuilderMarker lacks.
- The tests skip with a message if no fallback font exists.

## After

On task/B11 (main at 932f1b6):

- `cargo test --workspace --no-fail-fast` passes, 0 failed.
- Both named tests are ok, and really measure here: neither prints the skip message.
- With Wine off the `PATH` (`PATH=/usr/bin`), both say they skipped and why.

## Tried that failed

- The first full run was cut off by my own 25-minute limit while still compiling, because other slots were saturating the disk. It gave no result.
- The second run compiled in 2m 56s and passed.

## Not verified

none (nothing new was built here; B9's own Not verified list still stands).
