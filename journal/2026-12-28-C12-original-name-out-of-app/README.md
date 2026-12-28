# C12: take the original's name out of the app

The app no longer shows the original program's name, Scrapbook MAX! 2, in the places a user sees it. Saved files and the Documents folder keep the old name on purpose.

## What changed

- About box (`src/app/help.rs`): now says "An open-source digital scrapbooking app" and "openscrap is an independent project with content of its own."
- Preferences, Content group (`src/app/preferences.rs`): "Content From Scrapbook MAX! 2" is now "Older Scrapbooks".
- Project reader error (`src/project.rs`): now starts "not a scrapbook project (.sbm)".

## Kept on purpose

- `IRProductName` "Scrapbook MAX! 2.0" in saved projects. Other programs read it, so it stays.
- The Documents folder "Scrapbook MAX! 2.0/Projects". Users already have files there, so it stays.

## Left to other tasks

- The Help window text in `docs/help.md` still names the original. Task D6 covers it.
- Code comments still name the original. Task C13 covers them.

## Tests

- `tests/app_help.rs`: the About box text.
- `tests/app_preferences.rs`: the Content group name.
- `tests/project_format.rs`: one new check on the reader error text.

## Not verified

- none
