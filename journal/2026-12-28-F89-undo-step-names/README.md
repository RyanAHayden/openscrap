# F89: Undo and Redo name the step

The Edit menu now names the step: "Undo object move", "Redo delete object(s)". With nothing to undo or redo, the rows say just "Undo" and "Redo".

## What I did

- Each step in the history keeps a name. The menu row reads it.
- Cut has its own name, apart from Delete.
- The name stays with the step when it goes from Undo to Redo and back.
- Toolbar buttons, their tooltips and the Customize window still say Undo and Redo.
- Docs:
  - `research/undo-names.md` (new): the rules and the names.
  - `research/ui-inventory.md`: three notes now say built in openscrap F89.
  - `README.md`: F89 taken off Known gaps.
  - `docs/help.md`: a line says the Edit menu names the step.

## The check

- `tests/app_menus.rs`: a new test moves, groups, pins, cuts, pastes, locks, unlocks and deletes in the app and duplicates a page. After each, it reads the names in the Edit menu.
- A picture of the menu with names is drawn by `every_menu_is_drawn`.

## What failed

- The first full test run: a test in `tests/app_customize_menus.rs` expected plain "Undo" after a caption was added. It now expects "Undo add caption".
- The second: five tests in `tests/editor_clipboard.rs` looked for the row by the bare name Undo. Their helper now takes the step's name after it.

## Not verified

- The original's wording for the names openscrap decided itself (see `research/undo-names.md`). The original was not run, and the research is silent on them, so these names may differ from the original's.
