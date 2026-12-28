# F48: bend text on the page

Ribbon text and bendable captions bend on the page, with control dots. Rules are in `research/bending.md`.

## What

- One selected ribbon text or bendable caption, not pinned or locked, shows its line or lines with control dots, not the box. With Shift held, the box and handles show instead.
- Drag a dot to bend the text. One Undo step. Dragging back to the start leaves no change.
- On a caption, an end dot also moves the frame. A middle dot leaves it.
- Drag a caption's top or bottom line between its dots to move that line. Dragging ribbon text's curve moves the text.
- Right-click on the line to add a dot there. No menu opens. One Undo step.
- Bendable in the right-click menu switches a caption between bendable and straight. Ribbon text is ticked and greyed. Journal text is greyed.
- Bent text can be clicked where its letters stand outside its frame.
- Resizing text bent almost flat scales by its other side, so it does not jump in size.

## Code

- `src/editor/bend.rs`: the new file. It holds the lines and dots, the drag, adding a dot, and Bendable.
- `src/editor.rs`, `src/editor/input.rs`, `src/editor/selection.rs`, `src/editor/right_click.rs`, `src/editor/geometry.rs`: the drag, the selection, the right-click and resizing.
- `src/app/object.rs`, `src/app/context_menus.rs`: the Bendable command and its menu row.
- `src/page_render.rs`, `src/page_render/ribbon.rs`: `nearest_on_ribbon`, for the place of a new dot.
- `tests/editor_bend.rs`: the new tests.
- `tests/editor_resize_rules.rs`, `tests/app_context_menus.rs`: changed, because corners now have dots.

## Decisions

- From the notes: the dots show without Shift, a dot drag bends, and a caption's bottom line moves as a whole.
- Openscrap's own: the top line moving as a whole, the frame rules, the Bendable menu rules, the click outside the frame, and the rest of `research/bending.md`.
- Dots are 5 points across, with a 9 point grab reach. Both were chosen, not measured.
- Ribbon text's frame is the box round its control points, turned as the line from first to last. A bent flat ribbon has no height, so the click needs the letter-height reach.

## Tests

- 14 tests in `tests/editor_bend.rs`. They drag and add dots, undo both, and save and reopen.
- The spec review found one bug, now fixed with a test: on a connected curve with its first point again at its end, a drag moved only one of the two.
- One of the tests draws pictures to `target/tmp/bend-shots`. Those were looked at: the dots and lines sit where they should, and the letters follow the lines.
- Some of the first source edits were made with a script through the shell, not with the editing tool the brief asks for.

## Notes

- `research/bending.md`: the rules, which are from the notes and which are openscrap's own, and the code locations.
- `research/ui-inventory.md`, section 4: the Object line no longer says Bendable is greyed for a caption. Section 6: the Bendable text line is ticked.
- `research/snapping.md`: the openscrap section's bullet on eight handles is updated.
- `research/right-click-menus.md`: the Bendable row, and the right-click on a line rule.
- `research/text-properties.md`: Bending on the page is built in F48.
- `docs/help.md`: the page editor has bullets on bending. The "not built yet" line is gone.
- `GLOSSARY.md`: the Control dot term.

## Not verified

- Not tried by hand in a real window. Only the headless test harness was used.
- Dot size, reach and look were chosen, not compared with the original.
- The top line moving when dragged was not measured in the original.
