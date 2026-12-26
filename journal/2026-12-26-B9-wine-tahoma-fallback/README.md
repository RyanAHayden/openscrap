# B9: Wine's Tahoma as the fallback font

The merge gate no longer needs Tahoma or DejaVu Sans installed.

## Reproduced

Check failing on main (before the fix), on this machine (no Tahoma or DejaVu Sans in `fc-list`):

- Command: `cargo test --test editor --test text_metrics --no-fail-fast`
- `new_ribbon_text_in_another_font_gets_the_box_the_original_gives_it_when_present` FAILED at the c.y assertion.
  - Box bottom y 0.33 + 0.2403 in, times 200 dpi = 114.07.
  - The original gives 115.4.
- `builder_marker_measures_as_the_originals_when_present` FAILED at its ribbon text height: 99 against the original's 101.
- 2 failed, 14 passed.

## Cause

- BuilderMarker has no `|`.
- The fallback families were looked up only among system and added fonts.
- Wine keeps its Tahoma in its own folder. fontconfig does not list that folder.

## What I did

- `src/text_metrics.rs` reads Wine's own Tahoma as the last fallback.
  - It is used only for missing glyphs.
  - It does not become a font text can be set in.
  - System fonts still come first.
- New `has_fallback_font`.
- The two tests skip with a message when no fallback font is there.
- New unit test `wines_fonts_are_found_through_a_link_to_wine`.

## After

- `cargo test --workspace` passes on this machine, with no font installed. Both tests above really measure, they do not skip.
- With Wine taken off the `PATH` (`PATH=/usr/bin`), both tests pass and say they skipped.

## Not verified

- Wine installs other than this machine's (Wine 11.23 in a folder of its own, reached by a link).
- Distribution packages that keep the fonts elsewhere are not found. Then the tests skip.
