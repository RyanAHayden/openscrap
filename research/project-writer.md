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

## Not verified

- Newline, tab and non-ASCII escaping in attributes and text (see Escaping).
- The meaning of `Align` 0.5 and 1.
- The meaning of the 4-digit `BGColor`.
- Whether the app accepts 17-digit numbers. This only happens for values the app would not write.
- Whether the app's own screen matches the model.
