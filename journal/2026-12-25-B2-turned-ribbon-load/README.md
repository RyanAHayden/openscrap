# B2: Turned ribbon text loads turned

A turned ribbon text read from a project loaded as an unturned box round its curve. The editor showed and resized it unturned. Fixed in the loader.

## What I did

- Changed `src/project_model.rs`.
  - Added `ribbon_placement`.
  - The turn is the angle of the chord, from the first curve point to the last. A flat chord gives no turn, as for new ribbon text.
  - The box is the smallest box turned that way round the curve points. For the original's arch that is the chord long and a tenth of it high.
  - The curve's control points are stored as fractions of that turned box.
- Added two tests in `tests/project_model.rs`.
  - `turned_ribbon_text_loads_with_its_turn_and_saves_back_unchanged` always runs. A new ribbon turned 30 degrees saves, loads back with the same placement and arch, and saves the same bytes.
  - `the_originals_turned_ribbon_text_loads_turned_and_saves_back_when_present` uses F18's sample `context/dumps/t21/original-turned/f18-turned-font.sbm`.
    - Ribbon Text1 loads with a turn of about 53.7 degrees.
    - Its box is as long as the chord and a tenth of it high.
    - The project saves back byte for byte as the original's file.
- Both new tests pass. `cargo test --workspace` passes.

## Changed behaviour

- The hand-made template fixture's ribbon text has ends at y 1900.25 and 1910. It now loads turned by about 0.7 degrees.
- `journal_text_ribbon_text_and_groups_load_from_the_template` now checks that turn and the chord length, not the flat bounds.

## What failed

- Nothing else.

## Not verified

- Any ribbon whose curve a person reshaped in the original: ends moved by hand, or more than three points.
  - The chord rule was checked only against the original's own arch, at one angle.
  - Such a ribbon now loads turned by its chord's angle. That may not be how the original shows its handles.
  - No such sample exists in `context/dumps`.
- Not opened in the running original after this change. Loading only. The saved bytes are unchanged.
