# B42: titles in Japanese, Chinese and other scripts are drawn

Before, a title in another script in Stock Photos results was drawn as empty boxes. Clipart Search had the same bug, and it is fixed there too.

## Reproduced

- Before the fix, on main's code (only test dependencies added), two new tests failed:
  - `tests/stock_photo_search.rs`, `a_japanese_title_is_drawn_in_a_font_that_has_it_or_as_a_readable_name`: `No glyph for "ひ" (U+3072) in Proportional. Installed fonts: ["Ubuntu-Light", "egui-icons"]`
  - `tests/clipart_search.rs`, `a_japanese_title_that_no_font_has_is_drawn_as_a_readable_name`: `No glyph for "桜" (U+685C)`
- The test window fails where the app draws an empty box.
- After the fix both pass.

## Cause

- eframe can look for missing letters in the system's fonts (feature `system_fonts`).
- Our `Cargo.toml` turns default features off, so it was off.

## Decisions

- Turned `system_fonts` on. The whole app window gets it, file names too. Nothing is bundled.
- When no font on the computer has a letter, it is left out.
- If that leaves no word, the picture is called "Photo" or "Clipart". Code: `src/app/readable.rs`.
- This is used for titles and makers in both tabs. A maker whose name cannot be drawn is left out.
- A screen reader still gets the real title. The saved file keeps its real name.
- The new crate brings a second version of fontique that opens fontconfig at run time.
- It and parley's fontique share the fontconfig binding. Parley had to be switched to the same way (`fontconfig-dlopen`), or it does not compile.

## Checked

- The two tests above.
- The unit test in `src/app/readable.rs`.
- The pictures `target/tmp/stock-photo-search-shots/letters.png` and `no-letters.png` were looked at.
- A throwaway eframe window with these settings, under headless weston, found a font for every letter of Japanese, Chinese, Korean, Arabic and Thai samples.

## Not verified

- No test notices when `system_fonts` is taken out of `Cargo.toml`: the tests add the same font finder by hand, as they have no eframe window.
- Windows and macOS. No such machine was used. There the same crate asks DirectWrite and CoreText.
- The real app with a real internet search showing such a title. Only the stand-in server was used.
- Whether page text rendering is unchanged with fontconfig opened at run time, beyond the test suite passing.
