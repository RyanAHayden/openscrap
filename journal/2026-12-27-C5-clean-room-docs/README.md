# C5: the docs now say the app stands alone

The app no longer needs a Scrapbook MAX! 2 install. `AGENTS.md`, `README.md` and `GLOSSARY.md` now say so. No code changed.

## Direction

- No Scrapbook MAX! 2 install is needed.
- The app ships its own starter content.
- Built-in clipart and stock photo search are part of the app.
- `.sbm` and `.sm2t` files are still read and written.
- The app is built from the specs in `research/`.
- No Wine or Windows VM runs are used to check parity.
- Movie and Slideshow are out of scope.

## Changes

- `AGENTS.md`: updated for the direction above.
- `README.md`: updated for the direction above.
- `README.md` says the bundled content and the two searches are not built yet. Until then, the app still looks for an install.
- `GLOSSARY.md`: the Extra entry now says starter content and the two searches are standard, not extras.

## Follow-up for C6a

- When install detection is removed, drop the install sentence from `README.md`.
- Also drop the "Original install" term from `GLOSSARY.md`.

## Not verified

- None for code. This is docs only.
- The status text in `README.md` was not checked by running the app.
