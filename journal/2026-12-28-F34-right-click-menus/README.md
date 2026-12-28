# F34: right-click menus

openscrap now has two right-click menus: the page's, and an object's. Rules are in `research/right-click-menus.md`.

## What

- The page's menu: Paste, the six Add items (Journal Text among them), Save As Image, Settings.
- An object's menu: Properties, Cut, Copy, Delete, Align, Arrange, Group, Ungroup, Lock (or Unlock), Pin, Unpin, Restore aspect, Bendable on a text, Save As PNG.
- Greyed, not built yet: Properties, Journal Text, Save As Image (F55), Save As PNG (F55), Bendable (F48).
- Paste from the page's menu puts the copied objects where you right-clicked. It is one Undo step.
- Restore aspect gives photos, embellishments and paper scraps the shape of the part of their picture they show. Width, turn and top-left corner stay.
- Unlock is in the object's menu when a selected object is locked.
- A right-click selects the object under the pointer, or keeps the selection when the object is already selected.

## Code

- `src/app/context_menus.rs`: the two menus and their rows.
- `src/editor/right_click.rs`: the selection rules, Paste at the pointer, Unlock, Restore aspect.
- `src/app/object.rs`: the Unlock, Restore aspect, Bendable, and Save As PNG commands.
- `src/editor.rs` and `tests/app_context_menus.rs`: wiring, and the tests.

## Tests

- 11 tests in `tests/app_context_menus.rs`.
- One of them draws both menus with a GPU into `target/tmp/right-click-shots`. It skips when no GPU adapter is found, unless `OPENSCRAP_REQUIRE_GPU` is set.

## Notes

- `research/ui-inventory.md`, section 4: both context-menu bullets are ticked, with the greyed rows named.
- `GLOSSARY.md`: "Right-click menu" added.
- Filed F81: Effects and Clear image in the object's menu.
- The spec review found no bug. It asked why Bendable is hidden, not greyed, on a photo: the notes saw it only on texts.

## Not verified

- Restore aspect, the lines between rows, and the locked and backdrop rules are openscrap's own decisions. They are not checked against the original. Clean-room work, so none is required.
- Not tried by hand in a real window on Windows, macOS or Linux. Only the headless test harness was used.
