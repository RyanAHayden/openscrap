# Writing `.sbm` as Scrapbook MAX! 2.0.7 does

Extends `research/project-format.md` (read it first; this file does not repeat it). Checked by the tests in `tests/project_format.rs` against the hand-written fixtures and, when the git-ignored files are on the machine, against the app's own saves (`context/dumps/r2`, `context/dumps/f8`) and the three shipped templates.

## Scope

- `src/project.rs` reads and writes the file model in page pixels and corner points.
- The model is not the inch-based one in `src/model.rs`. Converting between them is not done.
- Typed objects: caption (1), journal text (2), picture (3), ribbon text (6), group (30).
- Unknown object types and unknown child elements are kept as plain elements and written back.

## Round trip

- Each fixture writes back byte for byte.
- `Document::new_blank` writes exactly `tests/fixtures/project/blank.sbm`.
- The app's own saves (R2 samples, shipped templates, R12 text, picture group and multi-page files) also write back byte for byte, when present.

## Numbers

- The app prints `%.16g` with a 3-digit exponent (MSVC style).
- Its C library rounds to 17 significant digits first, then rounds that text half-up to 16 digits.
- Example: the double nearest 562.6184538653368 (exact value ...3368463...) is written `562.6184538653369` in Crafty Charm. A correctly rounding printf would give ...3368.
- The writer copies this double rounding.
- If the 16-digit text would not read back to the same double, the writer uses 17 digits.
- Negative zero is written `-0` (seen as `shy="-0"` in a flipped photo's matrix).
- `PageSizeData` uses `%.6f`.

## Escaping

- Attributes: `&amp;`, `&lt;`, `&gt;`, `&quot;`. This is from R12's saved file (`&` `<` `>` `"` in the text).
- Element text (journal `<Text>`): `&amp;` (seen in R12's save).
- Tabs and line breaks inside attributes: `&#9;`, `&#10;`, `&#13;`. Not checked against the app.
- Newlines in journal text: CRLF. Not checked against the app.
- Characters above U+00FF: `&#N;` references. Not checked against the app.

## Fonts

- A 2.0.7 journal text has `CharSet` on its `<Font>`.
- Font `Height` for the default 12 pt is `33.33333333333334`, which is points x dpi / 72 (12 x 200 / 72).
- This answers the open question in `project-format.md`: the template's `69.44` is 25 pt.

## Alignment and fills

- `Align` is a fraction: 0, 0.5 and 1 appear in the templates. R12's save has 0.5.
- The meaning of 0.5 and 1 is not checked in the app (left, centre and right are presumed, not seen).
- `FillStyle="1"` is a pattern fill. The Hints Of Autumn caption has it with `PatternImage` set.
- A text's new fill picture gets its `SourceWidth` and `SourceHeight`, the picture's pixel size, when it is picked (F47).

## Groups (type 30)

- `<Object Type="30" Name="Group1" ...>`, then `<Shadow>`, then `<InteractiveRectangle>` (the group's box), then `<Children>`.
- `<Children>` holds whole `<Object>` elements. Each keeps its own page coordinates.
- Groups can nest (the template fixture has a group in a group).

## Older writer (templates)

- Hints Of Autumn (ProductVersion 0.2.2.1):
  - `Transforms` without `SourceWidth` and `SourceHeight`.
  - Journal text has an extra `<OutlinePipeline WorldUnits ContourWidth ContourJoin ContourInnerJoin/>` after `<Font>`.
- Blank Scrapbook template: no XML declaration, `<tags/>` (lowercase), and `<Shadow>` on the page instead of `<GlobalShadow>`.
- The reader accepts both spellings. The writer writes what the file had.

## Checked against the original (T12)

- Four project files saved by openscrap (through `project_model::ProjectPages`) were opened in Scrapbook MAX! 2.0.7 under Wine. Each opened without an error:
  - a moved photo (from the R2 `s-photo` save)
  - edited caption text (R12 `r12-text`)
  - a new photo and new journal text (`s-photo`)
  - a refitted group (one member of `Group1` in R12 `r12-pic` moved)
- The screen showed each object where the file put it (checked by pixel position at 45 % zoom).
- The group's selection box matched the written box.
- Re-save method:
  - The original greys out Save for an unchanged project, so File > Save As was used.
  - Save As writes `<name>.sbm` in `Documents\Scrapbook MAX! 2.0\Projects\Copy of <name>\` and copies `Resources`.
  - Files are kept in the git-ignored `context/dumps/t12/`: `orig/` (inputs), `t12-*` (our saves), `resaved/` (the original's saves).
- After the fixes, the original's re-save is byte for byte ours for:
  - the moved photo
  - the new photo and new journal text
  - the refitted group
- For the caption edit, the only difference is a field the original always rewrites (below).

Fields the original always rewrites:

- An empty font name (`Typeface=""`, which its own saves write for the default font) becomes `Typeface="Arial"` on every text object (caption, journal, ribbon) when it saves a file it opened.
  - Seen with its own untouched `r12-text` too.
  - Opening such a file also shows a "Missing Fonts" box that lists Arial under Wine. This happens for its own file too.
- A plain Save (Ctrl+S, after a change) writes the page's `Thumbnail` as the full path of `Pages\page.ptn` in the project folder. Save As keeps `Thumbnail` as read.
- A caption's `TextWidth` is not recomputed when only its text changed. The original kept our old value.
  - openscrap measures all three again since B33: see "A changed caption" below.

Fixed in `src/project_model.rs`. These differed before the fix:

- New journal text:
  - The original's own new journal text has `LineSpacing="1.2"` and `CharSet="1"`.
  - For 12 pt at 200 dpi, `Height="33.33333333333334"` (points x dpi / 72, in that order; dividing first gives ...33).
  - Its `Typeface` is empty (the default font).
  - openscrap had line spacing 1, no `CharSet`, and ...33.
- New picture:
  - The original writes the picture file's pixel size as `SourceWidth`/`SourceHeight` of `ImageTransforms` (300x200 for a 300x200 JPEG; same for paper scraps and embellishments in the R2 saves).
  - openscrap wrote 0. The original filled in the size on open.
  - New API: `ProjectPages::save_in(folder)` reads the size from `<folder>\Resources\<File>`. `save()` still writes 0.
  - Only PNG and JPEG sizes are read; other picture files get 0.
  - A picture whose file is changed: see "Changed picture file (F10)" below.
- Numbers:
  - The original always prints 16 significant digits.
  - A refitted group's `AspectRatio` that openscrap wrote with 17 digits (`1.1396430683421526`) came back as `1.139643068342153`.
  - Every number openscrap works out on save is now rounded to the value the original's 16-digit text reads back as. That covers moved, turned, resized and new corners, refitted group boxes, aspect ratios and font heights.
- The original did not move or refit the group box itself on open. It kept the box openscrap wrote.

Tests in `tests/project_model.rs`:

- `new_journal_text_and_pictures_get_the_defaults_the_original_writes`
- `numbers_worked_out_on_save_have_16_digits_as_the_original_writes`
- `edits_save_as_the_original_saves_them_again_when_present`: re-makes the four edits and compares them with the original's saves in `context/dumps/t12`. Skipped when absent.

## Changed picture file (F10)

Checked in Scrapbook MAX! 2.0.7 under Wine (same headless setup as T12, prefix copy `context/wine-f10`). Files in the git-ignored `context/dumps/f10/`.

- Stale size:
  - Copy of R2 `s-photo`, with `test-photo.jpg` (300x200) replaced by a 150x400 JPEG of the same name. The file still says `SourceWidth="300" SourceHeight="200"`.
  - The original opened it without an error. It drew the new picture stretched to fill the old 3:2 box.
  - File > Save As wrote `SourceWidth="150" SourceHeight="400"`. Nothing else in the file changed (box, crop matrices and zoom kept).
  - So the original reads the size from the picture file and does not trust the saved one.
- openscrap now does the same on save:
  - When a picture's file changes in the page model, `save_in(folder)` writes the new file's pixel size.
  - `save()` (no folder) writes 0. The original fills that in on open (T12).
  - A file without the size fields (oldest templates) stays without them.
- openscrap's save (Photo1's file changed to a 150x400 `swap.jpg`) re-saved by the original with Save As is byte for byte ours.
- Test: `a_changed_picture_file_saves_as_the_original_saves_it_again_when_present` (skipped when the files are absent), and `a_picture_whose_file_changed_saves_the_new_files_size`.

## New captions and ribbon text (F15)

The page model's text now has a kind (`TextKind` in `src/model.rs`): Caption, Journal or Ribbon. Loading sets it from the object type. `new_object` saves new text of each kind as the original writes it. Text whose kind changes is saved as a new object of the new kind.

Checked in Scrapbook MAX! 2.0.7 under Wine (headless sway, prefix copy `context/wine-f15`). Files in the git-ignored `context/dumps/f15/`.

- Opened T12's blank project (`s-blank`). Toolbar Caption, then OK with the dialog's defaults. Toolbar Ribbon Text, then OK. Then File > Save.
- The dialogs' default words: `This is Caption Text` and `This is ribbon text`.
- The original's save is `context/dumps/f15/original-new/f15-new.sbm`.

What the original wrote:

- Caption (`Caption1`, type 1):
  - `Spacing="1" DistBelowPath="0" yFontAdjustment="23" Baseheight="96" TextWidth="954" RectangleMode="1" StretchTextToFit="1" PreserveXScale="1"`.
  - Font: `Typeface="" Height="100" Weight="700" CharSet="1"` (bold on by default).
  - Box at (0,0), 953.9999999999999 x 96 (the measured text). `TextWidth` is that width in whole pixels.
  - `AspectRatio="9.937499999999998"`: the ratio of the written corners, not of 954 / 96.
- Ribbon text (`Ribbon Text1`, type 6):
  - `Spacing="1" DistBelowPath="-3" yFontAdjustment="0" PreventOverlapping="0" OverlapMode="0"`.
  - Font: `Typeface="" Height="66.66666666666667" Weight="400" CharSet="1"` (24 pt).
  - Curve: (17.58,116.07), (281.24,63.33), (544.91,116.07). An arch from the bottom-left corner of its box, up to the middle of the top edge, down to the bottom-right corner.
  - The width follows the words (R12's shorter `Ribbon <r>` was 333.33 wide). In both samples the left end is at width / 30, the top at y 63.33, and the arch is width / 10 high.
- Fill, outline and shadow are the same as for new journal text.

What openscrap writes for a new caption or ribbon text, from its box in the page model:

- Caption: the top line is the box's top edge, the bottom line its bottom edge. `TextWidth` is the box width in whole pixels. `Baseheight` and `yFontAdjustment` are measured in the caption's font at 100 px, then scaled by font height / 100 (since F25; 96 and 23 for the default font). `AspectRatio` comes from the corners.
- Ribbon text: the arch as above, through the box's corners. Since F25 the box is sized to the words in the ribbon's font (`new_ribbon_box_in`). See `research/text-metrics.md`.
- `TextItem::caption(text)` gives 36 pt (height 100 at 200 dpi, the only caption size the original has). `TextItem::ribbon(text)` gives 24 pt.

Result: the same two items added in openscrap, in the boxes the original gave them, save byte for byte what the original saved. The one difference is the page's `Thumbnail`, which a plain Save writes as a full path (see T12).

Tests in `tests/project_model.rs`:

- `new_captions_and_ribbon_text_get_the_defaults_the_original_writes` (always runs, with the values above)
- `new_captions_and_ribbon_text_save_as_the_original_adds_them_when_present` (skipped when the files are absent)
- `text_that_changes_kind_saves_as_a_new_object_of_that_kind`

## A changed caption (B33)

- When a saved caption's words, font, size, bold or character spacing change, `Baseheight`, `yFontAdjustment` and `TextWidth` are measured again. They get the values a new caption with those words has.
- `TextWidth` is then the words' own width in whole pixels, not the box's, as the box may have been resized. Where the font is not on this machine, it is the box's width.
- Any other change (place, size of the box, colours, underline) keeps the three as read.
- The original keeps `TextWidth` when only the font changes (`research/text-metrics.md`). openscrap does not, so that the three always match the words.
- Test: `tests/project_text_measures.rs`.

## Turned and other-font captions and ribbon text (F18)

Checked in Scrapbook MAX! 2.0.7 under Wine (headless sway, Xwayland `:61`, prefix copy `context/wine-t21`). Files in the git-ignored `context/dumps/t21/`. Screenshots of the dialogs are in `context/screenshots/t21/`.

- Dialog defaults, as the original shows them:
  - Caption: words `This is Caption Text`, font empty (default font), Bold on, Solid Color black, transparency 0, Shadow off, no size field.
  - Ribbon text: words `This is ribbon text`, font empty, no bold, Size 24, Solid Color black, transparency 0, Shadow off.
  - These match `TextItem::caption` (36 pt, weight 700) and `TextItem::ribbon` (24 pt).
- Editor adds (default font, no turn): the caption and ribbon text added through the editor commands save byte for byte as the original's own F15 save, apart from `Thumbnail`.

Other font (caption and ribbon text both set to BuilderMarker in the original's dialog):

- Caption: the box stays 954 x 96 (`TextWidth` 954). The original writes `yFontAdjustment="25"` and `Baseheight="104"`. The default font gives 23 and 96. Since F25 openscrap measures the caption's words in its font and writes 104 and 25 for BuilderMarker. See `research/text-metrics.md`.
- Ribbon text: its box follows the words in that font. Since F25 openscrap sizes a new ribbon text's box to the words in its font (`new_ribbon_box_in`). The arch is 480.67 px long in BuilderMarker, against 527.33 in the default font. See `research/text-metrics.md`.

Turned (one angle each, dragged just outside the bottom-right corner, the same BuilderMarker items):

- Caption: given the same turned placement, openscrap writes the same file apart from float rounding in the last digits of the corner points and `AspectRatio` (for example `25.98175047808138` against `25.98175047808149`, and `9.937499999999982` against `9.937500000000011`). Not byte for byte.
- Ribbon text: the original turned it about the curve's right end. That point stayed at (496.69, 115.4). The curve is still an arch a tenth of the chord high. openscrap writes the same curve when given the turned box built from the curve's ends (chord as width, chord / 10 as height, the chord's angle as the turn).
- Since B2 the loader reads the turn from the curve's ends (the chord's angle), and the box as the turned bounds round the curve: a tenth of the chord high for the original's arch. Before B2 it read a turned ribbon text as an unturned box round the curve (rotation 0).

Tests in `tests/editor.rs` (compare against the original's files when present, skipped otherwise):

- `caption_and_ribbon_text_added_in_the_editor_save_as_the_originals_own_when_present`
- `a_turned_caption_and_ribbon_text_in_another_font_against_the_originals_when_present` (tolerance for rounding; asserts the one known difference, the caption's metrics line)

## Not verified

- Changing a picture's file in the original's own UI (its photo dialog was not driven). Only the original's open and re-save of a swapped file was checked.
- Newline, tab and non-ASCII escaping in attributes and text (see Escaping).
- The meaning of `Align` 0.5 and 1.
- The meaning of the 4-digit `BGColor`.
- Whether the app accepts 17-digit numbers. This only happens for values the app would not write.
- Whether the original refits a group's box itself when a member is moved in its own UI (only checked that it keeps the box openscrap wrote).
- New captions and ribbon text (F15): only the original's defaults were compared (default words, default font, a 200 dpi page).
  - A caption's `TextWidth` and a ribbon's curve come from the box given in the page model. Since F25 openscrap measures the words for a caption's `Baseheight` and `yFontAdjustment` and for a new ribbon's box (`research/text-metrics.md`).
  - `Baseheight` 96 and `yFontAdjustment` 23 are for the default font under Wine. In BuilderMarker the original writes 104 and 25 (F18). Since F25 openscrap writes those too, measured in the caption's font.
  - The original did not open openscrap's file for this check. Its bytes are the original's own save, apart from `Thumbnail`.
  - Turned new captions and ribbon text were checked only at one angle, in one font (BuilderMarker), with the default words (F18). The ribbon's turn centre (its right end) differs from openscrap's (the centre). Not changed.
- New photos' other defaults were compared only through the original's re-save of openscrap's object (it kept them), not against a photo added in the original's own UI (its photo dialog was not driven).
- Fonts other than the default: only BuilderMarker was tried (F18). Since F25 openscrap writes the caption metrics (104 and 25 in BuilderMarker) and sizes the ribbon box to the words in the font (see `research/text-metrics.md`). Only BuilderMarker and the default font have been checked against the original. Other font sizes and sizes other than 12 pt for the height formula; pages at other resolutions.
