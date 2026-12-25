# F15: new captions and ribbon text

Made new captions (object type 1) and ribbon text (type 6). Checked the saved bytes against the original's own UI under Wine. This is the comparison T16 and T19 could not run.

## What I did

- Added a text kind to the page model.
  - `TextKind` (Caption, Journal, Ribbon) in `src/model.rs`, stored as `TextItem::kind`.
  - `TextItem::new` still makes journal text.
  - New `TextItem::caption(text)` (36 pt, default font) and `TextItem::ribbon(text)` (24 pt).
- Changed `src/project_model.rs`.
  - Loading sets the kind from the object type.
  - `new_object` makes a Caption or Ribbon Text object for those kinds (helpers `new_caption` and `new_ribbon_text`).
  - Text whose kind changes is saved as a new object of the new kind. `same_family` compares the text kind.
- Ran the original in a private headless sway (`WLR_BACKENDS=headless WLR_RENDERER=pixman`, 1600x1000), with Xwayland on `:47`.
  - Used `wine explorer /desktop=sb,1580x980` with Scrapbook MAX! and T12's blank project `s-blank` on the command line.
  - Used a copy of the Wine prefix at `context/wine-f15`. The blank project's copy is `context/dumps/f15/orig/s-blank`.
  - Input used python-xlib XTEST. Screenshots are in `context/screenshots/f15/` (a1 to a5).
- In the original:
  - Toolbar Caption, then OK on the defaults (words "This is Caption Text", bold on, font box empty).
  - Toolbar Ribbon Text, words "This is ribbon text", size 24, then OK.
  - File > Save. The saved file is kept as `context/dumps/f15/original-new/f15-new.sbm`.
- First comparison differed only in the caption's `AspectRatio`. openscrap wrote 9.9375 (box width over height). The original wrote 9.937499999999998 (ratio of its written corners, 953.9999999999999 over 96).
  - Fixed: a new caption's aspect now comes from its corners.
- After the fix, the two items added in openscrap, in the boxes the original gave them, save byte for byte what the original saved. The only difference is the page `Thumbnail`, which a plain Save writes as a full path (known from T12).
- Ribbon curve: an arch from the box's bottom-left corner, through the middle of the top edge, to the bottom-right corner.
  - In the original, the width follows the words.
  - Both samples (F15 and R12) have the left end at width/30, the top at y 63.33, and arch height width/10.
- Added tests in `tests/project_model.rs`:
  - `new_captions_and_ribbon_text_get_the_defaults_the_original_writes`
  - `new_captions_and_ribbon_text_save_as_the_original_adds_them_when_present` (skipped without `context/dumps`)
  - `text_that_changes_kind_saves_as_a_new_object_of_that_kind`
- Updated `research/project-writer.md`.
  - New section "New captions and ribbon text (F15)".
  - Replaced the old Not-verified line about T16 and T19.
- Added the term "Text kind" to `GLOSSARY.md`.

## What failed or got in the way

- The first comparison's `AspectRatio` difference, fixed as above.
- The outline helper the runner names was missing. It was not needed.

## Left behind

- `context/wine-f15` (prefix copy, about 1 GB), `context/dumps/f15/` and `context/screenshots/f15/`. All are git-ignored.
- The original's Save rewrote the copy in `context/dumps/f15/orig/s-blank`. That is its own input copy, so T12's files are untouched.
- My sway, Xwayland and wineserver are stopped.

## Not verified

- openscrap does not measure text. A caption's `TextWidth` and a ribbon's curve come from the box in the page model, not from the words.
- `Baseheight` 96 and `yFontAdjustment` 23 are the default font's values under Wine. Scaling them for other font heights is a guess. The original's captions are always height 100.
- Only the default words, default font and a 200 dpi page were compared.
- The original did not open openscrap's file in this task. Its bytes equal the original's own save, apart from `Thumbnail`.
- A turned new caption or ribbon text was not compared.
- Text whose kind changes (say a caption made ribbon text) is saved as a new object with new-object defaults and a new name; its old shadow, outline and fill are not kept. The original has no way to change a text's kind, so there is nothing to compare. The kind had to count in `same_family`, or a kind change would be dropped on save.
- The GUI editor (`src/editor.rs`) cannot add a caption or ribbon text yet. Only the page model can.
