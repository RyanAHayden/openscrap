# C6b: remove the legacy menu items

Removed the menu items the owner chose to leave out. Publish To now has Print..., Order Prints Online..., Images..., PDF... and HTML....

## What was removed

- Help > Scrapbook MAX! User's Guide.
- File > Publish To > Movie, Slideshow, Photo CD, Slideshow CD and Screensaver. They are also gone from the Publish button's list (F7).
- Code that only these items used:
  - their icons, in `src/app/icons.rs`;
  - the guide lookup in the install, in `src/app/help.rs` and `src/app.rs`;
  - the "Cannot open" message box for the guide, in `src/app/help.rs`.
- The system file opener stays, because Import Template uses it.

## Files

- `src/app.rs`, `src/app/file.rs`, `src/app/help.rs`, `src/app/icons.rs`: the removed items and their code.
- `tests/app_help.rs`, `tests/app_menus.rs`, `tests/app_toolbars.rs`: updated to match.
- `docs/help.md`: the User's Guide section is gone.
- `README.md`: the status list no longer mentions the User's Guide.
- `research/ui-inventory.md`: the original's items are kept. Each removed Publish To item and the User's Guide line now say openscrap leaves them out (C6b).

## Decisions

- Older saved research about the original's Publish To behaviour is kept. It describes the original, not openscrap.

## What failed on the way

- The first test runs used a stale build: the menu still showed the User's Guide after it was gone from the source. `cargo clean -p openscrap` fixed it, and the menu, help and toolbar tests then passed.

## Not verified

- none
