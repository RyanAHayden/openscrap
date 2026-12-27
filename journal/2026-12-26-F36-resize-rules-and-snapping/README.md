# F36: resize rules and snapping

Resizing now follows the original's rules: photos keep their aspect, and Shift changes that for each kind of item. Moving an object snaps it to the page edge, and Ctrl during the move stops the snap.

## What was built

- `src/editor/snap.rs`: new. Snaps a moved object to the page edges.
- `src/editor/input.rs`, `src/editor/geometry.rs`, `src/editor/selection.rs`, `src/editor.rs`: the resize rules, which items resize only with Shift, and the snap during a move.
- `src/project_model.rs` and `src/model.rs`: `TextItem` gets `bendable`, read from the project file. The editor could not tell a bendable caption from a plain one before.
- Ribbon and journal letters grow with a resize.
- `tests/editor_resize_rules.rs`: new. `tests/editor_handles.rs` also changed, four lines.

## Decisions

- Snapping by letters needs `text_ink` from page_render. F35 had just landed it on main, and this branch did not have it. So `src/page_render/ink.rs` and its lines in `src/page_render.rs` were taken from main unchanged. Main was not merged in.
- Modifier keys are read when the button goes down, because egui reports a drag late.
- A press that does not move never snaps. A click does not jump an object to the edge.

## What failed

- The first run moved the window to 0,0. Every y was then 30 px off, so sides were hit instead of corners. It was redone with the window at 4,30.
- A Shift+drag sweep turned the photo. The test was restarted from a clean page.
- Shift+click could not add texts to a selection. Select All was used instead.

## Not verified

- The original on Windows.
- Embellishments and paper scraps in the original. Only empty photo frames and texts were measured.
- Alt pressed after the button goes down, in snapping. The test object was spoiled by then.
- Snapping's exact limit, between 3.84 and 4.16 px.
- What a bendable caption with bent lines does.
- Whether the original snaps on an axis that a Shift move keeps still. openscrap does not.
- Our real window. Only egui_kittest drove it.
