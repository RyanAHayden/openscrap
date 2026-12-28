# C6a: remove install detection

openscrap no longer looks for a Scrapbook MAX! 2 install. It uses only its built-in content and the user's own content in the `openscrap` folder of their documents.

## What was removed

- `--find-install`, `OPENSCRAP_INSTALL`, and the Wine and Program Files search.
- The "Scrapbook MAX! 2 was not found" line and the "Find It..." button.
- The `install = ` settings line. An old one is ignored.
- `src/install.rs`. `ContentKind` is now in `src/gallery.rs`.

## What changed

- Create New Scrapbook and Page > Add list the built-in themes and the user's Templates folder.
- Built-in themes cannot be renamed or deleted. The user's can.
- The picture picker's Gallery shortcut opens the galleries' Photos folder.
- `docs/help.md`, `README.md`, `GLOSSARY.md` and `research/` no longer describe the install search. The glossary entry Original install is removed.
- `tests/standalone_no_install.rs` is new.

## Decisions

- (a) File > Open still lists Documents/Scrapbook MAX! 2.0/Projects. Those are the user's own saved scrapbooks, not an install.
- (b) The Wine-drive users search went with the install detection.
- (c) The old tests' fake installs became the user's own Templates and Gallery folders.
- (d) Added `App::load_user` so the startup path is testable.
- (e) The real-original tests now read only `context/`, with no env override for the install. `OPENSCRAP_REAL_INSTALL` became `OPENSCRAP_REAL_GALLERY`.

## Not verified

- macOS and Windows behaviour was not run. This machine is Linux.
- Built-in themes and papers loading: `assets/` has none yet (only embellishments and fonts), so Create New
  Scrapbook lists only Blank Scrapbook. `tests/standalone_no_install.rs` checks whatever themes are there.
- The app window was checked through test screenshots, not a real desktop window.
- The tests that read the original's templates from `context/` pass without checking anything when the
  files are absent; whether they ran here was not checked.
