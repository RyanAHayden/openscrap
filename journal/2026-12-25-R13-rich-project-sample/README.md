# R13: a rich project saved by the original

## What I did

- Drove the original Scrapbook MAX! 2 (2.0.7.0) under Wine. The app ran on a private Xwayland `:41`.
  I used a copy of the Wine prefix, `context/wine-r13`, because other tasks use the shared one.
- Built one rich project, `r13-rich`, and saved it 8 times. Then I read the XML.
- Used the R12 recipe (`journal/2026-12-25-R12-more-project-samples/recipe.md`) for the window, keys and coordinates.
- Dumps are in git-ignored `context/dumps/r13/`.
- Results are in `research/project-format.md` (R13 findings) and `research/content-formats.md` (R9 section updated).

## New input facts

- To select two objects, use **Ctrl+click**. Shift+click did not add to the selection.
- **Ctrl+S** did not always save under the XTEST input. The toolbar Save button did.
- **Page > Add** opens a "Select a Theme" box first, then a name box.
- Screenshots came out padded to 2376 px wide. The app window is 1181 px wide. Keep that in mind when you read screen positions.

## What failed

- A nested group could not be reached. A group stayed greyed out when I selected it with another object.
- Ctrl+S did not save at times (see above).
- Typing an apostrophe crashed my helper until I mapped the key.
- The effect Blur was not looked at on a photo. I ran it on the embellishment only.

## Side effects

- A copy of the Wine prefix, about 1 GB, is in `context/wine-r13`. It is git-ignored.
- The dumps are in `context/dumps/r13/`, also git-ignored.
- I stopped my Xwayland and my wineserver by pid. I did not match by name.

## Follow-up

- Filed R18.

## Not verified

- Every fact here is from one sample.
- Blur on a photo and Flip Vertical were not run.
- Nested groups were not done.
- Which step cleans up the Resources folder was not isolated.
- `é` and characters above U+00FF were not typed.
- The app's reading of the file (reopen) was not checked.
- The exe was not read again.
- Shape polarity was read from the dialog preview, not from a rendered export.
