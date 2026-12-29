# Text metrics: how the original measures text

Found from the exe (Ghidra headless, project in the git-ignored `context/dumps/f25/ghidra`). Checked with a small Windows probe program (mingw, run under Wine in `context/wine-t21`; its source is kept out of git). The probe calls `GetGlyphOutlineW` and `GetTextMetrics`.

## Text engine

- The engine is AGG's Win32 TrueType font engine. It has a glyph cache. It imports `GetGlyphOutlineW` and `GetOutlineTextMetricsA`.
- Rendering mode is "outline" (2).
- Hinting is off. Outlines are fetched with `GGO_NATIVE | GGO_UNHINTED` (`FUN_005c5870`, prepare glyph).
- The engine's font is always 100 px high.
  - The constant 100.0 is at `0x961e90`.
  - `FUN_005bd9d0` sets the engine height to round(100). It sets the scale to the font height / 100, for x and y.
  - `CreateFont` gets -100, so the em is 100 px.

## Glyph boxes

- A glyph's box is the floor and ceil of the bounds of all its outline points.
- Control points count too.
- y points down.
- A glyph with no outline (a space) has an empty box at 0.

## Caption fields

- Object offsets: `Baseheight` at `0x3278`, `TextWidth` at `0x3280`, `yFontAdjustment` at `0x3298`.
- The writer is in `context/dumps/r2/ghidra/save.txt`.
- `FUN_005b1540` (caption layout) and `FUN_005b1be0` (font change) set them.
- `FUN_005be790` is the measuring function.
  - Over the string's glyphs, it takes the min and max of each glyph's box top and bottom. Both start at 0.
  - It multiplies by the y scale.
  - `Baseheight` is max minus min.
  - `yFontAdjustment` is the max. It is how far the ink reaches below the baseline.
- The measured string is the caption's words with `|y` added.
  - `FUN_005a3600` joins the strings. The constant `|y` is at `0x960998`.
  - So any words give at least the height of the bar and the y.
  - "a" gave 96 and 23, the same as "This is Caption Text".
  - "cafxéo" gave 97. The é is taller.
- `TextWidth` (`FUN_005bde10`) is the sum of the advances, with the first and last glyph adjusted.
- A font change (`FUN_005b1be0`) measures `Baseheight` and `yFontAdjustment` again. It does not change `TextWidth`.
  - So the BuilderMarker caption kept `TextWidth` 954 and its 954 x 96 box.

## Fonts

- An empty Typeface is drawn by Wine with Liberation Sans (the metric twin of Arial).
- Default font: Liberation Sans Bold, "This is Caption Text|y", at -100 unhinted.
  - Ink runs from -22.21 to 72.48.
  - So 23 below the baseline and 73 above.
  - Result: `Baseheight` 96, `yFontAdjustment` 23. This matches F15.
- BuilderMarker has no bold face. Wine thickens it with `FT_Outline_Embolden`.
  - The strength is ppem × 64 / 24 = 267 / 64 px.
  - That raises the top by that much and leaves the bottom where it is.
  - Ink runs from -24.19 to 78.57.
  - Result: `yFontAdjustment` 25, `Baseheight` 104. This matches F18.
- Missing glyphs: BuilderMarker has no `|`. Wine draws it from its own Tahoma, which is made from DejaVu Sans.
  - It has the same bar: -23.57 to 76.43 at em 100.

## Ribbon text

- Ribbon text is 24 pt. At 200 dpi the font height is 66.67 px, so the scale is 2/3.
- Arch length = scale × the sum of each glyph's advance at 100 px, unhinted.
  - Each advance is rounded up to a whole pixel.
  - Default font: 791, so 527.33 px.
  - BuilderMarker: 721, so 480.67 px.
- Box:
  - Left = length / 30.
  - Top = scale × the height of the words with `|y` added. That is 95 for the default font and 101 for BuilderMarker, so 63.33 and 67.33 px.
  - Height = length / 10.
- These values reproduce the original's F15 default box exactly.
- They also reproduce F18's BuilderMarker arch. Its right end is at 496.69, 115.4. That point stayed put when the text was turned.
- The line "495 x 92" in `research/project-writer.md` was not this box. The arch is 480.67 x 48.07.

## What openscrap does

- `src/text_metrics.rs` measures the same way.
  - fontique finds the fonts. These are the system's fonts plus any folders added, for example the install's Wine prefix `windows/Fonts`.
  - skrifa gives the unhinted outlines and advances at 100 px. Values are rounded to 64ths, as Wine does.
- Default font: Arial, else Liberation Sans.
- Fallback for missing glyphs: Tahoma, else DejaVu Sans.
  - If neither is in the system's or added fonts, it reads Wine's own Tahoma from `share/wine/fonts` beside the `bin` folder of the `wine` command on the PATH. Links are followed.
  - The files are `tahoma.ttf`, and `tahomabd.ttf` for bold.
  - With none of these, a missing glyph measures as the font's missing-glyph box. Numbers then differ from the original's.
- Wine's thickening: a regular face asked for a weight over 550 gets its top raised by 267 / 64 px. Each advance also gets 1 px.
- If a font is not found, the default font's measured values are used.
- The system's fonts are listed once per process and shared with the page renderer (src/system_fonts.rs) (B52).
- The system's fonts are listed, the default font is read, and the built-in font files are read ahead on a thread as the app starts. So the first text window does not wait for them (B52).
  - The built-in fonts are added to measuring when text is first added or changed, or the pages are first taken to be saved (B54).
- A caption in one of openscrap's built-in fonts always gets its `Baseheight` and `yFontAdjustment` from its own font (B54).
  - Before, the default font's numbers were written unless a text window was opened earlier in the run.
  - The shipped templates in assets/Templates are measured in their own fonts too.

## Not verified

- Fonts other than Liberation Sans and BuilderMarker.
- Caption font heights other than 100. The original always uses 100 for captions.
- The thickening rule was checked on BuilderMarker only.
  - The bound moves as described. Not every point moves exactly as FreeType moves it.
- Words with characters outside Latin-1. The original passes ANSI bytes.
- OpenType (CFF) fonts.
- The original on Windows (real Arial and real Tahoma). Only Wine was used.
- The first and last glyph rule for `TextWidth` is not used. openscrap writes the box width.
