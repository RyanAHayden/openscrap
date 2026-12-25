# F18: Caption and Ribbon Text in the editor

Added Caption and Ribbon Text to the page editor. Checked the defaults against the original's dialogs, and checked the turned and other-font cases F15 skipped.

## What I did

- Added `src/editor/add.rs`.
  - `Editor::add_caption` and `Editor::add_ribbon_text` put a new item on the page and select it. Undo takes it off.
  - Words: "This is Caption Text" and "This is ribbon text" (`CAPTION_WORDS`, `RIBBON_WORDS`).
  - Caption box: page top-left, 954 x 96 px at 200 dpi, stored in inches.
  - Ribbon box: the same box F15 used, 17.58,63.33 to 544.91,116.07 px at 200 dpi.
- Added a toolbar strip above the page.
  - Buttons "Caption" and "Ribbon Text".
  - Tooltips "Add a Caption to the page (Ctrl+4)" and "Add Ribbon Text to the page (Ctrl+5)".
  - The strip pushes the page down a little. The other editor tests still pass.
- Added Ctrl+4 and Ctrl+5 in `src/editor/input.rs` (`handle_keys`). They do nothing while a text field has the keyboard.
- Decision: the original opens its Properties dialog first. openscrap has no such dialog yet, so the item goes on the page with the defaults straight away.
- Compared the defaults with the original's own dialogs (2.0.7 under Wine).
  - Caption: words, font box empty, Bold on, Solid Color black, transparency 0, Shadow off, Bendable off, no size field.
  - Ribbon text: words, font empty, no bold, Size 24, Solid Color black, transparency 0, Shadow off.
  - These match `TextItem::caption` (36 pt, bold) and `TextItem::ribbon` (24 pt).
- Ran the original in a private headless sway with Xwayland `:61` and a Wine desktop.
  - Project copy: T12's blank project.
  - Caption with font BuilderMarker, OK, moved down, turned by dragging just outside the bottom-right corner.
  - Ribbon Text with font BuilderMarker, OK, turned the same way.
  - File > Save. The saved file is `context/dumps/t21/original-turned/f18-turned-font.sbm` (git-ignored).
- Checked the saves against openscrap. Findings are in `research/project-writer.md` ("Turned and other-font captions and ribbon text (F18)").
  - Default font, no turn: byte for byte the original's F15 save, apart from `Thumbnail`.
  - Other font: the caption's metrics differ (25 and 104 in the original, 23 and 96 in openscrap). Filed as F25. The ribbon's box also follows the words in that font. Also F25.
  - Turned caption: the same file apart from float rounding in the last digits.
  - Turned ribbon: openscrap's loader reads a turned ribbon as unturned. Filed as B2.
- Tests in `tests/editor.rs`.
  - `caption_and_ribbon_text_commands_add_the_originals_defaults_and_save_as_caption1_and_ribbon_text1`: Ctrl+4 and Ctrl+5 through egui_kittest. Checks words, font, size, colour, boxes and selection. Saved names Caption1 and Ribbon Text1. Undo removes both. The toolbar buttons do the same.
  - `caption_and_ribbon_text_added_in_the_editor_save_as_the_originals_own_when_present`: byte compare with F15's file.
  - `a_turned_caption_and_ribbon_text_in_another_font_against_the_originals_when_present`: compares with a tolerance for rounding. Asserts the one known difference, the caption's metrics line.
  - The last two skip without `context/dumps`.
- Results: `editor` (12), `editor_handles` (16) and `editor_open` (8) pass.

## What failed or got in the way

- The original's Properties dialog is not in openscrap. Added the items with defaults instead (see above).
- The original's toolbar icons (a "T" and a curved "ABC") were not copied. openscrap shows text buttons.
- Other-font and turned cases do not match yet. Filed as F25 and B2 rather than fixed here.

- Spec review: the F15 byte compare no longer needs the F18 file to be present (each test reads only its own dump). Ticked Caption and Ribbon Text in `research/ui-inventory.md`.
- The turned test builds the turned boxes from the original's file; it checks the writer, not a turn made in openscrap's editor (the editor cannot turn to an exact angle).

## Left behind

- `context/wine-t21`, `context/dumps/t21` and `context/screenshots/t21`. All are git-ignored.
- sway, Xwayland and Wine are stopped.

## Not verified

- The new caption's and ribbon text's look on screen beside the original's. The editor's text drawing is a plain stand-in, not compared.
- Ctrl+4 and Ctrl+5 in a real window. Only tested through egui_kittest.
- Default boxes on a page at a dpi other than 200. Taken as the same size in inches. Not tried in the original.
- Where the original puts a new caption when the page is scrolled or zoomed differently. Only tried at 52 %, page in view, top-left of the page.
- Turned items: one angle each, one font (BuilderMarker).
- The original turned the ribbon about its right end and the caption seemingly about its centre. openscrap turns everything about the centre in the editor. Not changed here.
