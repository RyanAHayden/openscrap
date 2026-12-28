# B33: A changed caption is measured again when it is saved

Saving a caption whose words or font changed now writes `Baseheight`, `yFontAdjustment` and `TextWidth` for the new words. The rule is in `research/project-writer.md`, "A changed caption (B33)".

## Reproduced: the check fails on main, before the fix

`a_changed_caption_is_measured_again` in `tests/project_text_measures.rs`, run on the old saving code: FAILED. A saved "Fill" in Lato, changed to "Ångström jumps high" in Pacifico, still had 96, 18 and 133 in the file, the values of "Fill".

After the fix the same test passes: the three values are those of a new caption with the same words, font, bold and spacing.

## What

- `src/project_model.rs`: `write_caption_measures` runs after the words, font and style are written.
- `src/text_metrics.rs`: `line_length`, the words' width with their spacing. `src/editor/add.rs` had this sum. Both use it now.
- A second test checks that a change of colour, underline or place keeps the three values as read.

## Test changed

- `tests/project_model.rs`, `edits_save_as_the_original_saves_them_again_when_present`: it held openscrap to the old `TextWidth`, which the original had only kept from the file openscrap gave it. It now leaves that one attribute out, and still compares all else.

## Not verified

- The original, or another reader, did not open a file saved this way.
