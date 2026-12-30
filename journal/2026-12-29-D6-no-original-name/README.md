# D6: take the original's name off the front pages

## Why

- The person asked for the original program's name and its maker's name to come out of the public front pages.
- The front pages are the README, the help text, and the asset notes.

## What changed

- `README.md`
  - Opens with what openscrap is, on its own.
  - The "no install needed" section is now "What comes with it".
  - The clean-room statement is said once.
  - "The original" is introduced once, here.
- `AGENTS.md`
  - Reworded.
  - New rule: do not name the original in the README, docs, app text, release notes, commit messages or pull requests.
  - One exception: a real folder or file value that people or the code need.
- `docs/help.md`: reworded to say "the original".
- `assets/README.md`: reworded.
- `assets/LICENSES.md`: reworded.
- `assets/LICENSES-shapes.md`: reworded.
- `assets/LICENSES-embellishments.md`: reworded.
- `assets/LICENSES-templates.md`: reworded.

Every licence and source fact is kept. Only the name changed.

## Left alone

- `research/`, `journal/` and `plan/`, as asked.
- Source code and tests. They still hold the name where they need the real file and folder values. Not in scope.

## Check

- A case-insensitive search for the name and the maker over `README.md`, `AGENTS.md`, `docs` and `assets` finds two lines.
  - `docs/help.md`, under "Opening a scrapbook". This is the real folder path where old scrapbooks are. Kept on purpose.
  - `assets/Dictionaries/en_US.dic`, line 14324. This is an ordinary English word in a third-party spelling dictionary. Not the publisher. Left alone.
- Tests run: the help window tests (`app_help`, `app_help_mac`).
- The full gate runs at merge and at done.
- Nothing failed along the way.

## Not verified

- The README and the help were not looked at rendered, on GitHub or in the Help window picture.
- Only text changed.
