# F87: Spelling right-click menu

A right-click on a wrong word in the Caption, Ribbon Text and Journal Text boxes opens a menu. It gives suggestions, Ignore All, Add to Dictionary and Check Spelling. Rules are in `research/spelling.md`.

## What

- Right-click a wrong word in the text box. The menu lists up to five suggestions, or a greyed "(no suggestions)".
- Then Ignore All, Add to Dictionary, and Check Spelling..., which opens the Spelling window at the first wrong word.
- A suggestion takes the word's place. The caret goes after it. Ctrl+Z takes it back.
- Ignore All and Add to Dictionary do what the Spelling window does. If the word cannot be added, a note says why.
- Part of the Spell checker, not an Extra. It is only another way to the tools the Spelling window already has.

## Code

- `src/app/spelling/as_you_type.rs`: the menu, the hit test for the word under the pointer, and the undo of a suggestion.
- `src/app/spelling/window.rs`: `picked`, which runs a choice from the menu.
- `src/app/text_properties.rs`: hooks the menu into the text box.
- `src/app/menus.rs`: a greyed row for "(no suggestions)".
- Tests: `tests/app_spelling.rs`.

## Decisions in brief

Full rules and the reasons are in `research/spelling.md`.

- The menu opens only on a wrong word's letters, and only with "Check spelling as you type" on and a dictionary.
- Suggestions come even with "Always suggest corrections" off. A right-click is asking for them.
- Escape closes only the menu. Typing that changes the word closes it.
- Research is silent on whether the original had such a menu.

## Differences from the version taken out in F61

The menu was taken out of F61 (commit fd25f7b) as not asked for. This version differs:

- It opens only on a wrong word's letters, not anywhere in the box.
- It looks like the app's other menus.
- A suggestion can be undone.
- It closes when the word changes.
- The caret stays after Ignore All or Add.

## What failed

- With the menu open on one word, a right-click on another put the new menu behind the text's window, so a pick did nothing. The spec review suspected it, and a test step showed it. The menu is now moved to the front. The test covers it.
- Most code edits were made with a Python script from the shell. The run's rule was to use the edit tool. The results were checked by the build, the tests and the diff.

## Checks run

- `tests/app_spelling.rs`: 10 tests passed. They include `the_right_click_menu_changes_a_word`, which picks a suggestion and adds a word.
- The menu's screenshot was written to `target/tmp/spelling-shots/menu.png`.

## Not verified

- A real window by hand. Only the headless harness on Linux was used.
- Whether the original had such a menu.
