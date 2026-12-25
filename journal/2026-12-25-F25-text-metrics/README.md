# F25: Text metrics measured in the caption's font

The original writes a new caption's `Baseheight` and `yFontAdjustment` from its font. It sizes a new ribbon text's box to the words in that font. openscrap wrote the default font's values for every font. Now openscrap measures the text too.

Findings are in `research/text-metrics.md`.

## What I did

- Found the original's measuring code in the exe with Ghidra, and checked it with a small Windows probe under Wine.
  - The probe calls `GetGlyphOutlineW` and `GetTextMetrics`. Its source is kept out of git.
- Added `src/text_metrics.rs`.
  - `measure` gives the extent of a string in a font, at 100 px, unhinted.
  - `add_font_folder` and `add_fonts_for_root` add folders to the font search. The install's Wine prefix is one.
  - `MEASURE_HEIGHT` is 100.0. `HEIGHT_SAMPLE` is `|y`, the text the original appends.
- Added `skrifa` 0.50 to `Cargo.toml`. It was already built for vello.
- Added `caption_metrics` in `src/project_model.rs`, used by `new_caption`.
  - It gives `Baseheight` and `yFontAdjustment` for the caption's own font.
- Added `new_ribbon_box_in(font)` in `src/editor/add.rs`.
  - `new_ribbon_box()` is the same with the default font.
  - The editor adds the install's fonts for measuring when Caption or Ribbon Text is added.
- `src/editor.rs` exports `new_ribbon_box_in`.
- Updated `research/project-writer.md` to say the metrics and the ribbon box are now measured.

## Tests

- `tests/text_metrics.rs` has three tests.
  - Default font: caption 96 and 23, ribbon 791 and 95.
  - BuilderMarker: caption 104 and 25, ribbon 721 and 101.
  - An unknown font gives nothing.
- `tests/editor.rs`:
  - `a_turned_caption_and_ribbon_text_in_another_font_against_the_originals_when_present` now passes with no difference left.
  - New: `new_ribbon_text_in_another_font_gets_the_box_the_original_gives_it_when_present`.
- The F15 byte-for-byte test still passes.
- After the spec review:
  - Ribbon Text now takes its box from `new_ribbon_box_in` with the new item's own font.
  - New test in `tests/project_model.rs`: a caption in a font not on this machine saves 96 and 23.
  - The two BuilderMarker editor tests skip, not fail, when `context/wine-full` is missing.

## What failed

- GDI ink bounds alone, without `|y`, gave 21 and 94 for Liberation Sans.
- Hinted outlines and text-metric formulas fitted neither font.
- Rounding each advance to the nearest pixel gave 786, not 791. Wine rounds up.
- BuilderMarker's `|y` height came out 99. It was right only once missing glyphs fell back to Tahoma and DejaVu Sans.

## Not verified

- Fonts other than Liberation Sans and BuilderMarker.
- Caption font heights other than 100. The original always uses 100 for captions.
- The thickening rule was checked on BuilderMarker only. The bound moves as described, not every point exactly as FreeType moves it.
- Words with characters outside Latin-1. The original passes ANSI bytes.
- OpenType (CFF) fonts.
- The original on Windows (real Arial and real Tahoma). Only Wine was used.
- `TextWidth`'s first and last glyph rule is not used. openscrap writes the box width.
- The editor has no Properties dialog yet, so a new item always starts in the default font.
- `new_ribbon_box_in` is used only by tests until the dialog lets a font be picked.
- The default-font tests need Liberation Sans (or Arial) installed. They skip otherwise.
- The BuilderMarker tests need `context/wine-full`.
