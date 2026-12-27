# B15: journal letters already fixed by F46

B15 changed no product code. The letter drift is gone on main, because F46 fixed it. B15 adds a test that guards it: `journal_text_letters_stand_where_the_originals_do` in `tests/page_render_text.rs`.

## Question, answered

Yes, the original rounds each letter's advance. But not to page pixels, and not to the nearest.

- It rounds UP to a whole pixel of letters at 100 px em.
- The line is then scaled to the text's size.
- `src/page_render/glyphs.rs` does this since F46.

## Why it was still open

- B15 was filed by F44a.
- F44a measured on code that did not have F46.

## How checked

- The test draws `context/dumps/f44a/save.sbm` at 200 per inch.
- It compares the text box (800,800 to 1200,1000) with the original's Save As Image, `p1.png`.
- It skips when those git-ignored files are missing.

Runs of the same test:

| code | mean difference of 255 | ink columns (theirs 0 to 88) | centre of the last 15 ink columns, the "s" (theirs 81.26) | test |
| --- | --- | --- | --- | --- |
| before the fix: main at 5d8efcc, just before F46 | 0.763 | 0 to 87 | 80.18 | FAILED |
| main now, with F46 | 0.056 | 0 to 88 | 81.27 | passes |
| main now, advances rounded to nearest instead of up (temporary try, put back) | 0.395 | 0 to 88 | 80.62 | FAILED |

Before the fix, on main at 5d8efcc, the check failed: `the text box is 0.763 of 255 off`.

The before run used a temporary detached worktree, since removed.

## Not verified

- Real Windows. The export was made under Wine 11.
- Other words, fonts and sizes. Only "words" at 12 pt in Arial (Liberation Sans on this machine) was compared here. F46 compared other texts.
