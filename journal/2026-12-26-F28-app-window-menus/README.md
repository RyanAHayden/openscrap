# F28: the app window and its menus

`openscrap` now opens one window with the original's eight menus. Most items are still greyed until a later task builds them.

## What I did

- `openscrap` with no arguments opens the app window on one empty 8 x 8 inch page.
- `openscrap --version` prints the version.
- `--editor [FILE.sbm]` opens the same window on the sample page or a project file.
- Code:
  - `src/app.rs`: App, run.
  - `src/app/commands.rs`: Command, Action, Entry, MENUS, all.
  - `src/app/menus.rs`: drawing.
  - `src/app/icons.rs`: our own line-drawn icons.
  - One file per menu: `src/app/{file,edit,align,page,object,effects,view,help}.rs`.
- A command is a `static` in its menu's file.
- A command with no action is NotBuilt, so it is greyed.
- A later task builds one by giving it `on_editor` or `on_app` in that file.
- Shortcuts match modifiers exactly, so Ctrl+Alt+4 is not Ctrl+4.
- The editor's two text buttons and its keys now read the table too (`src/editor/add.rs`, `src/editor/input.rs`).
- `editor::run` was replaced by `app::run`, so there is one window.
- Tests: `tests/app_menus.rs` (10 tests) and `tests/smoke.rs`.
- Docs: README (how to open the app, status), `research/ui-inventory.md` (ticks and notes), GLOSSARY.md (App window and Command added, Page editor corrected).
- Ran the real binary with no arguments in a private headless sway: the window "openscrap" opened with the menu bar.

## Decisions

- Exit stays greyed. The brief lists the six that work; F37 builds Exit with its save question.
- No ticks on Fit All, Status Bar, Standard or Common yet, as those things are not there (F29, F30).
- No recent projects row until F38.
- Help and About items say openscrap where the original names itself. The User's Guide keeps its name because it is the original's book.
- Previous Page and Next Page are lit on every page of a multi-page project, as R8's picture m.png shows.
- Ctrl+Shift+Z is kept as a second Redo key.
- Keys are now ignored only while a text field is typed in, not whenever any widget has focus.

## Compared by eye

- Our pictures (`target/tmp/menu-shots`, made by `tests/app_menus.rs`) against `context/screenshots/R4` m1 to m4 and R8 m.png.
- Same: rows, lines, 20-point rows, icon column, grey 245 face, blue 48,150,250 picked row, the open title's blue box.
- Differences: the font is egui's, our menus are a little wider, and the icons are our own drawings.

## What failed

- egui_kittest refuses a render state used twice, so each picture test makes its own.
- My first Edit row count was wrong.
- My first read of the exe's string table kept only the texts with a tooltip part, so it missed the Effects items' help. Read again in full, and used.
- `tests/cli_install.rs` still expected no arguments to print the version. Removed that test; `tests/smoke.rs` checks `--version`.
- `cargo fmt` also changed five files that are not part of this task. Put them back.

## Notes for later tasks

- egui turns Ctrl+C, Ctrl+X and Ctrl+V into Copy, Cut and Paste events, not key presses (F32).
- egui itself uses Ctrl+0 for its own zoom (F30) and Tab for focus (F31).

## Not verified

- Whether Previous Page on the first page (or Next Page on the last) does anything in the original, such as wrap round. Not tried under Wine; ours does nothing.
- The original's help text for Adjust Color, Reset Menu and the three Toolbars items: the exe's string table has none, so ours are our own words.
- Shortcuts on macOS and Windows (only Linux here).
- Clicks and keys in the real window (only driven through egui_kittest).
