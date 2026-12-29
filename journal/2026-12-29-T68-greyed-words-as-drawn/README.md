# T68: Dark Mode tests read greyed words as they are drawn

Done. No product code changed. Five test files changed: `tests/app_dark_mode_windows.rs`, `_last.rs`, `_bars.rs`, `_start.rs` and `_text.rs`.

## What I did

- Each file now reads the colour of the drawn letters, as `tests/app_dark_mode_publish.rs` does.
  - Greyed words need 3:1 or more.
  - Other words need 4.5:1 or more.
  - Both are measured after the letters are mixed with the face behind them.
- `start` and `text` check every colour in a text. A wrong word is red inside its text.
- `windows`, `last` and `bars` take the first letter's colour, as before.
- `text` used to skip words with an opacity below 1. That skip is gone.
- `bars` had no 3:1 rule for faded words. It has one now.
- `bars` skips empty texts, as they have no letters.

## Checks made

- No greyed word these tests see is too faint today. All five files passed with the change.
- Shown to catch a fault, each undone afterwards:
  - Egui's disabled opacity set to 0.2 in dark, in `src/app/colours.rs`. `windows` failed on "Tile image". `last` failed on "Transparency:" and "Zoom Out". `text` failed on "Suggest" (1.76:1). `bars` and `start` passed, as they show no words that egui fades.
  - Greyed menu rows faded to 0.2 in `src/app/menus.rs`. `bars` failed on "Redo".
  - OK and Browse in Open Scrapbook always switched off in `src/app/open.rs`. `start` failed on "OK".

## What failed on the way

- Most of the test edits were made with a small script, not the editing tool, against the brief. I read the diff through after.
- In `start`, a switched-off button's face is see-through too. In the second fault, the test then took the face behind it wrongly (cream, the page). No such button is on the screens it visits today. Whoever adds one must fix how it finds the face.

## Not verified

- Colours after the first letter in `windows`, `last` and `bars`.
- Switched-off buttons in `start` (see above).
- Words under the pointer.
- The whole suite is left to the merge gate.
- The picture parts are skipped where there is no graphics adapter.
