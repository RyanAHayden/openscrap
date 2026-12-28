# F77: bundled fonts

openscrap now ships 15 font families in `assets/Fonts`. Nothing in the product code changed.

## What

- 15 families, 26 font files, about 5.7 MB.
- Each family has its licence file beside it.
- `tests/builtin_fonts.rs` has 4 tests:
  - The folder gives all 15 families.
  - Each file loads under its Windows family name and is not variable. It has printable ASCII, é, ñ, ü and curly quotes.
  - Each family has exactly one licence.
  - Text laid out in each family really uses the bundled file, bold too.

## Decisions

- Static fonts, not variable ones like Inter, Lora, Caveat or Dancing Script. The bold of a variable font would be measured and drawn at the default weight.
- Regular, plus bold where the family has one. Lato, Crimson Text and Courier Prime also get italic. This keeps the size down.
- Loading is not wired here. F73 (built-in content root) runs at the same time. It adds every content root's Fonts folder to the text code and embeds `assets/` in release builds. A second loader here would clash with it.
- The fonts are not an Extra. They add no control to the UI. The goal is to ship starter content.

## Looked at

- A headless browser sheet of all 26 faces.
- All 26 drew in their own letters.

## Checked with F73

- F73 was not on main yet, so its branch (commit d366793) and this one were merged in a scratch clone.
- `tests/builtin_content.rs` (8 tests) and `tests/builtin_fonts.rs` (4 tests) passed there in a debug build.
- Until F73 lands, the app does not load these fonts by itself.

## Not verified

- Font loading on Windows and macOS: only Linux was run.
- A release build that unpacks the fonts from inside the program: that is F73's code.
