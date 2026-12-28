# F61: Spell checker

The spell checker of the Caption, Ribbon Text and Journal Text windows: wrong words are marked as you type, the Spelling window goes through them, and the Spell Checker page is in Preferences. Rules are in `research/spelling.md`.

## What

- The Spelling button in the three text windows opens the Spelling window at the first wrong word. Its buttons: Ignore, Ignore All, Add, Change, Change All, Suggest, Close.
- Wrong words get a red wave as you type. The word being typed is not marked until it is finished.
- A marked word is corrected with the Spelling button.
- Auto-correct puts right a short list of sure slips. Two initial capitals are corrected. Capitalize sentences is optional.
- Preferences > Spell Checker: nine options, the custom dictionary, and the main dictionaries.
- Each of these is a settings file line.

## Code

- `src/app/spelling.rs`: the options, the custom dictionary file, the Ignore All words, and the suggestions.
- `src/app/spelling/words.rs`: which words are looked up, and which are left alone.
- `src/app/spelling/corrections.rs`: auto-correct, two initial capitals, and capitalize sentences.
- `src/app/spelling/as_you_type.rs`: the red wave, and putting right as you type.
- `src/app/spelling/window.rs`: the Spelling window.
- `src/app/spelling/page.rs`: the Spell Checker page.
- `src/app/spelling/dictionaries.rs`: the folders, the choice by language, the encodings, and reading.
- `src/app/settings.rs`: the settings file lines for the page.
- Hooked in: `src/app/text_properties.rs` (the Spelling button, the marks, the menu), `src/app/preferences.rs` (the sixth page), and `src/app.rs` (the folders and the language at start).
- Tests: `tests/app_spelling.rs`, plus unit tests in `words.rs` and `dictionaries.rs`.

## Decisions in brief

Full rules and the reasons are in `research/spelling.md`.

- Auto-correct uses a short list of sure slips of our own. It never uses the first suggestion, because names would be changed.
- Ctrl+Z in the box takes an auto-correct back.
- Ignore All lasts until openscrap closes. It is not saved.
- The custom dictionary is `Custom.dic` beside the settings file. It is UTF-8. It is never overwritten if it cannot be read.
- Main dictionaries are found in the system's and LibreOffice's folders. A dictionary elsewhere is added with Add > From a file... on the Spell Checker page. The usual one follows the system's language.
- No Dictionaries folder of openscrap's own.
- Library: spellbook 0.4, pure Rust, chosen over binding the Hunspell C library.
- The main dictionary buttons have icons and words, as in the inventory. "Suggest" is ours.

## What failed

- Two scroll areas in the Spelling window shared an id. Their ids are now different.
- After the Spelling window closed, the keyboard was not back in the text box. It goes back to the box now, at the end of its text.
- The Spell Checker page was too tall for its window. Its rows are closer together now, so the whole page fits.

All three are fixed.

- Many code edits were made with small Python scripts from the shell, against the run's rule to use the edit tool. The results were checked by the build, the tests and clippy.

## Checks run

- `tests/app_spelling.rs`: 9 tests in the app's window.
- Unit tests: the word rules (`what_is_looked_up`), the choice of language (`the_one_for_the_language`), and the encodings (`how_it_is_written`).
- Screenshots were written to `target/tmp/spelling-shots`, and looked at.
- The ignored test `real_ones` was run by hand on real en_US, de_DE_frami and hu_HU dictionaries. They were downloaded to a temp folder, not kept in git.
- clippy.

## Spec review

A fresh reviewer read the diff and the brief.

- Fixed: the address rule skipped ordinary text.
- Fixed: capitals after every line break. A new sentence now needs an empty line.
- Fixed: no icons on the dictionary buttons. They have icons now.
- Taken out as not asked for: the right-click menu (filed as F87), and openscrap's own Dictionaries folder.
- Left: auto-correct has only English slips, as there is no list of ours for other languages.

## Not verified

- How the original's Spelling window looks, and what its auto-correct changes.
- The order of the tick boxes on the original's page.
- Auto-correct with a language other than English.
- A real window by hand. Only the headless harness on Linux was used.
- Windows and macOS dictionary folders. They were not tried on those systems.
- The system's own file window. The tests did not open it.
