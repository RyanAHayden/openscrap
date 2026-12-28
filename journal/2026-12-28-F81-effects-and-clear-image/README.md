# F81: Effects and Clear image in the object's menu

An object's right-click menu now has Effects and Clear image. Rules are in `research/right-click-menus.md`.

## What

- Effects: a submenu with the Effects menu's items, after Arrange. Only when the selected object is a photo or an embellishment.
- Clear image: before Restore aspect. Only for a photo or an embellishment.
- All the Effects items are still greyed. They are not built yet (other tasks).
- Clear image takes the picture out of each selected photo or embellishment. The object becomes an empty photo frame in the same place. It is one Undo step.
- Clear image keeps the transparency, the shadow and a photo's shape. The crop, flips, eraser and Adjust color go with the picture. An embellishment's shape goes too.
- Pinned objects count. Locked objects are skipped. Groups and other kinds are left alone.

## Code

- `src/app/context_menus.rs`: the Effects and Clear image rows in the object's menu.
- `src/app/object.rs`: the Clear image command.
- `src/editor/right_click.rs`: which objects Clear image works on, and what it changes.
- `src/project_model.rs`: see Saving below.
- `tests/app_context_menus.rs`: the tests.

## Saving

- `write_look` in `src/project_model.rs` now writes a changed shape: ApplyShape, InvertShape, ShapeFile, and ShapeTransforms, sized from the shape picture.
- A removed eraser is turned off in the file (ApplyEraser 0). The eraser stays in the file, turned off.
- The shape part is exercised by F45's tests, on this same branch.

## Tests

- 13 tests in `tests/app_context_menus.rs`, all pass.

## Notes

- `research/right-click-menus.md`: the object menu rows, and the Clear image rules.
- `research/ui-inventory.md`, section 4: the object bullet notes F81.
- `research/ui-inventory.md`, section 7: the Clear image entry notes F81.

## Not verified

- Clear image's behaviour is openscrap's own decision. It is not seen in the original.
- Not tried by hand in a real window. Only the headless test harness was used.
