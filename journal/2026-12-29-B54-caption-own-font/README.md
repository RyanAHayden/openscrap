# B54: a caption is always saved with its own font's numbers

A caption in one of openscrap's own fonts now gets its `Baseheight` and `yFontAdjustment` from that font. This is true whether or not a text window was opened earlier in the run. The three shipped templates were written again with the right numbers.

## Cause

- The built-in fonts were added to text measuring (`src/text_metrics.rs`) only when text was added or changed in the editor.
- Saving did not add them. With no text window opened before, the font was not found, so the default font's 96 and 23 were written.
- The template builder never added them either.

## Why B33's check missed it

- The tests in `tests/project_text_measures.rs` call `text_metrics::add_font_folder` on `assets/Fonts` first, so the fonts were always there.
- They also add their captions through the editor's text functions, which add the fonts of the content folders.
- So the state "nothing added yet" was never tested.

## Reproduced: the check fails on main, before the fix

- New test `a_caption_is_saved_with_its_own_fonts_numbers_before_any_text_window` in `tests/project_caption_own_font.rs`: FAILED.
- A Pacifico caption was saved with 96 and 23. Its own font gives 170 and 46.
- The test is alone in its file, because added fonts stay for the whole process.
- After the fix the test passes.

## What

- `src/editor/pages.rs`, `Editor::as_project`: every save goes through it. It adds the content folders' fonts first. This runs once per folder, and later calls skip it.
- `src/builtin_content/templates.rs`, `StarterTheme::document`: adds the fonts in `assets` before it saves.
- `src/project_model.rs` needed no change. It does not know the content folders, and its callers do.
- `assets/Templates/Botanical Journal.sm2t`, `Everyday Bright.sm2t`, `Warm Craft.sm2t`: written again. Only `_sbm_template.sbm` changed in each. In it, only `Baseheight` and `yFontAdjustment` changed. The thumbnails are byte for byte the same.
- Examples, as Baseheight / yFontAdjustment:
  - Garden Days: 96 / 23 to 121 / 38
  - Hello, Sunshine!: 96 / 23 to 102 / 31
  - Our Story: 96 / 23 to 82 / 4
- `research/text-metrics.md`: updated.
- Before the rewrite, `the_files_are_what_the_builder_lays_out` failed ("Botanical Journal: _sbm_template.sbm is out of date"). After `write_the_templates`, it passes.
- All built-in fonts have `|` and `y`, the two letters added for measuring. So those two never come from another font on the machine.

## Not changed

- Scrapbooks saved earlier keep their numbers in the file. They change only when the caption's words or font change (the rule from B33).

## Not verified

- The original, or another reader, did not open a file saved this way.
- The real window, by hand.
- Windows and macOS: only Linux was run.
