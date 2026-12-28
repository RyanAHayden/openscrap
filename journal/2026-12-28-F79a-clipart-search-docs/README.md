# F79a: Clipart Search docs

F79's session ended before its journal and docs. So its code landed as "part".

F79a compared the code with the F79 text. Every asked part was in place. No code change.

F79a wrote the docs:

- `research/online-search.md`: new. Clipart only. A later task adds photos.
- `research/adding-pictures.md`: one bullet under "Where openscrap differs, on purpose".
- `docs/help.md`: five bullets under "Adding pictures".
- `README.md`: Clipart Search is no longer listed as still to come. Stock photo search still is.

## Checked

- The 8 tests in `tests/clipart_search.rs` pass.
- Their pictures of the Clipart Search tab (found, and offline) were looked at.
- One real run of the search code:
  - Wikimedia Commons, "flower": 20 results, and a next part of 20. The small pictures read. A drawing downloaded as a 960 x 555 PNG.
  - Openverse: 20 results. Its next part was refused as busy, because the 10 searches a day were used up.

## Not verified

- Openverse's page size and its 240 limit. The daily searches were used up, so these are F79's numbers.
- The real services through the app window, by hand. The window was only driven against the test server.
- Windows and macOS.
